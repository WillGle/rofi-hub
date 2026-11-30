# Screen Time user guide

Purpose: install, configure, and use Screen Time.

Screen Time is a local tracker for Hyprland or Sway. It records active apps and
shows daily totals, timelines, and sessions in a Rofi popup. History stays on
the device. Window titles are not stored.

## Install

Needs: Hyprland or Sway, Rofi 2.x, systemd user session, `jq` (Sway).

### Distros

Install dependencies, then run the installer as your desktop user.

| Distro | Command |
|---|---|
| Debian/Ubuntu/Mint | `sudo apt install curl minisign rofi` |
| Fedora | `sudo dnf install curl minisign rofi` |
| Arch/Manjaro | `sudo pacman -Syu --needed curl minisign rofi` |
| openSUSE | `sudo zypper install curl minisign rofi` |

```bash
base=https://github.com/WillGle/rofi-hub/releases/latest/download
curl -fsSLO https://raw.githubusercontent.com/WillGle/rofi-hub/main/minisign.pub
curl -fsSLO "$base/install.sh" "$base/install.sh.minisig"
minisign -Vm install.sh -p minisign.pub
bash install.sh --app screen-time
screen-time doctor
rofi-screen-time
```

### Nix

```bash
nix build .#screen-time
./result/bin/rofi-screen-time
```

Or enable `services.rofi-apps.screen-time.enable = true` in Home Manager.

### First launch

```bash
systemctl --user status screen-time.service
screen-time doctor
rofi-screen-time
```

Bind `rofi-screen-time` in your compositor. History:
`${XDG_STATE_HOME:-~/.local/state}/screen-time/screen-time.db`.

## Use

```bash
rofi-screen-time
```

Keys:

| Key | Action |
|---|---|
| `Left` / `Right` | Previous / next day |
| `Up` / `Down` | Select app |
| `Ctrl+PgDn` / `Ctrl+PgUp` | Next / previous app page |
| `Enter` | Expand or collapse details |
| `Esc` | Close |
| `Backspace` | Collapse details |
| `T` | Today |
| `R` | Re-read live snapshot and database |
| `Ctrl+1-3` | Nord / Solarized / Gruvbox |
| `Ctrl+4` | Restore configured theme |

Timeline shows up to 5 apps per page. Expanded details show below it.
App names are normalized and merged on read.

## Theme and font

Config: `${XDG_CONFIG_HOME:-~/.config}/screen-time/config.toml` (optional).
Template: `~/.local/share/screen-time/config.example.toml`.

```bash
screen-time config path
screen-time config init
screen-time config example
```

Example:

```toml
[theme]
mode = "auto" # auto | matugen | static | config | nord | solarized | gruvbox
[font]
family = "JetBrainsMono Nerd Font"
size = 12
[layout]
mode = "auto" # auto | full | compact
```

Modes: `auto`/`matugen` try Matugen then static then fallback. `static` uses
`static.env`. `config` uses built-in fallback. Presets: `nord`, `solarized`,
`gruvbox` (`dark`/`light`/`high-contrast` are aliases).

Font priority: config -> `THEME_MONO_FONT` + `THEME_ROFI_FONT_SIZE` ->
JetBrainsMono Nerd Font 12 pt. Layout auto switches to compact if needed.

Changes apply on next popup open. No daemon restart.

### History retention

Kept forever by default. Opt in with `[retention]`:

```toml
[retention]
events_days = 30
sessions_days = 90
aggregates_days = 365
power_days = 365
```

`0` or missing means keep forever. Invalid TOML keeps all.

## Update and uninstall

Nix: `nix flake update rofi-hub`, then rebuild.

Installer:

```bash
bash install.sh --update screen-time
bash install.sh --uninstall screen-time
bash install.sh --app screen-time --no-service
```

Database and config are kept. See [AUTO_UPDATE.md](AUTO_UPDATE.md).

## Troubleshooting

```bash
screen-time doctor
screen-time doctor --json | jq .
journalctl --user -u screen-time -n 100 --no-pager
```

Common:
- `live snapshot missing`: daemon stopped. Start it.
- `Hyprland event socket not found`: service not in a Hyprland session.
- Empty day on first launch: daemon has not recorded yet.

Snapshot without sqlite3:

```bash
screen-time snapshot --to /tmp/screen-time-snapshot --json
```

See [EVALUATION.md](EVALUATION.md) for charts and comparison.
