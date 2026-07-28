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

// Konsole exposes each open tab as a child node under /Sessions (e.g. /Sessions/1,
// /Sessions/2, ...), one per tab in the window. We introspect that node to discover
// every tab rather than assuming a single "/Sessions/1", since a window can have many tabs.
fn get_tab_object_paths(
    connection: &Connection,
    service_name: &str,
) -> Result<Vec<String>, Box<dyn Error>> {
    let proxy = zbus::blocking::fdo::IntrospectableProxy::builder(connection)
        .destination(service_name)?
        .path("/Sessions")?
        .build()?;

    let xml = proxy.introspect()?;

    let tab_paths = xml
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix("<node name=\"")
                .and_then(|rest| rest.split('"').next())
        })
        .map(|name| format!("/Sessions/{}", name))
        .collect();

    Ok(tab_paths)
}

fn set_session_theme(session_id: &String, profile: &str) -> Result<(), Box<dyn Error>> {
    // Connect to the session bus
    let connection = Connection::session()?;

    // Compose the D-Bus destination
    let service_name = format!("{}", session_id);

    let tab_paths = get_tab_object_paths(&connection, &service_name)?;

    for object_path in tab_paths.iter() {
        log::debug!(
            "Setting Konsole tab {} (session {}) profile to: {}",
            object_path,
            session_id,
            profile
        );

        // Each tab is updated independently so that one tab's failure
        // (e.g. a stale session) doesn't prevent the others from updating.
        let result: Result<(), Box<dyn Error>> = (|| {
            let proxy = Proxy::new(
                &connection,
                service_name.as_str(),
                object_path.as_str(),
                "org.kde.konsole.Session",
            )?;
            proxy.call_method("setProfile", &profile)?;
            Ok(())
        })();

        match result {
            Ok(_) => {
                log::info!(
                    "Konsole tab {} (session {}) profile set to: {}",
                    object_path,
                    session_id,
                    profile
                );
            }
            Err(e) => {
                log::warn!(
                    "Failed to update Konsole tab {} (session {}): {}",
                    object_path,
                    session_id,
                    e
                );
            }
        }
    }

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
