use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use rofi_dmenu::paths;

use super::{Binding, combo, exec_description, section_title};

pub(super) fn config_path() -> Result<Option<PathBuf>> {
    if let Some(path) = env::var_os("ROFI_KEYBINDS_SWAY_CONFIG") {
        return Ok(Some(path.into()));
    }
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let desktop_is = |name| {
        desktop
            .split(':')
            .any(|entry| entry.eq_ignore_ascii_case(name))
    };
    if desktop_is("Hyprland") {
        return Ok(None);
    }
    if env::var_os("SWAYSOCK").is_some_and(|socket| !socket.is_empty()) {
        let output = Command::new("swaymsg")
            .args(["-r", "-t", "get_version"])
            .output()
            .context("cannot query the Sway config path with swaymsg")?;
        ensure!(
            output.status.success(),
            "swaymsg could not find the live config: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        let reply: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        let path = reply["loaded_config_file_name"]
            .as_str()
            .filter(|path| !path.is_empty())
            .context("Sway did not report the config path; set ROFI_KEYBINDS_SWAY_CONFIG")?;
        return Ok(Some(path.into()));
    }
    Ok(desktop_is("Sway").then(|| paths::config_home().join("sway/config")))
}

pub(super) fn read(path: &Path) -> Result<Vec<Binding>> {
    let mut parser = Parser {
        section: "Basic".to_owned(),
        ..Parser::default()
    };
    parser.read(path)?;
    Ok(parser.bindings)
}

#[derive(PartialEq, Eq, Hash)]
struct BindingKey {
    mode: Option<String>,
    options: Vec<String>,
    keys: Vec<String>,
}

#[derive(Default)]
struct Parser {
    variables: HashMap<String, String>,
    visited: HashSet<PathBuf>,
    bindings: Vec<Binding>,
    positions: HashMap<BindingKey, usize>,
    section: String,
    mode: Option<String>,
}

impl Parser {
    fn read(&mut self, path: &Path) -> Result<()> {
        let source = path
            .canonicalize()
            .with_context(|| format!("cannot read {}", path.display()))?;
        if !self.visited.insert(source.clone()) {
            return Ok(());
        }
        let text = fs::read_to_string(&source)
            .with_context(|| format!("cannot read {}", source.display()))?;
        let text = text.replace("\\\n", "");
        let mut description = None;
        for line in text.lines().map(str::trim) {
            if let Some(section) = section_title(line) {
                self.section = section;
                description = None;
                continue;
            }
            if let Some(comment) = line.strip_prefix("# ").filter(|line| !line.is_empty()) {
                description = Some(comment.to_owned());
                continue;
            }
            let (directive, argument) = split_word(line);
            if directive == "set" {
                let (variable, value) = split_word(argument);
                self.variables
                    .insert(variable.to_owned(), self.expand(value));
                continue;
            }
            let argument = self.expand(argument);
            let argument = argument.as_str();
            let description = description.take();
            match directive {
                "include" => {
                    let includes = shlex::split(argument).context("invalid Sway include")?;
                    for pattern in includes {
                        self.include(source.parent().unwrap_or(Path::new("/")), &pattern)?;
                    }
                }
                "mode" if argument.ends_with('{') => {
                    self.mode = shlex::split(argument.trim_end_matches('{')).and_then(|words| {
                        words
                            .into_iter()
                            .find(|word| word != "--pango_markup" && word != "default")
                    });
                }
                "}" => self.mode = None,
                "bindsym" => self.add_binding(argument, description),
                _ => {}
            }
        }
        Ok(())
    }

    fn expand(&self, line: &str) -> String {
        expand_variables(line, |name| {
            self.variables.get(&format!("${name}")).cloned()
        })
    }

    fn include(&mut self, base: &Path, pattern: &str) -> Result<()> {
        let pattern = expand_variables(pattern, |name| env::var(name).ok());
        let path = base.join(paths::expand_tilde(&pattern));
        let pattern = path.to_str().context("Sway include path is not UTF-8")?;
        for entry in glob::glob(pattern)? {
            let entry = entry?;
            if entry.is_file() {
                self.read(&entry)?;
            }
        }
        Ok(())
    }

    fn add_binding(&mut self, argument: &str, description: Option<String>) {
        let (mut keys, mut action) = split_word(argument);
        let mut options = Vec::new();
        while keys.starts_with("--") {
            if !matches!(keys, "--no-warn" | "--no-repeat") {
                options.push(keys.to_owned());
            }
            (keys, action) = split_word(action);
        }
        options.sort_unstable();
        if keys.is_empty() || action.is_empty() {
            return;
        }
        let (modifiers, key) = keys.rsplit_once('+').unwrap_or(("", keys));
        let key_label = if key.len() == 1 {
            key.to_ascii_uppercase()
        } else {
            key.to_owned()
        };
        let mut key_names: Vec<_> = keys
            .split('+')
            .map(|key| match key.to_ascii_lowercase().as_str() {
                "alt" => "mod1".to_owned(),
                "ctrl" => "control".to_owned(),
                "super" => "mod4".to_owned(),
                key => key.to_owned(),
            })
            .collect();
        key_names.sort_unstable();
        let identity = BindingKey {
            mode: self.mode.clone(),
            options,
            keys: key_names,
        };
        let (dispatcher, arguments) = split_word(action);
        let command = arguments
            .strip_prefix("--no-startup-id ")
            .unwrap_or(arguments);
        let can_run = self.mode.is_none()
            && dispatcher == "exec"
            && shlex::split(command).is_some_and(|words| {
                words.first().is_some_and(|word| {
                    !matches!(
                        Path::new(word).file_name().and_then(|name| name.to_str()),
                        Some(
                            "swaymsg"
                                | "hyprctl"
                                | "i3-msg"
                                | "systemctl"
                                | "loginctl"
                                | "wpctl"
                                | "brightnessctl"
                                | "toggle_waybar.sh"
                                | "screenshot"
                                | "screen-rec"
                        )
                    )
                })
            })
            && single_command(command);
        let binding = Binding {
            section: self.mode.clone().unwrap_or_else(|| self.section.clone()),
            combo: combo(&modifiers.replace('+', " "), &key_label, &self.variables),
            description: description.unwrap_or_else(|| {
                if dispatcher == "exec" {
                    exec_description(command)
                } else {
                    action.to_owned()
                }
            }),
            command: can_run.then(|| command.to_owned()),
        };
        if let Some(index) = self.positions.get(&identity) {
            self.bindings[*index] = binding;
        } else {
            self.positions.insert(identity, self.bindings.len());
            self.bindings.push(binding);
        }
    }
}

fn expand_variables(line: &str, resolve: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((prefix, variable)) = rest.split_once('$') {
        out.push_str(prefix);
        let (name, tail) = if let Some((name, tail)) =
            variable.strip_prefix('{').and_then(|v| v.split_once('}'))
        {
            (name, tail)
        } else {
            let end = variable
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(variable.len());
            variable.split_at(end)
        };
        if let Some(value) = resolve(name) {
            out.push_str(&value);
        } else {
            out.push('$');
            out.push_str(&variable[..variable.len() - tail.len()]);
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn split_word(line: &str) -> (&str, &str) {
    match line.trim_start().split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim_start()),
        None => (line.trim_start(), ""),
    }
}

/// Sway treats unquoted commas and semicolons as compositor command separators.
fn single_command(command: &str) -> bool {
    let mut quote = None;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (None, '\'' | '"') => quote = Some(c),
            (None | Some('"'), '\\') => {
                chars.next();
            }
            (None, ',' | ';') => return false,
            _ => {}
        }
    }
    true
}
