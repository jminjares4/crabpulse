pub fn is_out_of_range(reading: f64, max: f64, min: f64) -> bool {
    !reading.is_finite() || (reading > max || reading < min)
}

#[cfg(test)]
pub mod test {

    use crate::{GYRO_MAX_RANGE, GYRO_MIN_RANGE, sensors::tests};
    #[test]
    fn test_in_range() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(10.0);
        assert!(!sensor.is_out_of_range());
    }
    #[test]
    fn test_out_range_min() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(-25.0);
        assert!(sensor.is_out_of_range());
    }

    #[test]
    fn test_out_range_max() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(25.0);
        assert!(sensor.is_out_of_range());
    }

    #[test]
    fn test_max_range() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(20.0);
        assert!(!sensor.is_out_of_range());
    }
    #[test]
    fn test_min_range() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(-20.0);
        assert!(!sensor.is_out_of_range());
    }

    #[test]
    fn test_pos_inf_range() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(f64::INFINITY);
        assert!(sensor.is_out_of_range());
    }

    #[test]
    fn test_neg_inf_range() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(f64::NEG_INFINITY);
        assert!(sensor.is_out_of_range());
    }

    #[test]
    fn test_nan_range() {
        let mut sensor = tests::create_sensor(GYRO_MAX_RANGE, GYRO_MIN_RANGE).unwrap();
        sensor.update_reading(f64::NAN);
        assert!(sensor.is_out_of_range());
    }
}
