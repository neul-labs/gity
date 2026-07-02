# gity-cli

**Make large Git repositories feel instant — install via npm.**

[![NPM Version](https://img.shields.io/npm/v/gity-cli)](https://www.npmjs.com/package/gity-cli)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](https://github.com/neul-labs/gity/blob/main/LICENSE)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-blue)](https://github.com/neul-labs/gity)

**[Website](https://gity.neullabs.com)** · **[Documentation](https://docs.neullabs.com/gity)** · **[GitHub](https://github.com/neul-labs/gity)**

## What is gity?

Gity is a lightweight, cross-platform daemon that accelerates Git operations on large repositories. It watches your files, maintains warm caches, and runs background maintenance so `git status` stays fast even in repos with millions of files.

This npm package is a thin wrapper that downloads the correct pre-built native binary for your platform on install.

## Installation

```bash
npm install -g gity-cli
```

Or with npx (no install required):

```bash
npx gity-cli register /path/to/large-repo
```

## Quick Start

```bash
# Register your large repo (one-time setup)
gity register /path/to/large-repo

# Git commands are now accelerated
cd /path/to/large-repo
git status  # Fast!
```

## Supported Platforms

| Platform | Architecture | Status |
|----------|--------------|--------|
| Linux    | x64, arm64   | Supported |
| macOS    | x64, arm64   | Supported |
| Windows  | x64          | Supported |

## Commands

| Command | Description |
|---------|-------------|
| `gity register <path>` | Start accelerating a repository |
| `gity unregister <path>` | Stop accelerating and clean up |
| `gity list` | Show registered repos |
| `gity status <path>` | Fast status summary |
| `gity health <path>` | Detailed diagnostics |
| `gity daemon start/stop` | Control the background daemon |

## Requirements

- Node.js 14+
- Git 2.37+
- Linux, macOS, or Windows

## Links

- [Source Code](https://github.com/neul-labs/gity)
- [Releases](https://github.com/neul-labs/gity/releases)
- [Issues](https://github.com/neul-labs/gity/issues)
- [Changelog](https://github.com/neul-labs/gity/releases)

## Part of the Neul Labs toolchain

Explore the rest of the Neul Labs developer tools:

| Project | Description |
| --- | --- |
| [rjest](https://github.com/neul-labs/rjest) | A blazing-fast, Jest-compatible test runner — 100x faster warm runs. |
| [rpytest](https://github.com/neul-labs/rpytest) | Run your pytest suite faster. Change nothing. |
| [rninja](https://github.com/neul-labs/rninja) | Drop-in Ninja replacement with built-in caching. |
| [stkd](https://github.com/neul-labs/stkd) | Stacked diffs for GitHub and GitLab. |
| [grite](https://github.com/neul-labs/grite) | The issue tracker that lives in your repo. Built for AI agents. |

Learn more at [neullabs.com](https://www.neullabs.com).

## License

MIT
