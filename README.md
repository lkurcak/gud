# gud

[![crates.io](https://img.shields.io/crates/v/gud.svg)](https://crates.io/crates/gud)
[![Release](https://github.com/lkurcak/gud/actions/workflows/release.yml/badge.svg)](https://github.com/lkurcak/gud/actions/workflows/release.yml)
[![License](https://img.shields.io/crates/l/gud.svg)](#license)

Interactive git helper.

## Install

```sh
brew install lkurcak/tap/gud
```

or, on Windows,

```sh
winget install lkurcak.gud
```

or

```sh
cargo install gud
```

or download a prebuilt binary from the [releases page](https://github.com/lkurcak/gud/releases).

## Usage

```sh
gud branch  # (aliases: b, switch) interactively switch to or delete local branches
gud log     # (alias: l) browse commits; tag, soft/hard reset or edit a commit message
```

### Background fetch

While `gud branch` or `gud log` is open, gud runs `git fetch --all` in the background, once at
start and then every 30 seconds, so remote branches stay current. It never prompts for
credentials: a remote that needs a password typed is skipped. To turn it off, pass `--no-fetch`,
or run `git config gud.autoFetch false` (with `--global` for every repository).
`git config gud.fetchInterval <seconds>` changes the interval; `0` fetches once, at start.

## Privacy

gud collects nothing and sends nothing anywhere. Its only network traffic is the background
fetch from your repository's own remotes. See the [privacy policy](PRIVACY.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
