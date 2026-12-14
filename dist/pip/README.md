# gity

**Make large Git repositories feel instant.**

Gity is a lightweight, cross-platform daemon that accelerates Git operations on large repositories.

**[Website](https://gity.neullabs.com)** · **[Documentation](https://docs.neullabs.com/gity)** · **[GitHub](https://github.com/neul-labs/gity)**

## Installation

```bash
pip install gity
```

## Quick Start

```bash
# Register your large repo (one-time setup)
gity register /path/to/large-repo

# That's it! Git commands are now accelerated
cd /path/to/large-repo
git status  # Fast!
```

## How It Works

Gity runs a background daemon that:

1. **Watches your files** — Detects changes instantly via OS-native file watchers
2. **Tells Git what changed** — Implements Git's fsmonitor protocol
3. **Keeps objects fresh** — Runs `git maintenance` during idle periods
4. **Caches results** — Remembers status results and serves them instantly

## Commands

| Command | Description |
|---------|-------------|
| `gity register <path>` | Start accelerating a repository |
| `gity unregister <path>` | Stop accelerating and clean up |
| `gity list` | Show registered repos |
| `gity health <path>` | Detailed diagnostics |
| `gity daemon start` | Start daemon in background |
| `gity daemon stop` | Stop daemon gracefully |

## Documentation

See [GitHub](https://github.com/neul-labs/gity) for full documentation.

## Part of the Neul Labs toolchain

Explore the rest of the Neul Labs developer tools:

| Project | Description |
| --- | --- |
| [rjest](https://github.com/neul-labs/rjest) | A blazing-fast, Jest-compatible test runner with a warm Rust daemon. |
| [rpytest](https://github.com/neul-labs/rpytest) | Run your pytest suite faster. Change nothing. |
| [rninja](https://github.com/neul-labs/rninja) | Drop-in Ninja replacement with built-in caching. |
| [stkd](https://github.com/neul-labs/stkd) | Stacked diffs for GitHub and GitLab. |
| [grite](https://github.com/neul-labs/grite) | The issue tracker that lives in your repo. Built for AI agents. |

Learn more at [neullabs.com](https://www.neullabs.com).

## License

MIT
