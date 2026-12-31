<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/img/crabpulse-logo-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/img/crabpulse-logo-light.svg">
  <img alt="CrabPulse" src="docs/assets/img/crabpulse-logo-light.svg">
</picture>

**Break it. Detect it. Recover.**

[![CI](https://github.com/jminjares4/crabpulse/actions/workflows/ci.yml/badge.svg)](https://github.com/jminjares4/crabpulse/actions/workflows/ci.yml)
[![Docs](https://github.com/jminjares4/crabpulse/actions/workflows/docs.yml/badge.svg)](https://jminjares4.github.io/crabpulse/)
![Rust](https://img.shields.io/badge/built%20with-Rust-E65D2F?logo=rust)
[![License: MIT](https://img.shields.io/badge/license-MIT-535A63)](LICENSE)
![Status](https://img.shields.io/badge/status-early%20development-yellow)

CrabPulse is a terminal simulator for fault detection, isolation and
recovery (FDIR) on a flight vehicle.

I'm building it to learn Rust, starting with individual sensors and
gradually working toward a complete fault management simulator.

## Status

Early development. The Cargo project and CI are configured.
Sensor simulation and fault detection are under development.

## How it works

The first release will simulate three sensors:

- Gyroscope
- Battery voltage
- Motor temperature

Each sensor will have its own operating limits and fault detector.
Faults can be injected independently to observe how the vehicle responds.

An example scenario:

1. All three sensors are healthy. The vehicle is Nominal.
2. The gyro produces three consecutive out-of-range readings.
   The vehicle enters Degraded mode.
3. The battery voltage freezes for ten identical readings.
   The vehicle enters Safe mode.
4. A manual reset returns the vehicle to Nominal.

All sensors, faults and recovery actions are simulated.

See the [design document](docs/design.md) for sensor limits,
fault detection rules and vehicle modes.

## Roadmap

| Version | Objective | Status |
| --- | --- | --- |
| v0.9.0 | Sensor simulation and fault detection | In progress |
| v1.0.0 | Interactive terminal dashboard | Planned |
| v1.1.0 | Fault isolation and recovery | Planned |
| v1.2.0 | Navigation diagnostics | Planned |
| v1.3.0 | Scenario testing and verification | Planned |

See the [full roadmap](docs/roadmap.md) for development progress.

## Building from source

Install Rust using [rustup](https://rustup.rs).

```sh
git clone https://github.com/jminjares4/crabpulse
cd crabpulse
cargo run
```

## Testing

```sh
cargo test
```

## Documentation

- [Documentation site](https://jminjares4.github.io/crabpulse/)
- [Getting started](docs/getting-started.md)
- [Design](docs/design.md)
- [Roadmap](docs/roadmap.md)

### Preview documentation locally

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install zensical
zensical serve
```

## Limitations

CrabPulse is an educational simulator. Sensor limits, fault thresholds,
vehicle modes and recovery policies are simplified for simulation.

CrabPulse is not flight-qualified software.

## License

[MIT](LICENSE)