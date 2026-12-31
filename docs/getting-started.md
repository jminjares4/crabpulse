# Getting started

## Prerequisites

- [Git](https://git-scm.com/)
- [Rust and Cargo](https://rustup.rs/)

Verify your installation:

```sh
git --version
rustc --version
cargo --version
```

## Clone the repository

```sh
git clone https://github.com/jminjares4/crabpulse
cd crabpulse
```

## Build and run

```sh
cargo run
```

CrabPulse is in early development. The simulation engine is planned
for v0.9.0, followed by the interactive terminal dashboard in v1.0.0.

## Run tests

```sh
cargo test
```

## Development checks

Run the same checks used by CI:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Keyboard controls

Planned for v1.0.0.

| Key | Action |
| --- | --- |
| `↑` / `↓` | Select a sensor |
| `o` | Inject an out-of-range fault |
| `f` | Freeze the selected sensor |
| `c` | Clear the selected injection |
| `r` | Reset the simulation |
| `-` / `+` | Decrease or increase the update rate |
| `q` | Quit |

Available update rates: 1, 2, 5, 10, 20 and 50 Hz.

## First simulation

Planned for v1.0.0.

### 1. Start the simulator

Run `cargo run` and verify that all three sensors are Healthy
and the vehicle is Nominal.

### 2. Inject an out-of-range fault

Select the gyroscope and press `o`.

- The first out-of-range reading sets the sensor to Suspect.
- The third consecutive out-of-range reading sets it to Faulted.
- The vehicle enters Degraded mode.

### 3. Clear the injection

Press `c` to restore normal gyroscope readings.

The fault remains latched and the vehicle stays in Degraded mode.

### 4. Inject a stuck fault

Select the battery voltage sensor and press `f`.

- The reading remains constant.
- The tenth identical reading triggers a Stuck fault.
- The vehicle enters Safe mode.

### 5. Reset the simulation

Press `r` to clear all injections, faults and reading histories.

All sensors return to Healthy and the vehicle returns to Nominal.

### 6. Exit

Press `q` to quit.

## Further reading

- [Design](design.md) — Sensor limits, fault detection and vehicle modes
- [Roadmap](roadmap.md) — Development progress and planned releases