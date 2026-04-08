# Game Boy Emulator

A Game Boy emulator written in Rust, built from scratch as a learning project.

## Project Structure

```
crates/
├── core/       # Emulation core (CPU, memory bus, system)
└── desktop/    # Desktop frontend
```

- **`core`** — the emulation library. Contains the memory bus (with Work RAM mapped at `0xC000–0xDFFF`) and the top-level `GameBoy` struct.
- **`desktop`** — a binary crate that creates a `GameBoy` instance and will eventually drive the emulation loop.

## Building & Running

Requires [Rust](https://www.rust-lang.org/tools/install) (edition 2024).

```sh
cargo run -p desktop
```

## Running Tests

```sh
cargo test -p core
```
