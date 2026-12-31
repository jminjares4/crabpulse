# CrabPulse Design

CrabPulse simulates vehicle sensors, detects faults and determines
vehicle health from sensor states.

- v0.9.0 — Simulation and fault detection
- v1.0.0 — Interactive terminal dashboard

## Sensors

| Sensor | Min | Max | Unit |
| --- | --- | --- | --- |
| Gyro rate | -20 | 20 | deg/s |
| Battery voltage | 22 | 30 | V |
| Motor temperature | -10 | 60 | °C |

Each sensor has its own reading, limits, fault detector and history.

### Validation

- Both limits must be finite.
- The minimum must be less than the maximum.
- Both limits are inclusive.
- NaN and positive or negative infinity are out of range.
- Invalid sensor configurations are rejected.

## Sensor states

| State | Meaning |
| --- | --- |
| Healthy | No latched fault or consecutive out-of-range readings |
| Suspect | 1 or 2 consecutive out-of-range readings |
| Faulted | A fault has been detected and latched |

All sensors start Healthy.

## Fault detection

| Fault | Trigger |
| --- | --- |
| OutOfRange | 3 consecutive out-of-range readings |
| Stuck | 10 consecutive identical readings, including the first |

### Out of range

- Each out-of-range reading increments the counter.
- The first and second consecutive bad readings set the state to Suspect.
- The third consecutive bad reading sets the state to Faulted.
- A valid reading before faulting clears the counter and returns
  the sensor to Healthy.

### Stuck

- The first reading starts the counter at 1.
- An identical reading increments the counter.
- A different reading restarts the counter at 1.
- Repeated readings alone do not set the state to Suspect.
- The tenth identical valid reading sets the state to Faulted.

### Fault latching

- Both fault counters operate independently.
- The first detected fault is latched.
- Subsequent faults cannot overwrite the latched fault type.
- Valid readings do not clear a latched fault.
- A Faulted sensor remains Faulted until manually reset.
- Reset clears the fault type, previous reading and both counters.

## Vehicle modes

| Mode | Faulted sensors |
| --- | --- |
| Nominal | 0 |
| Degraded | 1 |
| Safe | 2 or more |

- The vehicle starts in Nominal.
- Only Faulted sensors contribute to the fault count.
- Suspect sensors do not affect the vehicle mode.
- The vehicle mode is updated after all sensors have been processed.

## Simulation

The simulation advances one tick at a time.

Each tick performs the following operations:

1. Generate sensor readings.
2. Apply active fault injections.
3. Update each sensor's fault detector.
4. Count Faulted sensors.
5. Update the vehicle mode.
6. Record sensor history.

The simulation uses repeatable input sequences.
Timing, terminal rendering and keyboard input are handled separately.

Changing the update rate does not change the number of readings
required to detect a fault.

## Fault injection

| Injection | Behavior |
| --- | --- |
| None | Generate normal readings |
| OutOfRange | Force readings outside the sensor limits |
| Stuck | Hold the current reading constant |

- Each sensor can have one active injection at a time.
- Multiple sensors can have active injections simultaneously.
- Injections remain active until cleared or reset.
- Freezing a sensor preserves its current reading and repetition count.
- Clearing an injection restores normal reading generation.
- Clearing an injection does not clear a latched fault.
- Fault detection uses sensor readings independently of injection status.

## Reading history

Each sensor maintains its last 60 readings.

| Field | Description |
| --- | --- |
| Tick | Simulation tick number |
| Reading | Sensor value after fault injection |
| State | Sensor state at that tick |
| Fault type | Latched fault type, if present |

- One entry is recorded per sensor per tick.
- The oldest entry is removed when the buffer is full.
- Historical entries remain unchanged when the sensor state changes.
- Reset clears all sensor histories.

## Simulation reset

A full reset:

- Clears all active fault injections.
- Clears all latched faults.
- Clears all fault counters and previous readings.
- Returns every sensor to Healthy.
- Clears all sensor histories.
- Resets the simulation tick count.
- Returns the vehicle to Nominal.

## Terminal dashboard

The dashboard displays:

- Sensor readings and units
- Sensor states and fault types
- Vehicle mode
- Active fault injections
- Sensor history charts
- Simulation update rate
- Keyboard controls

The user can select a sensor, inject or clear a fault, adjust the
update rate, reset the simulation and quit.

Rendering the dashboard does not advance the simulation or modify
sensor readings.

## Limitations

CrabPulse is an educational simulator. Sensor limits, detection
thresholds and vehicle modes are simplified for simulation.

Stuck detection uses exact equality. Stationary or low-resolution
sensors may produce repeated valid readings and trigger a false fault.

Fault isolation and automatic recovery are outside the scope of v1.0.0.

CrabPulse is not flight-qualified software.