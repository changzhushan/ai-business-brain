# PanguAgent

Open the World, One Agent at a Time.

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/pangu-agent/pangu-agent?include_prereleases)](https://github.com/pangu-agent/pangu-agent/releases)
[![Platform](...)](https://pangu-agent.dev)
[![Language](...)](https://pangu-agent.dev)

---

## 简介

PanguAgent is a cross-platform, open-source, modular AI Agent runtime framework. It supports CLI mode and Desktop GUI mode, natively compatible with Windows, macOS, Linux, and HarmonyOS.

The name Pangu comes from the Chinese mythological creator god who parted the sky and earth, symbolizing building from scratch and opening a new era.

## Features

- Cross-platform: Windows / macOS / Linux / HarmonyOS
- CLI + Desktop dual mode
- Plugin architecture with hot-swappable tools and skills
- Multi-layer memory system (Short-term / Long-term / Experience)
- Multi-model routing (50+ LLMs supported)
- Multi-platform messenger integration (30+ chat platforms)
- Secure sandbox for tool execution
- Native installers for all platforms

## Quick Start

### Install

`ash
# Via Cargo
cargo install pangu-agent

# Or download pre-built installer
# Windows: https://github.com/pangu-agent/pangu-agent/releases
# macOS: https://github.com/pangu-agent/pangu-agent/releases
# Linux: https://github.com/pangu-agent/pangu-agent/releases
`

### Initialize

`ash
pangu init
pangu
`

### Basic Usage

`ash
# Run a task
pangu run \"analyze this sales data\"

# Manage plugins
pangu plugin install file-manager

# Switch models
pangu model set gpt-4
pangu model set claude-3.5-sonnet
`

## Documentation

- [Installation Guide](docs/INSTALL.md)
- [Architecture Design](docs/ARCHITECTURE.md)
- [Development Guide](docs/DEVELOPER_GUIDE.md)
- [Contributing Guide](docs/CONTRIBUTING.md)
- [API Reference](docs/API_REFERENCE.md)

## Support

- GitHub Issues: https://github.com/pangu-agent/pangu-agent/issues
- Discord: https://discord.gg/pangu-agent
- WeChat Group: Scan QR code on website

## License

Apache-2.0

---

Made with love by the PanguAgent Team

GitHub: https://github.com/pangu-agent/pangu-agent



