# Legend Type CLI

nano/vim-like terminal editor in Rust (crossterm). Optional AI, off by
default. Everything configurable
in-UI: themes, every colour, tab width, **word wrap**, line numbers, auto-indent,
auto-close brackets, cursor style, vim keys, mouse, output pane height and all
keybindings. Settings persist to `~/.config/legend-type-cli/config.txt`.

## Keys (all rebindable in Settings, F2)
- Ctrl+S save · Alt+S save as · Ctrl+O open (file chooser) · Ctrl+Q quit
- Ctrl+R / F5 run with output pane · Ctrl+X cut · Ctrl+C copy · Ctrl+V paste
- Ctrl+F find · Alt+R replace · Ctrl+G go to line · Ctrl+N new tab
- Ctrl+Z undo · Ctrl+Y redo · Alt+/ toggle comment · Ctrl+D duplicate line
- F1 help · F2 settings (Ctrl+, also works where the terminal sends it)
- Ctrl+U update from GitHub (mathurMaster47/LegendTypeCLI)
- AI (only if enabled in Settings): Alt+A complete (Tab inserts suggestion),
  Alt+C chat about the file

## Features
- Tabs, file chooser, unsaved-changes prompts, mouse click + wheel, bracketed paste
- Syntax highlighting + run support: Python, JavaScript, TypeScript, HTML, CSS,
  Rust, C, C++, Shell, JSON, Markdown, Java, Go, Ruby, PHP, Lua, SQL, YAML,
  TOML, XML, Makefile, Dockerfile (per-language run commands overridable with
  `run.<ext>=... {file} {dir} {name}` in the config)
- Word wrap toggle, line numbers, find/replace with match highlighting,
  optional vim normal mode (h/j/k/l/w/b/gg/G/x/dd/u/p, i/a/o insert)
- 6 themes (Legend Dark default) + per-colour customisation

## Optional AI (off by default)

Enable in Settings (F2): "AI enabled", optional "AI autocomplete as I type",
and pick a provider - Groq (default models `openai/gpt-oss-120b` /
`openai/gpt-oss-20b`), Gemini, Ollama (local `http://localhost:11434`, no
key), Hugging Face router, or any custom OpenAI-compatible endpoint
(base URL + key + model, e.g. OpenAI/OpenRouter). Keys are entered in
Settings (shown only as "(set)"), or read from environment variables /
`~/.config/la-discoteca.env` where that applies; never printed. Config file
is mode 600 because it may hold keys.

## Update
Ctrl+U checks GitHub VERSION, downloads source, rebuilds with cargo, replaces
the binary. Bump VERSION + VERSION constant in src/main.rs every release.

## Build
cargo build --release   # binary: target/release/legend-type-cli

Big files: like Copilot, the whole file is never sent. Autocomplete sends
~100 lines before and 20 after the cursor; Alt+C chat sends a cached
outline (definitions with line numbers) plus the sections most relevant
to your question and cursor. Requests are trimmed to a per-provider
input-token cap (Groq tightest), oldest history first.
