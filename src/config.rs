use dirs;
use log;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::{File, create_dir_all};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};
use toml;

use crate::get::terminal_profile;
use crate::schedule::Schedule;
use crate::theme::Style;

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    #[serde(skip)]
    pub path: PathBuf,
    #[serde(skip)]
    pub light_scripts_dir: PathBuf,
    #[serde(skip)]
    pub dark_scripts_dir: PathBuf,
    pub light: Style,
    pub dark: Style,
    pub schedule: Schedule,
    pub konsolerc: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        let path = dirs::config_dir().unwrap().join("kswitch/config.toml");

        let konsolerc = PathBuf::from(
            dirs::config_dir()
                .unwrap_or(PathBuf::from("~/.config"))
                .join("konsolerc"),
        );

        // Prefer profiles named for the theme (e.g. "light"/"dark") if they
        // exist; otherwise fall back to whichever Konsole profile is
        // currently active for both, which leaves the profile unchanged
        // until the user configures something more specific.
        let (light_terminal_profile, dark_terminal_profile) = terminal_profile::get(&konsolerc);

        let light_style = Style {
            wallpaper: Some(PathBuf::from(
                "/usr/share/wallpapers/Bamboo/contents/images/5120x2880.png",
            )),
            color_scheme: Some(String::from("BreathLight")),
            desktop_theme: Some(String::from("breath")),
            terminal_profile: light_terminal_profile,
            cursor_theme: Some(String::from("breeze_cursors")),
        };
        let dark_style = Style {
            wallpaper: Some(PathBuf::from(
                "/usr/share/wallpapers/Bamboo at Night/contents/images/5120x2880.png",
            )),
            color_scheme: Some(String::from("BreathDark")),
            desktop_theme: Some(String::from("breath-dark")),
            terminal_profile: dark_terminal_profile,
            cursor_theme: Some(String::from("breeze_cursors")),
        };
        let schedule = Schedule::default();
        Config {
            path: path.clone(),
            light_scripts_dir: path.parent().unwrap().join("light"),
            dark_scripts_dir: path.parent().unwrap().join("dark"),
            light: light_style,
            dark: dark_style,
            schedule: schedule,
            konsolerc,
        }
    }
}

impl Config {
    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        // Serialize the config struct to a TOML string
        let toml_string = toml::to_string(&self)?;

        // create config dir if needed
        if let Some(parent) = self.path.parent() {
            create_dir_all(parent).unwrap();
        }

        // create script dirs if needed
        self.create_script_dirs();

        // Open a file in write mode
        let mut file = File::create(&self.path)?;

        // Write the serialized string to the file
        file.write_all(toml_string.as_bytes())?;

        log::info!("Saved config to {}", self.path.to_string_lossy());
        Ok(())
    }

    pub fn edit(&self) -> Result<(), Box<dyn Error>> {
        let editor = env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());

        // spawn the editor process
        let mut command = Command::new(editor);
        command.arg(&self.path);

        // execute command
        match command.spawn() {
            Ok(mut child) => match child.wait() {
                Ok(status) => log::info!("Editor exited with status: {}", status),
                Err(e) => log::error!("Failed to wait on editor process: {}", e),
            },
            Err(e) => log::error!("Failed to start editor: {}", e),
        };

        Ok(())
    }

    pub fn load(file_path: &PathBuf) -> Result<Config, Box<dyn Error>> {
        // Open the file in read mode
        let mut file = File::open(file_path)?;

        // Read the file contents into a string
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;

        // Deserialize the TOML string into a Config struct
        let mut config: Config = toml::from_str(&contents)?;
        config.path = dirs::config_dir().unwrap().join("kswitch/config.toml");

        // create script dirs if needed
        config.light_scripts_dir = config.path.parent().unwrap().join("light");
        config.dark_scripts_dir = config.path.parent().unwrap().join("dark");
        config.create_script_dirs();

        log::info!("Loaded config from {}", file_path.to_string_lossy());
        Ok(config)
    }

    /// Create light and dark script dirs if they do not exist
    fn create_script_dirs(&self) {
        // Light
        if !&self.light_scripts_dir.is_dir() {
            match fs::create_dir(&self.light_scripts_dir) {
                Err(_) => log::error!(
                    "Failed to create scripts dir at: {}",
                    &self.light_scripts_dir.to_string_lossy()
                ),
                Ok(_) => log::info!(
                    "Created scripts dir at: {}",
                    &self.light_scripts_dir.to_string_lossy()
                ),
            }
        }

        // Dark
        if !&self.dark_scripts_dir.is_dir() {
            match fs::create_dir(&self.dark_scripts_dir) {
                Err(_) => log::error!(
                    "Failed to create scripts dir at: {}",
                    &self.dark_scripts_dir.to_string_lossy()
                ),
                Ok(_) => log::info!(
                    "Created scripts dir at: {}",
                    &self.dark_scripts_dir.to_string_lossy()
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use env::temp_dir;
    use std::fs::remove_file;

    use super::*;

    #[test]
    fn test_create_and_load_config() {
        let light_style = Style {
            wallpaper: Some(PathBuf::from(
                "/usr/share/wallpapers/Bamboo/contents/images/5120x2880.png",
            )),
            color_scheme: Some(String::from("BreathLight")),
            desktop_theme: Some(String::from("breath")),
            terminal_profile: Some(String::from("light")),
            cursor_theme: Some(String::from("breeze_cursors")),
        };
        let dark_style = Style {
            wallpaper: Some(PathBuf::from(
                "/usr/share/wallpapers/Bamboo at Night/contents/images/5120x2880.png",
            )),
            color_scheme: Some(String::from("BreathDark")),
            desktop_theme: Some(String::from("breath-dark")),
            terminal_profile: Some(String::from("dark")),
            cursor_theme: Some(String::from("breeze_cursors")),
        };
        let conf = Config {
            path: temp_dir().join("test_config.toml"),
            light_scripts_dir: temp_dir().join("test_config_light"),
            dark_scripts_dir: temp_dir().join("test_config_dark"),
            light: light_style,
            dark: dark_style,
            schedule: Schedule::default(),
            konsolerc: PathBuf::from(
                dirs::config_dir()
                    .unwrap_or(PathBuf::from("~/.config"))
                    .join("konsolerc"),
            ),
        };

        let _ = conf.save();

        let loaded = Config::load(&conf.path).unwrap();
        assert!(loaded.light.color_scheme == Some(String::from("BreathLight")));
        assert!(loaded.dark.color_scheme == Some(String::from("BreathDark")));
        assert!(loaded.konsolerc.is_file());

        let _ = remove_file(loaded.path);
    }

    #[test]
    fn test_load_config_with_missing_style_field() {
        // Simulates an older config.toml written before the `cursor_theme`
        // field existed: it should still load instead of failing to parse.
        let toml_string = r#"
konsolerc = "/tmp/konsolerc"

[light]
wallpaper = "/usr/share/wallpapers/Bamboo/contents/images/5120x2880.png"
color_scheme = "BreathLight"
desktop_theme = "breath"

[dark]
wallpaper = "/usr/share/wallpapers/Bamboo at Night/contents/images/5120x2880.png"
color_scheme = "BreathDark"
desktop_theme = "breath-dark"

[schedule]
windows = []
"#;

        let path = temp_dir().join("test_config_missing_field.toml");
        fs::write(&path, toml_string).unwrap();

        let loaded = Config::load(&path).expect("Config with a missing field should still load");
        assert_eq!(loaded.light.cursor_theme, None);
        assert_eq!(loaded.dark.cursor_theme, None);
        assert_eq!(loaded.light.color_scheme, Some(String::from("BreathLight")));

        let _ = remove_file(&path);
    }
}
