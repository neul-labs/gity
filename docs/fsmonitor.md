# FSMonitor Integration

This document describes how gity integrates with Git's fsmonitor feature to accelerate `git status` and related commands.

## Overview

Git's fsmonitor feature allows an external process to tell Git which files have changed since the last query. Instead of Git scanning every file in the working tree, it asks the fsmonitor "what changed?" and only examines those files.

Gity implements the fsmonitor protocol by:

1. Running a file watcher that tracks all filesystem changes
2. Maintaining a dirty paths cache with generation tokens
3. Responding to Git's fsmonitor queries with only the changed paths

## Protocol

Gity implements **fsmonitor protocol version 2** (Git 2.26+).

### Query Format

Git invokes the fsmonitor helper with:

```
gity fsmonitor-helper <version> <token>
```

- `version`: Protocol version (must be `2`)
- `token`: Opaque token from the previous response (or empty for first query)

### Response Format

The helper outputs NUL-separated data:

```
<new_token>\0<path1>\0<path2>\0...
```

- `new_token`: Token for Git to pass in the next query
- `path1`, `path2`, ...: Relative paths that changed since the previous token

If nothing changed, the response is just:

```
<same_token>\0
```

### Token Semantics

Gity keeps **one dirty-path set per repository** and a single generation
counter, which is the token returned to Git. There is no per-token history.

- Filesystem events only mark paths dirty; they do not bump the generation.
- Each query drains the dirty set, so a path is reported to the next query
  only.
- A query bumps the generation only when it has something to report (the dirty
  set was non-empty, or the caller's token differs from the current
  generation). The response carries that new generation.
- A query with the current generation and an empty dirty set returns no paths
  and the same generation.

Consequently, passing an old token does not return everything since that
token; it returns what has accumulated since the previous query.
