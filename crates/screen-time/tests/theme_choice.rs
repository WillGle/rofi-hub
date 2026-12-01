mod common;

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;

use common::{Fixture, init_tz};

fn theme_background(fixture: &Fixture) -> String {
    let theme = fixture.render(&["render", "--format", "rofi-theme"]);
    let line = theme
        .lines()
        .find(|line| line.trim_start().starts_with("background-color:"))
        .expect("generated theme has no background");
    line.trim().to_owned()
}

#[test]
fn launcher_theme_cache_reuses_identical_bytes_and_refreshes_changed_palette() {
    let fixture = Fixture::empty();
    let runtime = fixture.paths.runtime_dir.to_str().unwrap();
    let cache = || {
        PathBuf::from(
            fixture
                .render_env(
                    &["render", "--format", "rofi-theme-path"],
                    &[("XDG_RUNTIME_DIR", runtime)],
                )
                .trim(),
        )
    };
    fixture.write_config("[theme]\nmode = \"solarized\"\n");
    let path = cache();
    assert!(path.starts_with(&fixture.paths.runtime_dir), "{path:?}");
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
    let contents = fs::read_to_string(&path).unwrap();
    assert!(contents.contains("#fdf6e3"));
    assert_eq!(cache(), path);
    let hit = fs::metadata(&path).unwrap();
    assert_eq!(hit.ino(), metadata.ino());
    assert_eq!(hit.modified().unwrap(), metadata.modified().unwrap());

    fixture.write_config("[theme]\nmode = \"nord\"\n");
    assert_eq!(cache(), path);
    assert!(fs::read_to_string(path).unwrap().contains("#2e3440"));
}

#[test]
fn theme_shortcuts_persist_to_app_state_and_ctrl4_restores_config() {
    init_tz();
    let fixture = Fixture::new();
    fixture.write_config("[theme]\nmode = \"solarized\"\n");
    let config_path = fixture
        .config_home()
        .join("screen-time")
        .join("config.toml");
    let config_before = std::fs::read_to_string(&config_path).unwrap();
    let choice_path = fixture.paths.state_dir.join("theme-choice");
    let request_path = fixture.dir.path().join("theme-request");
    let request = request_path.to_str().unwrap();

    assert_eq!(theme_background(&fixture), "background-color: #fdf6e3;");

    std::fs::write(&request_path, "").unwrap();
    fixture.render_env(
        &["render", "--format", "rofi"],
        &[
            ("ROFI_RETV", "17"),
            ("SCREEN_TIME_ROFI_THEME_REQUEST", request),
        ],
    );
    assert_eq!(std::fs::read_to_string(&choice_path).unwrap(), "nord");
    assert_eq!(std::fs::read_to_string(&request_path).unwrap(), "reopen");
    assert_eq!(theme_background(&fixture), "background-color: #2e3440;");

    // Screen Time owns its theme choice; no global/hub state is written.
    assert!(
        !fixture.config_home().join("rofi-hub/theme").exists(),
        "screen-time must not write hub theme state"
    );

    // A normal popup open resets the transient UI state, never the theme choice.
    fixture.render_env(&["render", "--format", "rofi"], &[("ROFI_RETV", "0")]);
    assert_eq!(theme_background(&fixture), "background-color: #2e3440;");

    // Ctrl+4 clears the app choice and returns to the configured theme.
    std::fs::write(&request_path, "").unwrap();
    fixture.render_env(
        &["render", "--format", "rofi"],
        &[
            ("ROFI_RETV", "20"),
            ("SCREEN_TIME_ROFI_THEME_REQUEST", request),
        ],
    );
    assert!(!choice_path.exists());
    assert_eq!(std::fs::read_to_string(&request_path).unwrap(), "reopen");
    assert_eq!(
        std::fs::read_to_string(&config_path).unwrap(),
        config_before
    );
    assert_eq!(theme_background(&fixture), "background-color: #fdf6e3;");
}
