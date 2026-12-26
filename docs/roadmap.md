# Roadmap

## v1.0: Detect faults

- [ ] `is_out_of_range` and its test
- [ ] Modes: Nominal, Degraded, Safe
- [ ] Simulated gyro, battery and motor temperature
- [ ] Fault after 3 bad readings in a row
- [ ] Fault after 10 identical readings in a row
- [ ] Print readings and states
- [ ] Terminal screen with text
- [ ] Terminal screen with charts
- [ ] Keys to break sensors, reset, change the rate and quit
- [ ] Demo GIF in the README

## v1.1: Find the cause and recover

- [ ] Event log
- [ ] Accelerometer and noisy fault
- [ ] Low battery freezes the gyro and accelerometer
- [ ] Name the battery as the cause
- [ ] Recovering state
- [ ] Restart the gyro, then use the backup
- [ ] Switch to battery B
- [ ] Turn off a shorted radio
- [ ] Reduce motor power when hot
- [ ] Detection and recovery times
- [ ] Scripted demo

## v1.2: GPS

- [ ] Read NMEA messages and check the checksum
- [ ] Show altitude and satellite count
- [ ] Barometer
- [ ] Detect jamming
- [ ] Detect spoofing
