# gity

**Make large Git repositories feel instant.**

Gity is a lightweight, cross-platform daemon that accelerates Git operations on large repositories.

**[Website](https://gity.neullabs.com)** · **[Documentation](https://docs.neullabs.com/gity)** · **[GitHub](https://github.com/neul-labs/gity)**

## Installation

```bash
npm install -g gity
```

## Quick Start

```bash
# Register your large repo (one-time setup)
gity register /path/to/large-repo

# That's it! Git commands are now accelerated
cd /path/to/large-repo
git status  # Fast!
```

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
