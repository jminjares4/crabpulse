![CrabPulse](docs/assets/img/crabpulse-logo-light.svg#gh-light-mode-only)
![CrabPulse](docs/assets/img/crabpulse-logo-dark.svg#gh-dark-mode-only)

**Take the pulse of your sensor data.**

[![CI](https://github.com/jminjares4/crabpulse/actions/workflows/ci.yml/badge.svg)](https://github.com/jminjares4/crabpulse/actions/workflows/ci.yml)
[![Docs](https://github.com/jminjares4/crabpulse/actions/workflows/docs.yml/badge.svg)](https://jminjares4.github.io/crabpulse/)
![Rust](https://img.shields.io/badge/built%20with-Rust-E65D2F?logo=rust)
![License: MIT](https://img.shields.io/badge/license-MIT-535A63)
![Status](https://img.shields.io/badge/status-early%20development-yellow)

CrabPulse is a command-line tool, written in Rust, that reads a sensor log and tells you
whether the data looks healthy. It's meant to be the quick check you run before you trust
a log: which channels look fine, which don't, and what's wrong with them.

It's also how I'm learning Rust, so it grows one version at a time.

## Status

Early. The project is set up (build, CI, docs site), and v0.1 is in progress.
Right now `cargo run` doesn't do anything useful yet. The [roadmap](#roadmap) shows what's
planned and what works.

## What it will check

| Check | What it looks for |
| --- | --- |
| Stuck | A channel that stops changing and repeats the same value |
| Spikes | Values far outside the channel's normal range |
| Gaps | Missing samples in the time column |
| Drift | A slow, steady creep across the whole log (v0.2) |
| Bad values | Empty or unreadable cells, reported with line numbers (v0.2) |

Each channel will get a health score from 0 to 100, plus an overall score for the file.

## Input files

| Format | Description | Planned for |
| --- | --- | --- |
| `.csv` | A header row with channel names, time in seconds in the first column, numbers in the rest | v0.1 |
| `.pak` | Binary packet logs, with the packet layout described in a small TOML file | v0.4 |

A CSV that CrabPulse can read looks like this:

```csv
time,gyro_x,gyro_y,accel_z,temp
0.00,0.12,-0.03,9.81,24.1
0.01,0.11,-0.02,9.80,24.1
```

## Building from source

You need Rust, which you can install from [rustup.rs](https://rustup.rs).

```sh
git clone https://github.com/jminjares4/crabpulse
cd crabpulse
cargo build
cargo run -- samples/imu.csv
```

## Project layout

```text
crabpulse/
├── src/            Rust source
├── samples/        Example sensor logs to test with
├── docs/           Documentation site (Zensical)
├── .github/        CI, docs and release workflows
├── Cargo.toml
└── zensical.toml
```

## Roadmap

| Version | What's coming | Status |
| --- | --- | --- |
| v0.1 | Read a CSV log, check each channel for stuck values, spikes and gaps, give it a health score | In progress |
| v0.2 | Handle messy files, detect drift, save reports | Planned |
| v0.3 | Automated tests, a proper command-line interface, downloadable binaries | Planned |
| v0.4 | Binary `.pak` packet logs | Planned |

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