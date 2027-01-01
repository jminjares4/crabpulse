use crate::checks;

#[derive(Debug)]
pub struct Sensor {
    name: String,
    unit: String,
    max: f64,
    min: f64,
    reading: f64,
}

#[derive(Debug)]
pub enum RangeError {
    EqualLimit,
    ReverseLimit,
    NonFiniteLimit,
}

impl Sensor {
    pub fn new(
        name: String,
        unit: String,
        max: f64,
        min: f64,
        reading: f64,
    ) -> Result<Self, RangeError> {
        if !max.is_finite() || !min.is_finite() {
            return Err(RangeError::NonFiniteLimit);
        }
        if max < min {
            return Err(RangeError::ReverseLimit);
        }

        if max == min {
            return Err(RangeError::EqualLimit);
        }

        Ok(Self {
            name,
            unit,
            max,
            min,
            reading,
        })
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
    use crate::{
        GYRO_MAX_RANGE, GYRO_MIN_RANGE,
        sensors::{self, RangeError},
    };

    pub fn create_sensor(max: f64, min: f64) -> Result<sensors::Sensor, RangeError> {
        sensors::Sensor::new("Sensor".to_string(), "unitless".to_string(), max, min, 0.0)
    }

    #[test]
    pub fn test_reverse_limit() {
        let result = create_sensor(GYRO_MIN_RANGE, GYRO_MAX_RANGE);

        let error = result.unwrap_err();
        assert!(matches!(error, RangeError::ReverseLimit));
    }

    #[test]
    pub fn test_equal_limit() {
        let result = create_sensor(GYRO_MAX_RANGE, GYRO_MAX_RANGE);
        let error = result.unwrap_err();
        assert!(matches!(error, RangeError::EqualLimit));
    }

    #[test]
    pub fn test_infinity_limit() {
        let result = create_sensor(f64::INFINITY, GYRO_MIN_RANGE);
        let error = result.unwrap_err();
        assert!(matches!(error, RangeError::NonFiniteLimit));
    }

    #[test]
    pub fn test_nan_limit() {
        let result = create_sensor(GYRO_MAX_RANGE, f64::NAN);
        let error = result.unwrap_err();
        assert!(matches!(error, RangeError::NonFiniteLimit));
    }

    #[test]
    pub fn test_sensor_update_reading() {
        let mut sensor = create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(42.0);
        assert_eq!(sensor.reading, 42.0);
    }

    #[test]
    fn test_sensor_create() {
        let sensor = create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        assert_eq!(sensor.name, "Sensor");
        assert_eq!(sensor.unit, "unitless");
        assert_eq!(sensor.max, crate::GYRO_MAX_RANGE);
        assert_eq!(sensor.min, crate::GYRO_MIN_RANGE);
        assert_eq!(sensor.reading, 0.0);
    }
}
