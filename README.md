# `pixcat`

Display pictures directly in the terminal.

## Features

- Render images from a file path
- Auto-detects the best renderer for your terminal
- Alternatively, manually choose render mode: `unicode`, `ascii`, `kitty`, or `sixel`
- Optionally set output width in terminal columns

## Usage

```bash
pixcat <IMAGE_PATH>
```

Examples:

```bash
# Auto renderer, terminal width
pixcat ./cat.png

# Force ascii renderer
pixcat ./cat.png --renderer ascii

# Set width to 80 columns
pixcat ./cat.png --width 80
```

## CLI Options

- `file` (required): Path to the image file
- `-w, --width <WIDTH>`: Output width in terminal columns (defaults to terminal width)
- `-r, --renderer <RENDERER>`: Renderer to use (`auto`, `unicode`, `ascii`, `kitty`, `sixel`) [default: `auto`]
- `-h, --help`: Show help
- `-V, --version`: Show version


## Notes

- `auto` prefers `kitty` or `sixel` when supported, otherwise falls back to `unicode`.
- If the image path does not exist, `pixcat` exits with an error.

---

## Build

```bash
cargo build --release
```

Binary path:

```text
target/release/pixcat
```

## Installation

```bash
cargo install --path .
```

---

## License

MIT License. See [LICENSE](LICENSE) for details.
