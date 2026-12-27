// Legend Type CLI - nano/vim-like terminal editor. Optional AI (off by default). Everything configurable.
// Ctrl+S save | Ctrl+X cut | Ctrl+Q quit | Ctrl+R run | Ctrl+O open | Ctrl+U update
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste,
        EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton,
        MouseEventKind,
    },
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const VERSION: &str = "1.2.1";
const REPO: &str = "mathurMaster47/LegendTypeCLI";

// ---------- colours ----------
const PALETTE: &[&str] = &[
    "black", "dark-grey", "grey", "white", "red", "dark-red", "green", "dark-green", "yellow",
    "dark-yellow", "blue", "dark-blue", "magenta", "dark-magenta", "cyan", "dark-cyan",
    "#0d1117", "#161b22", "#1a1b26", "#282a36", "#f8f8f2", "#ff79c6", "#bd93f9", "#8be9fd",
    "#50fa7b", "#f1fa8c", "#ffb86c", "#ff5555", "#6272a4", "#44475a", "#e6edf3", "#7ee787",
    "#79c0ff", "#d2a8ff", "#ffa657", "#a5d6ff", "#8b949e", "#30363d", "#ffd700", "#00ff9c",
];
fn parse_color(s: &str) -> Color {
    let s = s.trim().to_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..2], 16),
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
            ) {
                return Color::Rgb { r, g, b };
            }
        }
    }
    match s.as_str() {
        "black" => Color::Black,
        "dark-grey" | "dark-gray" => Color::DarkGrey,
        "grey" | "gray" => Color::Grey,
        "white" => Color::White,
        "red" => Color::Red,
        "dark-red" => Color::DarkRed,
        "green" => Color::Green,
        "dark-green" => Color::DarkGreen,
        "yellow" => Color::Yellow,
        "dark-yellow" => Color::DarkYellow,
        "blue" => Color::Blue,
        "dark-blue" => Color::DarkBlue,
        "magenta" => Color::Magenta,
        "dark-magenta" => Color::DarkMagenta,
        "cyan" => Color::Cyan,
        "dark-cyan" => Color::DarkCyan,
        _ => Color::White,
    }
}
fn cycle_palette(cur: &str, dir: i32) -> String {
    let i = PALETTE.iter().position(|c| *c == cur).unwrap_or(0) as i32;
    let n = PALETTE.len() as i32;
    PALETTE[((((i + dir) % n) + n) % n) as usize].to_string()
}

// ---------- config ----------
#[derive(Clone)]
struct Config {
    theme: String,
    fg: String, bg: String, accent: String, keyword: String, string: String,
    comment: String, number: String, line_no: String, selection: String, status_bg: String,
    tab_width: usize,
    indent_spaces: bool,
    line_numbers: bool,
    wrap: bool,
    auto_indent: bool,
    auto_close: bool,
    current_line: bool,
    show_footer: bool,
    output_height: usize,
    cursor_style: String,
    vim_keys: bool,
    mouse: bool,
    bindings: HashMap<String, String>,
    run_overrides: HashMap<String, String>,
    ai_enabled: bool, ai_autocomplete: bool, ai_provider: String,
    groq_key: String, groq_model: String, groq_complete_model: String,
    gemini_key: String, gemini_model: String, gemini_complete_model: String,
    ollama_url: String, ollama_model: String, ollama_complete_model: String,
    custom_base_url: String, custom_key: String,
    custom_model: String, custom_complete_model: String,
    hf_token: String, hf_model: String, hf_complete_model: String,
}
const ACTIONS: &[(&str, &str, &str)] = &[
    ("save", "Save", "ctrl+s"),
    ("save_as", "Save as", "alt+s"),
    ("open", "Open file chooser", "ctrl+o"),
    ("quit", "Quit", "ctrl+q"),
    ("run", "Run file", "ctrl+r"),
    ("update", "Update from GitHub", "ctrl+u"),
    ("find", "Find", "ctrl+f"),
    ("replace", "Replace", "alt+r"),
    ("goto", "Go to line", "ctrl+g"),
    ("new", "New tab", "ctrl+n"),
    ("close_tab", "Close tab", "alt+w"),
    ("next_tab", "Next tab", "alt+."),
    ("prev_tab", "Previous tab", "alt+,"),
    ("settings", "Settings", "f2"),
    ("help", "Help", "f1"),
    ("cut", "Cut", "ctrl+x"),
    ("copy", "Copy", "ctrl+c"),
    ("paste", "Paste", "ctrl+v"),
    ("select_all", "Select all", "ctrl+a"),
    ("undo", "Undo", "ctrl+z"),
    ("redo", "Redo", "ctrl+y"),
    ("comment", "Toggle comment", "alt+/"),
    ("duplicate", "Duplicate line", "ctrl+d"),
    ("delete_line", "Delete line", "alt+d"),
    ("ai_complete", "AI complete", "alt+a"),
    ("ai_chat", "AI chat (ask about file)", "alt+c"),
];
fn default_bindings() -> HashMap<String, String> {
    ACTIONS.iter().map(|(a, _, d)| (a.to_string(), d.to_string())).collect()
}
impl Default for Config {
    fn default() -> Self {
        let mut c = Config {
            theme: "Legend Dark".into(),
            fg: "#e6edf3".into(), bg: "#0d1117".into(), accent: "#ffd700".into(),
            keyword: "#ff79c6".into(), string: "#f1fa8c".into(), comment: "#6272a4".into(),
            number: "#bd93f9".into(), line_no: "#8b949e".into(), selection: "#44475a".into(),
            status_bg: "#161b22".into(),
            tab_width: 4, indent_spaces: true, line_numbers: true, wrap: false,
            auto_indent: true, auto_close: true, current_line: true, show_footer: true,
            output_height: 8, cursor_style: "block".into(), vim_keys: false, mouse: true,
            bindings: default_bindings(), run_overrides: HashMap::new(),
            ai_enabled: false, ai_autocomplete: false, ai_provider: "groq".into(),
            groq_key: String::new(), groq_model: "openai/gpt-oss-120b".into(),
            groq_complete_model: "openai/gpt-oss-20b".into(),
            gemini_key: String::new(), gemini_model: "gemini-3.8-flash".into(),
            gemini_complete_model: "gemini-3.1-flash-lite".into(),
            ollama_url: "http://localhost:11434".into(),
            ollama_model: "llama3.2".into(), ollama_complete_model: String::new(),
            custom_base_url: "https://api.openai.com/v1".into(), custom_key: String::new(),
            custom_model: String::new(), custom_complete_model: String::new(),
            hf_token: String::new(), hf_model: "openai/gpt-oss-120b".into(),
            hf_complete_model: "openai/gpt-oss-20b".into(),
        };
        c.apply_theme("Legend Dark");
        c
    }
}
const THEMES: &[&str] = &["Legend Dark", "Dracula", "Tokyo Night", "Monokai", "Solarized Dark", "Light"];
impl Config {
    fn apply_theme(&mut self, name: &str) {
        self.theme = name.to_string();
        let t: [&str; 10] = match name {
            "Dracula" => ["#f8f8f2", "#282a36", "#ff79c6", "#ff79c6", "#f1fa8c", "#6272a4", "#bd93f9", "#6272a4", "#44475a", "#44475a"],
            "Tokyo Night" => ["#a9b1d6", "#1a1b26", "#7aa2f7", "#bb9af7", "#9ece6a", "#565f89", "#ff9e64", "#565f89", "#33467c", "#16161e"],
            "Monokai" => ["#f8f8f2", "#272822", "#a6e22e", "#f92672", "#e6db74", "#75715e", "#ae81ff", "#75715e", "#49483e", "#3e3d32"],
            "Solarized Dark" => ["#839496", "#002b36", "#268bd2", "#859900", "#2aa198", "#586e75", "#d33682", "#586e75", "#073642", "#073642"],
            "Light" => ["#24292f", "#ffffff", "#0969da", "#cf222e", "#0a3069", "#6e7781", "#0550ae", "#6e7781", "#dbeafe", "#f6f8fa"],
            _ => ["#e6edf3", "#0d1117", "#ffd700", "#ff79c6", "#f1fa8c", "#6272a4", "#bd93f9", "#8b949e", "#30363d", "#161b22"],
        };
        self.fg = t[0].into(); self.bg = t[1].into(); self.accent = t[2].into();
        self.keyword = t[3].into(); self.string = t[4].into(); self.comment = t[5].into();
        self.number = t[6].into(); self.line_no = t[7].into(); self.selection = t[8].into();
        self.status_bg = t[9].into();
    }
    fn path() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".config/legend-type-cli/config.txt")
    }
    fn load() -> Config {
        let mut c = Config::default();
        if let Ok(text) = fs::read_to_string(Self::path()) {
            for line in text.lines() {
                let Some((k, v)) = line.split_once('=') else { continue };
                let (k, v) = (k.trim(), v.trim());
                match k {
                    "theme" => c.theme = v.into(),
                    "fg" => c.fg = v.into(), "bg" => c.bg = v.into(),
                    "accent" => c.accent = v.into(), "keyword" => c.keyword = v.into(),
                    "string" => c.string = v.into(), "comment" => c.comment = v.into(),
                    "number" => c.number = v.into(), "line_no" => c.line_no = v.into(),
                    "selection" => c.selection = v.into(), "status_bg" => c.status_bg = v.into(),
                    "tab_width" => c.tab_width = v.parse().unwrap_or(4).clamp(1, 16),
                    "indent_spaces" => c.indent_spaces = v == "true",
                    "line_numbers" => c.line_numbers = v == "true",
                    "wrap" => c.wrap = v == "true",
                    "auto_indent" => c.auto_indent = v == "true",
                    "auto_close" => c.auto_close = v == "true",
                    "current_line" => c.current_line = v == "true",
                    "show_footer" => c.show_footer = v == "true",
                    "output_height" => c.output_height = v.parse().unwrap_or(8).clamp(3, 30),
                    "cursor_style" => c.cursor_style = v.into(),
                    "vim_keys" => c.vim_keys = v == "true",
                    "mouse" => c.mouse = v == "true",
                    "ai_enabled" => c.ai_enabled = v == "true",
                    "ai_autocomplete" => c.ai_autocomplete = v == "true",
                    "ai_provider" => c.ai_provider = v.into(),
                    "groq_key" => c.groq_key = v.into(),
                    "groq_model" => c.groq_model = v.into(),
                    "groq_complete_model" => c.groq_complete_model = v.into(),
                    "gemini_key" => c.gemini_key = v.into(),
                    "gemini_model" => c.gemini_model = v.into(),
                    "gemini_complete_model" => c.gemini_complete_model = v.into(),
                    "ollama_url" => c.ollama_url = v.into(),
                    "ollama_model" => c.ollama_model = v.into(),
                    "ollama_complete_model" => c.ollama_complete_model = v.into(),
                    "custom_base_url" => c.custom_base_url = v.into(),
                    "custom_key" => c.custom_key = v.into(),
                    "custom_model" => c.custom_model = v.into(),
                    "custom_complete_model" => c.custom_complete_model = v.into(),
                    "hf_token" => c.hf_token = v.into(),
                    "hf_model" => c.hf_model = v.into(),
                    "hf_complete_model" => c.hf_complete_model = v.into(),
                    _ => {
                        if let Some(a) = k.strip_prefix("bind.") {
                            c.bindings.insert(a.to_string(), v.to_string());
                        } else if let Some(e) = k.strip_prefix("run.") {
                            c.run_overrides.insert(e.to_string(), v.to_string());
                        }
                    }
                }
            }
        }
        if c.groq_model.trim().is_empty()
            || c.groq_model.trim() == "llama-3.3-70b-versatile"
            || c.groq_model.trim() == "llama-3.1-8b-instant" {
            c.groq_model = "openai/gpt-oss-120b".into();
        }
        if c.groq_complete_model.trim().is_empty()
            || c.groq_complete_model.trim() == "llama-3.3-70b-versatile"
            || c.groq_complete_model.trim() == "llama-3.1-8b-instant" {
            c.groq_complete_model = "openai/gpt-oss-20b".into();
        }
        c
    }
    fn save(&self) {
        let p = Self::path();
        if let Some(d) = p.parent() { let _ = fs::create_dir_all(d); }
        let mut s = String::new();
        let mut kv = |k: &str, v: &str| s.push_str(&format!("{k}={v}\n"));
        kv("theme", &self.theme);
        kv("fg", &self.fg); kv("bg", &self.bg); kv("accent", &self.accent);
        kv("keyword", &self.keyword); kv("string", &self.string); kv("comment", &self.comment);
        kv("number", &self.number); kv("line_no", &self.line_no);
        kv("selection", &self.selection); kv("status_bg", &self.status_bg);
        kv("tab_width", &self.tab_width.to_string());
        kv("indent_spaces", &self.indent_spaces.to_string());
        kv("line_numbers", &self.line_numbers.to_string());
        kv("wrap", &self.wrap.to_string());
        kv("auto_indent", &self.auto_indent.to_string());
        kv("auto_close", &self.auto_close.to_string());
        kv("current_line", &self.current_line.to_string());
        kv("show_footer", &self.show_footer.to_string());
        kv("output_height", &self.output_height.to_string());
        kv("cursor_style", &self.cursor_style);
        kv("vim_keys", &self.vim_keys.to_string());
        kv("mouse", &self.mouse.to_string());
        kv("ai_enabled", &self.ai_enabled.to_string());
        kv("ai_autocomplete", &self.ai_autocomplete.to_string());
        kv("ai_provider", &self.ai_provider);
        kv("groq_key", &self.groq_key);
        kv("groq_model", &self.groq_model);
        kv("groq_complete_model", &self.groq_complete_model);
        kv("gemini_key", &self.gemini_key);
        kv("gemini_model", &self.gemini_model);
        kv("gemini_complete_model", &self.gemini_complete_model);
        kv("ollama_url", &self.ollama_url);
        kv("ollama_model", &self.ollama_model);
        kv("ollama_complete_model", &self.ollama_complete_model);
        kv("custom_base_url", &self.custom_base_url);
        kv("custom_key", &self.custom_key);
        kv("custom_model", &self.custom_model);
        kv("custom_complete_model", &self.custom_complete_model);
        kv("hf_token", &self.hf_token);
        kv("hf_model", &self.hf_model);
        kv("hf_complete_model", &self.hf_complete_model);
        for (a, _, _) in ACTIONS {
            if let Some(b) = self.bindings.get(*a) { kv(&format!("bind.{a}"), b); }
        }
        for (e, cmd) in &self.run_overrides { kv(&format!("run.{e}"), cmd); }
        let _ = fs::write(&p, s);
        #[cfg(unix)]
        { use std::os::unix::fs::PermissionsExt;
          let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o600)); }
    }
    fn binding(&self, action: &str) -> String {
        self.bindings.get(action).cloned().unwrap_or_default()
    }
}

// ---------- key specs ----------
fn key_spec(ev: &KeyEvent) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if ev.modifiers.contains(KeyModifiers::CONTROL) { parts.push("ctrl".into()); }
    if ev.modifiers.contains(KeyModifiers::ALT) { parts.push("alt".into()); }
    if ev.modifiers.contains(KeyModifiers::SHIFT)
        && ev.modifiers.contains(KeyModifiers::CONTROL)
    {
        parts.push("shift".into());
    }
    let key = match ev.code {
        KeyCode::Char(c) => c.to_lowercase().to_string(),
        KeyCode::F(n) => format!("f{n}"),
        KeyCode::Enter => "enter".into(),
        KeyCode::Esc => "esc".into(),
        KeyCode::Tab => "tab".into(),
        KeyCode::Backspace => "backspace".into(),
        KeyCode::Delete => "delete".into(),
        KeyCode::Left => "left".into(), KeyCode::Right => "right".into(),
        KeyCode::Up => "up".into(), KeyCode::Down => "down".into(),
        KeyCode::Home => "home".into(), KeyCode::End => "end".into(),
        KeyCode::PageUp => "pageup".into(), KeyCode::PageDown => "pagedown".into(),
        _ => return None,
    };
    parts.push(key);
    Some(parts.join("+"))
}
fn valid_spec(s: &str) -> bool {
    !s.is_empty() && s.split('+').all(|p| !p.is_empty())
}

// ---------- languages ----------
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Text, Keyword, Str, Comment, Number, Accent }
struct Lang {
    name: &'static str,
    keywords: &'static str,
    line_comment: &'static str,
    block: Option<(&'static str, &'static str)>,
}
fn lang_for_path(p: Option<&Path>) -> Lang {
    let ext = p.and_then(|x| x.extension()).map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let fname = p.and_then(|x| x.file_name()).map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "py" => Lang { name: "Python", keywords: "def class return if elif else for while import from as pass break continue lambda yield with try except finally raise in is not and or None True False print self async await global nonlocal assert del", line_comment: "#", block: None },
        "js" | "mjs" | "jsx" => Lang { name: "JavaScript", keywords: "function const let var return if else for while class extends new import export from default async await try catch finally throw typeof instanceof in of switch case break continue this null undefined true false", line_comment: "//", block: Some(("/*", "*/")) },
        "ts" | "tsx" => Lang { name: "TypeScript", keywords: "function const let var return if else for while class extends implements interface type enum new import export from default async await try catch throw typeof instanceof in of switch case break continue this null undefined true false public private readonly", line_comment: "//", block: Some(("/*", "*/")) },
        "html" | "htm" => Lang { name: "HTML", keywords: "html head body div span p a img script style link meta title h1 h2 h3 ul ol li table form input button", line_comment: "", block: Some(("<!--", "-->")) },
        "css" | "scss" => Lang { name: "CSS", keywords: "color background margin padding display flex grid position width height font border content important media root var calc", line_comment: "", block: Some(("/*", "*/")) },
        "rs" => Lang { name: "Rust", keywords: "fn let mut const static struct enum impl trait for in if else match return loop while break continue pub use mod crate self Self super ref move async await dyn box where type unsafe extern true false None Some Ok Err", line_comment: "//", block: Some(("/*", "*/")) },
        "c" | "h" => Lang { name: "C", keywords: "int char void float double long short unsigned signed struct union enum typedef static const return if else for while do switch case break continue sizeof include define NULL", line_comment: "//", block: Some(("/*", "*/")) },
        "cpp" | "cc" | "cxx" | "hpp" => Lang { name: "C++", keywords: "int char void float double long bool auto class struct public private protected virtual override template typename namespace using return if else for while switch case break continue new delete this nullptr true false const static include", line_comment: "//", block: Some(("/*", "*/")) },
        "sh" | "bash" | "zsh" => Lang { name: "Shell", keywords: "if then else elif fi for while do done case esac function return echo export local readonly source set shift exit in", line_comment: "#", block: None },
        "json" => Lang { name: "JSON", keywords: "true false null", line_comment: "", block: None },
        "md" | "markdown" => Lang { name: "Markdown", keywords: "", line_comment: "", block: None },
        "java" => Lang { name: "Java", keywords: "public private protected class interface extends implements static final void int long double boolean char return if else for while new this super import package try catch finally throw throws enum abstract synchronized volatile true false null", line_comment: "//", block: Some(("/*", "*/")) },
        "go" => Lang { name: "Go", keywords: "func var const type struct interface map chan go defer return if else for range switch case break continue select package import nil true false", line_comment: "//", block: Some(("/*", "*/")) },
        "rb" => Lang { name: "Ruby", keywords: "def end class module return if elsif else unless while until for do begin rescue ensure raise require include attr_accessor nil true false self yield lambda proc", line_comment: "#", block: None },
        "php" => Lang { name: "PHP", keywords: "function class public private protected static return if elseif else foreach while echo new try catch finally throw namespace use as true false null", line_comment: "//", block: Some(("/*", "*/")) },
        "lua" => Lang { name: "Lua", keywords: "function end local return if then elseif else for while do repeat until break in and or not nil true false", line_comment: "--", block: Some(("--[[", "]]")) },
        "sql" => Lang { name: "SQL", keywords: "SELECT FROM WHERE INSERT INTO VALUES UPDATE SET DELETE CREATE TABLE DROP ALTER JOIN LEFT RIGHT INNER OUTER ON GROUP BY ORDER LIMIT OFFSET AS AND OR NOT NULL PRIMARY KEY", line_comment: "--", block: Some(("/*", "*/")) },
        "yml" | "yaml" => Lang { name: "YAML", keywords: "true false null yes no on off", line_comment: "#", block: None },
        "toml" | "ini" | "cfg" | "conf" => Lang { name: "TOML", keywords: "true false", line_comment: "#", block: None },
        "xml" | "svg" => Lang { name: "XML", keywords: "", line_comment: "", block: Some(("<!--", "-->")) },
        _ if matches!(fname.as_str(), ".bashrc" | ".bash_profile" | ".bash_aliases" | ".zshrc" | ".profile") => Lang { name: "Shell", keywords: "if then else elif fi for while do done case esac function return echo export local readonly source set shift exit in", line_comment: "#", block: None },
        _ if fname == "makefile" => Lang { name: "Makefile", keywords: "all clean install", line_comment: "#", block: None },
        _ if fname.starts_with("dockerfile") => Lang { name: "Dockerfile", keywords: "FROM RUN COPY ADD CMD ENTRYPOINT ENV ARG WORKDIR EXPOSE USER VOLUME", line_comment: "#", block: None },
        _ => Lang { name: "Text", keywords: "", line_comment: "", block: None },
    }
}
fn highlight_line(line: &str, lang: &Lang, in_block_start: bool) -> (Vec<Kind>, bool) {
    let chars: Vec<char> = line.chars().collect();
    let mut kinds = vec![Kind::Text; chars.len()];
    if lang.name == "Markdown" {
        let t = line.trim_start();
        if t.starts_with('#') { return (vec![Kind::Keyword; chars.len()], false); }
        if t.starts_with("```") { return (vec![Kind::Accent; chars.len()], false); }
    }
    let kw: Vec<&str> = lang.keywords.split_whitespace().collect();
    let mut i = 0usize;
    let mut in_block = in_block_start;
    let starts = |i: usize, pat: &str| -> bool {
        let p: Vec<char> = pat.chars().collect();
        !p.is_empty() && i + p.len() <= chars.len() && chars[i..i + p.len()] == p[..]
    };
    while i < chars.len() {
        if in_block {
            if let Some((_, end)) = lang.block {
                if starts(i, end) {
                    for k in i..i + end.chars().count() { kinds[k] = Kind::Comment; }
                    i += end.chars().count();
                    in_block = false;
                    continue;
                }
            }
            kinds[i] = Kind::Comment;
            i += 1;
            continue;
        }
        if !lang.line_comment.is_empty() && starts(i, lang.line_comment) {
            for k in i..chars.len() { kinds[k] = Kind::Comment; }
            break;
        }
        if let Some((beg, _)) = lang.block {
            if starts(i, beg) {
                in_block = true;
                continue;
            }
        }
        let c = chars[i];
        if c == '"' || c == '\'' || c == '`' {
            let q = c;
            kinds[i] = Kind::Str;
            i += 1;
            while i < chars.len() {
                kinds[i] = Kind::Str;
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    kinds[i] = Kind::Str;
                } else if chars[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c.is_ascii_digit() && (i == 0 || !chars[i - 1].is_alphanumeric()) {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '.' || chars[i] == '_') {
                kinds[i] = Kind::Number;
                i += 1;
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' || c == '$' || c == '@' {
            let start = i;
            i += 1; // always advance past $/@ prefix, else $- $HOME @x loop forever
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '-' && lang.name == "CSS") {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let kind = if kw.contains(&word.as_str()) {
                Kind::Keyword
            } else if i < chars.len() && chars[i] == '(' {
                Kind::Accent
            } else if word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && word.len() > 1 {
                Kind::Accent
            } else {
                Kind::Text
            };
            for k in start..i { kinds[k] = kind; }
            continue;
        }
        i += 1;
    }
    (kinds, in_block)
}
fn block_state_before(lines: &[String], upto: usize, lang: &Lang) -> bool {
    let mut in_block = false;
    for line in lines.iter().take(upto) {
        let (_, b) = highlight_line(line, lang, in_block);
        in_block = b;
    }
    in_block
}

// ---------- buffer ----------
#[derive(Clone)]
struct Snapshot { lines: Vec<String>, cx: usize, cy: usize }
struct Buffer {
    path: Option<PathBuf>,
    lines: Vec<String>,
    cx: usize, cy: usize,
    anchor: Option<(usize, usize)>,
    dirty: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    type_run: usize,
}
impl Buffer {
    fn new(path: Option<PathBuf>) -> Buffer {
        let mut lines = vec![String::new()];
        if let Some(p) = &path {
            if let Ok(text) = fs::read_to_string(p) {
                lines = text.replace("\r\n", "\n").split('\n').map(|s| s.to_string()).collect();
                if lines.is_empty() { lines = vec![String::new()]; }
            }
        }
        Buffer { path, lines, cx: 0, cy: 0, anchor: None, dirty: false, undo: Vec::new(), redo: Vec::new(), type_run: 0 }
    }
    fn title(&self) -> String {
        self.path.as_ref()
            .and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled".into())
    }
    fn snapshot(&self) -> Snapshot { Snapshot { lines: self.lines.clone(), cx: self.cx, cy: self.cy } }
    fn push_undo(&mut self, typing: bool) {
        if typing {
            self.type_run += 1;
            if self.type_run % 24 != 1 { self.redo.clear(); return; }
        } else {
            self.type_run = 0;
        }
        self.undo.push(self.snapshot());
        if self.undo.len() > 200 { self.undo.remove(0); }
        self.redo.clear();
    }
    fn restore(&mut self, s: Snapshot) {
        self.lines = s.lines; self.cx = s.cx; self.cy = s.cy;
        self.anchor = None; self.dirty = true; self.clamp();
    }
    fn clamp(&mut self) {
        if self.lines.is_empty() { self.lines.push(String::new()); }
        self.cy = self.cy.min(self.lines.len() - 1);
        self.cx = self.cx.min(self.lines[self.cy].chars().count());
    }
    fn sel_range(&self) -> Option<((usize, usize), (usize, usize))> {
        let a = self.anchor?;
        let b = (self.cy, self.cx);
        if a == b { None } else if a < b { Some((a, b)) } else { Some((b, a)) }
    }
    fn selected_text(&self) -> Option<String> {
        let ((y1, x1), (y2, x2)) = self.sel_range()?;
        let mut out = String::new();
        for y in y1..=y2 {
            let chars: Vec<char> = self.lines[y].chars().collect();
            let (s, e) = if y1 == y2 { (x1, x2) } else if y == y1 { (x1, chars.len()) } else if y == y2 { (0, x2) } else { (0, chars.len()) };
            out.extend(&chars[s.min(chars.len())..e.min(chars.len())]);
            if y < y2 { out.push('\n'); }
        }
        Some(out)
    }
    fn delete_selection(&mut self) -> bool {
        let Some(((y1, x1), (y2, x2))) = self.sel_range() else { return false };
        self.push_undo(false);
        let tail: String = self.lines[y2].chars().skip(x2).collect();
        let head: String = self.lines[y1].chars().take(x1).collect();
        self.lines[y1] = format!("{head}{tail}");
        self.lines.drain(y1 + 1..=y2);
        self.cy = y1; self.cx = x1; self.anchor = None; self.dirty = true;
        true
    }
    fn insert_text(&mut self, text: &str, typing: bool) {
        if self.sel_range().is_some() { self.delete_selection(); }
        self.push_undo(typing);
        for part in text.split('\n') {
            if part.is_empty() { continue; }
            let line = self.lines[self.cy].clone();
            let mut chars: Vec<char> = line.chars().collect();
            for (j, c) in part.chars().enumerate() { chars.insert(self.cx + j, c); }
            self.cx += part.chars().count();
            self.lines[self.cy] = chars.into_iter().collect();
        }
        // handle newlines inside pasted text
        let newlines = text.matches('\n').count();
        if newlines > 0 && text.len() > newlines {
            // re-do properly for multi-line paste
            // (simple path: rebuild from snapshot taken above)
            let snap = self.undo.last().cloned();
            if let Some(s) = snap {
                self.lines = s.lines; self.cx = s.cx; self.cy = s.cy;
                let mut first = true;
                for part in text.split('\n') {
                    if !first {
                        self.newline_raw();
                    }
                    first = false;
                    let line = self.lines[self.cy].clone();
                    let mut chars: Vec<char> = line.chars().collect();
                    for (j, c) in part.chars().enumerate() { chars.insert(self.cx + j, c); }
                    self.cx += part.chars().count();
                    self.lines[self.cy] = chars.into_iter().collect();
                }
            }
        } else if newlines > 0 {
            for _ in 0..newlines { self.newline_raw(); }
        }
        self.dirty = true;
        self.anchor = None;
    }
    fn newline_raw(&mut self) {
        let line = self.lines[self.cy].clone();
        let head: String = line.chars().take(self.cx).collect();
        let tail: String = line.chars().skip(self.cx).collect();
        self.lines[self.cy] = head;
        self.cy += 1;
        self.lines.insert(self.cy, tail);
        self.cx = 0;
    }
    fn save(&mut self) -> io::Result<()> {
        let Some(p) = self.path.clone() else {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "no file name"));
        };
        if let Some(d) = p.parent() { if !d.as_os_str().is_empty() { fs::create_dir_all(d)?; } }
        let mut text = self.lines.join("\n");
        if !text.ends_with('\n') { text.push('\n'); }
        fs::write(&p, text)?;
        self.dirty = false;
        Ok(())
    }
}
fn base64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        out.push(T[(b[0] >> 2) as usize] as char);
        out.push(T[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { T[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(b[2] & 63) as usize] as char } else { '=' });
    }
    out
}
fn shell_quote(s: &str) -> String { format!("'{}'", s.replace('\'', "'\\''")) }
fn expand_home(s: &str) -> PathBuf {
    if let Some(rest) = s.strip_prefix("~/") {
        PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(rest)
    } else if s == "~" {
        PathBuf::from(std::env::var("HOME").unwrap_or_default())
    } else {
        PathBuf::from(s)
    }
}
fn run_command_for(path: &Path, cfg: &Config) -> Option<String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let file = shell_quote(&path.to_string_lossy());
    let dir = shell_quote(&path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|| ".".into()));
    let name = shell_quote(&path.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
    if let Some(cmd) = cfg.run_overrides.get(&ext) {
        return Some(cmd.replace("{file}", &file).replace("{dir}", &dir).replace("{name}", &name));
    }
    let cmd = match ext.as_str() {
        "py" => format!("python3 {file}"),
        "js" | "mjs" => format!("node {file}"),
        "ts" => format!("npx -y tsx {file} || node {file}"),
        "sh" | "bash" => format!("bash {file}"),
        "rb" => format!("ruby {file}"),
        "php" => format!("php {file}"),
        "lua" => format!("lua {file}"),
        "pl" => format!("perl {file}"),
        "rs" => format!("rustc {file} -o /tmp/legend-run && /tmp/legend-run"),
        "c" => format!("cc {file} -o /tmp/legend-run && /tmp/legend-run"),
        "cpp" | "cc" | "cxx" => format!("c++ {file} -o /tmp/legend-run && /tmp/legend-run"),
        "java" => format!("cd {dir} && javac {file} && java {name}"),
        "go" => format!("go run {file}"),
        "html" | "htm" => format!("xdg-open {file}"),
        _ => return None,
    };
    Some(cmd)
}
fn version_tuple(v: &str) -> (u64, u64, u64) {
    let mut it = v.trim().trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

// ---------- AI providers (all OpenAI-compatible chat completions) ----------
// Groq, Gemini, Ollama (local), Hugging Face router, or any custom
// OpenAI-compatible endpoint (OpenAI, OpenRouter, ...). Keys come from
// Settings, environment variables, or ~/.config/la-discoteca.env, and are
// never printed or logged; they reach curl via a 0600 temp config file.
const AI_PROVIDERS: [(&str, &str); 5] = [
    ("groq", "Groq"), ("gemini", "Gemini"), ("ollama", "Ollama"),
    ("huggingface", "Hugging Face"), ("custom", "Custom"),
];
fn ai_provider_label(cfg: &Config) -> &'static str {
    AI_PROVIDERS.iter().find(|(id, _)| *id == cfg.ai_provider)
        .map(|(_, label)| *label).unwrap_or("Groq")
}
fn env_file_value(needles: &[&str]) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let text = std::fs::read_to_string(
        PathBuf::from(home).join(".config/la-discoteca.env")).ok()?;
    for line in text.lines() {
        let line = line.trim().trim_start_matches("export ").trim();
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim().to_uppercase();
            if needles.iter().all(|n| k.contains(n)) {
                let v = v.trim().trim_matches('"').trim_matches('\'');
                if !v.is_empty() { return Some(v.to_string()); }
            }
        }
    }
    None
}
fn ai_key(cfg: &Config) -> Option<String> {
    let (field, envs, needles): (&str, &[&str], &[&str]) = match cfg.ai_provider.as_str() {
        "gemini" => (&cfg.gemini_key, &["GEMINI_API_KEY", "GOOGLE_API_KEY"], &["GEMINI", "KEY"]),
        "huggingface" => (&cfg.hf_token, &["HF_TOKEN", "HUGGINGFACE_API_KEY"], &["HF", "TOKEN"]),
        "custom" => (&cfg.custom_key, &[], &[]),
        "ollama" => return None,
        _ => (&cfg.groq_key, &["GROQ_API_KEY"], &["GROQ", "KEY"]),
    };
    if !field.trim().is_empty() { return Some(field.trim().to_string()); }
    for e in envs {
        if let Ok(k) = std::env::var(e) {
            if !k.trim().is_empty() { return Some(k.trim().to_string()); }
        }
    }
    if needles.is_empty() { None } else { env_file_value(needles) }
}
fn chat_url(base: &str) -> String {
    let b = base.trim().trim_end_matches('/');
    if b.ends_with("/chat/completions") { b.to_string() }
    else { format!("{b}/chat/completions") }
}
/// (url, key, model) for the selected provider; `complete` picks the fast model.
fn ai_endpoint(cfg: &Config, complete: bool) -> (String, Option<String>, String) {
    let pick = |chat: &String, fast: &String| {
        if complete && !fast.trim().is_empty() { fast.clone() } else { chat.clone() }
    };
    match cfg.ai_provider.as_str() {
        "gemini" => ("https://generativelanguage.googleapis.com/v1beta/openai/chat/completions".into(),
            ai_key(cfg), pick(&cfg.gemini_model, &cfg.gemini_complete_model)),
        "ollama" => {
            let base = if cfg.ollama_url.trim().is_empty() { "http://localhost:11434" } else { cfg.ollama_url.trim() };
            let b = base.trim_end_matches('/');
            let url = if b.ends_with("/v1") || b.ends_with("/chat/completions") {
                chat_url(b)
            } else { format!("{b}/v1/chat/completions") };
            (url, None, pick(&cfg.ollama_model, &cfg.ollama_complete_model))
        }
        "huggingface" => ("https://router.huggingface.co/v1/chat/completions".into(),
            ai_key(cfg), pick(&cfg.hf_model, &cfg.hf_complete_model)),
        "custom" => (chat_url(&cfg.custom_base_url), ai_key(cfg),
            pick(&cfg.custom_model, &cfg.custom_complete_model)),
        _ => ("https://api.groq.com/openai/v1/chat/completions".into(),
            ai_key(cfg), pick(&cfg.groq_model, &cfg.groq_complete_model)),
    }
}
fn ai_ready(cfg: &Config) -> bool {
    match cfg.ai_provider.as_str() {
        "ollama" => true,
        "custom" => !cfg.custom_base_url.trim().is_empty() && !cfg.custom_model.trim().is_empty(),
        _ => ai_key(cfg).is_some(),
    }
}
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
/// Extract the first `"content":"..."` (or error `"message":"..."`) string.
fn json_extract(json: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let mut search_from = 0;
    while let Some(pos) = json[search_from..].find(&needle) {
        let after = search_from + pos + needle.len();
        let rest = json[after..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('"') {
                let mut out = String::new();
                let mut chars = rest.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => return Some(out),
                        '\\' => match chars.next() {
                            Some('n') => out.push('\n'), Some('t') => out.push('\t'),
                            Some('r') => out.push('\r'), Some('"') => out.push('"'),
                            Some('\\') => out.push('\\'), Some('/') => out.push('/'),
                            Some('u') => {
                                let hex: String = chars.by_ref().take(4).collect();
                                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                    out.push(ch);
                                }
                            }
                            Some(other) => out.push(other), None => break,
                        },
                        c => out.push(c),
                    }
                }
                return Some(out);
            }
        }
        search_from = after;
    }
    None
}

// ---------- big-file AI context ----------
// Like Copilot, never send a whole big file: autocomplete sends a window
// around the cursor, chat/explain sends a cached outline (definitions with
// line numbers) plus the most relevant chunks, and every request is trimmed
// to a per-provider input-token cap, oldest history first.
fn estimate_tokens(s: &str) -> usize { (s.chars().count() + 3) / 4 }
/// Conservative input-token budget per provider (free tiers have low
/// tokens-per-minute limits, e.g. Groq; Ollama local context is small).
fn ai_input_token_cap(cfg: &Config, complete: bool) -> usize {
    match (cfg.ai_provider.as_str(), complete) {
        ("gemini", false) => 60_000, ("gemini", true) => 12_000,
        ("ollama", false) => 3_000, ("ollama", true) => 2_000,
        ("huggingface", false) => 8_000, ("huggingface", true) => 3_000,
        ("custom", false) => 16_000, ("custom", true) => 4_000,
        (_, false) => 5_000, (_, true) => 2_500, // Groq (default)
    }
}
fn truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars { return s.to_string(); }
    if max_chars < 40 { return chars[..max_chars].iter().collect(); }
    let marker = "\n... [trimmed to fit AI token cap] ...\n";
    let keep = max_chars - marker.chars().count();
    let head = keep * 2 / 3;
    let tail = keep - head;
    let mut out: String = chars[..head].iter().collect();
    out += marker;
    out += &chars[chars.len() - tail..].iter().collect::<String>();
    out
}
/// Drop oldest messages first until system+messages fit the cap; if the
/// newest message alone is still too big, trim its middle.
fn trim_messages_to_cap(system: &str, messages: &[(String, String)],
                        cap_tokens: usize) -> Vec<(String, String)> {
    let budget = cap_tokens.saturating_mul(4)
        .saturating_sub(system.chars().count() + 64).max(256);
    let mut out: Vec<(String, String)> = messages.to_vec();
    let total = |v: &[(String, String)]| v.iter().map(|(_, c)| c.chars().count()).sum::<usize>();
    while out.len() > 1 && total(&out) > budget { out.remove(0); }
    if let Some(last) = out.last_mut() {
        if last.1.chars().count() > budget {
            last.1 = truncate_middle(&last.1, budget);
        }
    }
    out
}
/// Autocomplete context: ~100 lines before the cursor, 20 after, with
/// <CURSOR> at the exact spot, fitted to the token cap (oldest lines go
/// first, then farthest suffix lines, then a char window for huge lines).
fn cursor_context(text: &str, cursor_char: usize, cap_tokens: usize) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut remaining = cursor_char;
    let mut cur_line = lines.len() - 1;
    let mut cur_col = lines[cur_line].chars().count();
    for (i, line) in lines.iter().enumerate() {
        let n = line.chars().count();
        if remaining <= n { cur_line = i; cur_col = remaining; break; }
        remaining -= n + 1;
    }
    let mut start = cur_line.saturating_sub(100);
    let mut end = (cur_line + 21).min(lines.len());
    let render = |start: usize, end: usize| -> String {
        let mut parts: Vec<String> = Vec::new();
        for i in start..end {
            if i == cur_line {
                let chars: Vec<char> = lines[i].chars().collect();
                let col = cur_col.min(chars.len());
                let before: String = chars[col.saturating_sub(4000)..col].iter().collect();
                let after: String = chars[col..(col + 2000).min(chars.len())].iter().collect();
                parts.push(format!("{before}<CURSOR>{after}"));
            } else {
                parts.push(truncate_middle(lines[i], 500));
            }
        }
        parts.join("\n")
    };
    let mut out = render(start, end);
    while estimate_tokens(&out) > cap_tokens && start < cur_line {
        start += 1; out = render(start, end);
    }
    while estimate_tokens(&out) > cap_tokens && end > cur_line + 1 {
        end -= 1; out = render(start, end);
    }
    if estimate_tokens(&out) > cap_tokens {
        // One huge line (minified code): keep a char window around the cursor.
        let budget = cap_tokens.saturating_mul(4).max(256);
        if let Some(pos) = out.find("<CURSOR>") {
            let chars: Vec<char> = out.chars().collect();
            let marker = out[..pos].chars().count();
            let lo = marker.saturating_sub(budget * 3 / 4);
            let hi = (lo + budget).min(chars.len());
            out = chars[lo..hi].iter().collect();
        } else {
            out = truncate_middle(&out, budget);
        }
    }
    out
}
#[derive(Clone)]
struct AiFileIndex {
    hash: u64, line_count: usize,
    outline: Vec<String>, chunks: Vec<(usize, usize)>, // line ranges, end exclusive
}
#[derive(Default)]
struct AiIndexCache { map: HashMap<String, AiFileIndex>, builds: usize }
fn ai_text_hash(text: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}
fn is_outline_line(trimmed: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "fn ", "pub fn ", "pub async fn ", "async fn ", "def ", "async def ",
        "class ", "pub struct ", "struct ", "pub enum ", "enum ", "trait ",
        "pub trait ", "impl ", "interface ", "function ", "export function ",
        "export class ", "export const ", "const ", "static ", "type ",
        "pub type ", "pub const ", "pub static ", "mod ", "pub mod ",
        "func ", "public ", "private ", "protected ", "# ", "## ", "### ",
    ];
    PREFIXES.iter().any(|p| trimmed.starts_with(p))
        || (trimmed.contains('(') && trimmed.ends_with('{')
            && !trimmed.starts_with("if ") && !trimmed.starts_with("for ")
            && !trimmed.starts_with("while ") && trimmed.len() < 120)
}
fn build_ai_file_index(text: &str) -> AiFileIndex {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut outline = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if !t.is_empty() && is_outline_line(t) {
            outline.push(format!("{}: {}", i + 1, truncate_middle(t, 160)));
        }
    }
    if outline.len() > 300 {
        let tail: Vec<String> = outline.split_off(outline.len() - 150);
        outline.truncate(150);
        outline.push("... [outline trimmed] ...".into());
        outline.extend(tail);
    }
    let mut chunks = Vec::new();
    let mut start = 0usize;
    let mut chars = 0usize;
    for i in 0..lines.len() {
        chars += lines[i].chars().count() + 1;
        if (i + 1 - start >= 80 || chars >= 6000) && i + 1 < lines.len() {
            chunks.push((start, i + 1));
            start = i + 1; chars = 0;
        }
    }
    if start < lines.len() || chunks.is_empty() { chunks.push((start, lines.len())); }
    AiFileIndex { hash: ai_text_hash(text), line_count: lines.len(), outline, chunks }
}
/// Cached per file: repeated asks reuse the outline/chunk index until the
/// text actually changes (hash check), so big files stay fast.
fn cached_ai_file_index(cache: &mut AiIndexCache, key: &str, text: &str) -> AiFileIndex {
    let hash = ai_text_hash(text);
    if cache.map.get(key).map(|ix| ix.hash) != Some(hash) {
        cache.builds += 1;
        cache.map.insert(key.to_string(), build_ai_file_index(text));
    }
    cache.map.get(key).unwrap().clone()
}
fn ai_query_keywords(query: &str) -> Vec<String> {
    const STOP: &[&str] = &["the", "this", "that", "file", "code", "explain",
        "briefly", "find", "bugs", "improvements", "show", "corrected",
        "what", "does", "how", "why", "with", "from", "into", "please"];
    let mut out: Vec<String> = Vec::new();
    for w in query.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '_') {
        if w.len() >= 3 && !STOP.contains(&w) && !out.iter().any(|x| x == w) {
            out.push(w.to_string());
        }
    }
    out.truncate(24);
    out
}
/// Chat/explain context. Small files go whole; big files send the outline
/// plus the chunks most relevant to the question and the cursor, fitted to
/// the provider cap. The rest of the file is chunked in the cached index,
/// not sent.
fn ai_file_context(cache: &mut AiIndexCache, key: &str, text: &str, lang: &str,
                   query: &str, cursor_line: Option<usize>,
                   cap_tokens: usize) -> String {
    let budget_chars = cap_tokens.saturating_mul(4);
    if text.chars().count() <= budget_chars / 2 {
        return format!("```{lang}\n{text}\n```");
    }
    let index = cached_ai_file_index(cache, key, text);
    let lines: Vec<&str> = text.split('\n').collect();
    let keywords = ai_query_keywords(query);
    let mut scored: Vec<(i64, usize)> = index.chunks.iter().enumerate().map(|(ci, &(s, e))| {
        let chunk = lines[s..e].join("\n").to_lowercase();
        let mut score: i64 = keywords.iter()
            .map(|k| chunk.matches(k.as_str()).count().min(8) as i64 * 10).sum();
        if ci == 0 { score += 5; } // imports / top of file
        if let Some(cur) = cursor_line {
            if cur >= s && cur < e { score += 100; }
            else {
                let dist = if cur < s { s - cur } else { cur - e };
                if dist < 200 { score += 20; }
            }
        }
        (score, ci)
    }).collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    // Outline gets at most a quarter of the budget.
    let mut outline = String::new();
    for entry in &index.outline {
        if outline.chars().count() + entry.chars().count() + 1 > budget_chars / 4 { break; }
        outline += entry; outline += "\n";
    }
    let header = format!(
        "Large {lang} file: {} lines, {} chunks. Only the outline and the most relevant sections are included; line numbers are shown. Do not assume the omitted sections are empty.\n\nOutline:\n{}\nRelevant sections:\n",
        index.line_count, index.chunks.len(),
        if outline.is_empty() { "(no definitions found)\n".to_string() } else { outline });
    let mut selected: Vec<usize> = Vec::new();
    let mut used = header.chars().count();
    for &(_, ci) in &scored {
        let (s, e) = index.chunks[ci];
        let size: usize = lines[s..e].iter().map(|l| l.chars().count() + 24).sum();
        if used + size <= budget_chars || selected.is_empty() {
            selected.push(ci); used += size;
        }
    }
    selected.sort_unstable();
    let mut out = header;
    for &ci in &selected {
        let (s, e) = index.chunks[ci];
        out += &format!("\n--- lines {}-{} ---\n", s + 1, e);
        for i in s..e { out += &format!("{}: {}\n", i + 1, truncate_middle(lines[i], 500)); }
    }
    if selected.len() < index.chunks.len() {
        out += &format!("\n[{} of {} sections omitted to fit the AI token cap]\n",
            index.chunks.len() - selected.len(), index.chunks.len());
    }
    if estimate_tokens(&out) > cap_tokens {
        out = truncate_middle(&out, budget_chars);
    }
    out
}

/// Blocking chat call via curl. The key goes in a 0600 temp curl config,
/// never in argv. Returns assistant text or an error message.
fn ai_chat(cfg: &Config, complete: bool, system: &str,
           messages: &[(String, String)], max_tokens: u32) -> Result<String, String> {
    let (url, key, model) = ai_endpoint(cfg, complete);
    let label = ai_provider_label(cfg);
    if model.trim().is_empty() {
        return Err(format!("No {label} model set - Settings -> AI."));
    }
    if cfg.ai_provider != "ollama" && cfg.ai_provider != "custom" && key.is_none() {
        return Err(format!("No {label} key found. Add one in Settings -> AI."));
    }
    let trimmed = trim_messages_to_cap(system, messages,
        ai_input_token_cap(cfg, complete));
    let mut msgs = format!("{{\"role\":\"system\",\"content\":\"{}\"}}", json_escape(system));
    for (role, content) in &trimmed {
        msgs += &format!(",{{\"role\":\"{}\",\"content\":\"{}\"}}", role, json_escape(content));
    }
    let body = format!("{{\"model\":\"{}\",\"messages\":[{}],\"max_tokens\":{},\"temperature\":0.3}}",
        json_escape(&model), msgs, max_tokens);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos()).unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("legend-ai-{stamp}"));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cfg_file = dir.join("curl.conf");
    let body_file = dir.join("body.json");
    let auth = match &key {
        Some(k) if !k.is_empty() => format!("header = \"Authorization: Bearer {k}\"\n"),
        _ => String::new(),
    };
    let _ = std::fs::write(&cfg_file, format!(
        "url = \"{url}\"\nrequest = \"POST\"\n{auth}header = \"Content-Type: application/json\"\ndata-binary = \"@{}\"\nsilent\nshow-error\nmax-time = 60\n",
        body_file.display()));
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt;
      let _ = std::fs::set_permissions(&cfg_file, std::fs::Permissions::from_mode(0o600)); }
    let _ = std::fs::write(&body_file, &body);
    let result = Command::new("curl").args(["-K", &cfg_file.display().to_string()]).output();
    let _ = std::fs::remove_dir_all(&dir);
    let out = result.map_err(|e| format!("curl failed: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if let Some(content) = json_extract(&text, "content") {
        if !content.is_empty() { return Ok(content); }
    }
    if let Some(msg) = json_extract(&text, "message") {
        return Err(format!("{label}: {msg}"));
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(if err.is_empty() {
        format!("{label} returned no content (check model/key in Settings -> AI).")
    } else { format!("{label}: {err}") })
}

// ---------- editor ----------
#[derive(PartialEq, Clone, Copy)]
enum Mode { Edit, Prompt, Settings, Help, Chooser, ConfirmQuit }
#[derive(PartialEq, Clone, Copy)]
enum PromptKind { SaveAs, Find, ReplaceFind, ReplaceWith, Goto, AiChat, Setting(&'static str) }
struct Chooser { dir: PathBuf, entries: Vec<PathBuf>, sel: usize, filter: String, show_hidden: bool }
impl Chooser {
    fn new(dir: PathBuf) -> Chooser {
        let mut c = Chooser { dir, entries: Vec::new(), sel: 0, filter: String::new(), show_hidden: false };
        c.refresh();
        c
    }
    fn refresh(&mut self) {
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        if let Ok(rd) = fs::read_dir(&self.dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !self.show_hidden && name.starts_with('.') { continue; }
                if !self.filter.is_empty() && !name.to_lowercase().contains(&self.filter.to_lowercase()) { continue; }
                if e.path().is_dir() { dirs.push(e.path()); } else { files.push(e.path()); }
            }
        }
        dirs.sort(); files.sort();
        self.entries = dirs.into_iter().chain(files).collect();
        if self.sel >= self.entries.len() { self.sel = self.entries.len().saturating_sub(1); }
    }
}
struct Editor {
    cfg: Config,
    buffers: Vec<Buffer>,
    active: usize,
    mode: Mode,
    status: String,
    clipboard: String,
    output: Vec<String>,
    show_output: bool,
    output_scroll: usize,
    prompt_kind: PromptKind,
    prompt: String,
    prompt_cursor: usize,
    replace_find: String,
    find_query: String,
    chooser: Option<Chooser>,
    settings_sel: usize,
    settings_scroll: usize,
    capturing: Option<String>,
    pending_run: bool,
    pending_quit: bool,
    vim_normal: bool,
    vim_pending: Option<char>,
    scroll_row: usize,
    scroll_x: usize,
    // last frame geometry for mouse
    ai_chat_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    ai_suggest_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    ai_suggestion: Option<String>,
    ai_last_edit: Option<std::time::Instant>,
    ai_index_cache: AiIndexCache,
    view_rows: Vec<(usize, usize, usize)>, // (line, char_start, char_end)
    view_top: u16,
    view_left: u16,
    gutter: usize,
    quit: bool,
}
impl Editor {
    fn buf(&mut self) -> &mut Buffer { &mut self.buffers[self.active] }
    fn buf_ref(&self) -> &Buffer { &self.buffers[self.active] }
    fn set_status(&mut self, s: impl Into<String>) { self.status = s.into(); }

    fn open_path(&mut self, path: PathBuf) {
        let path = expand_home(&path.to_string_lossy());
        if path.is_dir() {
            self.chooser = Some(Chooser::new(path));
            self.mode = Mode::Chooser;
            return;
        }
        if let Some(i) = self.buffers.iter().position(|b| b.path.as_deref() == Some(path.as_path())) {
            self.active = i;
        } else {
            let existed = path.exists();
            self.buffers.push(Buffer::new(Some(path.clone())));
            self.active = self.buffers.len() - 1;
            self.set_status(if existed { format!("Opened {}", path.display()) } else { format!("New file {}", path.display()) });
        }
        self.mode = Mode::Edit;
        self.scroll_row = 0; self.scroll_x = 0;
    }
    fn start_prompt(&mut self, kind: PromptKind, initial: String) {
        self.mode = Mode::Prompt;
        self.prompt_kind = kind;
        self.prompt_cursor = initial.chars().count();
        self.prompt = initial;
    }
    fn save_current(&mut self) {
        if self.buf_ref().path.is_none() {
            self.start_prompt(PromptKind::SaveAs, String::new());
            return;
        }
        match self.buf().save() {
            Ok(()) => {
                let t = self.buf_ref().title();
                self.set_status(format!("Saved {t}"));
                if self.pending_run { self.pending_run = false; self.run_current(); }
            }
            Err(e) => self.set_status(format!("Save failed: {e}")),
        }
    }
    fn run_current(&mut self) {
        if self.buf_ref().dirty || self.buf_ref().path.is_none() {
            self.pending_run = true;
            self.save_current();
            if self.mode == Mode::Prompt { return; }
            if self.pending_run { self.pending_run = false; } else { return; }
        }
        let Some(path) = self.buf_ref().path.clone() else { return };
        let Some(cmd) = run_command_for(&path, &self.cfg) else {
            self.set_status("No run command for this file type (add run.<ext> in config)");
            return;
        };
        self.set_status(format!("Running: {cmd}"));
        self.output = vec![format!("$ {cmd}")];
        self.show_output = true;
        self.output_scroll = 0;
        match Command::new("sh").arg("-c").arg(&cmd).output() {
            Ok(out) => {
                let mut text = String::from_utf8_lossy(&out.stdout).to_string();
                text.push_str(&String::from_utf8_lossy(&out.stderr));
                if text.trim().is_empty() { text = "(no output)".into(); }
                self.output.extend(text.lines().map(|s| s.to_string()));
                self.output.push(format!("[exit {}]", out.status.code().map(|c| c.to_string()).unwrap_or_else(|| "?".into())));
                self.set_status("Run finished");
            }
            Err(e) => {
                self.output.push(format!("Failed to run: {e}"));
                self.set_status("Run failed");
            }
        }
    }
    fn update(&mut self) {
        self.output = vec![format!("Checking {REPO} for updates...")];
        self.show_output = true;
        let raw = format!("https://raw.githubusercontent.com/{REPO}/main/VERSION");
        let fetched = Command::new("curl").args(["-fsSL", "--max-time", "20", &raw]).output();
        let remote = match fetched {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
            _ => {
                self.output.push("Could not reach GitHub (repo may not exist yet, or offline).".into());
                self.set_status("Update check failed");
                return;
            }
        };
        self.output.push(format!("Installed v{VERSION}, latest v{remote}"));
        if version_tuple(&remote) <= version_tuple(VERSION) {
            self.output.push("Already up to date.".into());
            self.set_status("Already up to date");
            return;
        }
        self.output.push("Downloading and rebuilding... this can take a minute.".into());
        let tmp = std::env::temp_dir().join("legend-type-cli-update");
        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::create_dir_all(&tmp);
        let tarball = format!("https://codeload.github.com/{REPO}/tar.gz/refs/heads/main");
        let script = format!(
            "set -e; cd {tmp}; curl -fsSL {tarball} -o src.tar.gz; tar -xzf src.tar.gz; \
             cd LegendTypeCLI-main; export PATH=\"$HOME/.cargo/bin:$PATH\"; \
             cargo build --release; cp target/release/legend-type-cli {tmp}/new-bin",
            tmp = shell_quote(&tmp.to_string_lossy())
        );
        match Command::new("sh").arg("-c").arg(&script).output() {
            Ok(o) if o.status.success() => {
                let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("legend-type-cli"));
                let backup = exe.with_extension("bak");
                let _ = fs::copy(&exe, &backup);
                match fs::copy(tmp.join("new-bin"), &exe) {
                    Ok(_) => {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            let _ = fs::set_permissions(&exe, fs::Permissions::from_mode(0o755));
                        }
                        self.output.push(format!("Updated to v{remote}. Quit and reopen Legend Type CLI."));
                        self.set_status(format!("Updated to v{remote} - reopen to use it"));
                    }
                    Err(e) => self.output.push(format!("Could not replace binary: {e}")),
                }
            }
            Ok(o) => {
                self.output.push("Build failed:".into());
                self.output.extend(String::from_utf8_lossy(&o.stderr).lines().rev().take(12).map(|s| s.to_string()).collect::<Vec<_>>().into_iter().rev());
                self.set_status("Update build failed");
            }
            Err(e) => self.output.push(format!("Update failed: {e}")),
        }
    }
    fn find_next(&mut self, query: &str) {
        if query.is_empty() { return; }
        self.find_query = query.to_string();
        let b = self.buf_ref();
        let start = (b.cy, b.cx + 1);
        let total = b.lines.len();
        for off in 0..total {
            let y = (start.0 + off) % total;
            let line = &self.buf_ref().lines[y];
            let from_char = if off == 0 { start.1.min(line.chars().count()) } else { 0 };
            let hay: String = line.chars().skip(from_char).collect();
            if let Some(byte) = hay.find(query) {
                let x = from_char + hay[..byte].chars().count();
                let b = self.buf();
                b.cy = y; b.cx = x;
                b.anchor = Some((y, x + query.chars().count()));
                // selection drawn from anchor..cursor; put cursor at match end instead
                b.anchor = Some((y, x));
                b.cx = x + query.chars().count();
                self.set_status(format!("Found \"{query}\" at line {}", y + 1));
                return;
            }
        }
        self.set_status(format!("Not found: {query}"));
    }
    fn replace_all(&mut self, find: &str, with: &str) {
        if find.is_empty() { return; }
        self.buf().push_undo(false);
        let mut count = 0usize;
        for line in self.buf().lines.iter_mut() {
            count += line.matches(find).count();
            *line = line.replace(find, with);
        }
        self.buf().dirty = true;
        self.buf().clamp();
        self.set_status(format!("Replaced {count} occurrence(s)"));
    }
    fn copy_selection(&mut self, cut: bool) {
        let text = match self.buf_ref().selected_text() {
            Some(t) => t,
            None => {
                // whole line, nano-style
                let b = self.buf_ref();
                format!("{}\n", b.lines[b.cy])
            }
        };
        self.clipboard = text.clone();
        // OSC 52 to system clipboard where the terminal supports it
        let mut out = io::stdout();
        let _ = write!(out, "\x1b]52;c;{}\x07", base64(text.as_bytes()));
        let _ = out.flush();
        if cut {
            if self.buf_ref().sel_range().is_some() {
                self.buf().delete_selection();
            } else {
                self.buf().push_undo(false);
                let y = self.buf_ref().cy;
                if self.buf_ref().lines.len() > 1 {
                    self.buf().lines.remove(y);
                } else {
                    self.buf().lines[0] = String::new();
                }
                self.buf().dirty = true;
                self.buf().clamp();
            }
            self.set_status("Cut");
        } else {
            self.set_status("Copied");
        }
    }
    fn paste(&mut self) {
        if self.clipboard.is_empty() {
            self.set_status("Clipboard empty (terminal paste also works)");
            return;
        }
        let text = self.clipboard.clone();
        self.buf().insert_text(&text, false);
        self.set_status("Pasted");
    }
    fn toggle_comment(&mut self) {
        let lang = lang_for_path(self.buf_ref().path.as_deref());
        let prefix = if !lang.line_comment.is_empty() {
            lang.line_comment
        } else if lang.name == "HTML" || lang.name == "XML" {
            "<!--"
        } else if lang.name == "CSS" {
            "/*"
        } else {
            self.set_status("No comment syntax for this file type");
            return;
        };
        self.buf().push_undo(false);
        let (y1, y2) = match self.buf_ref().sel_range() {
            Some(((a, _), (b, _))) => (a, b),
            None => (self.buf_ref().cy, self.buf_ref().cy),
        };
        let all_commented = (y1..=y2).all(|y| self.buf_ref().lines[y].trim_start().starts_with(prefix));
        for y in y1..=y2 {
            let line = self.buf_ref().lines[y].clone();
            let indent_len = line.len() - line.trim_start().len();
            let (indent, rest) = line.split_at(indent_len);
            self.buf().lines[y] = if all_commented {
                let rest = rest.strip_prefix(prefix).unwrap_or(rest);
                format!("{indent}{}", rest.strip_prefix(' ').unwrap_or(rest))
            } else {
                format!("{indent}{prefix} {rest}")
            };
        }
        self.buf().dirty = true;
    }
    fn do_action(&mut self, action: &str) {
        match action {
            "save" => self.save_current(),
            "save_as" => {
                let cur = self.buf_ref().path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                self.start_prompt(PromptKind::SaveAs, cur);
            }
            "open" => {
                let dir = self.buf_ref().path.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf()))
                    .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
                self.chooser = Some(Chooser::new(dir));
                self.mode = Mode::Chooser;
            }
            "quit" => {
                if self.buffers.iter().any(|b| b.dirty) {
                    self.pending_quit = true;
                    self.mode = Mode::ConfirmQuit;
                } else {
                    self.quit = true;
                }
            }
            "run" => self.run_current(),
            "update" => self.update(),
            "find" => self.start_prompt(PromptKind::Find, self.find_query.clone()),
            "replace" => self.start_prompt(PromptKind::ReplaceFind, self.find_query.clone()),
            "goto" => self.start_prompt(PromptKind::Goto, String::new()),
            "new" => {
                self.buffers.push(Buffer::new(None));
                self.active = self.buffers.len() - 1;
                self.set_status("New tab");
            }
            "close_tab" => {
                if self.buf_ref().dirty {
                    self.pending_quit = false;
                    self.mode = Mode::ConfirmQuit;
                } else {
                    self.close_active();
                }
            }
            "next_tab" => { self.active = (self.active + 1) % self.buffers.len(); }
            "prev_tab" => { self.active = (self.active + self.buffers.len() - 1) % self.buffers.len(); }
            "settings" => { self.mode = Mode::Settings; }
            "help" => { self.mode = Mode::Help; }
            "cut" => self.copy_selection(true),
            "copy" => self.copy_selection(false),
            "paste" => self.paste(),
            "select_all" => {
                let b = self.buf();
                b.anchor = Some((0, 0));
                b.cy = b.lines.len() - 1;
                b.cx = b.lines[b.cy].chars().count();
            }
            "undo" => {
                if let Some(s) = self.buf().undo.pop() {
                    let cur = self.buf().snapshot();
                    self.buf().redo.push(cur);
                    self.buf().restore(s);
                    self.set_status("Undo");
                }
            }
            "redo" => {
                if let Some(s) = self.buf().redo.pop() {
                    let cur = self.buf().snapshot();
                    self.buf().undo.push(cur);
                    self.buf().restore(s);
                    self.set_status("Redo");
                }
            }
            "comment" => self.toggle_comment(),
            "duplicate" => {
                self.buf().push_undo(false);
                let y = self.buf_ref().cy;
                let line = self.buf_ref().lines[y].clone();
                self.buf().lines.insert(y + 1, line);
                self.buf().cy = y + 1;
                self.buf().dirty = true;
            }
            "ai_complete" => self.ai_complete_request(),
            "ai_chat" => {
                if !self.cfg.ai_enabled {
                    self.set_status("AI is off - enable it in Settings (F2)");
                } else {
                    self.start_prompt(PromptKind::AiChat, String::new());
                }
            }
            "delete_line" => {
                self.buf().push_undo(false);
                let y = self.buf_ref().cy;
                if self.buf_ref().lines.len() > 1 { self.buf().lines.remove(y); }
                else { self.buf().lines[0] = String::new(); }
                self.buf().dirty = true;
                self.buf().clamp();
            }
            _ => {}
        }
    }
    fn ai_ask(&mut self, question: String) {
        if !ai_ready(&self.cfg) {
            self.set_status(format!("No {} key/model - Settings (F2)",
                ai_provider_label(&self.cfg)));
            return;
        }
        let (text, lang, key, cursor_line) = {
            let b = self.buf_ref();
            (b.lines.join("\n"), lang_for_path(b.path.as_deref()).name,
             b.path.as_ref().map(|p| p.display().to_string())
                .unwrap_or_else(|| "untitled".into()), b.cy)
        };
        let cap = ai_input_token_cap(&self.cfg, false);
        let code = ai_file_context(&mut self.ai_index_cache, &key, &text,
            lang, &question, Some(cursor_line), cap);
        let cfg = self.cfg.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.ai_chat_rx = Some(rx);
        self.output = vec![format!("Asking {}...", ai_provider_label(&self.cfg))];
        self.show_output = true;
        self.output_scroll = 0;
        std::thread::spawn(move || {
            let prompt = format!(
                "{question}\n\nCurrent {lang} file context:\n{code}");
            let r = ai_chat(&cfg, false,
                "You are the AI inside Legend Type CLI, a terminal editor. Be concise and practical. Use code blocks for code.",
                &[("user".into(), prompt)], 2048);
            let _ = tx.send(r);
        });
    }
    fn ai_complete_request(&mut self) {
        if !self.cfg.ai_enabled {
            self.set_status("AI is off - enable it in Settings (F2)");
            return;
        }
        if self.ai_suggest_rx.is_some() { return; }
        if !ai_ready(&self.cfg) {
            self.set_status(format!("No {} key/model - Settings (F2)",
                ai_provider_label(&self.cfg)));
            return;
        }
        let b = self.buf_ref();
        let text = b.lines.join("\n");
        let chars: Vec<char> = text.chars().collect();
        // cursor char index in joined text
        let mut idx = 0usize;
        for (i, line) in b.lines.iter().enumerate() {
            if i == b.cy { idx += b.cx; break; }
            idx += line.chars().count() + 1;
        }
        let idx = idx.min(chars.len());
        let context = cursor_context(&text, idx,
            ai_input_token_cap(&self.cfg, true));
        let prefix = context.split("<CURSOR>").next().unwrap_or("");
        if prefix.trim().is_empty() { return; }
        let lang = lang_for_path(b.path.as_deref()).name.to_string();
        let cfg = self.cfg.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.ai_suggest_rx = Some(rx);
        self.set_status(format!("{} completing...", ai_provider_label(&self.cfg)));
        std::thread::spawn(move || {
            let prompt = format!(
                "Complete the {lang} code at <CURSOR>. Output ONLY the code that goes at the cursor, no explanation, no markdown fences. Keep it short (a few lines max).\n\n{context}");
            let r = ai_chat(&cfg, true,
                "You are a code autocomplete engine. Output only code.",
                &[("user".into(), prompt)], 256)
                .map(|s| s.trim_start_matches("```").trim_end_matches("```").trim_end().to_string());
            let _ = tx.send(r);
        });
    }
    /// Poll AI threads + debounced autocomplete. Called every loop tick.
    fn tick_ai(&mut self) {
        if let Some(rx) = &self.ai_chat_rx {
            if let Ok(r) = rx.try_recv() {
                self.ai_chat_rx = None;
                self.output = match r {
                    Ok(text) => text.lines().map(|l| l.to_string()).collect(),
                    Err(e) => vec![e],
                };
                self.show_output = true;
                self.output_scroll = 0;
                self.set_status("AI reply in output pane (Esc closes)");
            }
        }
        if let Some(rx) = &self.ai_suggest_rx {
            if let Ok(r) = rx.try_recv() {
                self.ai_suggest_rx = None;
                match r {
                    Ok(text) if !text.trim().is_empty() => {
                        self.output = std::iter::once(
                            "AI suggestion (Tab inserts, Esc dismisses):".to_string())
                            .chain(text.lines().map(|l| l.to_string())).collect();
                        self.show_output = true;
                        self.output_scroll = 0;
                        self.ai_suggestion = Some(text);
                        self.set_status("AI suggestion ready - Tab inserts");
                    }
                    Ok(_) => self.set_status("AI returned no suggestion"),
                    Err(e) => self.set_status(e),
                }
            }
        }
        if self.cfg.ai_enabled && self.cfg.ai_autocomplete
            && self.mode == Mode::Edit && !self.vim_normal
            && self.ai_suggest_rx.is_none() && self.ai_suggestion.is_none() {
            if let Some(since) = self.ai_last_edit {
                if since.elapsed() > std::time::Duration::from_millis(900) {
                    self.ai_last_edit = None;
                    self.ai_complete_request();
                }
            }
        }
    }
    fn close_active(&mut self) {
        if self.buffers.len() == 1 {
            self.buffers[0] = Buffer::new(None);
        } else {
            self.buffers.remove(self.active);
            if self.active >= self.buffers.len() { self.active = self.buffers.len() - 1; }
        }
        self.mode = Mode::Edit;
        self.set_status("Tab closed");
    }
}

// ---------- settings ----------
enum SettingItem {
    Theme, Color(&'static str, &'static str), // label, field key
    TabWidth, OutputHeight, CursorStyle, AiProvider,
    Text(&'static str, &'static str, bool), // label, field key, secret
    Toggle(&'static str, &'static str), // label, field key
    Binding(&'static str, &'static str), // action, label
    ResetBindings,
}
fn setting_items() -> Vec<SettingItem> {
    let mut v = vec![
        SettingItem::Theme,
        SettingItem::Color("Text colour", "fg"),
        SettingItem::Color("Background colour", "bg"),
        SettingItem::Color("Accent colour", "accent"),
        SettingItem::Color("Keyword colour", "keyword"),
        SettingItem::Color("String colour", "string"),
        SettingItem::Color("Comment colour", "comment"),
        SettingItem::Color("Number colour", "number"),
        SettingItem::Color("Line number colour", "line_no"),
        SettingItem::Color("Selection colour", "selection"),
        SettingItem::Color("Status bar colour", "status_bg"),
        SettingItem::TabWidth,
        SettingItem::OutputHeight,
        SettingItem::CursorStyle,
        SettingItem::Toggle("Word wrap", "wrap"),
        SettingItem::Toggle("Line numbers", "line_numbers"),
        SettingItem::Toggle("Indent with spaces", "indent_spaces"),
        SettingItem::Toggle("Auto-indent", "auto_indent"),
        SettingItem::Toggle("Auto-close brackets", "auto_close"),
        SettingItem::Toggle("Highlight current line", "current_line"),
        SettingItem::Toggle("Show shortcut footer", "show_footer"),
        SettingItem::Toggle("Vim keys (Esc = normal mode)", "vim_keys"),
        SettingItem::Toggle("Mouse support", "mouse"),
        SettingItem::Toggle("AI enabled (optional)", "ai_enabled"),
        SettingItem::Toggle("AI autocomplete as I type", "ai_autocomplete"),
        SettingItem::AiProvider,
        SettingItem::Text("Groq API key (blank = auto)", "groq_key", true),
        SettingItem::Text("Groq chat model", "groq_model", false),
        SettingItem::Text("Groq autocomplete model", "groq_complete_model", false),
        SettingItem::Text("Gemini API key (blank = auto)", "gemini_key", true),
        SettingItem::Text("Gemini chat model", "gemini_model", false),
        SettingItem::Text("Gemini autocomplete model", "gemini_complete_model", false),
        SettingItem::Text("Ollama URL (local)", "ollama_url", false),
        SettingItem::Text("Ollama chat model", "ollama_model", false),
        SettingItem::Text("Ollama autocomplete model", "ollama_complete_model", false),
        SettingItem::Text("Custom base URL (OpenAI-compatible)", "custom_base_url", false),
        SettingItem::Text("Custom API key", "custom_key", true),
        SettingItem::Text("Custom chat model", "custom_model", false),
        SettingItem::Text("Custom autocomplete model", "custom_complete_model", false),
        SettingItem::Text("Hugging Face token (blank = auto)", "hf_token", true),
        SettingItem::Text("HF chat model", "hf_model", false),
        SettingItem::Text("HF autocomplete model", "hf_complete_model", false),
    ];
    for (a, label, _) in ACTIONS {
        v.push(SettingItem::Binding(a, label));
    }
    v.push(SettingItem::ResetBindings);
    v
}
impl Editor {
    fn color_field(&mut self, key: &str) -> &mut String {
        match key {
            "fg" => &mut self.cfg.fg, "bg" => &mut self.cfg.bg,
            "accent" => &mut self.cfg.accent, "keyword" => &mut self.cfg.keyword,
            "string" => &mut self.cfg.string, "comment" => &mut self.cfg.comment,
            "number" => &mut self.cfg.number, "line_no" => &mut self.cfg.line_no,
            "selection" => &mut self.cfg.selection, _ => &mut self.cfg.status_bg,
        }
    }
    fn toggle_field(&mut self, key: &str) -> &mut bool {
        match key {
            "wrap" => &mut self.cfg.wrap,
            "line_numbers" => &mut self.cfg.line_numbers,
            "indent_spaces" => &mut self.cfg.indent_spaces,
            "auto_indent" => &mut self.cfg.auto_indent,
            "auto_close" => &mut self.cfg.auto_close,
            "current_line" => &mut self.cfg.current_line,
            "show_footer" => &mut self.cfg.show_footer,
            "vim_keys" => &mut self.cfg.vim_keys,
            "ai_enabled" => &mut self.cfg.ai_enabled,
            "ai_autocomplete" => &mut self.cfg.ai_autocomplete,
            _ => &mut self.cfg.mouse,
        }
    }
    fn text_field(&mut self, key: &str) -> &mut String {
        match key {
            "groq_key" => &mut self.cfg.groq_key,
            "groq_model" => &mut self.cfg.groq_model,
            "groq_complete_model" => &mut self.cfg.groq_complete_model,
            "gemini_key" => &mut self.cfg.gemini_key,
            "gemini_model" => &mut self.cfg.gemini_model,
            "gemini_complete_model" => &mut self.cfg.gemini_complete_model,
            "ollama_url" => &mut self.cfg.ollama_url,
            "ollama_model" => &mut self.cfg.ollama_model,
            "ollama_complete_model" => &mut self.cfg.ollama_complete_model,
            "custom_base_url" => &mut self.cfg.custom_base_url,
            "custom_key" => &mut self.cfg.custom_key,
            "custom_model" => &mut self.cfg.custom_model,
            "custom_complete_model" => &mut self.cfg.custom_complete_model,
            "hf_token" => &mut self.cfg.hf_token,
            "hf_model" => &mut self.cfg.hf_model,
            _ => &mut self.cfg.hf_complete_model,
        }
    }
    fn text_field_ref(&self, key: &str) -> &str {
        match key {
            "groq_key" => &self.cfg.groq_key,
            "groq_model" => &self.cfg.groq_model,
            "groq_complete_model" => &self.cfg.groq_complete_model,
            "gemini_key" => &self.cfg.gemini_key,
            "gemini_model" => &self.cfg.gemini_model,
            "gemini_complete_model" => &self.cfg.gemini_complete_model,
            "ollama_url" => &self.cfg.ollama_url,
            "ollama_model" => &self.cfg.ollama_model,
            "ollama_complete_model" => &self.cfg.ollama_complete_model,
            "custom_base_url" => &self.cfg.custom_base_url,
            "custom_key" => &self.cfg.custom_key,
            "custom_model" => &self.cfg.custom_model,
            "custom_complete_model" => &self.cfg.custom_complete_model,
            "hf_token" => &self.cfg.hf_token,
            "hf_model" => &self.cfg.hf_model,
            _ => &self.cfg.hf_complete_model,
        }
    }
    fn setting_label_value(&self, item: &SettingItem) -> (String, String) {
        match item {
            SettingItem::Theme => ("Theme".into(), self.cfg.theme.clone()),
            SettingItem::Color(label, key) => {
                let v = match *key {
                    "fg" => &self.cfg.fg, "bg" => &self.cfg.bg, "accent" => &self.cfg.accent,
                    "keyword" => &self.cfg.keyword, "string" => &self.cfg.string,
                    "comment" => &self.cfg.comment, "number" => &self.cfg.number,
                    "line_no" => &self.cfg.line_no, "selection" => &self.cfg.selection,
                    _ => &self.cfg.status_bg,
                };
                (label.to_string(), v.clone())
            }
            SettingItem::TabWidth => ("Tab width".into(), self.cfg.tab_width.to_string()),
            SettingItem::OutputHeight => ("Output pane height".into(), self.cfg.output_height.to_string()),
            SettingItem::CursorStyle => ("Cursor style".into(), self.cfg.cursor_style.clone()),
            SettingItem::Toggle(label, key) => {
                let v = match *key {
                    "wrap" => self.cfg.wrap, "line_numbers" => self.cfg.line_numbers,
                    "indent_spaces" => self.cfg.indent_spaces, "auto_indent" => self.cfg.auto_indent,
                    "auto_close" => self.cfg.auto_close, "current_line" => self.cfg.current_line,
                    "show_footer" => self.cfg.show_footer, "vim_keys" => self.cfg.vim_keys,
                    "ai_enabled" => self.cfg.ai_enabled,
                    "ai_autocomplete" => self.cfg.ai_autocomplete,
                    _ => self.cfg.mouse,
                };
                (label.to_string(), if v { "on".into() } else { "off".into() })
            }
            SettingItem::AiProvider => {
                ("AI provider".into(), ai_provider_label(&self.cfg).to_string())
            }
            SettingItem::Text(label, key, secret) => {
                let v = self.text_field_ref(key);
                (label.to_string(), if *secret {
                    if v.is_empty() { "(blank = auto)".into() } else { "(set)".into() }
                } else { v.to_string() })
            }
            SettingItem::Binding(action, label) => {
                (format!("Key: {label}"), self.cfg.binding(action))
            }
            SettingItem::ResetBindings => ("Reset all keybindings".into(), "Enter".into()),
        }
    }
    fn adjust_setting(&mut self, item: &SettingItem, dir: i32) {
        match item {
            SettingItem::Theme => {
                let i = THEMES.iter().position(|t| *t == self.cfg.theme).unwrap_or(0) as i32;
                let n = THEMES.len() as i32;
                let name = THEMES[((((i + dir) % n) + n) % n) as usize];
                self.cfg.apply_theme(name);
            }
            SettingItem::Color(_, key) => {
                let cur = self.color_field(key).clone();
                *self.color_field(key) = cycle_palette(&cur, dir);
                self.cfg.theme = "Custom".into();
            }
            SettingItem::TabWidth => {
                self.cfg.tab_width = (self.cfg.tab_width as i32 + dir).clamp(1, 16) as usize;
            }
            SettingItem::OutputHeight => {
                self.cfg.output_height = (self.cfg.output_height as i32 + dir).clamp(3, 30) as usize;
            }
            SettingItem::CursorStyle => {
                let styles = ["block", "bar", "underline"];
                let i = styles.iter().position(|s| *s == self.cfg.cursor_style).unwrap_or(0) as i32;
                self.cfg.cursor_style = styles[((((i + dir) % 3) + 3) % 3) as usize].to_string();
                apply_cursor_style(&self.cfg.cursor_style);
            }
            SettingItem::AiProvider => {
                let i = AI_PROVIDERS.iter()
                    .position(|(id, _)| *id == self.cfg.ai_provider).unwrap_or(0) as i32;
                let n = AI_PROVIDERS.len() as i32;
                self.cfg.ai_provider =
                    AI_PROVIDERS[((((i + dir) % n) + n) % n) as usize].0.to_string();
            }
            SettingItem::Text(_, key, secret) => {
                // Enter/Left/Right all open the editor prompt; secrets start
                // blank so the stored value is never shown.
                let initial = if *secret { String::new() }
                    else { self.text_field_ref(key).to_string() };
                self.start_prompt(PromptKind::Setting(key), initial);
                return; // prompt handler saves
            }
            SettingItem::Toggle(_, key) => {
                let v = *self.toggle_field(key);
                *self.toggle_field(key) = !v;
                if *key == "vim_keys" && !self.cfg.vim_keys { self.vim_normal = false; }
            }
            _ => {}
        }
        self.cfg.save();
    }
}
fn apply_cursor_style(style: &str) {
    let code = match style { "bar" => 6, "underline" => 4, _ => 2 };
    let mut out = io::stdout();
    let _ = write!(out, "\x1b[{code} q");
    let _ = out.flush();
}

// ---------- key handling ----------
impl Editor {
    fn handle_key(&mut self, ev: KeyEvent) {
        if ev.kind == KeyEventKind::Release { return; }
        match self.mode {
            Mode::Settings => self.key_settings(ev),
            Mode::Help => {
                if matches!(ev.code, KeyCode::Esc | KeyCode::Enter) || ev.code == KeyCode::Char('q') {
                    self.mode = Mode::Edit;
                }
            }
            Mode::Chooser => self.key_chooser(ev),
            Mode::Prompt => self.key_prompt(ev),
            Mode::ConfirmQuit => match ev.code {
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    // save all dirty, then quit/close if clean
                    let mut all_saved = true;
                    for i in 0..self.buffers.len() {
                        if self.buffers[i].dirty {
                            if self.buffers[i].path.is_some() {
                                if self.buffers[i].save().is_err() { all_saved = false; }
                            } else {
                                all_saved = false;
                                self.active = i;
                            }
                        }
                    }
                    if all_saved {
                        if self.pending_quit { self.quit = true; } else { self.close_active(); }
                    } else {
                        self.mode = Mode::Edit;
                        self.set_status("Untitled tab needs a name first (Ctrl+S)");
                        self.save_current();
                    }
                }
                KeyCode::Char('d') | KeyCode::Char('D') => {
                    if self.pending_quit { self.quit = true; } else { self.close_active(); }
                }
                KeyCode::Esc => { self.mode = Mode::Edit; self.pending_quit = false; }
                _ => {}
            },
            Mode::Edit => self.key_edit(ev),
        }
    }
    fn key_settings(&mut self, ev: KeyEvent) {
        let items = setting_items();
        if let Some(action) = self.capturing.clone() {
            if ev.code == KeyCode::Esc {
                self.capturing = None;
                self.set_status("Rebind cancelled");
                return;
            }
            if let Some(spec) = key_spec(&ev) {
                if valid_spec(&spec) {
                    // clear clash
                    for (a, b) in self.cfg.bindings.iter_mut() {
                        if *b == spec && *a != action { *b = String::new(); }
                    }
                    self.cfg.bindings.insert(action.clone(), spec.clone());
                    self.cfg.save();
                    self.set_status(format!("{action} = {spec}"));
                }
            }
            self.capturing = None;
            return;
        }
        match ev.code {
            KeyCode::Esc | KeyCode::Char('q') if !ev.modifiers.contains(KeyModifiers::CONTROL) => {
                self.mode = Mode::Edit;
                self.cfg.save();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings_sel = self.settings_sel.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.settings_sel + 1 < items.len() { self.settings_sel += 1; }
            }
            KeyCode::PageUp => self.settings_sel = self.settings_sel.saturating_sub(10),
            KeyCode::PageDown => self.settings_sel = (self.settings_sel + 10).min(items.len() - 1),
            KeyCode::Left | KeyCode::Char('h') => {
                let item = &items[self.settings_sel];
                self.adjust_setting(item, -1);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                let item = &items[self.settings_sel];
                self.adjust_setting(item, 1);
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                match &items[self.settings_sel] {
                    SettingItem::Binding(action, _) => {
                        self.capturing = Some(action.to_string());
                        self.set_status(format!("Press new keys for {action} (Esc cancels)"));
                    }
                    SettingItem::ResetBindings => {
                        self.cfg.bindings = default_bindings();
                        self.cfg.save();
                        self.set_status("Keybindings reset");
                    }
                    item => self.adjust_setting(item, 1),
                }
            }
            _ => {
                // allow the settings binding itself to close
                if let Some(spec) = key_spec(&ev) {
                    if spec == self.cfg.binding("settings") {
                        self.mode = Mode::Edit;
                        self.cfg.save();
                    }
                }
            }
        }
    }
    fn key_chooser(&mut self, ev: KeyEvent) {
        let Some(ch) = self.chooser.as_mut() else { self.mode = Mode::Edit; return };
        match ev.code {
            KeyCode::Esc => { self.mode = Mode::Edit; self.chooser = None; }
            KeyCode::Up => ch.sel = ch.sel.saturating_sub(1),
            KeyCode::Down => { if ch.sel + 1 < ch.entries.len() { ch.sel += 1; } }
            KeyCode::PageUp => ch.sel = ch.sel.saturating_sub(10),
            KeyCode::PageDown => ch.sel = (ch.sel + 10).min(ch.entries.len().saturating_sub(1)),
            KeyCode::Backspace => {
                if !ch.filter.is_empty() { ch.filter.pop(); ch.refresh(); }
                else if let Some(parent) = ch.dir.parent().map(|p| p.to_path_buf()) {
                    ch.dir = parent; ch.sel = 0; ch.refresh();
                }
            }
            KeyCode::Char('.') if ev.modifiers.contains(KeyModifiers::CONTROL) => {
                ch.show_hidden = !ch.show_hidden;
                ch.refresh();
            }
            KeyCode::Char('~') => {
                ch.dir = expand_home("~"); ch.filter.clear(); ch.sel = 0; ch.refresh();
            }
            KeyCode::Enter => {
                if let Some(p) = ch.entries.get(ch.sel).cloned() {
                    if p.is_dir() {
                        ch.dir = p; ch.filter.clear(); ch.sel = 0; ch.refresh();
                    } else {
                        self.chooser = None;
                        self.open_path(p);
                    }
                } else if !ch.filter.is_empty() {
                    // create/open typed name in this dir
                    let p = ch.dir.join(ch.filter.clone());
                    self.chooser = None;
                    self.open_path(p);
                }
            }
            KeyCode::Char(c) if !ev.modifiers.contains(KeyModifiers::CONTROL) => {
                ch.filter.push(c);
                ch.sel = 0;
                ch.refresh();
            }
            _ => {}
        }
    }
    fn key_prompt(&mut self, ev: KeyEvent) {
        match ev.code {
            KeyCode::Esc => {
                self.mode = if matches!(self.prompt_kind, PromptKind::Setting(_)) {
                    Mode::Settings
                } else { Mode::Edit };
                self.pending_run = false;
                self.set_status("Cancelled");
            }
            KeyCode::Enter => {
                let input = self.prompt.clone();
                self.mode = Mode::Edit;
                match self.prompt_kind {
                    PromptKind::SaveAs => {
                        if input.trim().is_empty() {
                            self.set_status("No file name given");
                            self.pending_run = false;
                            return;
                        }
                        self.buf().path = Some(expand_home(input.trim()));
                        self.save_current();
                    }
                    PromptKind::Find => self.find_next(&input),
                    PromptKind::ReplaceFind => {
                        self.replace_find = input.clone();
                        self.find_query = input;
                        self.start_prompt(PromptKind::ReplaceWith, String::new());
                    }
                    PromptKind::ReplaceWith => {
                        let find = self.replace_find.clone();
                        self.replace_all(&find, &input);
                    }
                    PromptKind::Goto => {
                        if let Ok(n) = input.trim().parse::<usize>() {
                            let b = self.buf();
                            b.cy = n.saturating_sub(1).min(b.lines.len() - 1);
                            b.cx = 0;
                            b.anchor = None;
                        }
                    }
                    PromptKind::AiChat => {
                        if !input.trim().is_empty() { self.ai_ask(input.trim().to_string()); }
                    }
                    PromptKind::Setting(key) => {
                        // blank secret = keep existing; "clear" wipes it
                        let secret = matches!(key,
                            "groq_key" | "gemini_key" | "custom_key" | "hf_token");
                        if secret && input.trim().is_empty() {
                            self.set_status("Kept existing key (type clear to wipe)");
                        } else if secret && input.trim() == "clear" {
                            *self.text_field(key) = String::new();
                            self.set_status("Key cleared");
                        } else {
                            *self.text_field(key) = input.trim().to_string();
                            self.set_status("Setting saved");
                        }
                        self.cfg.save();
                        self.mode = Mode::Settings;
                    }
                }
            }
            KeyCode::Backspace => {
                if self.prompt_cursor > 0 {
                    let mut chars: Vec<char> = self.prompt.chars().collect();
                    chars.remove(self.prompt_cursor - 1);
                    self.prompt = chars.into_iter().collect();
                    self.prompt_cursor -= 1;
                }
            }
            KeyCode::Delete => {
                let mut chars: Vec<char> = self.prompt.chars().collect();
                if self.prompt_cursor < chars.len() {
                    chars.remove(self.prompt_cursor);
                    self.prompt = chars.into_iter().collect();
                }
            }
            KeyCode::Left => self.prompt_cursor = self.prompt_cursor.saturating_sub(1),
            KeyCode::Right => {
                if self.prompt_cursor < self.prompt.chars().count() { self.prompt_cursor += 1; }
            }
            KeyCode::Home => self.prompt_cursor = 0,
            KeyCode::End => self.prompt_cursor = self.prompt.chars().count(),
            KeyCode::Char(c) if !ev.modifiers.contains(KeyModifiers::CONTROL) => {
                let mut chars: Vec<char> = self.prompt.chars().collect();
                chars.insert(self.prompt_cursor, c);
                self.prompt = chars.into_iter().collect();
                self.prompt_cursor += 1;
            }
            _ => {}
        }
    }
}

impl Editor {
    fn move_cursor(&mut self, dy: i32, dx: i32, select: bool) {
        let b = self.buf();
        if select && b.anchor.is_none() { b.anchor = Some((b.cy, b.cx)); }
        if !select { b.anchor = None; }
        if dy != 0 {
            b.cy = (b.cy as i32 + dy).clamp(0, b.lines.len() as i32 - 1) as usize;
            b.cx = b.cx.min(b.lines[b.cy].chars().count());
        }
        if dx != 0 {
            let len = b.lines[b.cy].chars().count() as i32;
            let nx = b.cx as i32 + dx;
            if nx < 0 {
                if b.cy > 0 {
                    b.cy -= 1;
                    b.cx = b.lines[b.cy].chars().count();
                } else { b.cx = 0; }
            } else if nx > len {
                if b.cy + 1 < b.lines.len() {
                    b.cy += 1;
                    b.cx = 0;
                } else { b.cx = len as usize; }
            } else {
                b.cx = nx as usize;
            }
        }
    }
    fn key_edit(&mut self, ev: KeyEvent) {
        // bound actions first
        if let Some(spec) = key_spec(&ev) {
            if spec == "ctrl+," && self.cfg.binding("settings") != "ctrl+," {
                self.do_action("settings");
                return;
            }
            // F5 always runs too (IDLE habit), unless rebound to something else
            if spec == "f5" && self.cfg.binding("run") != "f5"
                && !self.cfg.bindings.values().any(|b| b == "f5")
            {
                self.run_current();
                return;
            }
            for (action, _, _) in ACTIONS {
                if self.cfg.binding(action) == spec && !spec.is_empty() {
                    // plain-letter bindings must not eat typing in insert mode:
                    // only honour them in vim normal mode
                    let plain = !spec.contains('+') && spec.len() == 1;
                    if plain && !(self.cfg.vim_keys && self.vim_normal) {
                        break;
                    }
                    self.do_action(action);
                    return;
                }
            }
        }
        if self.cfg.vim_keys && self.vim_normal {
            self.key_vim_normal(ev);
            return;
        }
        let shift = ev.modifiers.contains(KeyModifiers::SHIFT);
        match ev.code {
            KeyCode::Esc => {
                if self.ai_suggestion.is_some() {
                    self.ai_suggestion = None;
                    self.show_output = false;
                    self.set_status("AI suggestion dismissed");
                } else if self.cfg.vim_keys {
                    self.vim_normal = true;
                    self.set_status("-- NORMAL -- (i to insert)");
                } else if self.buf_ref().anchor.is_some() {
                    self.buf().anchor = None;
                } else if self.show_output {
                    self.show_output = false;
                } else {
                    self.find_query.clear();
                }
            }
            KeyCode::Left => {
                if ev.modifiers.contains(KeyModifiers::CONTROL) {
                    self.word_move(-1, shift);
                } else { self.move_cursor(0, -1, shift); }
            }
            KeyCode::Right => {
                if ev.modifiers.contains(KeyModifiers::CONTROL) {
                    self.word_move(1, shift);
                } else { self.move_cursor(0, 1, shift); }
            }
            KeyCode::Up => {
                if ev.modifiers.contains(KeyModifiers::ALT) {
                    self.output_scroll = self.output_scroll.saturating_sub(1);
                } else { self.move_cursor(-1, 0, shift); }
            }
            KeyCode::Down => {
                if ev.modifiers.contains(KeyModifiers::ALT) {
                    self.output_scroll += 1;
                } else { self.move_cursor(1, 0, shift); }
            }
            KeyCode::PageUp => self.move_cursor(-20, 0, shift),
            KeyCode::PageDown => self.move_cursor(20, 0, shift),
            KeyCode::Home => {
                let b = self.buf();
                if shift && b.anchor.is_none() { b.anchor = Some((b.cy, b.cx)); }
                if !shift { b.anchor = None; }
                // smart home: first non-space, then column 0
                let line = b.lines[b.cy].clone();
                let first = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                b.cx = if b.cx == first { 0 } else { first };
            }
            KeyCode::End => {
                let b = self.buf();
                if shift && b.anchor.is_none() { b.anchor = Some((b.cy, b.cx)); }
                if !shift { b.anchor = None; }
                b.cx = b.lines[b.cy].chars().count();
            }
            KeyCode::Enter => {
                if self.buf_ref().sel_range().is_some() { self.buf().delete_selection(); }
                self.buf().push_undo(false);
                let indent: String = if self.cfg.auto_indent {
                    let line = self.buf_ref().lines[self.buf_ref().cy].clone();
                    let mut ind: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
                    let trimmed = line.trim_end();
                    if trimmed.ends_with(':') || trimmed.ends_with('{') || trimmed.ends_with('(') || trimmed.ends_with('[') {
                        ind.push_str(&self.indent_unit());
                    }
                    ind
                } else { String::new() };
                self.buf().newline_raw();
                if !indent.is_empty() {
                    let cy = self.buf_ref().cy;
                    let rest = self.buf_ref().lines[cy].clone();
                    self.buf().lines[cy] = format!("{indent}{rest}");
                    self.buf().cx = indent.chars().count();
                }
                self.buf().dirty = true;
                self.ai_suggestion = None;
                self.ai_last_edit = Some(std::time::Instant::now());
            }
            KeyCode::Tab => {
                if let Some(sug) = self.ai_suggestion.take() {
                    self.buf().insert_text(&sug, false);
                    self.show_output = false;
                    self.set_status("AI completion inserted");
                } else if self.buf_ref().sel_range().is_some() {
                    self.indent_selection(!shift);
                } else if shift {
                    self.indent_selection(false);
                } else {
                    let unit = self.indent_unit();
                    self.buf().insert_text(&unit, false);
                }
            }
            KeyCode::Backspace => {
                if self.buf_ref().sel_range().is_some() {
                    self.buf().delete_selection();
                } else {
                    self.buf().push_undo(true);
                    let (cy, cx) = (self.buf_ref().cy, self.buf_ref().cx);
                    if cx > 0 {
                        let mut chars: Vec<char> = self.buf_ref().lines[cy].chars().collect();
                        // delete a whole indent unit of spaces at line start area
                        let mut n = 1;
                        if self.cfg.indent_spaces && chars[..cx].iter().all(|c| *c == ' ') && cx >= self.cfg.tab_width {
                            n = self.cfg.tab_width;
                        }
                        for _ in 0..n { chars.remove(cx - n); }
                        self.buf().lines[cy] = chars.into_iter().collect();
                        self.buf().cx = cx - n;
                    } else if cy > 0 {
                        let tail = self.buf_ref().lines[cy].clone();
                        let prev_len = self.buf_ref().lines[cy - 1].chars().count();
                        self.buf().lines[cy - 1].push_str(&tail);
                        self.buf().lines.remove(cy);
                        self.buf().cy = cy - 1;
                        self.buf().cx = prev_len;
                    }
                    self.buf().dirty = true;
                }
            }
            KeyCode::Delete => {
                if self.buf_ref().sel_range().is_some() {
                    self.buf().delete_selection();
                } else {
                    self.buf().push_undo(false);
                    let (cy, cx) = (self.buf_ref().cy, self.buf_ref().cx);
                    let len = self.buf_ref().lines[cy].chars().count();
                    if cx < len {
                        let mut chars: Vec<char> = self.buf_ref().lines[cy].chars().collect();
                        chars.remove(cx);
                        self.buf().lines[cy] = chars.into_iter().collect();
                    } else if cy + 1 < self.buf_ref().lines.len() {
                        let tail = self.buf_ref().lines[cy + 1].clone();
                        self.buf().lines[cy].push_str(&tail);
                        self.buf().lines.remove(cy + 1);
                    }
                    self.buf().dirty = true;
                }
            }
            KeyCode::Char(c) => {
                if ev.modifiers.contains(KeyModifiers::CONTROL) || ev.modifiers.contains(KeyModifiers::ALT) {
                    return; // unbound combo: ignore
                }
                let close = match c {
                    '(' => Some(')'), '[' => Some(']'), '{' => Some('}'),
                    '"' => Some('"'), '\'' => Some('\''), '`' => Some('`'),
                    _ => None,
                };
                // typing over an auto-closed char
                if matches!(c, ')' | ']' | '}' | '"' | '\'' | '`') {
                    let b = self.buf_ref();
                    let next = b.lines[b.cy].chars().nth(b.cx);
                    if next == Some(c) && b.sel_range().is_none() {
                        self.buf().cx += 1;
                        return;
                    }
                }
                self.buf().insert_text(&c.to_string(), true);
                self.ai_suggestion = None;
                self.ai_last_edit = Some(std::time::Instant::now());
                if self.cfg.auto_close {
                    if let Some(cl) = close {
                        let cx = self.buf_ref().cx;
                        self.buf().insert_text(&cl.to_string(), true);
                        self.buf().cx = cx;
                    }
                }
            }
            _ => {}
        }
    }
    fn indent_unit(&self) -> String {
        if self.cfg.indent_spaces { " ".repeat(self.cfg.tab_width) } else { "\t".into() }
    }
    fn indent_selection(&mut self, indent: bool) {
        self.buf().push_undo(false);
        let (y1, y2) = match self.buf_ref().sel_range() {
            Some(((a, _), (b, _))) => (a, b),
            None => (self.buf_ref().cy, self.buf_ref().cy),
        };
        let unit = self.indent_unit();
        for y in y1..=y2 {
            if indent {
                let line = self.buf_ref().lines[y].clone();
                self.buf().lines[y] = format!("{unit}{line}");
            } else {
                let line = self.buf_ref().lines[y].clone();
                self.buf().lines[y] = if let Some(rest) = line.strip_prefix('\t') {
                    rest.to_string()
                } else {
                    let n = line.chars().take_while(|c| *c == ' ').count().min(self.cfg.tab_width);
                    line.chars().skip(n).collect()
                };
            }
        }
        self.buf().dirty = true;
        self.buf().clamp();
    }
    fn word_move(&mut self, dir: i32, select: bool) {
        let b = self.buf();
        if select && b.anchor.is_none() { b.anchor = Some((b.cy, b.cx)); }
        if !select { b.anchor = None; }
        let chars: Vec<char> = b.lines[b.cy].chars().collect();
        if dir > 0 {
            let mut i = b.cx;
            while i < chars.len() && !chars[i].is_alphanumeric() && chars[i] != '_' { i += 1; }
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') { i += 1; }
            if i == b.cx && b.cy + 1 < b.lines.len() { b.cy += 1; b.cx = 0; } else { b.cx = i; }
        } else {
            let mut i = b.cx;
            if i == 0 && b.cy > 0 {
                b.cy -= 1;
                b.cx = b.lines[b.cy].chars().count();
                return;
            }
            while i > 0 && !chars[i - 1].is_alphanumeric() && chars[i - 1] != '_' { i -= 1; }
            while i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_') { i -= 1; }
            b.cx = i;
        }
    }
    fn key_vim_normal(&mut self, ev: KeyEvent) {
        let pending = self.vim_pending.take();
        match ev.code {
            KeyCode::Char('i') => { self.vim_normal = false; self.set_status("-- INSERT --"); }
            KeyCode::Char('a') => { self.move_cursor(0, 1, false); self.vim_normal = false; }
            KeyCode::Char('o') => {
                self.buf().cx = self.buf_ref().lines[self.buf_ref().cy].chars().count();
                self.key_edit(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                self.vim_normal = false;
            }
            KeyCode::Char('h') => self.move_cursor(0, -1, false),
            KeyCode::Char('l') => self.move_cursor(0, 1, false),
            KeyCode::Char('j') => self.move_cursor(1, 0, false),
            KeyCode::Char('k') => self.move_cursor(-1, 0, false),
            KeyCode::Char('w') => self.word_move(1, false),
            KeyCode::Char('b') => self.word_move(-1, false),
            KeyCode::Char('0') => self.buf().cx = 0,
            KeyCode::Char('$') => {
                let b = self.buf();
                b.cx = b.lines[b.cy].chars().count();
            }
            KeyCode::Char('G') => {
                let b = self.buf();
                b.cy = b.lines.len() - 1;
                b.cx = 0;
            }
            KeyCode::Char('g') => {
                if pending == Some('g') {
                    self.buf().cy = 0;
                    self.buf().cx = 0;
                } else {
                    self.vim_pending = Some('g');
                }
            }
            KeyCode::Char('x') => {
                self.buf().push_undo(false);
                let (cy, cx) = (self.buf_ref().cy, self.buf_ref().cx);
                let mut chars: Vec<char> = self.buf_ref().lines[cy].chars().collect();
                if cx < chars.len() {
                    chars.remove(cx);
                    self.buf().lines[cy] = chars.into_iter().collect();
                    self.buf().dirty = true;
                    self.buf().clamp();
                }
            }
            KeyCode::Char('d') => {
                if pending == Some('d') {
                    self.do_action("delete_line");
                } else {
                    self.vim_pending = Some('d');
                }
            }
            KeyCode::Char('u') => self.do_action("undo"),
            KeyCode::Char('p') => self.paste(),
            KeyCode::Left => self.move_cursor(0, -1, false),
            KeyCode::Right => self.move_cursor(0, 1, false),
            KeyCode::Up => self.move_cursor(-1, 0, false),
            KeyCode::Down => self.move_cursor(1, 0, false),
            _ => {}
        }
    }
    fn handle_mouse(&mut self, kind: MouseEventKind, col: u16, row: u16) {
        match kind {
            MouseEventKind::ScrollDown => self.move_cursor(3, 0, false),
            MouseEventKind::ScrollUp => self.move_cursor(-3, 0, false),
            MouseEventKind::Down(MouseButton::Left) => {
                if self.mode != Mode::Edit { return; }
                if row < self.view_top { return; }
                let idx = (row - self.view_top) as usize;
                if let Some(&(line, start, _end)) = self.view_rows.get(idx) {
                    let x = (col as usize).saturating_sub(self.view_left as usize + self.gutter);
                    let tab_w = self.cfg.tab_width;
                    let b = self.buf();
                    b.cy = line;
                    // map visual x (tabs expanded) back to char index
                    let chars: Vec<char> = b.lines[line].chars().collect();
                    let mut visual = 0usize;
                    let mut ci = start;
                    // account for horizontal scroll: start already includes it when not wrapping
                    while ci < chars.len() && visual < x {
                        visual += if chars[ci] == '\t' { tab_w } else { 1 };
                        ci += 1;
                    }
                    b.cx = ci.min(chars.len());
                    b.anchor = None;
                }
            }
            _ => {}
        }
    }
}

// ---------- rendering ----------
fn visual_len(s: &[char], tab: usize) -> usize {
    s.iter().map(|c| if *c == '\t' { tab } else { 1 }).sum()
}
impl Editor {
    fn kind_color(&self, k: Kind) -> Color {
        parse_color(match k {
            Kind::Text => &self.cfg.fg,
            Kind::Keyword => &self.cfg.keyword,
            Kind::Str => &self.cfg.string,
            Kind::Comment => &self.cfg.comment,
            Kind::Number => &self.cfg.number,
            Kind::Accent => &self.cfg.accent,
        })
    }
    fn draw(&mut self, out: &mut impl Write) -> io::Result<()> {
        let (w, h) = terminal::size()?;
        let (w, h) = (w as usize, h as usize);
        if w < 10 || h < 5 { return Ok(()); }
        let bg = parse_color(&self.cfg.bg);
        let fg = parse_color(&self.cfg.fg);
        queue!(out, Hide, SetBackgroundColor(bg), SetForegroundColor(fg), Clear(ClearType::All))?;

        // title bar with tabs
        let mut title = format!(" Legend Type CLI v{VERSION}  ");
        for (i, b) in self.buffers.iter().enumerate() {
            let mark = if b.dirty { "*" } else { "" };
            if i == self.active {
                title.push_str(&format!("[{}{}] ", b.title(), mark));
            } else {
                title.push_str(&format!(" {}{}  ", b.title(), mark));
            }
        }
        self.bar(out, 0, w, &title, parse_color(&self.cfg.accent), parse_color(&self.cfg.status_bg))?;

        let footer_h = if self.cfg.show_footer && self.mode == Mode::Edit { 1 } else { 0 };
        let output_h = if self.show_output { self.cfg.output_height.min(h / 2) } else { 0 };
        let status_y = h - 1 - footer_h;
        let editor_top = 1usize;
        let editor_h = status_y.saturating_sub(editor_top + output_h).max(1);

        match self.mode {
            Mode::Settings => self.draw_settings(out, w, editor_top, editor_h + output_h)?,
            Mode::Help => self.draw_help(out, w, editor_top, editor_h + output_h)?,
            Mode::Chooser => self.draw_chooser(out, w, editor_top, editor_h + output_h)?,
            _ => self.draw_buffer(out, w, editor_top, editor_h)?,
        }

        if self.show_output && self.mode == Mode::Edit {
            let oy = editor_top + editor_h;
            self.bar(out, oy, w, " -- output (Esc closes, Alt+Up/Down scrolls) ", parse_color(&self.cfg.accent), parse_color(&self.cfg.status_bg))?;
            let max_scroll = self.output.len().saturating_sub(output_h.saturating_sub(1));
            if self.output_scroll > max_scroll { self.output_scroll = max_scroll; }
            for i in 0..output_h.saturating_sub(1) {
                let y = oy + 1 + i;
                if y >= status_y { break; }
                if let Some(line) = self.output.get(self.output_scroll + i) {
                    self.text_at(out, 1, y, &truncate(line, w.saturating_sub(2)), fg, bg)?;
                }
            }
        }

        // status bar
        let b = self.buf_ref();
        let lang = lang_for_path(b.path.as_deref());
        let path = b.path.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|| "untitled".into());
        let mode_tag = if self.cfg.vim_keys {
            if self.vim_normal { " NORMAL " } else { " INSERT " }
        } else { "" };
        let status = format!(
            "{mode_tag} {}  Ln {}, Col {}  {}  {}",
            path, b.cy + 1, b.cx + 1, lang.name,
            if self.status.is_empty() { String::new() } else { format!("| {}", self.status) }
        );
        self.bar(out, status_y, w, &status, fg, parse_color(&self.cfg.status_bg))?;

        if footer_h == 1 {
            let footer = format!(
                " {} save  {} open  {} run  {} quit  {} settings  {} help  {} update",
                self.cfg.binding("save"), self.cfg.binding("open"), self.cfg.binding("run"),
                self.cfg.binding("quit"), self.cfg.binding("settings"), self.cfg.binding("help"),
                self.cfg.binding("update")
            );
            self.bar(out, h - 1, w, &footer, parse_color(&self.cfg.line_no), bg)?;
        }

        // prompt / confirm overlay on status line
        let mut cursor_pos: Option<(u16, u16)> = None;
        if self.mode == Mode::Prompt {
            let label: String = match self.prompt_kind {
                PromptKind::SaveAs => "Save as: ".into(),
                PromptKind::Find => "Find: ".into(),
                PromptKind::ReplaceFind => "Replace: ".into(),
                PromptKind::ReplaceWith => "With: ".into(),
                PromptKind::Goto => "Go to line: ".into(),
                PromptKind::AiChat => "Ask AI: ".into(),
                PromptKind::Setting(key) => format!("{key}: "),
            };
            let text = format!(" {label}{}", self.prompt);
            self.bar(out, status_y, w, &text, parse_color(&self.cfg.accent), parse_color(&self.cfg.status_bg))?;
            cursor_pos = Some(((1 + label.chars().count() + self.prompt_cursor) as u16, status_y as u16));
        } else if self.mode == Mode::ConfirmQuit {
            let names: Vec<String> = self.buffers.iter().filter(|b| b.dirty).map(|b| b.title()).collect();
            let text = format!(" Unsaved changes in {} - [S]ave  [D]iscard  [Esc] cancel", names.join(", "));
            self.bar(out, status_y, w, &text, parse_color(&self.cfg.keyword), parse_color(&self.cfg.status_bg))?;
        } else if self.mode == Mode::Edit {
            cursor_pos = self.cursor_screen_pos(w, editor_top, editor_h);
        }
        queue!(out, ResetColor)?;
        if let Some((cx, cy)) = cursor_pos {
            queue!(out, MoveTo(cx.min(w as u16 - 1), cy.min(h as u16 - 1)), Show)?;
        }
        out.flush()
    }
    fn bar(&self, out: &mut impl Write, y: usize, w: usize, text: &str, fg: Color, bg: Color) -> io::Result<()> {
        let mut t = truncate(text, w);
        while t.chars().count() < w { t.push(' '); }
        queue!(out, MoveTo(0, y as u16), SetForegroundColor(fg), SetBackgroundColor(bg), Print(t))
    }
    fn text_at(&self, out: &mut impl Write, x: usize, y: usize, text: &str, fg: Color, bg: Color) -> io::Result<()> {
        queue!(out, MoveTo(x as u16, y as u16), SetForegroundColor(fg), SetBackgroundColor(bg), Print(text.to_string()))
    }
    fn gutter_width(&self) -> usize {
        if self.cfg.line_numbers {
            let digits = self.buf_ref().lines.len().to_string().len();
            digits + 2
        } else { 1 }
    }
    // display rows: (line, char_start, char_end)
    fn display_rows(&self, text_w: usize) -> Vec<(usize, usize, usize)> {
        let b = self.buf_ref();
        let mut rows = Vec::new();
        for (y, line) in b.lines.iter().enumerate() {
            let chars: Vec<char> = line.chars().collect();
            if !self.cfg.wrap {
                rows.push((y, 0, chars.len()));
            } else {
                // wrap by visual width
                let mut start = 0usize;
                let mut visual = 0usize;
                for (i, c) in chars.iter().enumerate() {
                    let cw = if *c == '\t' { self.cfg.tab_width } else { 1 };
                    if visual + cw > text_w && i > start {
                        rows.push((y, start, i));
                        start = i;
                        visual = 0;
                    }
                    visual += cw;
                }
                rows.push((y, start, chars.len()));
            }
        }
        rows
    }
    fn cursor_screen_pos(&mut self, w: usize, top: usize, editor_h: usize) -> Option<(u16, u16)> {
        let gutter = self.gutter_width();
        let text_w = w.saturating_sub(gutter).max(1);
        let rows = self.display_rows(text_w);
        let b = self.buf_ref();
        let row_idx = rows.iter().position(|&(y, s, e)| {
            y == b.cy && b.cx >= s && (b.cx < e || (b.cx == e && e == b.lines[y].chars().count()))
        }).unwrap_or(0);
        if row_idx < self.scroll_row || row_idx >= self.scroll_row + editor_h {
            return None; // draw_buffer already fixed scroll; next frame will place it
        }
        let (_, start, _) = rows[row_idx];
        let line_chars: Vec<char> = b.lines[b.cy].chars().collect();
        let seg = &line_chars[start.min(line_chars.len())..b.cx.min(line_chars.len())];
        let mut vx = visual_len(seg, self.cfg.tab_width);
        if !self.cfg.wrap {
            vx = vx.saturating_sub(self.scroll_x);
        }
        Some(((gutter + vx) as u16, (top + row_idx - self.scroll_row) as u16))
    }
    fn draw_buffer(&mut self, out: &mut impl Write, w: usize, top: usize, editor_h: usize) -> io::Result<()> {
        let gutter = self.gutter_width();
        self.gutter = gutter;
        self.view_top = top as u16;
        self.view_left = 0;
        let text_w = w.saturating_sub(gutter).max(1);
        let rows = self.display_rows(text_w);
        let (bcy, bcx) = (self.buf_ref().cy, self.buf_ref().cx);
        let cursor_row = rows.iter().position(|&(y, s, e)| {
            y == bcy && bcx >= s && (bcx < e || (bcx == e && e == self.buffers[self.active].lines[y].chars().count()))
        }).unwrap_or(0);
        if cursor_row < self.scroll_row { self.scroll_row = cursor_row; }
        if cursor_row >= self.scroll_row + editor_h {
            self.scroll_row = cursor_row + 1 - editor_h;
        }
        // horizontal scroll (no wrap)
        if !self.cfg.wrap {
            let line_chars: Vec<char> = self.buffers[self.active].lines[bcy].chars().collect();
            let vx = visual_len(&line_chars[..bcx.min(line_chars.len())], self.cfg.tab_width);
            if vx < self.scroll_x { self.scroll_x = vx; }
            if vx >= self.scroll_x + text_w { self.scroll_x = vx + 1 - text_w; }
        } else {
            self.scroll_x = 0;
        }
        let b = self.buf_ref();
        let lang = lang_for_path(b.path.as_deref());
        let sel = b.sel_range();
        let bg = parse_color(&self.cfg.bg);
        let cur_bg = parse_color(&self.cfg.status_bg);
        let sel_bg = parse_color(&self.cfg.selection);
        let mut visible = Vec::new();
        let first_line = rows.get(self.scroll_row).map(|r| r.0).unwrap_or(0);
        let mut block_state = block_state_before(&b.lines, first_line, &lang);
        let mut hl_cache: HashMap<usize, Vec<Kind>> = HashMap::new();
        for i in 0..editor_h {
            let Some(&(y, start, end)) = rows.get(self.scroll_row + i) else { break };
            visible.push((y, start, end));
            let line = b.lines[y].clone();
            let chars: Vec<char> = line.chars().collect();
            if !hl_cache.contains_key(&y) {
                let (kinds, nb) = highlight_line(&line, &lang, block_state);
                block_state = nb;
                hl_cache.insert(y, kinds);
            }
            let kinds = hl_cache.get(&y).cloned().unwrap_or_default();
            let row_bg = if self.cfg.current_line && y == b.cy { cur_bg } else { bg };
            // gutter
            if self.cfg.line_numbers {
                let num = if start == 0 { format!("{:>width$} ", y + 1, width = gutter - 2) } else { " ".repeat(gutter - 1) };
                let num_color = if y == b.cy { parse_color(&self.cfg.accent) } else { parse_color(&self.cfg.line_no) };
                self.text_at(out, 0, top + i, &format!("{num} "), num_color, row_bg)?;
            } else {
                self.text_at(out, 0, top + i, " ", parse_color(&self.cfg.fg), row_bg)?;
            }
            // text, honouring horizontal scroll in visual columns
            let mut x = gutter;
            let mut visual = 0usize;
            for ci in start..end {
                let c = chars[ci];
                let cw = if c == '\t' { self.cfg.tab_width } else { 1 };
                if visual + cw <= self.scroll_x {
                    visual += cw;
                    continue;
                }
                if x >= w { break; }
                let in_sel = sel.map(|((y1, x1), (y2, x2))| {
                    (y > y1 || (y == y1 && ci >= x1)) && (y < y2 || (y == y2 && ci < x2))
                }).unwrap_or(false);
                let in_find = !self.find_query.is_empty()
                    && line[..].chars().skip(ci).collect::<String>().starts_with(&self.find_query);
                let cell_bg = if in_sel { sel_bg } else if in_find { sel_bg } else { row_bg };
                let shown: String = if c == '\t' { " ".repeat(cw.min(w - x)) } else { c.to_string() };
                let kind = kinds.get(ci).copied().unwrap_or(Kind::Text);
                self.text_at(out, x, top + i, &shown, self.kind_color(kind), cell_bg)?;
                x += cw;
                visual += cw;
            }
            // pad rest of row with row background
            if x < w {
                self.text_at(out, x, top + i, &" ".repeat(w - x), parse_color(&self.cfg.fg), row_bg)?;
            }
        }
        self.view_rows = visible;
        Ok(())
    }
    fn draw_settings(&mut self, out: &mut impl Write, w: usize, top: usize, height: usize) -> io::Result<()> {
        let items = setting_items();
        let bg = parse_color(&self.cfg.bg);
        let fg = parse_color(&self.cfg.fg);
        self.text_at(out, 2, top, "Settings - Up/Down move | Left/Right change | Enter rebind/toggle | Esc back (saved automatically)",
            parse_color(&self.cfg.accent), bg)?;
        let list_h = height.saturating_sub(2);
        if self.settings_sel < self.settings_scroll { self.settings_scroll = self.settings_sel; }
        if self.settings_sel >= self.settings_scroll + list_h {
            self.settings_scroll = self.settings_sel + 1 - list_h;
        }
        for i in 0..list_h {
            let idx = self.settings_scroll + i;
            let Some(item) = items.get(idx) else { break };
            let (label, mut value) = self.setting_label_value(item);
            if let SettingItem::Binding(action, _) = item {
                if self.capturing.as_deref() == Some(action) {
                    value = "press keys... (Esc cancels)".into();
                }
            }
            let selected = idx == self.settings_sel;
            let row_bg = if selected { parse_color(&self.cfg.selection) } else { bg };
            let marker = if selected { ">" } else { " " };
            let line = format!(" {marker} {:<38} {}", label, value);
            let mut t = truncate(&line, w);
            while t.chars().count() < w { t.push(' '); }
            // colour swatch for colour rows
            self.text_at(out, 0, top + 1 + i, &t, if selected { parse_color(&self.cfg.accent) } else { fg }, row_bg)?;
            if let SettingItem::Color(_, _) = item {
                self.text_at(out, 52.min(w.saturating_sub(3)), top + 1 + i, "##", parse_color(&value), row_bg)?;
            }
        }
        Ok(())
    }
    fn draw_help(&mut self, out: &mut impl Write, w: usize, top: usize, height: usize) -> io::Result<()> {
        let bg = parse_color(&self.cfg.bg);
        let fg = parse_color(&self.cfg.fg);
        let mut lines: Vec<String> = vec![
            format!("Legend Type CLI v{VERSION} - optional AI (off by default), everything configurable"),
            String::new(),
            "Arrows move | Shift+arrows select | Ctrl+arrows word jump | Home/End | PgUp/PgDn".into(),
            "Tab indent | Shift+Tab outdent | Esc clear selection / close output".into(),
            "F5 also runs. Mouse: click to place cursor, wheel scrolls.".into(),
            format!("Word wrap is {} (toggle in Settings, {})", if self.cfg.wrap { "ON" } else { "OFF" }, self.cfg.binding("settings")),
            String::new(),
        ];
        for (action, label, _) in ACTIONS {
            lines.push(format!("  {:<16} {}", self.cfg.binding(action), label));
        }
        lines.push(String::new());
        lines.push(format!("Config: {}", Config::path().display()));
        lines.push("Esc / q to go back".into());
        for (i, line) in lines.iter().take(height).enumerate() {
            let color = if i == 0 { parse_color(&self.cfg.accent) } else { fg };
            self.text_at(out, 2, top + i, &truncate(line, w.saturating_sub(3)), color, bg)?;
        }
        Ok(())
    }
    fn draw_chooser(&mut self, out: &mut impl Write, w: usize, top: usize, height: usize) -> io::Result<()> {
        let bg = parse_color(&self.cfg.bg);
        let fg = parse_color(&self.cfg.fg);
        let Some(ch) = &self.chooser else { return Ok(()) };
        self.text_at(out, 2, top, &truncate(&format!("Open - {}  (type to filter, Enter open, Backspace up, Ctrl+. hidden, ~ home, Esc cancel)", ch.dir.display()), w.saturating_sub(3)),
            parse_color(&self.cfg.accent), bg)?;
        if !ch.filter.is_empty() {
            self.text_at(out, 2, top + 1, &format!("filter: {}", ch.filter), fg, bg)?;
        }
        let list_top = top + 2;
        let list_h = height.saturating_sub(2);
        let scroll = if ch.sel >= list_h { ch.sel + 1 - list_h } else { 0 };
        for i in 0..list_h {
            let idx = scroll + i;
            let Some(p) = ch.entries.get(idx) else { break };
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let is_dir = p.is_dir();
            let selected = idx == ch.sel;
            let row_bg = if selected { parse_color(&self.cfg.selection) } else { bg };
            let icon = if is_dir { "/ " } else { "  " };
            let line = format!(" {} {} {}{}", if selected { ">" } else { " " }, icon, name, if is_dir { "/" } else { "" });
            let mut t = truncate(&line, w);
            while t.chars().count() < w { t.push(' '); }
            let color = if is_dir { parse_color(&self.cfg.accent) } else { fg };
            self.text_at(out, 0, list_top + i, &t, color, row_bg)?;
        }
        if ch.entries.is_empty() {
            self.text_at(out, 2, list_top, "(empty - type a name and press Enter to create it)", fg, bg)?;
        }
        Ok(())
    }
}
fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { s.chars().take(max).collect() }
}

// ---------- main ----------
fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Legend Type CLI v{VERSION} - nano/vim-like terminal editor, optional AI (off by default), everything configurable");
        println!("Usage: legend-type-cli [file ...]");
        println!("Keys: Ctrl+S save | Ctrl+O open | Ctrl+R/F5 run | Ctrl+Q quit | F2 settings | Ctrl+U update | F1 help");
        println!("AI (off by default, enable in Settings): Alt+A complete | Alt+C chat - Groq/Gemini/Ollama/HF/custom");
        println!("Config: {}", Config::path().display());
        return Ok(());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("legend-type-cli {VERSION}");
        return Ok(());
    }
    let cfg = Config::load();
    let mut buffers: Vec<Buffer> = args.iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| Buffer::new(Some(expand_home(a))))
        .collect();
    if buffers.is_empty() { buffers.push(Buffer::new(None)); }
    let mut ed = Editor {
        cfg, buffers, active: 0, mode: Mode::Edit,
        status: format!("Legend Type CLI v{VERSION} - {} help, {} settings",
            Config::load().binding("help"), Config::load().binding("settings")),
        clipboard: String::new(), output: Vec::new(), show_output: false, output_scroll: 0,
        prompt_kind: PromptKind::Find, prompt: String::new(), prompt_cursor: 0,
        replace_find: String::new(), find_query: String::new(), chooser: None,
        settings_sel: 0, settings_scroll: 0, capturing: None,
        pending_run: false, pending_quit: false, vim_normal: false, vim_pending: None,
        scroll_row: 0, scroll_x: 0, view_rows: Vec::new(), view_top: 1, view_left: 0,
        gutter: 1, quit: false, ai_chat_rx: None, ai_suggest_rx: None,
        ai_suggestion: None, ai_last_edit: None,
        ai_index_cache: AiIndexCache::default(),
    };
    if ed.cfg.vim_keys { ed.vim_normal = true; }

    let mut out = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(out, EnterAlternateScreen, EnableBracketedPaste)?;
    if ed.cfg.mouse { execute!(out, EnableMouseCapture)?; }
    apply_cursor_style(&ed.cfg.cursor_style);

    let result = (|| -> io::Result<()> {
        loop {
            ed.tick_ai();
            ed.draw(&mut out)?;
            if ed.quit { break; }
            if !event::poll(std::time::Duration::from_millis(100))? { continue; }
            match event::read()? {
                Event::Key(ev) => ed.handle_key(ev),
                Event::Paste(text) => {
                    if ed.mode == Mode::Edit && !ed.vim_normal {
                        ed.buf().insert_text(&text.replace("\r\n", "\n"), false);
                    }
                }
                Event::Mouse(m) => {
                    if ed.cfg.mouse { ed.handle_mouse(m.kind, m.column, m.row); }
                }
                Event::Resize(_, _) => {}
                _ => {}
            }
            if ed.quit { break; }
        }
        Ok(())
    })();

    execute!(out, DisableBracketedPaste, DisableMouseCapture, LeaveAlternateScreen, Show, ResetColor)?;
    terminal::disable_raw_mode()?;
    let mut out = io::stdout();
    let _ = write!(out, "\x1b[0 q");
    let _ = out.flush();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ui_source_is_ascii_no_tofu_glyphs() {
        // UI icons/labels must stay ASCII: the default egui/terminal fonts
        // lack many symbol glyphs, which showed up as tofu boxes.
        assert!(include_str!("main.rs").is_ascii(),
            "non-ASCII glyph in source may render as a tofu box");
    }
    fn ev(code: KeyCode, mods: KeyModifiers) -> KeyEvent { KeyEvent::new(code, mods) }
    #[test]
    fn key_specs() {
        assert_eq!(key_spec(&ev(KeyCode::Char('s'), KeyModifiers::CONTROL)).unwrap(), "ctrl+s");
        assert_eq!(key_spec(&ev(KeyCode::Char('x'), KeyModifiers::CONTROL)).unwrap(), "ctrl+x");
        assert_eq!(key_spec(&ev(KeyCode::Char('q'), KeyModifiers::CONTROL)).unwrap(), "ctrl+q");
        assert_eq!(key_spec(&ev(KeyCode::Char('r'), KeyModifiers::CONTROL)).unwrap(), "ctrl+r");
        assert_eq!(key_spec(&ev(KeyCode::Char('o'), KeyModifiers::CONTROL)).unwrap(), "ctrl+o");
        assert_eq!(key_spec(&ev(KeyCode::Char('u'), KeyModifiers::CONTROL)).unwrap(), "ctrl+u");
        assert_eq!(key_spec(&ev(KeyCode::F(5), KeyModifiers::NONE)).unwrap(), "f5");
        assert_eq!(key_spec(&ev(KeyCode::Char(','), KeyModifiers::CONTROL)).unwrap(), "ctrl+,");
        assert!(valid_spec("ctrl+s"));
        assert!(!valid_spec(""));
    }
    #[test]
    fn defaults_present() {
        let c = Config::default();
        assert_eq!(c.binding("save"), "ctrl+s");
        assert_eq!(c.binding("cut"), "ctrl+x");
        assert_eq!(c.binding("quit"), "ctrl+q");
        assert_eq!(c.binding("run"), "ctrl+r");
        assert_eq!(c.binding("open"), "ctrl+o");
        assert_eq!(c.binding("update"), "ctrl+u");
        assert!(!c.wrap); // word wrap off by default, toggle in settings
        assert!(!c.ai_enabled); // AI off by default
        assert!(!c.ai_autocomplete);
    }
    #[test]
    fn ai_provider_endpoints() {
        let mut c = Config::default();
        assert_eq!(ai_provider_label(&c), "Groq");
        let (url, _, model) = ai_endpoint(&c, false);
        assert_eq!(url, "https://api.groq.com/openai/v1/chat/completions");
        assert_eq!(model, "openai/gpt-oss-120b");
        assert_eq!(ai_endpoint(&c, true).2, "openai/gpt-oss-20b");
        c.ai_provider = "gemini".into();
        assert!(ai_endpoint(&c, false).0.contains("generativelanguage.googleapis.com"));
        c.ai_provider = "ollama".into();
        let (url, key, _) = ai_endpoint(&c, false);
        assert_eq!(url, "http://localhost:11434/v1/chat/completions");
        assert!(key.is_none());
        assert!(ai_ready(&c));
        c.ai_provider = "huggingface".into();
        assert_eq!(ai_endpoint(&c, false).0, "https://router.huggingface.co/v1/chat/completions");
        c.ai_provider = "custom".into();
        c.custom_base_url = "https://openrouter.ai/api/v1/".into();
        c.custom_model = "some/model".into();
        assert_eq!(ai_endpoint(&c, false).0, "https://openrouter.ai/api/v1/chat/completions");
        assert!(ai_ready(&c));
    }
    #[test]
    fn languages_and_highlight() {
        assert_eq!(lang_for_path(Some(Path::new("a.py"))).name, "Python");
        assert_eq!(lang_for_path(Some(Path::new("a.rs"))).name, "Rust");
        assert_eq!(lang_for_path(Some(Path::new("a.html"))).name, "HTML");
        let lang = lang_for_path(Some(Path::new("a.py")));
        let (kinds, _) = highlight_line("def f(): # hi", &lang, false);
        assert_eq!(kinds[0], Kind::Keyword);
        assert_eq!(*kinds.last().unwrap(), Kind::Comment);
        let (kinds, _) = highlight_line("x = \"s\" + 42", &lang, false);
        assert!(kinds.contains(&Kind::Str));
        assert!(kinds.contains(&Kind::Number));
    }
    #[test]
    fn highlight_dollar_and_at_always_advance() {
        // Regression: $/@ started a "word" whose scan never advanced past
        // the prefix char, hanging draw on any .bashrc (case $- in).
        assert_eq!(lang_for_path(Some(Path::new(".bashrc"))).name, "Shell");
        for name in ["a.sh", ".bashrc", "a.py", "a.txt"] {
            let lang = lang_for_path(Some(Path::new(name)));
            for line in ["case $- in", "echo $HOME $@ $$ $? $# $(pwd) $", "@decorator", "mail a@b.com @", "# don't do anything"] {
                let (kinds, _) = highlight_line(line, &lang, false);
                assert_eq!(kinds.len(), line.chars().count(), "{name}: {line}");
            }
        }
    }
    #[test]
    fn run_commands() {
        let c = Config::default();
        assert!(run_command_for(Path::new("/tmp/a.py"), &c).unwrap().contains("python3"));
        assert!(run_command_for(Path::new("/tmp/a.rs"), &c).unwrap().contains("rustc"));
        assert!(run_command_for(Path::new("/tmp/a.txt"), &c).is_none());
    }
    #[test]
    fn versions_and_base64() {
        assert!(version_tuple("2.0.0") > version_tuple("1.9.9"));
        assert_eq!(base64(b"hi"), "aGk=");
        assert_eq!(base64(b"hello"), "aGVsbG8=");
    }
    #[test]
    fn edit_ops() {
        let mut b = Buffer::new(None);
        b.insert_text("hello\nworld", false);
        assert_eq!(b.lines, vec!["hello".to_string(), "world".to_string()]);
        b.anchor = Some((0, 0));
        b.cy = 0; b.cx = 5;
        assert_eq!(b.selected_text().unwrap(), "hello");
        assert!(b.delete_selection());
        assert_eq!(b.lines[0], "");
    }

    #[test]
    fn big_file_ai_context() {
        // Autocomplete window: 100 lines before, 20 after the cursor line.
        let text: String = (1..=500).map(|i| format!("line{i} = {i}\n")).collect();
        let cursor: usize = (1..250).map(|i| format!("line{i} = {i}\n").chars().count()).sum::<usize>() + 4;
        let ctx = cursor_context(&text, cursor, 2500);
        assert!(ctx.contains("line150"), "100 lines before cursor included");
        assert!(!ctx.contains("line149 ="), "older lines left out");
        assert!(ctx.contains("line270"), "20 lines after cursor included");
        assert!(!ctx.contains("line271 ="), "farther suffix left out");
        assert!(ctx.contains("<CURSOR>"));
        assert!(estimate_tokens(&ctx) <= 2500);
        // Huge single line still fits the cap and keeps the cursor.
        let huge = "x".repeat(200_000);
        let ctx = cursor_context(&huge, 100_000, 2500);
        assert!(ctx.contains("<CURSOR>"));
        assert!(estimate_tokens(&ctx) <= 2500);
        // Chat context: outline + relevant chunk, not the whole file.
        let mut big = String::from("def alpha():\n    pass\n");
        for i in 0..400 { big += &format!("# filler {i}\n"); }
        big += "def zebra_handler():\n    return 'zebra'\n";
        for i in 0..400 { big += &format!("# more filler {i}\n"); }
        let mut cache = AiIndexCache::default();
        let ctx = ai_file_context(&mut cache, "big.py", &big, "Python",
            "what does zebra_handler do?", Some(0), 5000);
        assert!(ctx.contains("Outline:"), "outline sent for big file");
        assert!(ctx.contains("zebra_handler"), "relevant section sent");
        assert!(ctx.contains("omitted"), "omission is stated");
        assert!(estimate_tokens(&ctx) <= 5000);
        assert_eq!(cache.builds, 1);
        // Second ask reuses the cached index; an edit rebuilds it.
        let _ = ai_file_context(&mut cache, "big.py", &big, "Python",
            "zebra again?", None, 5000);
        assert_eq!(cache.builds, 1, "index cached between asks");
        let changed = format!("{big}def omega():\n    pass\n");
        let _ = ai_file_context(&mut cache, "big.py", &changed, "Python",
            "omega?", None, 5000);
        assert_eq!(cache.builds, 2, "edit invalidates the cached index");
        // Small files still go whole.
        let small = ai_file_context(&mut cache, "s.py", "print(1)\n", "Python", "hi", None, 5000);
        assert!(small.contains("print(1)"));
        // Per-provider caps: Groq is the tightest cloud cap.
        let mut cfg = Config::default();
        assert_eq!(ai_input_token_cap(&cfg, false), 5000);
        assert_eq!(ai_input_token_cap(&cfg, true), 2500);
        cfg.ai_provider = "gemini".into();
        assert!(ai_input_token_cap(&cfg, false) > ai_input_token_cap(&Config::default(), false));
        // History trimming drops oldest first, keeps the newest.
        let msgs: Vec<(String, String)> = (0..10)
            .map(|i| ("user".into(), format!("msg{i} {}", "y".repeat(4000)))).collect();
        let trimmed = trim_messages_to_cap("sys", &msgs, 5000);
        assert!(trimmed.len() < msgs.len());
        assert!(trimmed.last().unwrap().1.contains("msg9"), "newest kept");
        assert!(!trimmed.iter().any(|(_, c)| c.contains("msg0 ")), "oldest dropped first");
        let total: usize = trimmed.iter().map(|(_, c)| estimate_tokens(c)).sum();
        assert!(total <= 5000);
    }
}
