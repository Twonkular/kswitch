use crate::config::Config;
use crate::theme::Theme;
use log;
use std::error::Error;
use std::fs;
use std::io::Write;
use std::result::Result;
use zbus;
use zbus::blocking::{Connection, Proxy};

fn set_default_profile(profile: &str, config: &Config) -> Result<(), Box<dyn Error>> {
    log::debug!("Setting default Konsole profile to: {}.profile", profile);

    // Read the file contents into a String
    let contents = fs::read_to_string(&config.konsolerc)?;

    // Prepare a buffer to store the modified lines
    let mut output = Vec::new();
    let mut in_desktop_entry = false;

    for line in contents.lines() {
        let trimmed = line.trim();

        // Track section headers
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_desktop_entry = trimmed == "[Desktop Entry]";
        }

        // Update the DefaultProfile key if in the right section
        if in_desktop_entry && trimmed.starts_with("DefaultProfile=") {
            output.push(format!("DefaultProfile={}.profile", profile).to_string());
        } else {
            output.push(line.to_string());
        }
    }

    // Write the modified content back to the file
    let mut file = fs::File::create(&config.konsolerc)?;
    for line in output {
        writeln!(file, "{}", line)?;
    }

    log::info!("Default Konsole profile updated to: {}.profile", profile);
    Ok(())
}

// Konsole exposes each open tab/window as a child node under /Sessions or /Windows
// (e.g. /Sessions/1, /Sessions/2, ...), one per item. We introspect the parent node
// to discover every child rather than assuming a single "/Sessions/1" or "/Windows/1",
// since a Konsole process can have many tabs and, in single-instance mode, many windows.
fn get_child_object_paths(
    connection: &Connection,
    service_name: &str,
    parent_path: &str,
) -> Result<Vec<String>, Box<dyn Error>> {
    let proxy = zbus::blocking::fdo::IntrospectableProxy::builder(connection)
        .destination(service_name)?
        .path(parent_path)?
        .build()?;

    let xml = proxy.introspect()?;

    let child_paths = xml
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix("<node name=\"")
                .and_then(|rest| rest.split('"').next())
        })
        .map(|name| format!("{}/{}", parent_path, name))
        .collect();

    Ok(child_paths)
}

// Calls a D-Bus method on every given object path independently, logging the
// outcome of each so that one failure (e.g. a stale tab) doesn't prevent the
// others from being updated.
fn call_on_paths<F>(
    connection: &Connection,
    service_name: &str,
    object_paths: &[String],
    interface: &str,
    description: &str,
    session_id: &String,
    call: F,
) where
    F: Fn(&Proxy) -> Result<(), Box<dyn Error>>,
{
    for object_path in object_paths.iter() {
        log::debug!(
            "Setting Konsole {} {} (session {})",
            description,
            object_path,
            session_id
        );

        let result = Proxy::new(connection, service_name, object_path.as_str(), interface)
            .map_err(|e| Box::new(e) as Box<dyn Error>)
            .and_then(|proxy| call(&proxy));

        match result {
            Ok(_) => {
                log::info!(
                    "Konsole {} {} (session {}) updated successfully",
                    description,
                    object_path,
                    session_id
                );
            }
            Err(e) => {
                log::warn!(
                    "Failed to update Konsole {} {} (session {}): {}",
                    description,
                    object_path,
                    session_id,
                    e
                );
            }
        }
    }
}

fn set_session_theme(session_id: &String, profile: &str) -> Result<(), Box<dyn Error>> {
    // Connect to the session bus
    let connection = Connection::session()?;

    // Compose the D-Bus destination
    let service_name = format!("{}", session_id);

    // Update every open tab so already-visible terminals reflect the new theme.
    let tab_paths = get_child_object_paths(&connection, &service_name, "/Sessions")?;
    call_on_paths(
        &connection,
        &service_name,
        &tab_paths,
        "org.kde.konsole.Session",
        "tab",
        session_id,
        |proxy| {
            proxy.call_method("setProfile", &profile)?;
            Ok(())
        },
    );

    // Also update each window's default profile. Konsole reads konsolerc's
    // DefaultProfile once, at startup, and caches it in memory from then on, so
    // without this, any new tab opened later in an already-running window would
    // keep using whichever theme was active when that window was first launched.
    let window_paths = get_child_object_paths(&connection, &service_name, "/Windows")?;
    call_on_paths(
        &connection,
        &service_name,
        &window_paths,
        "org.kde.konsole.Window",
        "window default profile",
        session_id,
        |proxy| {
            proxy.call_method("setDefaultProfile", &profile)?;
            Ok(())
        },
    );

    Ok(())
}

fn get_session_ids() -> zbus::Result<Vec<String>> {
    log::debug!("Retrieving list of Konsole session IDs from D-Bus");

    // Connect to the session bus
    let connection = Connection::session()?;

    // Get a proxy to the org.freedesktop.DBus interface
    let proxy = zbus::blocking::fdo::DBusProxy::new(&connection)?;

    // List all names registered on the bus
    let names = proxy.list_names()?;

    // Filter names that contain "org.kde.konsole"
    let konsole_names: Vec<String> = names
        .into_iter()
        .filter(|name| name.contains("org.kde.konsole"))
        .map(|name| name.to_string())
        .collect();

    log::debug!("Found {} Konsole session(s)", konsole_names.len());
    Ok(konsole_names)
}

pub fn set(theme: &Theme, config: &Config) {
    let style = match theme {
        Theme::Dark => &config.dark,
        Theme::Light => &config.light,
    };

    let profile = match &style.terminal_profile {
        Some(profile) => profile,
        None => {
            log::debug!("terminal_profile not configured for this style; skipping Konsole switch");
            return;
        }
    };

    log::info!("Configuring Konsole theme to profile: {}", profile);

    // Set the default profile in konsolerc
    match set_default_profile(profile, config) {
        Ok(_) => {
            log::debug!("Successfully updated konsolerc default profile");
        }
        Err(e) => {
            log::warn!("Failed to update default Konsole profile: {}", e);
        }
    }

    // Get all active Konsole sessions and update their profiles
    match get_session_ids() {
        Ok(session_ids) => {
            if session_ids.is_empty() {
                log::debug!("No active Konsole sessions found");
                return;
            }

            log::info!(
                "Updating {} active Konsole session(s) to profile: {}",
                session_ids.len(),
                profile
            );

            for session_id in session_ids.iter() {
                match set_session_theme(session_id, profile) {
                    Ok(_) => {
                        log::debug!("Session {} profile updated successfully", session_id);
                    }
                    Err(e) => {
                        log::warn!("Failed to update session {} profile: {}", session_id, e);
                    }
                }
            }
        }
        Err(e) => {
            log::warn!("Failed to retrieve Konsole session IDs: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_open_konsoles() {
        let konsole_ids = get_session_ids().unwrap();

        for id in konsole_ids.iter() {
            println!("{}", id);
        }
    }
}
