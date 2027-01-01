// crabpulse
use std::thread;
use std::time::Duration;

fn sleep(millis: u64) {
    thread::sleep(Duration::from_millis(millis));
}

const GYRO_MAX_RANGE: f64 = 20.0;
const GYRO_MIN_RANGE: f64 = -20.0;

#[derive(Debug)]
struct Sensor {
    name: String,
    unit: String,
    max: f64,
    min: f64,
    reading: f64,
}

impl Sensor {
    pub fn new(name: String, unit: String, max: f64, min: f64, reading: f64) -> Self {
        Self {
            name,
            unit,
            max,
            min,
            reading,
        }
    }

    pub fn update_reading(&mut self, reading: f64) {
        self.reading = reading;
    }

    pub fn is_out_of_range(&self) -> bool {
        !self.reading.is_finite() || (self.reading > self.max || self.reading < self.min)
    }

    pub fn display(&self) {
        println!(
            "{}| {:.2} {} | is_out_of_range ({})",
            self.name,
            self.reading,
            self.unit,
            self.is_out_of_range()
        );
    }
}

fn main() {
    let mut gyro = Sensor::new(
        "Sensor".to_string(),
        "deg/sec".to_string(),
        GYRO_MAX_RANGE,
        GYRO_MIN_RANGE,
        0.0,
    );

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
