// crabpulse
const GYRO_MAX_RANGE: f64 = 20.0;
const GYRO_MIN_RANGE: f64 = -20.0;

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

    for degree in degrees {
        println!(
            "Degree: {:2}, is_out_of_range: {}",
            degree,
            is_out_of_range(degree)
        );
    }
}

fn is_out_of_range(degree: f64) -> bool {
    !degree.is_finite() || (degree > GYRO_MAX_RANGE || degree < GYRO_MIN_RANGE)
}
