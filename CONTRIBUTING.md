# Contributing to Gity

Thank you for your interest in contributing to Gity! This document provides guidelines and information for contributors.

## Finding and claiming work

- Start with the [`good first issue` list](https://github.com/neul-labs/gity/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22). Each one names the files involved and has a **Done when** section, so you know when the PR is finished. `help wanted` issues are larger; `agent-ready` ones are precise enough for a coding agent to pick up from the issue alone.
- Compatibility gaps with git make some of the best first issues: if something behaves differently from git, open an issue with the command, what git does and what gity does.
- **To claim an issue, comment "I'd like to take this".** It is yours for 7 days. If there is no PR or update by then, anyone else may take it. Ask in the issue if you need more time or get stuck.
- One issue per pull request. Link it with `Fixes #N`, say how you tested it, and run the checks CI runs (listed in `AGENTS.md`) before pushing. Bug fixes need a test that failed before the fix.
- Small PRs are reviewed quickly. The organization-wide guide is [neul-labs/.github CONTRIBUTING.md](https://github.com/neul-labs/.github/blob/main/CONTRIBUTING.md).
- Once a PR of yours is merged, you can list yourself in [neul-labs/talent](https://github.com/neul-labs/talent), a directory that links your merged work for people hiring Rust and Python engineers.

## Code of Conduct

By participating in this project, you agree to maintain a respectful and inclusive environment for everyone.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/gity.git`
3. Create a feature branch: `git checkout -b feature/your-feature`
4. Make your changes
5. Run tests and checks (see below)
6. Commit your changes
7. Push to your fork and submit a pull request

## Development Setup

### Prerequisites

- Rust 1.75 or later
- Git 2.37 or later

### Building

```bash
cargo build --all
```

### Running Tests

```bash
cargo test --all
```

## Before Submitting a PR

Please run the following commands and ensure they pass:

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test --all
```

## Pull Request Guidelines

### Branch Naming

- Feature branches: `feature/<topic>`
- Bug fixes: `fix/<topic>`

### PR Process

1. Draft PRs are welcome for early feedback
2. Link to any relevant design docs or architecture sections
3. Every PR requires at least one reviewer familiar with the affected system component (watching, scheduler, IPC, storage)

### What to Include

- Clear description of what the PR does
- Link to any related issues
- Test coverage for new functionality
- Documentation updates if user-facing behavior changes

## Testing Expectations

- **Unit tests**: Focus on deterministic logic - queue ordering, metadata transforms, IPC serialization
- **Integration tests**: Cover async-nng command routing, sled persistence, resource monitor accounting
- Use `tempfile` + fake watchers for filesystem-heavy tests to avoid flakiness

## Documentation

When making changes, please update relevant documentation:

- `README.md` - User-facing behavior changes
- `docs/architecture.md` - System design changes
- `docs/commands.md` - CLI/daemon changes
- `docs/alternatives.md` - Rejected options after evaluation

## Reporting Issues

When filing issues, please include:

- Steps to reproduce
- Logs (`RUST_LOG=info gity daemon run`)
- Platform details (OS, Git version, Rust version)

## Releasing

Maintainers only. Add the release's entries under a new `## [X.Y.Z] - YYYY-MM-DD` heading in `CHANGELOG.md`, bump the version in `crates/gity/Cargo.toml`, and merge that to `main`.
Then tag the merge commit `vX.Y.Z` and push the tag (`git tag vX.Y.Z && git push origin vX.Y.Z`).
The release workflow builds the binaries, creates the GitHub Release with that `CHANGELOG.md` section in its notes, and publishes the packages. It stops before releasing if `CHANGELOG.md` has no section for the tag. See [docs/release-requirements.md](docs/release-requirements.md) for secrets and trusted publishing.

## License

By contributing to Gity, you agree that your contributions will be licensed under the MIT License.

## Questions?

Feel free to open an issue for any questions about contributing.

## Roadmap, labels and mentorship

- All open work is on the public roadmap board: https://github.com/orgs/neul-labs/projects/1
- `good first issue` marks small, self-contained items; `help wanted` marks work the maintainers would welcome; `agent-ready` marks issues that name the files involved and have "Done when" criteria, suitable for a coding agent.
- Comment "I'd like to take this" on an issue to claim it; the claim lapses after 7 days without a PR or update.
- `AGENTS.md` lists the build, test and lint commands and the project layout.
- If you'd like ongoing guidance while you contribute, see the [Open Source Mentorship Programme](https://github.com/orgs/neul-labs/discussions/1).
- Questions are welcome in [Q&A](https://github.com/neul-labs/gity/discussions/categories/q-a).
