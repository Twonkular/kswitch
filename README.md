# kswitch

A simple command line tool for light/dark theme switching in KDE Plasma.

![transition.gif](transition.gif)

## Features

- Simple command line interface to set or toggle theme
- Easy to configure a keyboard shortcut — just make a keyboard shortcut for `kswitch toggle`
- Configurable through a simple config file (`~/.config/kswitch/config.toml` by default)
- Switches KDE Plasma's global theme, color scheme, wallpaper, and cursor theme
- Switches Konsole theme and also updates theme for all open Konsole instances, their tabs and future tabs in open windows.
- Time-based default theme, with current state tracked between runs
- Support for user-defined scripts to run on switch (`~/.config/kswitch/light/`, `~/.config/kswitch/dark/`)
- Synchronous, multithreaded design for smooth transitions

## Installation Instructions

### Dependencies

- KDE Plasma (tested on 6.3.5)
- A running D-Bus session bus (standard on any Plasma session)
- `kde-cli-tools` (provides `plasma-apply-desktoptheme`, `plasma-apply-colorscheme`, `plasma-apply-cursortheme`)
- Rust (for building from source)
- `cargo` for installation

### From Cargo

```sh
cargo install kswitch
```

### From Source

```sh
git clone https://github.com/Twonkular/kswitch
cd kswitch
cargo install --path .
```

## Usage

```sh
kswitch toggle         # Toggle between light and dark themes
kswitch set light      # Force light mode
kswitch set dark       # Force dark mode
kswitch config edit    # Open config in your default editor
```

## Configuration

`kswitch` uses a simple TOML config file located at the system default location:

```sh
~/.config/kswitch/config.toml
```

It includes paths and names of your preferred themes, wallpapers, etc. The config can be created or edited using your default editor with:

```sh
kswitch config edit
```

Every field under `[light]`/`[dark]` (`wallpaper`, `color_scheme`, `desktop_theme`, `terminal_profile`, `cursor_theme`) is optional — if you remove one, `kswitch` simply leaves that aspect untouched when switching rather than failing to load.

`terminal_profile` is the name of the Konsole profile to switch to (i.e. a profile you've created via Konsole's Settings → Manage Profiles, without the `.profile` suffix). The first time `kswitch` generates a config, it looks for existing profiles with "light" or "dark" in their name and uses those; if it can't find a match for one (or either), it falls back to whichever Konsole profile is currently active, so it never switches you to a nonexistent profile. Edit the config directly if you want to point light/dark at specific profiles.

## Configuring a keyboard shortcut

You can create a custom keyboard shortcut in KDE System Settings to run `kswitch toggle`.

Recommended shortcut command:

```sh
sh -c "kswitch toggle"
```

(execution in an interactive shell like this prevents and issues with kswitch not being in the PATH)

## Warnings

- Currently tested only on **KDE Plasma 6.3.5** (Manjaro Linux).
- Functionality may vary or break on other Plasma versions or KDE-based environments.
- Use at your own risk and backup your theme settings.

## Future Improvements

- [ ] Kvantum engine theme switching (for Qt apps)
- [ ] Interactive configuration tool
- [ ] Implement timed changes via `systemctl` and `systemd` timers
- [ ] Replace binary dependencies with full D-Bus control where possible.
- [ ] Automatic scheduling based on user config settings
- [ ] Sunrise/sunset-based scheduling using [`sunrise`](https://crates.io/crates/sunrise)
- [ ] Support for other terminal emulators.

## License

MIT License. See `LICENSE` file for details.

## Contributions

Feel free to open issues or submit pull requests. I will look at them if/when I have time.

## Existing solutions

Take a look at [koi](https://github.com/baduhai/Koi) and [YinYang](https://github.com/oskarsh/Yin-Yang). These do similar things, but there is no way to create a keyboard shortcut in Koi, and YinYang feels slow. Neither offer theme switching on active Konsole sessions.

## Declaration of AI Assistance

The vast majority of the code in this repository is human written. Claude AI was used at the later stages to add a couple of additional features and to abstract some shared functionality.
