# Docs

- [Architecture](ARCHITECTURE.md) — dependency graph, app package contract, theme precedence, installer and release model.
- [Packaging](PACKAGING.md) — per-app release layout, signing, install paths, and Nix outputs.
- [Migration](MIGRATING.md) — old `rofi-hub` install to per-app packages, theme ownership, and aliases.
- [UI style](UI_STYLE.md) — palette, component grammar, profiles, and theme ownership.
- [Screenshot matrix](screenshots/ui/README.md) — four-mode baseline and dated fixture-only interaction evidence.
- [Screen Time user guide](../crates/screen-time/docs/USER_GUIDE.md)
- [Screen Time data safety and updates](../crates/screen-time/docs/AUTO_UPDATE.md)
- [Screen Time evaluation](../crates/screen-time/docs/EVALUATION.md)
- [Screen Time developer notes](../crates/screen-time/docs/README.md)

## Reproduce checks

From the workspace root:

```bash
cargo fmt --check --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
python3 scripts/check-deps.py
python3 scripts/check-app-sync.py
shellcheck install.sh uninstall.sh scripts/*.sh \
  crates/screen-time/scripts/*.sh crates/screen-time/share/rofi-screen-time \
  crates/atomic-note/share/atomic-note crates/atomic-note/tests/menu.sh
bash crates/atomic-note/tests/menu.sh
scripts/test-apps.sh
scripts/test-theme.sh
scripts/test-installer.sh
scripts/test-release-index.sh
scripts/test-bundle.sh
scripts/test-migration.sh
scripts/test-performance.sh
scripts/test-nix.sh
nix flake check
```

## App startup

Run `scripts/test-performance.sh` from the workspace root. It starts all seven
apps five times each and reports the median time for each app. Each launch
must reach the Rofi stand-in and return the expected status after cancellation.
The median must be 400 ms or less. The script also checks that Calendar reuses
its theme file.

The check uses sample data and replaces Rofi with a stand-in that closes
immediately. It measures how long the app takes to prepare to open. For Screen
Time, it measures only the launcher. Time to draw the window is outside this check.

Historical results from release builds at `1b84123` on an AMD Ryzen 7 8845H:

| App | Middle time |
| --- | ---: |
| Calendar | 6 ms |
| Clipboard | 8 ms |
| Keybinds | 5 ms |
| Network | 10 ms |
| Screen Time | 20 ms |
| Atomic Tasks | 20 ms |
| Hub Menu | 6 ms |

These times were recorded before the check verified that each app reached Rofi
and handled cancellation. Rerun the current script to verify a build.
