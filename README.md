# fuzzyctl

A small fuzzy file finder with a preview pane, written in Rust with no external dependencies.

`fuzzyctl` walks a directory tree, ranks paths against a fuzzy query, and prints the
best matches together with a numbered preview of the top hit. It is meant to be
piped, scripted, and extended: exit codes are stable, output is plain text, and
shell completions live in `contrib/completions/`.

## Demo

![fuzzyctl demo](docs/demo.gif)

> The GIF placeholder above is reserved for a terminal recording of
> `fuzzyctl --root src main` showing the ranked list and preview pane.

## Install

Requires Rust 1.70 or newer.

```sh
cargo install --git https://github.com/mihit1120/fuzzyctl
```

Or build from a checkout:

```sh
cargo build --release
./target/release/fuzzyctl --help
```

## Usage

```sh
# Fuzzy-match paths under the current directory
fuzzyctl main

# Search another tree and show more results
fuzzyctl --root ~/code/blog post --limit 25

# Longer preview, or no preview at all
fuzzyctl --preview-lines 30
fuzzyctl --no-preview rfc
```

Options:

| Flag | Default | Meaning |
| --- | --- | --- |
| `--root <dir>` | `.` | Directory tree to walk (hidden files and `target/`, `node_modules/` are skipped) |
| `--limit <n>` | `15` | Maximum number of matches to print |
| `--preview-lines <n>` | `12` | Lines shown in the preview of the top match |
| `--no-preview` | off | Skip the preview pane |
| `-h`, `--help` | | Print usage |
| `-V`, `--version` | | Print version |

Scoring rewards consecutive characters and matches at path boundaries
(`/`, `_`, `-`, `.`), then prefers shorter paths. An empty query lists every
discovered file in sorted order.

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | At least one match was printed |
| `1` | No path matched the query |
| `2` | Invalid command line usage |
| `3` | I/O error (for example `--root` is not a directory) |

### Completions

Bash and Zsh completion scripts are provided under `contrib/completions/`:

```sh
# Bash
source contrib/completions/fuzzyctl.bash

# Zsh
mkdir -p ~/.zsh/completions
cp contrib/completions/fuzzyctl.zsh ~/.zsh/completions/_fuzzyctl
```

## Layout

```
Cargo.toml          crate metadata
src/main.rs         CLI argument parsing, directory walk, ranking, exit codes
src/matcher.rs      fuzzy subsequence scoring
src/preview.rs      bounded file preview with line numbers and binary detection
contrib/completions shell completions for bash and zsh
LICENSE             MIT
```

## License

MIT, see [LICENSE](LICENSE).
