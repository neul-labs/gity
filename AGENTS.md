# AGENTS.md

Notes for coding agents (and humans) working on gity, a cross-platform daemon that keeps Git operations responsive in very large repositories.

## Commands

These match `.github/workflows/ci.yml`.

```sh
cargo fmt --all -- --check                           # format check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --all-targets
cargo test --all                                     # CI runs this on Linux, macOS and Windows
cargo test -p gity-daemon                            # one crate
cargo audit                                          # dependency advisories (CI lint job)
```

On Linux, building the whole workspace needs the tray UI's system libraries:
`sudo apt-get install -y libgtk-3-dev libappindicator3-dev libxdo-dev`. Only `gity-tray` (an optional `tray` feature of the `gity` crate) needs them, so `cargo test -p <crate>` for any other crate works without them.

## Layout

- `crates/gity`: the `gity` binary (`src/main.rs`), daemon launcher, status cache, and the end-to-end tests in `tests/integration_test.rs`.
- `crates/gity-cli`: CLI argument parsing and command definitions.
- `crates/gity-daemon`: the background daemon: file watching, caching, scheduling Git maintenance, logs and metrics.
- `crates/gity-git`: Git operations.
- `crates/gity-ipc`: IPC protocol and message types between CLI and daemon, plus path validation.
- `crates/gity-storage`: persistent storage on sled.
- `crates/gity-watch`: cross-platform file watcher (inotify, FSEvents, ReadDirectoryChangesW).
- `crates/gity-tray`: system tray UI, enabled in the `gity` binary by the `tray` feature.
- `docs/`: architecture, commands, fsmonitor notes. `documentation/`: the mkdocs site.
- `packages/`, `packaging/`, `dist/`: distribution packaging (Homebrew, npm, PyPI, deb, snap, Chocolatey and others).
- `demo/`: a separate demo crate, excluded from the workspace.

## Conventions

- Keep CLI behaviour consistent across Linux, macOS and Windows. Put platform-specific code behind `cfg(target_os = ...)` and keep the tests passing on all three.
- IPC message types live in `gity-ipc`. Changing them changes the protocol between CLI and daemon, so update both sides in the same PR.
- Update `docs/commands.md` when CLI or daemon commands change, and `docs/architecture.md` for design changes.
- Tests should use temporary directories (`tempfile`) and must not touch the user's real gity data directory.

## Do not touch

- `README.md` performance claims and install instructions; they are being revised separately.
- `.github/workflows/release.yml` and the packaging directories unless the issue is about releases; publishing uses maintainer secrets.
- The `version-check` job in `ci.yml`, which tags releases when the version in `crates/gity/Cargo.toml` changes. Do not bump versions in a PR.

## Picking work

- Look for issues labelled [`agent-ready`](https://github.com/neul-labs/gity/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready): they name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/neul-labs/projects/1
- Comment on the issue to claim it, keep the PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow.
