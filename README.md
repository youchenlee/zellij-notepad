# zellij-notepad

A Zellij plugin that spawns a floating notepad pane using your `$EDITOR`.

## Features

- Opens a timestamped markdown file in your `$EDITOR`
- Floating pane with configurable position and size
- Pinned by default (stays visible when switching focus)
- Toggle behavior (no duplicate panes)
- Pipe interface for scripting

## Installation

### From Release

```bash
curl -L https://github.com/0xble/zellij-notepad/releases/latest/download/notepad.wasm \
  -o ~/.config/zellij/plugins/notepad.wasm
```

### From Source

```bash
git clone https://github.com/0xble/zellij-notepad
cd zellij-notepad
cargo build --release
cp target/wasm32-wasip1/release/notepad.wasm ~/.config/zellij/plugins/
```

## Configuration

Add the plugin to `load_plugins` in your Zellij config:

```kdl
load_plugins {
    "file:~/.config/zellij/plugins/notepad.wasm"
}
```

### Keybinding

Add a keybinding in the `shared_except "locked"` block:

```kdl
bind "Alt i" {
    MessagePlugin "notepad" {
        name "toggle"
    }
}
```

### Options

All options are optional. Configure via plugin parameters:

```kdl
load_plugins {
    "file:~/.config/zellij/plugins/notepad.wasm" {
        title "Notepad"
        x "60"
        y "30"
        width "100"
        height "100"
        notes_dir "~/.config/zellij/notes"
        filename "{year}-{month}-{day}T{hour}-{min}-{sec}.md"
    }
}
```

| Option | Default | Description |
|--------|---------|-------------|
| `title` | `Notepad` | Pane title displayed in Zellij |
| `x` | `60` | X position (percent from left) |
| `y` | `30` | Y position (percent from top) |
| `width` | `100` | Width (percent) |
| `height` | `100` | Height (percent) |
| `notes_dir` | `{config_dir}/notes` | Directory for note files (supports `~`) |
| `filename` | `{year}-{month}-{day}T{hour}-{min}-{sec}.md` | Filename template |
| `editor` | `$EDITOR` | Editor command (e.g., `nvim`, `vim`, `code`) |

### Filename Placeholders

| Placeholder | Description |
|-------------|-------------|
| `{year}` | 4-digit year |
| `{month}` | 2-digit month |
| `{day}` | 2-digit day |
| `{hour}` | 2-digit hour (24h) |
| `{min}` | 2-digit minute |
| `{sec}` | 2-digit second |

## Permissions

The plugin requests:

- `OpenFiles` - open note file in `$EDITOR`
- `ChangeApplicationState` - focus notepad pane
- `ReadApplicationState` - track notepad pane lifecycle

## Usage

- Press `Alt+i` to open or focus the notepad
- Close the notepad normally (e.g., `:q` in vim), then `Alt+i` spawns a fresh one

### CLI

```bash
zellij pipe notepad "toggle"
```

## Requirements

- [Zellij](https://zellij.dev/) 0.43+
- An `$EDITOR` set (vim, nvim, etc.)

## License

MIT
