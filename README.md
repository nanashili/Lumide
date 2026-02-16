<div align="center">
  <img src="public/icon.png" alt="Lumide" width="120">
  <h1>Lumide</h1>
  <p>A lightweight, cross-platform code editor, built with <a href="https://tauri.app/" title="Tauri">Tauri</a> (Rust and React) with Git support, AI agents, vim keybindings.</p>
  <img src="public/screenshot.png" alt="Lumide Screenshot" width="800">
</div>

## Features

- AI agents
- Git integration
- Syntax highlighting
- LSP support
- Vim keybindings
- Integrated terminal
- SQLite viewer
- External editor support

## Download

Get the latest version from the [releases page](https://github.com/lumidedev/lumide/releases).

## Documentation

See the [documentation](https://lumide.dev/docs).

## Development Setup

This project is a Tauri desktop app (`Rust + React + Vite`) and uses `bun` as the package manager.

### Prerequisites

- Bun 1.3+
- Node.js 22+ (this project currently runs on Node 25 as well)
- Rust toolchain via `rustup` (repo is pinned to `nightly` in `rust-toolchain.toml`)
- Platform-specific Tauri system dependencies

### Quick Start

```bash
# 1) Install JS dependencies
bun install

# 2) Start the app
bun tauri dev
```

On first run, Cargo will download and compile Rust dependencies, which can take several minutes.

### If Rust/Cargo Is Missing

If `bun tauri dev` fails with errors like `cargo metadata ... No such file or directory`, install Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
source "$HOME/.cargo/env"
```

Then run:

```bash
bun tauri dev
```

### Platform Setup Scripts

You can use the built-in setup script:

```bash
bun setup
```

- macOS/Linux script: `scripts/linux/setup.sh`
- Windows script: `scripts/windows/setup.ps1`

## Contributing

Contributions are welcome! See the [contributing guide](CONTRIBUTING.md).

## Support

- [Issues](https://github.com/lumidedev/lumide/issues)
- [Discussions](https://github.com/lumidedev/lumide/discussions)
- [Discord](https://discord.gg/DD8F38wFMv)

## License

[AGPL-3.0](LICENSE)
