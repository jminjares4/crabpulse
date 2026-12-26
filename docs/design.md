# Design

This is the plan for v1.0.

## Sensors

| Sensor | Min | Max | Unit |
| --- | --- | --- | --- |
| Gyro rate | -20 | 20 | deg/s |
| Battery | 22 | 30 | V |
| Motor temperature | -10 | 60 | °C |

## Sensor states

| State | Meaning |
| --- | --- |
| Healthy | Readings are good |
| Suspect | 1 or 2 bad readings in a row |
| Faulted | One of the faults below |

## Faults

| Fault | Rule |
| --- | --- |
| Out of range | 3 readings in a row outside the limits |
| Stuck | 10 identical readings in a row |

## Modes

| Mode | Faulted sensors |
| --- | --- |
| Nominal | 0 |
| Degraded | 1 |
| Safe | 2 or more |