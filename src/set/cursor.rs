use log;
use std::io::Error;
use std::process::{Command, Output};

pub fn set(cursor_theme_name: &String) -> Result<Output, Error> {
    log::info!("Applying cursor theme: {}", cursor_theme_name);
    let out = Command::new("plasma-apply-cursortheme")
        .arg(cursor_theme_name)
        .output();

    match &out {
        Ok(output) if output.status.success() => {
            log::info!("Cursor theme applied successfully: {}", cursor_theme_name);
        }
        Ok(output) => {
            log::warn!(
                "Failed to apply cursor theme {}: {:?}",
                cursor_theme_name,
                output.status
            );
        }
        Err(e) => {
            log::error!("Error applying cursor theme {}: {}", cursor_theme_name, e);
        }
    }
    out
}

/// Returns the current KDE Plasma cursor theme name, if found.
#[cfg(test)] // only build for tests
fn get_current_cursor_theme() -> Option<String> {
    let config_path = dirs::home_dir()?.join(".config/kcminputrc");
    let contents = std::fs::read_to_string(config_path).ok()?;

    let mut in_mouse_section = false;
    for line in contents.lines() {
        if line.trim() == "[Mouse]" {
            in_mouse_section = true;
        } else if line.starts_with('[') {
            in_mouse_section = false;
        } else if in_mouse_section && line.starts_with("cursorTheme=") {
            let theme_name = line.trim_start_matches("cursorTheme=").trim();
            return Some(theme_name.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn test_set_cursor_theme() {
        let config = Config::default();

        // KDE only persists `cursorTheme` to kcminputrc once it's been explicitly
        // changed away from its schema default, so a fresh system may not have it
        // set at all. With no known current theme there's nothing to switch away
        // from, so just skip rather than failing the test.
        let Some(current) = get_current_cursor_theme() else {
            return;
        };
        let light = config
            .light
            .cursor_theme
            .expect("light.cursor_theme should be set");
        let dark = config
            .dark
            .cursor_theme
            .expect("dark.cursor_theme should be set");

        let out = if current == light {
            set(&dark)
        } else {
            set(&light)
        };

        assert!(out.is_ok());
    }
}
