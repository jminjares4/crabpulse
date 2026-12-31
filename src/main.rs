// crabpulse
const GYRO_MAX_RANGE: f64 = 20.0;
const GYRO_MIN_RANGE: f64 = -20.0;

#[derive(Debug)]
struct Gyro {
    name: String,
    unit: String,
    max: f64,
    min: f64,
    reading: f64,
}

impl Gyro {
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
}

fn main() {
    let degrees: [f64; 12] = [
        38.0,
        4.2,
        23.5,
        1.53,
        -85.12,
        10.14,
        -7.65,
        35.34,
        -4.76,
        15.6,
        f64::NAN,
        f64::INFINITY,
    ];

    let mut gyro = Gyro::new(
        "Gyro".to_string(),
        "deg/sec".to_string(),
        GYRO_MAX_RANGE,
        GYRO_MIN_RANGE,
        0.0,
    );

    println!("{:?}", gyro);

    for degree in degrees {
        gyro.update_reading(degree);
        println!(
            "{}: {:6.2} {}, is_out_of_range: {}",
            gyro.name,
            gyro.reading,
            gyro.unit,
            gyro.is_out_of_range()
        );
    }
}
