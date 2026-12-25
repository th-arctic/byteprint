# byteprint

A tiny Rust + C command-line tool that draws a colored visual "fingerprint" of any file right in your terminal.

It analyzes a file in chunks, classifies each chunk by byte type, calculates its Shannon entropy, and renders an 8x8 TrueColor grid using Unicode half-block characters (`▀`) for crisp square pixels.

## How It Works

* **C (`c_core/analyzer.c`)** reads the binary file in chunks and calculates each block's dominant byte class and Shannon entropy (`0.0` to `8.0`).
* **Rust (`src/main.rs`)** calls the C analyzer via FFI and renders the output using 24-bit ANSI TrueColor escape codes.

### Color Legend

| Color | Byte Class | Meaning |
| :--- | :--- | :--- |
| Slate gray | `0` | Mostly null bytes (`0x00`) |
| Cyan-blue | `1` | Mostly printable ASCII text |
| Amber-orange | `2` | Binary, compressed, or high bytes |

Brightness reflects local **entropy**: darker blocks are flat or repetitive, and brighter blocks are varied or random.

## Requirements

* Rust & Cargo
* A C compiler (`gcc` or `clang`)
* A terminal with 24-bit TrueColor support (e.g., Windows Terminal, iTerm2, Alacritty, Kitty, VS Code terminal)

## Build & Run

```bash
git clone [https://github.com/](https://github.com/)<your-username>/byteprint.git
cd byteprint
cargo run -- <path-to-file>
```
