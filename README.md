# Notely

A simple terminal-based note-taking application built with Rust.

### Features

- File explorer popup for navigating notes.
- Open and edit Markdown files.
- Vim-inspired editing with EdTUI.
- Save changes with `Ctrl + S`.
- Keyboard-driven interface.

### Built With

- Rust
- Ratatui
- Crossterm
- EdTUI
- ratatui-explorer

### Installation

**Requirements:** Rust and Cargo.

Clone the repository:

```bash
git clone https://github.com/nasarrr1/notely.git
cd notely
```

Run the installation script:

```bash
chmod +x install.sh
./install.sh
```

After installation, launch Notely from anywhere:

```bash
notely
```

If `~/.local/bin` is not in your PATH, add it to your `~/.bashrc`:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

### Controls

| Shortcut   | Action              |
| ---------- | ------------------- |
| `Ctrl + F` | Open file explorer  |
| `Esc`      | Close file explorer |
| `Ctrl + S` | Save current note   |
| `Ctrl + Q` | Quit Notely         |

### Development

To run Notely directly from the repository:

```bash
cargo run
```

To build an optimized release:

```bash
cargo build --release
```

### License

Notely is an open-source project.
