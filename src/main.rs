// crabpulse
use crabpulse::{GYRO_MAX_RANGE, GYRO_MIN_RANGE, sensors};
use std::thread;
use std::time::Duration;

fn sleep(millis: u64) {
    thread::sleep(Duration::from_millis(millis));
}

fn main() {
    let result = sensors::Sensor::new(
        "Sensor".to_string(),
        "deg/sec".to_string(),
        GYRO_MAX_RANGE,
        GYRO_MIN_RANGE,
        0.0,
    );

    let mut gyro = match result {
        Ok(sensor) => {
            println!("valid sensor: {:?}", sensor);
            sensor
        }
        Err(err) => {
            println!("Error: {:?}", err);
            return;
        }
    };

    let offsets = [0.1, -0.15, 0.05, -0.08, 0.12];
    let mut base = 0.0;

    // 1. Twenty readings with small fixed offsets
    for idx in 0..20 {
        let offset = offsets[idx % offsets.len()];
        base += offset;
        gyro.update_reading(base);
        // print + sleep
        gyro.display();
        sleep(100);
    }

    // 2. Three out-of-range readings in a row
    for _ in 0..3 {
        gyro.update_reading(25.0);
        // print + sleep
        gyro.display();
        sleep(100);
    }

    // 3. Ten identical valid readings (frozen)
    for _ in 0..10 {
        gyro.update_reading(5.0);
        // print + sleep
        gyro.display();
        sleep(100);
    }
}
