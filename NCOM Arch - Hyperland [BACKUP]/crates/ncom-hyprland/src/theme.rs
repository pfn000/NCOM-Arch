use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
}

/// Parses Noctalia's `settings.toml` looking specifically for `shell_mode` inside `[theme]`.
pub fn parse_noctalia_toml(content: &str) -> Option<ThemeMode> {
    let mut in_theme_section = false;

    for raw_line in content.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') {
            let section = line[1..line.len() - 1].trim();
            in_theme_section = section == "theme";
            continue;
        }

        if !in_theme_section {
            continue;
        }

        if let Some((key, val)) = line.split_once('=') {
            if key.trim() == "shell_mode" {
                let cleaned = val
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim()
                    .to_ascii_lowercase();
                match cleaned.as_str() {
                    "light" => return Some(ThemeMode::Light),
                    "dark" => return Some(ThemeMode::Dark),
                    _ => {}
                }
            }
        }
    }

    None
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;

    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

pub fn default_noctalia_settings_path() -> Option<PathBuf> {
    if let Ok(state_home) = std::env::var("XDG_STATE_HOME") {
        let trimmed = state_home.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join("noctalia").join("settings.toml"));
        }
    }
    std::env::var("HOME").ok().map(|home| {
        PathBuf::from(home)
            .join(".local")
            .join("state")
            .join("noctalia")
            .join("settings.toml")
    })
}

pub struct ThemeDetector {
    noctalia_path: Option<PathBuf>,
    allow_external_fallbacks: bool,
    cached_mtime: Option<SystemTime>,
    cached_noctalia: Option<ThemeMode>,
    cached_fallback: Option<(Instant, ThemeMode)>,
    fallback_ttl: Duration,
}

impl Default for ThemeDetector {
    fn default() -> Self {
        Self::new(default_noctalia_settings_path(), true)
    }
}

impl ThemeDetector {
    pub fn new(noctalia_path: Option<PathBuf>, allow_external_fallbacks: bool) -> Self {
        Self {
            noctalia_path,
            allow_external_fallbacks,
            cached_mtime: None,
            cached_noctalia: None,
            cached_fallback: None,
            fallback_ttl: Duration::from_secs(5),
        }
    }

    pub fn detect(&mut self) -> ThemeMode {
        if let Some(mode) = self.read_noctalia_cached() {
            return mode;
        }

        if self.allow_external_fallbacks {
            if let Some((at, mode)) = self.cached_fallback {
                if at.elapsed() < self.fallback_ttl {
                    return mode;
                }
            }
            let mode = query_portal_color_scheme()
                .or_else(query_gsettings_color_scheme)
                .unwrap_or(ThemeMode::Dark);
            self.cached_fallback = Some((Instant::now(), mode));
            return mode;
        }

        ThemeMode::Dark
    }

    fn read_noctalia_cached(&mut self) -> Option<ThemeMode> {
        let path = self.noctalia_path.as_ref()?;
        let meta = std::fs::metadata(path).ok()?;
        let mtime = meta.modified().ok();

        if mtime.is_some() && mtime == self.cached_mtime {
            return self.cached_noctalia;
        }

        let content = std::fs::read_to_string(path).ok()?;
        let parsed = parse_noctalia_toml(&content);
        self.cached_mtime = mtime;
        self.cached_noctalia = parsed;
        parsed
    }
}

fn query_portal_color_scheme() -> Option<ThemeMode> {
    let output = Command::new("dbus-send")
        .args([
            "--session",
            "--reply-timeout=250",
            "--print-reply=literal",
            "--dest=org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings.Read",
            "string:org.freedesktop.appearance",
            "string:color-scheme",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_portal_color_scheme(&text)
}

pub fn parse_portal_color_scheme(text: &str) -> Option<ThemeMode> {
    // XDG Desktop Portal appearance color-scheme: 0 = no preference, 1 = prefer dark, 2 = prefer light
    let tokens: Vec<&str> = text.split_whitespace().collect();
    for pair in tokens.windows(2) {
        if pair[0] == "uint32" {
            match pair[1] {
                "1" => return Some(ThemeMode::Dark),
                "2" => return Some(ThemeMode::Light),
                _ => return None,
            }
        }
    }
    None
}

fn query_gsettings_color_scheme() -> Option<ThemeMode> {
    let output = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_gsettings_color_scheme(&text)
}

pub fn parse_gsettings_color_scheme(text: &str) -> Option<ThemeMode> {
    let cleaned = text.trim().trim_matches('\'').trim_matches('"').to_ascii_lowercase();
    if cleaned.contains("dark") {
        Some(ThemeMode::Dark)
    } else if cleaned.contains("light") {
        Some(ThemeMode::Light)
    } else {
        None
    }
}
