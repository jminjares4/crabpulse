# CrabPulse Roadmap

Work through one box at a time. Commit each working change.
Combine adjacent steps when they need each other to compile.

Use the Rust standard library through Stage 14. Check the output manually
in Stages 1–3. After Stage 4, add tests with each change in behavior.

## v0.9.0 — Simulation and fault detection

### 0. Setup

- [x] Initialize the Cargo project
- [x] Verify `cargo run` and `cargo test`
- [x] Configure CI to run formatting checks, Clippy and tests

### 1. Range check

- [x] Review functions, parameters and return values
- [x] Write `is_out_of_range` in `main.rs`, call it and print the result
- [x] Check readings below, within and above the gyro limits of -20 to 20 deg/s
- [x] Verify that both endpoints are valid
- [x] Treat NaN and both infinities as out of range

### 2. One sensor

- [x] Define a `Sensor` struct in `main.rs` with a name, unit, limits and reading
- [x] Create a gyro and print its reading with units
- [x] Add a constructor
- [x] Add a method to update the reading
- [x] Reuse the range check to report whether the reading is valid

### 3. Simulated readings

- [x] Update and print the gyro reading 20 times in a loop
- [x] Add a short delay between readings
- [x] Use a fixed sequence of small offsets to simulate repeatable noise
- [x] Try three out-of-range readings in a row
- [x] Repeat one valid reading ten times to simulate a frozen gyro

### 4. First unit tests

- [x] Learn how Rust runs a test and how assertions report failures
- [x] Write one test for a valid reading in `main.rs` and run it with `cargo test`
- [x] Change the expected result, read the failure and restore the correct expectation
- [x] Test both endpoints and a value beyond each one
- [x] Test NaN and both infinities
- [x] Test sensor creation and reading updates

### 5. Modules

- [ ] Learn how packages, crates, `mod`, `pub` and `use` fit together
- [ ] Move the range check and its tests into `src/checks.rs` and call it from `main.rs`
- [ ] Move the sensor and its tests into `src/sensor.rs` and update the imports
- [ ] Expose both modules through `src/lib.rs` and use the library from `main.rs`
- [ ] Verify that the output and test results are unchanged

### 6. Sensor validation

- [ ] Learn how `Result` represents success and failure
- [ ] Reject non-finite limits in the constructor
- [ ] Require the minimum to be less than the maximum
- [ ] Handle sensor creation errors in `main.rs`
- [ ] Test valid, equal, reversed and non-finite limits

### 7. Out-of-range detection

- [ ] Define Healthy, Suspect and Faulted in `src/detection.rs`
- [ ] Create a fault detector that starts Healthy
- [ ] Count consecutive out-of-range readings
- [ ] Set Suspect on the first bad reading and keep it through the second
- [ ] Return to Healthy and clear the count if a valid reading arrives before the third
- [ ] Latch Faulted on the third consecutive bad reading
- [ ] Add a manual reset that returns the detector to Healthy
- [ ] Test two bad readings followed by a good one
- [ ] Test three consecutive bad readings
- [ ] Test that a good reading after a fault leaves it latched until reset
- [ ] Print the gyro state alongside each reading

### 8. Stuck detection

- [ ] Use `Option` to track the previous reading
- [ ] Count identical readings separately from out-of-range readings
- [ ] Count the first reading as 1 and restart at 1 when the value changes
- [ ] Define the fault types OutOfRange and Stuck
- [ ] Verify that nine identical valid readings leave the sensor Healthy
- [ ] Latch Stuck on the tenth identical valid reading
- [ ] Record the first fault type and preserve it until reset
- [ ] Test that ten identical invalid readings latch OutOfRange on the third and keep it through the tenth
- [ ] Verify that a second fault cannot overwrite the first latched fault
- [ ] Clear the fault type, previous reading and both counters on reset
- [ ] Test detection again after reset
- [ ] Freeze the gyro and verify detection

### 9. Multiple sensors

- [ ] Add a battery voltage sensor using the limits in [design.md](design.md)
- [ ] Add a motor temperature sensor
- [ ] Pair each sensor with its own detector
- [ ] Store the three pairs in a `Vec`
- [ ] Update and print all readings and states in one loop
- [ ] Verify that a gyro fault leaves the other two sensors Healthy

### 10. Vehicle modes

- [ ] Define Nominal, Degraded and Safe in `src/vehicle.rs`
- [ ] Choose the mode from the number of Faulted sensors
- [ ] Test all four possible fault counts
- [ ] Verify that Suspect sensors are excluded
- [ ] Print the mode after all three sensors update

| Faulted sensors | Vehicle mode |
| --- | --- |
| 0 | Nominal |
| 1 | Degraded |
| 2–3 | Safe |

### 11. Simulation

- [ ] Move sensor initialization into `src/simulation.rs`
- [ ] Advance all sensors and detectors once per tick, keeping delays in `main.rs`
- [ ] Track the simulation tick count
- [ ] Update the vehicle mode once at the end of each tick
- [ ] Reset all sensors and detectors and return the vehicle to Nominal
- [ ] Verify that replaying the same readings produces the same states without delays

### 12. Fault injection

- [ ] Define the available fault injections
- [ ] Select a sensor and force its readings out of range
- [ ] Freeze a selected sensor at its current reading
- [ ] Track each sensor's active injection separately
- [ ] Clear an injection without clearing a latched fault
- [ ] Clear all injections on simulation reset
- [ ] Test two simultaneous injections and a full reset

### 13. Integration testing

- [ ] Learn how integration tests use the library's public interface
- [ ] Add a test under `tests/` that runs a fault-free simulation
- [ ] Inject a gyro range fault and verify Nominal for two ticks, then Degraded on the third
- [ ] Clear the injection and verify that the gyro stays Faulted
- [ ] Freeze the battery after a new valid reading, counting that reading as the first
- [ ] Verify that the vehicle remains Degraded through nine identical battery readings
- [ ] Verify that the tenth identical battery reading triggers Stuck and changes the vehicle to Safe
- [ ] Reset and verify Nominal, three Healthy sensors and no active injections
- [ ] Run the complete scenario in CI without a terminal or real-time delays

### 14. Reading history

- [ ] Use `VecDeque` in `src/history.rs`
- [ ] Store the simulation tick, reading, sensor state and fault type
- [ ] Limit each sensor's history to 60 entries
- [ ] Verify that entry 61 replaces the oldest and preserves the order
- [ ] Give each sensor its own history
- [ ] Store one entry per simulation tick
- [ ] Verify that historical states remain unchanged when a sensor changes state
- [ ] Clear all histories on reset and test the result
- [ ] Verify that all unit and integration tests pass
- [ ] Set the crate version to 0.9.0 and tag the release `v0.9.0`

## v1.0.0 — Interactive terminal dashboard

### 15. Terminal dashboard

- [ ] Learn how to add dependencies with Cargo
- [ ] Add Ratatui and Crossterm
- [ ] Open a blank screen, quit with `q` and restore the terminal
- [ ] Display the gyro reading and unit
- [ ] Display the battery voltage and motor temperature
- [ ] Show each sensor's state and fault type
- [ ] Display the vehicle mode
- [ ] Color each sensor state
- [ ] Refresh without keyboard input
- [ ] Move rendering into `src/ui.rs`
- [ ] Verify that redrawing never advances the simulation

### 16. Controls

- [ ] Select a sensor with the arrow keys
- [ ] Highlight the selected sensor
- [ ] Add a key to inject an out-of-range fault
- [ ] Add a key to freeze the selected sensor
- [ ] Add a key to clear the selected injection
- [ ] Add a key to reset the simulation
- [ ] Add keys to adjust the update rate
- [ ] Display the current update rate
- [ ] Display active fault injections
- [ ] Display keyboard controls

### 17. Charts

- [ ] Draw the gyro chart
- [ ] Draw the battery voltage chart
- [ ] Draw the motor temperature chart
- [ ] Label the axes and units
- [ ] Display sensor limits
- [ ] Indicate historical fault states on the charts
- [ ] Update charts after each simulation tick
- [ ] Verify that out-of-range readings remain visible
- [ ] Verify that charts clear on reset

### 18. Release

- [ ] Verify keyboard controls
- [ ] Verify terminal cleanup on exit
- [ ] Verify behavior when resizing the terminal
- [ ] Confirm that CI passes on a clean checkout
- [ ] Document the software architecture
- [ ] Document controls and fault detection rules
- [ ] Record a GIF showing Nominal → Degraded → Safe → reset
- [ ] Update the README with setup instructions, usage and limitations
- [ ] Set the crate version to 1.0.0 and tag the release `v1.0.0`

## Future releases

### v1.1 — Fault isolation and recovery

- [ ] Log faults, mode changes and recovery attempts by simulation tick
- [ ] Add an accelerometer
- [ ] Detect noisy readings
- [ ] Model dependencies between sensors
- [ ] Simulate a battery fault that affects other sensors
- [ ] Identify the likely root cause
- [ ] Add a recovery state
- [ ] Simulate bounded sensor restart attempts
- [ ] Simulate backup sensor selection
- [ ] Simulate battery switching
- [ ] Simulate radio shutdown
- [ ] Simulate motor power reduction
- [ ] Verify successful and unsuccessful recovery
- [ ] Measure detection and recovery times
- [ ] Record a scripted demonstration

### v1.2 — Navigation diagnostics

- [ ] Simulate GPS readings
- [ ] Parse NMEA messages
- [ ] Validate NMEA checksums
- [ ] Display satellite count and altitude
- [ ] Add a simulated barometer
- [ ] Detect missing and stale navigation data
- [ ] Detect inconsistent navigation readings
- [ ] Test synthetic navigation fault scenarios

### v1.3 — Scenario testing

- [ ] Load scenarios from files
- [ ] Validate scenario configurations
- [ ] Record simulation data
- [ ] Replay recorded data
- [ ] Compare observed faults and mode transitions with expected results
- [ ] Generate verification reports
- [ ] Run scenarios automatically in CI

## Before each commit

- Run `cargo fmt`
- Run `cargo clippy --all-targets -- -D warnings`
- Run `cargo test`
- Verify the changes
- Update the roadmap

## Limitations

CrabPulse is an educational simulator. Its fault thresholds, vehicle
modes and recovery policies are simplified for simulation.

Stationary or low-resolution sensors can produce identical readings
during normal operation and trigger a false stuck fault.

CrabPulse is not flight-qualified software.