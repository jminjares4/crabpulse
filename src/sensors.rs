use crate::checks;

#[derive(Debug)]
pub struct Sensor {
    pub name: String,
    pub unit: String,
    pub max: f64,
    pub min: f64,
    pub reading: f64,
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
        checks::is_out_of_range(self.reading, self.max, self.min)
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

#[cfg(test)]
pub mod tests {
    use crate::sensors;

    pub fn create_sensor() -> sensors::Sensor {
        sensors::Sensor::new(
            "Sensor".to_string(),
            "unitless".to_string(),
            crate::GYRO_MAX_RANGE,
            crate::GYRO_MIN_RANGE,
            0.0,
        )
    }
    #[test]
    pub fn test_sensor_update_reading() {
        let mut sensor = create_sensor();
        sensor.update_reading(42.0);
        assert_eq!(sensor.reading, 42.0);
    }

    #[test]
    fn test_sensor_create() {
        let sensor = create_sensor();
        assert_eq!(sensor.name, "Sensor");
        assert_eq!(sensor.unit, "unitless");
        assert_eq!(sensor.max, crate::GYRO_MAX_RANGE);
        assert_eq!(sensor.min, crate::GYRO_MIN_RANGE);
        assert_eq!(sensor.reading, 0.0);
    }
}
