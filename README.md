<div align="center">

<img src="docs/screenshots/icon.png" width="128" height="128" alt="RepoLens icon">

# RepoLens

**Explore any GitHub or GitLab repository without cloning it.**

Paste a link and you get the commit graph, branches and tags, the file tree with syntax
highlighting, diffs, pull/merge requests and issues. It is read-only and reads straight from the
hosting APIs. RepoLens is a native desktop app for macOS and Windows, written in Rust on
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework behind the Zed editor.

[![CI](https://github.com/baku01/RepoLens/actions/workflows/ci.yml/badge.svg)](https://github.com/baku01/RepoLens/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/baku01/RepoLens?sort=semver&label=release)](https://github.com/baku01/RepoLens/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/baku01/RepoLens/total?label=downloads)](https://github.com/baku01/RepoLens/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
<br>
![macOS](https://img.shields.io/badge/macOS-arm64%20%7C%20x86__64-000000?logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-x64-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![GPUI](https://img.shields.io/badge/UI-GPUI-7C5CFF)

**English** · [Português](README.pt-BR.md)

[Download](#installation) · [Features](#features) · [Usage](#usage) · [Shortcuts](#keyboard-shortcuts) · [Development](#development)

<img src="docs/screenshots/graph.png" alt="Commit graph with branches, tags and the commit details panel" width="900">

</div>

## Screenshots

| Diff | Files |
|---|---|
| <img src="docs/screenshots/diff.png" alt="Commit diff with syntax highlighting" width="440"> | <img src="docs/screenshots/files.png" alt="File tree and syntax-highlighted code viewer" width="440"> |
| Unified or side-by-side commit and PR diffs, with intra-line change marks. | Lazy file tree, fuzzy finder and syntax highlighting for about 200 languages. |

*The screenshots show RepoLens browsing its own repository.*

## Features

| Area | What you get |
|---|---|
| **Open anything** | `https://github.com/o/r`, `…/tree/<branch>/<path>`, `…/blob/…`, `…/commit/<sha>`, `…/pull/1`, GitLab `…/-/…` URLs (nested groups too), `git@host:o/r.git`, `ssh://…`, whole `git clone …` lines, or just `owner/name`. Also works from a command-line argument and from `repo-atlas://open?url=…` deep links. |
| **Workspace** | Tabs, recent repositories, favorites, and session restore. |
| **Commit graph** | Lane layout in 10 colors with merge nodes and branch/tag chips. You can show several branches at once and *show* or *solo* each one. Filter by message, author or SHA, move with the keyboard, and load older commits on demand. |
| **Files** | Lazy directory tree and a fuzzy **quick finder** (`Ctrl/Cmd+P`). Syntax highlighting for about 200 languages, **soft wrap** for long or minified lines (`Alt+Z`), binary detection, a big-file guard, and copy path / open in browser. |
| **Diffs** | Unified or side-by-side, intra-line change marks, rename badges, commit diffs and PR/MR file lists. |
| **Reviews & issues** | GitHub pull requests, GitLab merge requests and issues, with Open / Closed / All filters and a details panel. |
| **Self-hosted** | GitHub Enterprise Server and self-managed GitLab (*Settings → Self-hosted servers*). |
| **API-friendly** | ETag conditional requests (they don't count against GitHub's quota), a response cache, retries, a live "API remaining" indicator, and one token per host. `GITHUB_TOKEN` and `GITLAB_TOKEN` are read too. |
| **Safe updates** | Checks GitHub Releases, verifies SHA-256 **and** an Ed25519 signature, then replaces the app in place. Modes: *Automatic*, *Notify only* or *Off*. |
| **Look & feel** | Dark and light themes, a choice of interface and code fonts, and an animated ASCII home screen. |

What's planned is in [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Installation

Download the archive for your platform from the
[**latest release**](https://github.com/baku01/RepoLens/releases/latest):

| Platform | File |
|---|---|
| macOS, Apple Silicon | `repo-atlas-vX.Y.Z-macos-aarch64.zip` |
| macOS, Intel | `repo-atlas-vX.Y.Z-macos-x86_64.zip` |
| Windows x64 | `repo-atlas-vX.Y.Z-windows-x86_64.zip` |

Each release also ships `SHA256SUMS.txt` and its Ed25519 signature `SHA256SUMS.txt.sig`.

### macOS

1. Unzip the file and move **RepoLens.app** to `/Applications`.
2. The builds are ad-hoc signed, not notarized, so Gatekeeper blocks the first launch. Allow it
   once in *System Settings → Privacy & Security → Open Anyway*, or run:

   ```sh
   xattr -dr com.apple.quarantine /Applications/RepoLens.app
   ```

Updates installed by the app itself don't need this step.

### Windows

Unzip the file and run `repo-atlas.exe`. The executable isn't code-signed yet, so SmartScreen may
warn you on the first run: choose *More info → Run anyway*.

## Usage

1. Paste a repository address into the home screen and press `Enter`. Any of the forms in
   [Features](#features) works, including a link straight to a file, commit or pull request.
2. Use the **Graph**, **Files**, **Pull requests** and **Issues** tabs to browse. Click a commit to
   open its details and changed files, then open a file to see its diff.
3. Switch branches and tags from the **References** sidebar, or tick several branches to compare
   them in the same graph.

### Private repositories and rate limits

Without a token, GitHub allows 60 API requests per hour. Sign in from **Settings**, or set an
environment variable, to raise the limit and to see private repositories:

```sh
export GITHUB_TOKEN=ghp_…     # github.com / GitHub Enterprise
export GITLAB_TOKEN=glpat-…   # gitlab.com / self-managed GitLab
```

Tokens are stored per host. Hosts under *Settings → Self-hosted servers* get their own token.

## Keyboard shortcuts

Use `Cmd` on macOS and `Ctrl` on Windows.

| Shortcut | Action |
|---|---|
| `Cmd/Ctrl+T` | New tab (home) |
| `Cmd/Ctrl+W` | Close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Cmd/Ctrl+P` | Find a file in the current ref |
| `Cmd/Ctrl+F` | Focus the commit filter |
| `Cmd/Ctrl+R` | Refresh the repository |
| `Alt+Z` | Toggle line wrap in the code viewer |
| `Cmd/Ctrl+,` | Settings |
| `↑` / `↓` | Move the commit selection in the graph |
| `Esc` | Close the finder or diff |
| `Cmd/Ctrl+Q` | Quit |

## Development

### Build policy: nothing is compiled locally

All compiling, linting, testing and packaging happens in **GitHub Actions**. A local machine only
needs a text editor and `git`. Push a branch or open a pull request, and CI does the rest.

* [`ci.yml`](.github/workflows/ci.yml): `cargo fmt`, clippy (`-D warnings` on the engine), tests,
  type-checking of the GPUI app on macOS and Windows, and dependency advisories (`cargo deny`).
* [`release.yml`](.github/workflows/release.yml): [release-please](https://github.com/googleapis/release-please)
  keeps a release PR up to date from [Conventional Commits](https://www.conventionalcommits.org).
  Merging that PR tags the release, builds macOS (arm64 + x86_64) and Windows (x64), signs
  `SHA256SUMS.txt`, and publishes the archives the in-app updater downloads.

The full release process is in [`docs/RELEASING.md`](docs/RELEASING.md).

### Project layout

```
crates/atlas-core    engine: URL parsing, GitHub/GitLab providers, HTTP cache, graph layout,
                     diff, highlighting, ASCII cinema, settings, updater
crates/atlas-app     GPUI application (binary `repo-atlas`)
crates/atlas-tools   `atlas-sign`, the Ed25519 signer used by the release workflow
docs/                architecture, GPUI notes, release guide, roadmap
packaging/ scripts/  macOS bundle template, icon generator, packaging scripts
```

More reading: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) · [`docs/GPUI.md`](docs/GPUI.md)

### Contributing

Issues and pull requests are welcome. Please use
[Conventional Commits](https://www.conventionalcommits.org) (`feat:`, `fix:`, `chore:` …) for your
commit messages, since they drive the changelog and versioning. Make sure CI is green before you ask
for a review.

## License

Apache-2.0. See [`LICENSE`](LICENSE).
GPUI is Apache-2.0 (Zed Industries). The text input is based on GPUI's `examples/input.rs`.
