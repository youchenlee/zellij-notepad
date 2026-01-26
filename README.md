# zellij-notepad

A Zellij plugin that spawns a floating [vimput](https://github.com/0xble/vimput) notepad pane.

## Features

- Floating notepad positioned at 60% from left, 30% from top
- Toggle behavior via `LaunchOrFocusPlugin` (no duplicate panes)
- Pipe interface for scripting: `zellij pipe notepad "toggle"`

## Installation

### From Release

```bash
# Download the latest release
curl -L https://github.com/0xble/zellij-notepad/releases/latest/download/notepad.wasm \
  -o ~/.config/zellij/plugins/notepad.wasm
```

### From Source

```bash
# Clone and build
git clone https://github.com/0xble/zellij-notepad
cd zellij-notepad
cargo build --release

# Install
cp target/wasm32-wasip1/release/notepad.wasm ~/.config/zellij/plugins/
```

## Configuration

Add to your `~/.config/zellij/config.kdl`:

```kdl
plugins {
    notepad location="file:~/.config/zellij/plugins/notepad.wasm"
}
```

### Keybinding

Add a keybinding in the `shared_except "locked"` block:

```kdl
bind "Alt i" {
    LaunchOrFocusPlugin "notepad" {
        floating true
        move_to_focused_tab true
    }
}
```

## Permissions

The plugin requests these permissions:

- `RunCommands` - spawn vimput process
- `ChangeApplicationState` - hide plugin pane, focus notepad
- `ReadApplicationState` - track notepad pane lifecycle

## Usage

- Press `Alt+i` to open or focus the notepad
- Press `Alt+i` again to focus existing notepad (won't spawn duplicates)
- Close the notepad normally, then `Alt+i` spawns a fresh one

### CLI

```bash
# Toggle notepad from command line
zellij pipe notepad "toggle"
```

## Requirements

- [Zellij](https://zellij.dev/) 0.43+
- [vimput](https://github.com/0xble/vimput) in PATH

## License

MIT
