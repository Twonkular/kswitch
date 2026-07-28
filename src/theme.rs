use clap::Subcommand;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

/// Theme types, also used as part of the cli subcommand structure
#[derive(Subcommand, Debug, Serialize, Deserialize, PartialEq, Clone)]
pub enum Theme {
    #[command(about = "Set theme to Light")]
    Light,
    #[command(about = "Set theme to Dark")]
    Dark,
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Theme::Light => write!(f, "light"),
            Theme::Dark => write!(f, "dark"),
        }
    }
}

impl FromStr for Theme {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "light" => Ok(Theme::Light),
            "dark" => Ok(Theme::Dark),
            _ => Err(()),
        }
    }
}

/// A style's fields are all optional so that older config files (or configs
/// hand-edited to drop a field) keep loading. A field left out of
/// `config.toml` is simply not switched, rather than failing to parse.
#[derive(Serialize, Deserialize, Debug, PartialEq, Default)]
pub struct Style {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallpaper: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_scheme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop_theme: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor_theme: Option<String>,
}
