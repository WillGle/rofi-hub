# Screen Time

Local screen-time tracker for Hyprland or Sway with a Rofi dashboard.

## Quick start

Install dependencies, then:

```bash
base=https://github.com/WillGle/rofi-hub/releases/latest/download
curl -fsSLO https://raw.githubusercontent.com/WillGle/rofi-hub/main/minisign.pub
curl -fsSLO "$base/install.sh" "$base/install.sh.minisig"
minisign -Vm install.sh -p minisign.pub
bash install.sh --app screen-time
rofi-screen-time
```

Nix:

```bash
nix build .#screen-time
./result/bin/rofi-screen-time
```

Or enable `services.rofi-apps.screen-time.enable = true` in Home Manager.

## Use

- `Left` / `Right`: previous / next day
- `Up` / `Down`: select app
- `Ctrl+PgDn` / `Ctrl+PgUp`: next / previous app page
- `Enter`: expand or collapse details
- `Esc`: close
- `Backspace`: collapse details
- `T`: today, `R`: refresh
- `Ctrl+1-3`: Nord / Solarized / Gruvbox
- `Ctrl+4`: restore configured theme

Full guide: [docs/USER_GUIDE.md](docs/USER_GUIDE.md).
Evaluation: [docs/EVALUATION.md](docs/EVALUATION.md).
Data safety: [docs/AUTO_UPDATE.md](docs/AUTO_UPDATE.md).

[Developer docs](docs/README.md) · MIT license
