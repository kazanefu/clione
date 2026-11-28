/// PI is the mathematical constant π, representing the ratio of a circle's circumference to its diameter.
pub const PI: f32 = core::f32::consts::PI;
/// TAU is the mathematical constant τ, representing the ratio of a circle's circumference to its radius (τ = 2π).
pub const TAU: f32 = core::f32::consts::TAU;
/// FRAC_PI_2 is the mathematical constant π/2, representing a right angle in radians.
pub const FRAC_PI_2: f32 = core::f32::consts::FRAC_PI_2;
/// FRAC_PI_4 is the mathematical constant π/4, representing a 45-degree angle in radians.
pub const FRAC_PI_4: f32 = core::f32::consts::FRAC_PI_4;

/// Clamps a value between min and max.
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

/// Linearly interpolates between two values.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Remaps a value from one range to another.
///
/// Returns None if the input range has zero length.
pub fn remap(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> Option<f32> {
    let range = in_max - in_min;

    if range == 0.0 {
        return None;
    }

    let t = (value - in_min) / range;
    Some(lerp(out_min, out_max, t))
}

/// Returns sine and cosine of an angle in radians.
///
/// Uses range reduction and polynomial approximation.
pub fn sin_cos(angle: f32) -> (f32, f32) {
    if !angle.is_finite() {
        return (f32::NAN, f32::NAN);
    }

    // Reduce to [-PI, PI].
    let mut x = angle % TAU;

    if x > PI {
        x -= TAU;
    } else if x < -PI {
        x += TAU;
    }

    // Reduce to [-PI/2, PI/2].
    let mut cos_sign = 1.0;

    if x > FRAC_PI_2 {
        x = PI - x;
        cos_sign = -1.0;
    } else if x < -FRAC_PI_2 {
        x = -PI - x;
        cos_sign = -1.0;
    }

    let x2 = x * x;

    // Taylor polynomial.
    let sin = x
        * (1.0
            + x2 * (-1.0 / 6.0
                + x2 * (1.0 / 120.0 + x2 * (-1.0 / 5040.0 + x2 * (1.0 / 362880.0)))));

    let cos =
        1.0 + x2 * (-1.0 / 2.0 + x2 * (1.0 / 24.0 + x2 * (-1.0 / 720.0 + x2 * (1.0 / 40320.0))));

    (sin, cos * cos_sign)
}
