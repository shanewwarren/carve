# Agent Operational Knowledge

## Environment

- **OS:** Debian 12 (bookworm)
- **Rust Toolchain:** Not installed - validation must use alternative methods
- **TOML Validation:** Use `python3 -c "import tomllib; tomllib.load(open('Cargo.toml', 'rb'))"`

## Build Commands

Since Rust is not available in this environment, these commands will fail but are documented for reference:

```bash
# Build
cargo build

# Build (release)
cargo build --release

# Check syntax without compiling
cargo check

# Run tests
cargo test

# Lint
cargo clippy

# Format
cargo fmt
```

## Alternative Validation

When Rust toolchain is unavailable:

1. **TOML syntax:** `python3 -c "import tomllib; tomllib.load(open('Cargo.toml', 'rb'))"`
2. **Rust syntax:** Manual review (no rustfmt available)
3. **Logic validation:** Review against specs

## Project Structure

```
/workspace/
├── AGENTS.md              # This file
├── CLAUDE.md              # Project instructions
├── IMPLEMENTATION_PLAN.md # Task tracking
├── Cargo.toml             # Rust project manifest
├── specs/                 # Feature specifications
│   ├── README.md
│   ├── cli-interface.md
│   ├── video-ingestion.md
│   ├── silence-detection.md
│   ├── chunk-planning.md
│   ├── audio-extraction.md
│   └── output-management.md
└── src/                   # Rust source code
    └── main.rs            # Entry point
```

## Conventions

- Use `thiserror` for error types
- Use `clap` derive macros for CLI
- Use `serde` derive for JSON serialization
- Subprocess calls to ffmpeg/ffprobe (not bindings)
- 64kbps default bitrate for compressed audio
- -30dB default silence threshold
