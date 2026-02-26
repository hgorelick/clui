# clui

A terminal companion panel that pairs a file tree, editor, git status, and search with an embedded terminal — all in one TUI. Built for use alongside [Claude Code](https://docs.anthropic.com/en/docs/claude-code) but works great on its own.

```
┌────────────────┬───────────────────────┐
│[Files][Search][Git]                    │
├────────────────┤   Editor Pane         │
│                │   (opens when you     │
│  Sidebar       │    select a file)     │
│  Content       │                       │
│                ├───────────────────────┤
│                │ Terminal 1 │ Term 2   │
│                │   Embedded terminal   │
│                │   (your shell runs    │
│                │    right here)        │
├────────────────┴───────────────────────┤
│ TERMINAL  Files  main.rs │ main │ T1  │
└────────────────────────────────────────┘
```

## Features

- **Embedded terminal** with full PTY support — run your shell, Claude Code, or anything else
- **Multiple terminal tabs** — open as many shells as you need, name them whatever you want
- **File tree** with .gitignore support and git status indicators (M, A, D, ?, !)
- **Built-in editor** with line numbers and `:w`/`:q` commands
- **Git status panel** with staged/modified/untracked sections and worktree support
- **Project-wide search** powered by the same engine as ripgrep
- **File watching** — external changes auto-refresh the tree and git status
- **Mouse support** — click to focus panes, click files to open, drag to resize the sidebar

## Install

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (1.70+)
- A C compiler (for native dependencies like libgit2)
  - macOS: `xcode-select --install`
  - Ubuntu/Debian: `sudo apt install build-essential pkg-config libssl-dev`
  - Fedora: `sudo dnf install gcc pkg-config openssl-devel`

### From source

```bash
git clone https://github.com/hgorelick/clui.git
cd clui
cargo install --path .
```

This installs the `clui` binary to `~/.cargo/bin/`. Make sure that directory is in your PATH:

```bash
# Add to your ~/.bashrc, ~/.zshrc, or equivalent
export PATH="$HOME/.cargo/bin:$PATH"
```

### Verify

```bash
clui --help
# or just:
clui
```

## Usage

Run `clui` in any directory to open it there:

```bash
cd ~/my-project
clui
```

The app opens with your default shell in the terminal pane and the current directory in the file tree.

## Keybindings

### Global (work everywhere, even in the terminal)

| Key | Action |
|-----|--------|
| `Ctrl+q` | Quit |
| `Ctrl+b` | Toggle sidebar |
| `Ctrl+w` | Cycle focus (Sidebar → Editor → Terminal) |
| `Ctrl+e` | Close editor pane |
| `Ctrl+1` | Switch to Files tab |
| `Ctrl+2` | Switch to Search tab |
| `Ctrl+3` | Switch to Git tab |

### Terminal tabs

| Key | Action |
|-----|--------|
| `Ctrl+n` | New terminal tab |
| `Ctrl+r` | Rename current terminal tab |
| `Ctrl+Shift+Right` or `Ctrl+]` | Next terminal tab |
| `Ctrl+Shift+Left` or `Ctrl+[` | Previous terminal tab |
| `Ctrl+Shift+W` | Close current terminal tab |

### Sidebar — Files tab

| Key | Action |
|-----|--------|
| `j` / `k` or `Up` / `Down` | Navigate |
| `h` or `Left` | Collapse directory / go to parent |
| `l` or `Right` / `Enter` | Expand directory / open file |
| `Home` / `End` | Jump to first / last |
| `PageUp` / `PageDown` | Scroll by page |
| Mouse click | Open file or toggle directory |

### Sidebar — Search tab

| Key | Action |
|-----|--------|
| Type | Enter search query |
| `Enter` | Execute search (in query mode) / Open result (in results mode) |
| `j` / `k` or `Up` / `Down` | Navigate results |
| `Esc` | Clear search / back to query input |

### Sidebar — Git tab

| Key | Action |
|-----|--------|
| `j` / `k` or `Up` / `Down` | Navigate entries |
| `h` / `l` or `Left` / `Right` | Collapse / expand section |
| `Tab` | Cycle between worktrees |
| `Enter` | Open file in editor |

### Editor

| Key | Action |
|-----|--------|
| Arrow keys / standard editing | Edit text |
| `:w` + `Enter` | Save |
| `:q` + `Enter` | Close |
| `:wq` + `Enter` | Save and close |

### Terminal

| Key | Action |
|-----|--------|
| All keys | Forwarded to the shell |
| Click another pane | Switch focus away from terminal |

### Mouse

| Action | Effect |
|--------|--------|
| Click on a pane | Focus it |
| Click a file in the tree | Open it |
| Click sidebar tabs | Switch tab |
| Drag the sidebar border | Resize sidebar width |
| Scroll wheel | Scroll in any pane |

## Architecture

Multi-threaded event producer, single-threaded consumer:

```
Input Thread ──────┐
PTY Reader Thread ──┼──► crossbeam channel ──► Main Thread (event loop + render)
File Watcher Thread─┘
```

All UI state lives on the main thread. Background threads only send events via channels. The main loop drains events, updates state, and renders at ~20fps.

### Built with

| Component | Crate |
|-----------|-------|
| TUI framework | ratatui + crossterm |
| PTY | portable-pty |
| Terminal emulation | vt100 |
| Editor widget | tui-textarea |
| Syntax highlighting | syntect |
| Git | git2 (libgit2) |
| File watching | notify + notify-debouncer-mini |
| .gitignore handling | ignore (from ripgrep) |
| Text search | ignore + regex |

## License

MIT
