//! Sway and Hyprland keyboard shortcut reference.
//!
//! Every `bind` is shown with its section from `# --- Name ---` comments.
//! Shortcuts whose dispatcher is `exec` can be launched from the menu; all
//! other rows are reference only.

use std::collections::HashMap;
use std::fs;
use std::process::{Command, ExitCode, Stdio};

use anyhow::{Context, Result, bail};
use rofi_dmenu::{Item, MenuInput, Outcome, Rofi, Theme, app, paths, ui};

mod sway;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rofi-keybinds: {error:#}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Binding {
    section: String,
    combo: String,
    description: String,
    /// Only `exec` bindings are runnable from the menu.
    command: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedBinding {
    section: String,
    combo: String,
    description: String,
    command: Option<String>,
    key: String,
    mods: String,
    dispatcher: String,
}

impl Binding {
    fn from_parsed(parsed: &ParsedBinding) -> Self {
        Self {
            section: parsed.section.clone(),
            combo: parsed.combo.clone(),
            description: parsed.description.clone(),
            command: parsed.command.clone(),
        }
    }
}

fn run() -> Result<()> {
    let (config, bindings, source_label) = if let Some(config) = sway::config_path()? {
        let bindings = sway::read(&config)?;
        (config, bindings, "Sway config")
    } else {
        let config = paths::config_home().join("hypr/hyprland.conf");
        let text = fs::read_to_string(&config)
            .with_context(|| format!("cannot read {}", config.display()))?;
        (config, parse_config(&text), "hyprland.conf")
    };
    if bindings.is_empty() {
        bail!("no bindings found in {}", config.display());
    }

    let (mut theme, mut theme_path) = app::initial_theme("keybinds");
    let rofi = Rofi::find()?;
    let mut input = MenuInput::default();

    loop {
        let items = build_items(&bindings, &theme);
        let mut options = app::dmenu_options("keybinds", "SHORTCUTS");
        options.theme = theme_path.clone();
        options.extra_args = vec![
            // Substring matching keeps a section header with the bindings it
            // owns instead of fuzzy-matching unrelated header ids.
            "-matching".to_owned(),
            "normal".to_owned(),
            "-mesg".to_owned(),
            // Keep the keyboard hint in the fixed message. A hint row in the
            // filterable list disappears as soon as the user types.
            format!(
                "{}\n{}\n",
                ui::header(
                    "SHORTCUTS",
                    &format!("{} bindings", bindings.len()),
                    source_label,
                    &theme,
                ),
                ui::hint(
                    &[("Enter", "run"), ("Ctrl+1–4", "theme"), ("esc", "close")],
                    &theme,
                ),
            ),
            "-a".to_owned(),
            ui::active_rows(&items),
        ];
        options.theme_str.push(ui::static_header_theme(&theme));
        options.theme_str.push(ui::selected_row_theme(&theme));
        app::bind_theme_shortcuts(&mut options, 0);
        input.restore(&mut options, 1);

        let (outcome, current_input) = rofi.dmenu_with_input(&items, &options)?;
        input = current_input;
        match outcome {
            Outcome::Selected(id) if id == "hint" => return Ok(()),
            Outcome::Selected(id) if id.starts_with("section-") => {
                // A header is not an action. Keep the app open instead of
                // treating the header token as a binding.
            }
            Outcome::Custom(binding) if binding < 4 => {
                if let Some((next, path)) = app::session_theme("keybinds", binding, 0) {
                    theme = next;
                    theme_path = path;
                }
            }
            Outcome::Selected(id) => {
                let index = row_index(&id)
                    .with_context(|| format!("rofi selected an unknown keybinding row: {id}"))?;
                let Some(binding) = bindings.get(index) else {
                    bail!("rofi selected keybinding row {index}, which is out of range");
                };
                if let Some(command) = &binding.command {
                    run_command(command)?;
                }
                return Ok(());
            }
            Outcome::Cancelled | Outcome::Custom(_) => return Ok(()),
        }
    }
}

/// Rofi indexes the row id before the first NUL. Keybind rows put the stable
/// list index first and the shortcut/description after it, so both visible
/// fields are searchable while dispatch still uses the original binding.
fn row_index(id: &str) -> Option<usize> {
    id.split('\t').next()?.parse().ok()
}

/// Parse `hyprland.conf` text into menu rows.
fn parse_config(text: &str) -> Vec<Binding> {
    let variables = collect_variables(text);
    let mut section = "Basic".to_owned();
    let mut bindings = Vec::new();
    let mut pending: Option<Pending> = None;

    for line in text.lines() {
        if let Some(title) = section_title(line) {
            flush(&mut pending, &mut bindings);
            section = title;
            continue;
        }

        let Some(payload) = bind_payload(line) else {
            continue;
        };
        let Some(parsed) = parse_binding(payload, &section, &variables) else {
            continue;
        };

        let extends_workspace = pending.as_ref().is_some_and(|pending| {
            pending.parsed.section == parsed.section
                && pending.parsed.mods == parsed.mods
                && pending.parsed.dispatcher == parsed.dispatcher
                && parsed.key.len() == 1
                && parsed.key.chars().all(|ch| ch.is_ascii_digit())
                && pending.last_key.len() == 1
                && parsed
                    .key
                    .parse::<u32>()
                    .ok()
                    .zip(pending.last_key.parse::<u32>().ok())
                    .is_some_and(|(next, last)| next == last + 1)
        });

        if extends_workspace {
            let pending = pending.as_mut().expect("checked above");
            pending.last_key = parsed.key.clone();
            let range = format!("{}..{}", pending.first_key, pending.last_key);
            pending.parsed.combo = combo(&parsed.mods, &range, &variables);
            pending.parsed.description = if parsed.dispatcher == "movetoworkspace" {
                format!("Move to WS {range}")
            } else {
                format!("Workspace {range}")
            };
            continue;
        }

        flush(&mut pending, &mut bindings);
        pending = Some(Pending {
            first_key: parsed.key.clone(),
            last_key: parsed.key.clone(),
            parsed,
        });
    }

    flush(&mut pending, &mut bindings);
    bindings
}

#[derive(Debug)]
struct Pending {
    parsed: ParsedBinding,
    first_key: String,
    last_key: String,
}

fn flush(pending: &mut Option<Pending>, out: &mut Vec<Binding>) {
    if let Some(pending) = pending.take() {
        out.push(Binding::from_parsed(&pending.parsed));
    }
}

fn parse_binding(
    payload: &str,
    section: &str,
    variables: &HashMap<String, String>,
) -> Option<ParsedBinding> {
    let fields: Vec<&str> = payload.split(',').map(str::trim).collect();
    if fields.len() < 3 {
        return None;
    }
    let mods = fields[0].to_owned();
    let key = fields[1].to_owned();
    let dispatcher = fields[2].to_owned();
    if key.is_empty() || dispatcher.is_empty() {
        return None;
    }
    let argument = fields[3..].join(",");
    let argument = argument.trim();
    let description = describe(&dispatcher, argument);
    let command = (dispatcher == "exec" && !argument.is_empty()).then(|| argument.to_owned());

    Some(ParsedBinding {
        section: section.to_owned(),
        combo: combo(&mods, &key, variables),
        description,
        command,
        key,
        mods,
        dispatcher,
    })
}

fn collect_variables(text: &str) -> HashMap<String, String> {
    let mut variables = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let name = name.trim();
        if !name.starts_with('$') || name.len() < 2 {
            continue;
        }
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        variables.insert(name.to_owned(), value.to_owned());
    }
    variables
}

fn section_title(line: &str) -> Option<String> {
    let line = line.trim_start();
    for (prefix, suffix) in [("# --- ", " ---"), ("# ── ", " ──")] {
        if let Some(rest) = line.strip_prefix(prefix) {
            let title = rest.strip_suffix(suffix).unwrap_or(rest).trim();
            if !title.is_empty() {
                return Some(title.to_owned());
            }
        }
    }
    None
}

fn bind_payload(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let rest = line.strip_prefix("bind")?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=')?;
    Some(strip_inline_comment(rest).trim())
}

fn strip_inline_comment(value: &str) -> &str {
    let bytes = value.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'#' && index > 0 && bytes[index - 1].is_ascii_whitespace() {
            return &value[..index];
        }
    }
    value
}

fn combo(mods: &str, key: &str, variables: &HashMap<String, String>) -> String {
    let mut out = String::new();
    for raw in mods.split_whitespace() {
        let mut token = raw;
        if token.starts_with('$')
            && let Some(value) = variables.get(token)
        {
            token = value;
        }
        let name = match token.to_ascii_uppercase().as_str() {
            "$MOD" | "SUPER" | "MOD4" => "Super",
            "SHIFT" => "Shift",
            "ALT" | "MOD1" => "Alt",
            "CTRL" | "CONTROL" => "Ctrl",
            _ => token,
        };
        out.push_str(name);
        out.push('+');
    }
    out.push_str(&key_name(key));
    out
}

fn key_name(key: &str) -> String {
    if let Some(rest) = key.strip_prefix("XF86") {
        return match rest {
            "AudioMute" => "Mute".to_owned(),
            "AudioLowerVolume" => "Vol-".to_owned(),
            "AudioRaiseVolume" => "Vol+".to_owned(),
            "AudioMicMute" => "MicMute".to_owned(),
            "MonBrightnessDown" => "Bright-".to_owned(),
            "MonBrightnessUp" => "Bright+".to_owned(),
            "TouchpadToggle" => "Touchpad".to_owned(),
            _ => rest.to_owned(),
        };
    }

    match key.to_ascii_lowercase().as_str() {
        "return" => "Enter".to_owned(),
        "escape" => "Esc".to_owned(),
        "period" => ".".to_owned(),
        "equal" => "=".to_owned(),
        "mouse:272" => "LMB".to_owned(),
        "mouse:273" => "RMB".to_owned(),
        "left" | "right" | "up" | "down" => {
            let mut chars = key.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
        _ => key.to_owned(),
    }
}

fn describe(dispatcher: &str, argument: &str) -> String {
    match dispatcher {
        "movefocus" => {
            let direction = match argument {
                "l" => "Left",
                "r" => "Right",
                "u" => "Up",
                "d" => "Down",
                other => other,
            };
            format!("Focus ({direction})")
        }
        "movetoworkspace" => format!("Move to WS {argument}"),
        "workspace" => format!("Workspace {argument}"),
        "killactive" => "Close Window".to_owned(),
        "togglefloating" => "Toggle Float".to_owned(),
        "exit" => "Exit Session".to_owned(),
        "exec" => exec_description(argument),
        _ if argument.is_empty() => dispatcher.to_owned(),
        _ => format!("{dispatcher} {argument}"),
    }
}

fn exec_description(command: &str) -> String {
    let menu_command = command.replace("rofi-hub-menu ", "rofi-hub ");
    let contains = |needle: &str| menu_command.contains(needle);
    let mapped = if contains("rofi-hub launcher") || contains("rofi-hub drun") {
        Some("App Launcher")
    } else if contains("rofi-hub calc") {
        Some("Calculator")
    } else if contains("rofi-hub emoji") {
        Some("Emoji Picker")
    } else if contains("rofi-hub network") || contains("rofi-network") {
        Some("Network Manager")
    } else if contains("rofi-hub clipboard") || contains("rofi-clipboard") {
        Some("Clipboard History")
    } else if contains("rofi-screen-time") {
        Some("Screen Time")
    } else if contains("rofi-hub window") {
        Some("Window Switcher")
    } else if contains("rofi-hub calendar") {
        Some("Calendar")
    } else if contains("rofi-hub power") {
        Some("Power Menu")
    } else if contains("toggle_waybar") || contains("toggle-waybar") {
        Some("Toggle Waybar")
    } else if contains("monitor-setup") {
        Some("Monitor Setup")
    } else if contains("theme-lock") {
        Some("Lock Screen")
    } else if contains("foot yazi") {
        Some("File Manager")
    } else if contains("rotate_select") {
        Some("Rotate Screen")
    } else if contains("toggle_touchpad") {
        Some("Toggle Touchpad")
    } else if contains("wpctl set-mute") {
        Some("Audio Mute")
    } else if contains("wpctl set-volume") && command.contains('-') {
        Some("Volume -")
    } else if contains("wpctl set-volume") && command.contains('+') {
        Some("Volume +")
    } else if contains("brightnessctl") && command.contains('-') {
        Some("Brightness -")
    } else if contains("brightnessctl") && command.contains('+') {
        Some("Brightness +")
    } else if contains("screenshot region") {
        Some("Screenshot (Area)")
    } else if contains("screenshot clip") {
        Some("Screenshot (Clipboard)")
    } else if contains("screenshot full") {
        Some("Screenshot (Full)")
    } else if contains("screen-rec region") {
        Some("Record (Area)")
    } else if contains("screen-rec toggle") {
        Some("Record (Full)")
    } else {
        None
    };

    match mapped {
        Some(label) => label.to_owned(),
        None if command.trim() == "foot" => "Terminal".to_owned(),
        None => command.to_owned(),
    }
}

fn build_items(bindings: &[Binding], theme: &Theme) -> Vec<Item> {
    let mut items = Vec::with_capacity(bindings.len() + 4);
    let mut section = "";
    for (index, binding) in bindings.iter().enumerate() {
        if binding.section != section {
            section = &binding.section;
            // Keep the section header searchable with the bindings it owns.
            // When a shortcut or description matches, its header stays in the
            // filtered list, so the category is visible and the first binding
            // keeps its stable position under the header.
            let mut searchable = format!("section-{index}\t{section}");
            for other in bindings[index..]
                .iter()
                .take_while(|other| other.section == *section)
            {
                searchable.push('\t');
                searchable.push_str(&other.combo);
                searchable.push('\t');
                searchable.push_str(&other.description);
            }
            items.push(
                Item::new(searchable, ui::section(section, "", 98, theme))
                    .active()
                    .nonselectable(),
            );
        }
        let marker = if binding.command.is_some() {
            "\u{25b6}"
        } else {
            "\u{2022}"
        };
        // Rofi filters the text before the first NUL (the id), not the display
        // markup. Keep the stable list index first, then the visible fields and
        // section so a filtered row still carries its category context.
        let searchable = format!(
            "{index}\t{}\t{}\t{}",
            binding.combo, binding.description, binding.section
        );
        items.push(Item::new(
            searchable,
            ui::row(
                marker,
                &binding.combo,
                &binding.description,
                &binding.section,
                theme,
            ),
        ));
    }
    items
}

fn run_command(command: &str) -> Result<()> {
    // The command comes from the user's own Hyprland config and may use shell
    // syntax. It is user-owned configuration, not provider input.
    Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("cannot run shortcut: {command}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
$mod = MOD4

# --- Basic ---
bind = $mod, Return, exec, foot
bind = $mod, Q, killactive
bind = $mod SHIFT, left, movefocus, l

# --- Workspaces ---
bind = $mod, 1, workspace, 1
bind = $mod, 2, workspace, 2
bind = $mod, 3, workspace, 3
bind = $mod SHIFT, 1, movetoworkspace, 1
bind = $mod SHIFT, 2, movetoworkspace, 2

# --- Media ---
bind = , XF86AudioMute, exec, wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle
bind = , XF86AudioLowerVolume, exec, wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-
"#;

    #[test]
    fn parses_sections_and_shortcuts() {
        let bindings = parse_config(SAMPLE);
        assert!(bindings.iter().any(|binding| {
            binding.section == "Basic"
                && binding.combo == "Super+Enter"
                && binding.description == "Terminal"
                && binding.command.as_deref() == Some("foot")
        }));
        assert!(bindings.iter().any(|binding| {
            binding.combo == "Super+Q" && binding.description == "Close Window"
        }));
        assert!(bindings.iter().any(|binding| {
            binding.combo == "Super+Shift+Left" && binding.description == "Focus (Left)"
        }));
        assert!(
            bindings
                .iter()
                .any(|binding| { binding.section == "Media" && binding.combo == "Mute" })
        );
    }

    #[test]
    fn folds_consecutive_workspace_digits() {
        let bindings = parse_config(SAMPLE);
        assert!(bindings.iter().any(|binding| {
            binding.combo == "Super+1..3" && binding.description == "Workspace 1..3"
        }));
        assert!(bindings.iter().any(|binding| {
            binding.combo == "Super+Shift+1..2" && binding.description == "Move to WS 1..2"
        }));
        assert!(!bindings.iter().any(|binding| binding.combo == "Super+2"));
    }

    #[test]
    fn strips_inline_comments_and_handles_empty_mods() {
        let bindings = parse_config(
            "bind = , escape, exec, ~/.local/bin/foo # comment\n\
             bind = SUPER, period, exec, ~/.local/bin/bar\n",
        );
        assert_eq!(bindings[0].combo, "Esc");
        assert_eq!(bindings[0].command.as_deref(), Some("~/.local/bin/foo"));
        assert_eq!(bindings[1].combo, "Super+.");
    }

    #[test]
    fn shows_hyprland_dispatch_descriptions() {
        assert_eq!(describe("workspace", "3"), "Workspace 3");
        assert_eq!(describe("movetoworkspace", "3"), "Move to WS 3");
        assert_eq!(describe("movefocus", "r"), "Focus (Right)");
        assert_eq!(describe("exec", "rofi-hub calendar"), "Calendar");
        assert_eq!(
            describe("exec", "wpctl set-volume @DEFAULT_SINK@ 5%-"),
            "Volume -"
        );
        assert_eq!(describe("exec", "screenshot region"), "Screenshot (Area)");
        assert_eq!(describe("resizeactive", "10 10"), "resizeactive 10 10");
    }

    #[test]
    fn menu_has_section_headers_and_clean_rows() {
        let bindings = parse_config(SAMPLE);
        let items = build_items(&bindings, &Theme::gruvbox());
        let section_rows: Vec<_> = items
            .iter()
            .filter(|item| item.display.contains("\u{258c}"))
            .collect();
        assert!(!section_rows.is_empty());
        assert!(section_rows.iter().all(|item| item.nonselectable));
        assert!(
            items
                .iter()
                .any(|item| item.display.contains("Super+Enter"))
        );
        assert!(!items.iter().any(|item| item.display.contains("[Basic]")));
        assert!(
            items.iter().all(|item| item.id != "hint"),
            "the keyboard hint belongs in the fixed message, not the filtered list"
        );
        assert!(
            items
                .iter()
                .any(|item| item.display.contains("Super+Enter") && item.display.contains("Basic")),
            "a matching row keeps its category context"
        );
    }

    #[test]
    fn dense_fixture_keeps_39_bindings_and_their_sections() {
        let mut config = String::from("# --- Basic ---\n");
        for index in 0..20 {
            config.push_str(&format!(
                "bind = SUPER, F{}, exec, command-{index} with a deliberately long description\n",
                index + 1
            ));
        }
        config.push_str("# --- Windows ---\n");
        for index in 0..10 {
            config.push_str(&format!(
                "bind = SUPER SHIFT, F{}, resizeactive, {index} {index}\n",
                index + 21
            ));
        }
        config.push_str("# --- Media ---\n");
        for key in [
            "XF86AudioMute",
            "XF86AudioLowerVolume",
            "XF86AudioRaiseVolume",
            "XF86AudioMicMute",
            "XF86MonBrightnessDown",
            "XF86MonBrightnessUp",
            "XF86TouchpadToggle",
            "Print",
            "F1",
        ] {
            config.push_str(&format!("bind = , {key}, exec, handle-{key}\n"));
        }
        let bindings = parse_config(&config);
        assert_eq!(bindings.len(), 39);
        let items = build_items(&bindings, &Theme::gruvbox());
        assert!(items.iter().any(|item| item.display.contains("BASIC")));
        assert!(items.iter().any(|item| item.display.contains("WINDOWS")));
        assert!(items.iter().any(|item| item.display.contains("MEDIA")));
        let first = items
            .iter()
            .find(|item| item.display.contains("command-0"))
            .expect("first binding row");
        assert!(first.id.contains("Basic"), "{}", first.id);
        assert!(first.id.contains("command-0"), "{}", first.id);
        assert_eq!(row_index(&first.id), Some(0));
    }

    #[test]
    fn row_ids_are_searchable_and_keep_the_original_index() {
        let bindings = parse_config(SAMPLE);
        let items = build_items(&bindings, &Theme::gruvbox());
        let terminal = items
            .iter()
            .find(|item| item.display.contains("Terminal"))
            .expect("terminal row");
        assert!(terminal.id.contains("Super+Enter"), "{}", terminal.id);
        assert!(terminal.id.contains("Terminal"), "{}", terminal.id);
        assert!(terminal.id.contains("Basic"), "{}", terminal.id);
        assert_eq!(row_index(&terminal.id), Some(0));
        assert_eq!(row_index("0"), Some(0));
        let section = items.iter().find(|item| item.active).expect("section row");
        assert!(section.id.starts_with("section-"));
        assert!(section.id.contains("Basic"), "{}", section.id);
        assert!(section.id.contains("Super+Enter"), "{}", section.id);
        assert!(section.id.contains("Terminal"), "{}", section.id);
        assert_eq!(row_index(&section.id), None);
    }
}
