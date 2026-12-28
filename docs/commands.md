# Command Reference

All functionality lives in the single `gity` binary. Commands fall into three categories: daemon control, CLI workflows, and tray UX. Gity is configured through environment variables (see `documentation/docs/reference/environment-variables.md`); there is no config file.

## Daemon Subcommands (`gity daemon ...`)

| Command | Description |
| ------- | ----------- |
| `gity daemon run` | Runs the daemon in the foreground (press `Ctrl+C` to exit). |
| `gity daemon start` | Starts the daemon as a detached process; used by installers and `gity tray`. |
| `gity daemon stop` | Signals the running daemon to shut down gracefully (same effect as the tray “Exit” action). |
| `gity daemon oneshot <repo>` | Boots the daemon, services queued jobs for `<repo>`, then exits—handy for CI. |
| `gity daemon health` | Fetches the running daemon's health (repo count, pending jobs, uptime, per-repo generations). |
| `gity daemon metrics` | Prints CPU %, RSS, uptime, per-repo queue depth and spawned/completed/failed job counters, then exits. |
| `gity daemon queue-job <repo> <prefetch\|maintenance>` | Manually enqueues a background job for a repository. |

The daemon tracks CPU, memory, file descriptors, and sled storage size per registered repository. When resource limits are exceeded, low-priority jobs (prefetch, maintenance) are throttled until resources fall below the thresholds.

## CLI Commands

| Command | Description |
| ------- | ----------- |
| `gity register <repo>` | Adds a repository to the registry, kicks off an initial scan, and starts watching it. |
| `gity unregister <repo>` | Removes the repo from the registry, stops watchers, and drops cached metadata. |
| `gity list [--stats]` | Shows every registered repository, health indicators, and optional resource stats when `--stats` is specified (CPU/RSS/pending jobs + per-repo queue depth). |
| `gity status <repo>` | Returns a fast status summary (clean/dirty, changed paths) using cached metadata plus targeted Git verification. |
| `gity changed <repo> [--since <token>]` | Lists files changed since the provided watcher token (defaults to last status token). |
| `gity logs <repo> [--follow] [--limit N]` | Streams structured daemon logs for the repo. `--follow` tails live output; without it, the command prints the most recent entries (default `N=50`). |
| `gity events` | Subscribes to the daemon’s PUB socket and streams watcher notifications until interrupted. |
| `gity prefetch <repo> [--now]` | Enqueues background fetch/maintenance jobs. With `--now`, the job runs immediately instead of queuing. |
| `gity maintain <repo>` | Forces maintenance tasks (commit-graph refresh, GC) regardless of idle timers. |
| `gity health <repo>` | Runs diagnostic checks (sled integrity, watcher tokens, scheduler backlog, resource throttling) and prints a report including the generation token. |
| `gity fsmonitor-helper [version] [token] [--repo <path>]` | Implementation backing `core.fsmonitor`; Git invokes this with the protocol version (`1` or `2`, default `2`) + token, and it emits NUL-separated dirty paths. `--repo` overrides the repo path. |

## Database Subcommands (`gity db ...`)

| Command | Description |
| ------- | ----------- |
| `gity db stats` | Shows database statistics (file sizes and entry counts). |
| `gity db compact` | Compacts database files to reclaim space. |
| `gity db prune-logs [--older-than <days>]` | Prunes old log entries; `--older-than` defaults to `7` days. |

## System Tray

| Command | Description |
| ------- | ----------- |
| `gity tray` | Launches the cross-platform tray icon. The tray menu contains: |
|             | **Info** – opens a window summarizing registered repos, watcher health, queue depths, and resource usage. |
|             | **Exit** – equivalent to `gity daemon stop`; shuts down the daemon and removes the tray icon. |
