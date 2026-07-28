use std::path::PathBuf;

/// Directories that may contain user-created or system Konsole profiles.
fn default_profile_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(data_dir) = dirs::data_dir() {
        dirs.push(data_dir.join("konsole"));
    }
    dirs.push(PathBuf::from("/usr/share/konsole"));
    dirs
}

/// Returns the names (without the `.profile` extension) of all `.profile`
/// files found in the given directories.
fn list_profile_names(dirs: &[PathBuf]) -> Vec<String> {
    let mut names = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("profile") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    names.push(stem.to_string());
                }
            }
        }
    }
    names.sort();
    names
}

/// Finds the first profile name containing `keyword` (case-insensitive).
fn find_profile_containing(names: &[String], keyword: &str) -> Option<String> {
    names
        .iter()
        .find(|name| name.to_lowercase().contains(keyword))
        .cloned()
}

/// Returns the current default Konsole profile name (without the `.profile`
/// suffix), read from `konsolerc`'s `[Desktop Entry]` section, if found.
fn current_profile(konsolerc: &PathBuf) -> Option<String> {
    let contents = std::fs::read_to_string(konsolerc).ok()?;

    let mut in_desktop_entry = false;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_desktop_entry = trimmed == "[Desktop Entry]";
        } else if in_desktop_entry && trimmed.starts_with("DefaultProfile=") {
            let profile = trimmed.trim_start_matches("DefaultProfile=").trim();
            return Some(profile.trim_end_matches(".profile").to_string());
        }
    }
    None
}

/// Determines which Konsole profiles to use as the light/dark config
/// defaults: a profile whose name contains "light"/"dark" if one exists,
/// otherwise the currently active profile (read from `konsolerc`) for both,
/// which leaves the profile unchanged until the user configures something
/// more specific.
pub fn get(konsolerc: &PathBuf) -> (Option<String>, Option<String>) {
    let names = list_profile_names(&default_profile_dirs());
    let current = current_profile(konsolerc);

    let light = find_profile_containing(&names, "light").or_else(|| current.clone());
    let dark = find_profile_containing(&names, "dark").or_else(|| current);

    (light, dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_profile_containing_matches_case_insensitively() {
        let names = vec![
            String::from("Breath"),
            String::from("MyLightTheme"),
            String::from("dark"),
        ];

        assert_eq!(
            find_profile_containing(&names, "light"),
            Some(String::from("MyLightTheme"))
        );
        assert_eq!(
            find_profile_containing(&names, "dark"),
            Some(String::from("dark"))
        );
        assert_eq!(find_profile_containing(&names, "nonexistent"), None);
    }

    #[test]
    fn test_list_profile_names_reads_profile_files() {
        let dir = std::env::temp_dir().join("kswitch_test_list_profile_names");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("light.profile"), "").unwrap();
        std::fs::write(dir.join("dark.profile"), "").unwrap();
        std::fs::write(dir.join("notes.txt"), "").unwrap();

        let names = list_profile_names(&[dir.clone()]);
        assert_eq!(names, vec![String::from("dark"), String::from("light")]);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_current_profile_parses_default_profile() {
        let path = std::env::temp_dir().join("test_konsolerc_current_profile");
        std::fs::write(&path, "[Desktop Entry]\nDefaultProfile=custom.profile\n").unwrap();

        assert_eq!(current_profile(&path), Some(String::from("custom")));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_current_profile_missing_file() {
        let path = std::env::temp_dir().join("test_konsolerc_does_not_exist");
        assert_eq!(current_profile(&path), None);
    }
}
