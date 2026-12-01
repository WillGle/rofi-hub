# Data safety and updates

Purpose: explain install channels, updates, and database safety.

## Channels

One owner per install. Do not mix channels.

| Channel | Update |
|---|---|
| Nix / Home Manager | `nix flake update rofi-hub`, then rebuild |
| `install.sh` | `install.sh --update screen-time` (signed) |

The installer refuses Nix-owned paths and adds no update timers.

## What an update owns

App package owns binaries, service unit, manifest, fallback theme, and per-app
state file. It never touches the database, config, or migration backups.

Files use `0700` dirs and `0600` files.

## Commands

```bash
bash install.sh --update screen-time
bash install.sh --uninstall screen-time
bash install.sh --app screen-time --no-service
bash install.sh --list
```

Updates keep the original service install choice and leave the daemon's
enabled and running state alone. After updating a running daemon, use
`systemctl --user restart screen-time.service` when you want it to load the
new binary. Uninstall keeps database and config.

## Release verification

Releases are signed with minisign. Key id `F1A59235D536DB40`. Assets include
per-app tarballs (x86_64, aarch64), `index.json`, installer, and signatures.
Installer verifies index, checksum, and signature. `--allow-unsigned` is for
local builds only.

## Database safety

Schema migrates automatically at startup with a backup under
`backups/migrations/`. Backups are never pruned automatically. Run
`screen-time doctor` after updates.
