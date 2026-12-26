![CrabPulse](docs/assets/img/crabpulse-logo-light.svg#gh-light-mode-only)
![CrabPulse](docs/assets/img/crabpulse-logo-dark.svg#gh-dark-mode-only)

**Take the pulse of your sensor data.**

[![CI](https://github.com/jminjares4/crabpulse/actions/workflows/ci.yml/badge.svg)](https://github.com/jminjares4/crabpulse/actions/workflows/ci.yml)
[![Docs](https://github.com/jminjares4/crabpulse/actions/workflows/docs.yml/badge.svg)](https://jminjares4.github.io/crabpulse/)
![Rust](https://img.shields.io/badge/built%20with-Rust-E65D2F?logo=rust)
![License: MIT](https://img.shields.io/badge/license-MIT-535A63)
![Status](https://img.shields.io/badge/status-early%20development-yellow)

CrabPulse is a terminal simulator for fault detection, isolation and recovery (FDIR) on a flight
vehicle. It's also how I'm learning Rust, so it grows one version at a time.

## Status

Early. `cargo run` doesn't do anything useful yet.

## Roadmap
See the [full roadmap](docs/roadmap.md) for progress.

| Version | What's coming | Status |
| --- | --- | --- |
| v1.0 | Detect sensor faults and show them live | In progress |
| v1.1 | Find the cause and recover | Planned |
| v1.2 | GPS jamming and spoofing | Planned |

## Building from source

You need Rust, which you can install from [rustup.rs](https://rustup.rs).

```sh
git clone https://github.com/jminjares4/crabpulse
cd crabpulse
cargo run
```

## Documentation

The docs site is at [jminjares4.github.io/crabpulse](https://jminjares4.github.io/crabpulse/).
To preview it locally:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install zensical
zensical serve
```

## License

[MIT](LICENSE)