# rofi-apps

Independent, lightweight apps that open directly in Rofi. Install each app
once and launch it directly. Each app uses its own runtime tools. The optional
Hub Menu only launches apps.

## Apps

| App | Version | Launch | Needs |
|---|---|---|---|
| Calendar | 1.2.0 | `rofi-calendar` | Rofi |
| Clipboard | 0.8.0 | `rofi-clipboard` | Rofi, `cliphist`, `wl-copy` |
| Keybinds | 1.0.0 | `rofi-keybinds` | Rofi, `hyprctl` or `swaymsg` |
| Network | 0.3.0 | `rofi-network` | Rofi, NetworkManager (`nmcli`) |
| Atomic Tasks | 0.1.0 | `atomic-note` | Rofi, Bash, jq, awk, flock |
| Screen Time | 0.5.0 | `rofi-screen-time` | Rofi, `jq`; owns user service |
| Hub menu | 0.3.0 | `rofi-hub-menu` | Rofi, provider manifests (optional) |

All apps use `Ctrl+1-4` for theme switching (`Nord`, `Solarized Light`,
`Gruvbox Dark`, `Auto`) and keep filter and selection after a change.

`rofi-dmenu` is the shared library (`0.3.0`) for the Rust apps.

> `screen-time-rofi` is retired. This repo is the canonical home.
> See [docs/MIGRATING.md](docs/MIGRATING.md).

## UI

Shared design: cards, 1px borders, shared palette, accent strip on active row.
Real captures are in [`docs/screenshots/ui`](docs/screenshots/ui/).

- **Keybinds**: search shortcut + description; 3x10 grid; section bands do not run commands.
- **Clipboard**: Copy/Delete/Clear/Refresh are RASI buttons (`Enter`, `Alt+d`, `Alt+x`, `Alt+r`).
- **Hub Menu**: `Ctrl+1-4` keeps filter, selection, and height.
- **Screen Time**: cursor row is separate from expanded detail.
- **Atomic Tasks**: `Enter` or `Actions` expands Done/Edit/Move/priorities inline.
- **Calendar**: Prev/Today/Next stay visible while typing a date.
- **Network**: 12 nearby Wi-Fi candidates; Details/`Alt+i` inline.

## Install

Two channels: **Nix** (primary) and **install.sh** (secondary, signed per-app).

### NixOS

```nix
inputs.rofi-apps.url = "github:WillGle/rofi-hub";
imports = [ inputs.rofi-apps.nixosModules.default ];
services.rofi-apps.calendar.enable = true;
```

### Home Manager

```nix
imports = [ inputs.rofi-apps.homeManagerModules.default ];
services.rofi-apps.calendar.enable = true;
```

### Nix profile

```bash
nix profile add github:WillGle/rofi-hub#rofi-calendar
```

### Other distros

```bash
base=https://github.com/WillGle/rofi-hub/releases/latest/download
curl -fsSLO https://raw.githubusercontent.com/WillGle/rofi-hub/main/minisign.pub
curl -fsSLO "$base/install.sh" "$base/install.sh.minisig"
minisign -Vm install.sh -p minisign.pub
bash install.sh --app calendar
```

`install.sh --list|--app|--all|--update|--uninstall`. State: `~/.local/state/rofi-apps/installed/<id>`.

Run `bash install.sh --update calendar` to update one app from the latest
signed release, or `bash install.sh --update` to update all installed apps.
Downloads and signature checks happen when you run the installer. It checks
for each app's existing prerequisites. Screen Time's optional user service
records activity. Updates preserve its original install choice and leave its
running state alone.

### Sway

Use a Wayland Rofi build and keep `swaymsg` on PATH. Set
`ROFI_KEYBINDS_SWAY_CONFIG` to force a config file. Screen Time uses `SWAYSOCK`
and `swaymsg`+`jq`. See the [Sway session setup](crates/screen-time/docs/USER_GUIDE.md#sway-session).

## Use

```bash
rofi-calendar
rofi-clipboard
rofi-keybinds
rofi-network
atomic-note
rofi-screen-time
rofi-hub-menu list
```

## Theme

Layers: base theme (user), app layout (package), app override (user),
app theme lock (`Ctrl+1-4`), menu theme (optional).

Resolution order: `~/.config/rofi/<app>.rasi` -> `ROFI_THEME` ->
`~/.config/rofi/theme.rasi` + layout -> packaged layout -> built-in fallback.

## Environment

| Var | Effect |
|---|---|
| `ROFI_BIN` | Rofi executable |
| `ROFI_CONFIG` | Rofi config (`-config`) |
| `ROFI_THEME` | Full theme override |
| `ROFI_APPS_INDEX` | Default release index |
| `ROFI_APPS_PREFIX` | Default install prefix |
| `ROFI_APPS_PUBKEY` | minisign public key |

`ROFI_HUB_*` variables are removed.

## Menu config

Optional `~/.config/rofi-hub-menu/config.toml`:

```toml
[ui]
prompt = "Rofi Hub"
[theme]
mode = "gruvbox"
[launcher]
columns = 3
lines = 10
```

Defaults: 3x10 (clamped). Emoji: 4x15. Power: 3x2.

## Layout

```
crates/rofi-dmenu/       shared library
crates/rofi-*/           apps
crates/atomic-note/      task app
crates/screen-time/      tracker + service
crates/rofi-hub-menu/    optional menu
modules/                 Nix modules
install.sh               installer
scripts/                 release + tests
```

## Development

```bash
nix develop
cargo fmt --check --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
python3 scripts/check-deps.py
python3 scripts/check-app-sync.py
scripts/test-apps.sh
scripts/test-theme.sh
bash crates/atomic-note/tests/menu.sh
scripts/test-installer.sh
nix flake check
```

## License

MIT. See [LICENSE](LICENSE).
