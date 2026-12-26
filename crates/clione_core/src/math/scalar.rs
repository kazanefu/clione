/// π, half a turn in radians.
pub const PI: f32 = core::f32::consts::PI;
/// τ = 2π, a full turn in radians.
pub const TAU: f32 = core::f32::consts::TAU;
/// π/2, a quarter turn in radians.
pub const FRAC_PI_2: f32 = core::f32::consts::FRAC_PI_2;
/// π/4, an eighth of a turn in radians.
pub const FRAC_PI_4: f32 = core::f32::consts::FRAC_PI_4;

/// Limits a value to the range from `min` to `max`.
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

/// Linearly interpolates from `a` at `t = 0` to `b` at `t = 1`.
///
/// `t` is not clamped, so other values extrapolate.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Maps a value linearly from one range to another, without clamping.
///
/// Returns `None` if the input range has zero length.
///
/// ```
/// use clione_core::remap;
///
/// assert_eq!(remap(5.0, 0.0, 10.0, 0.0, 1.0), Some(0.5));
/// ```
pub fn remap(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> Option<f32> {
    let range = in_max - in_min;

    if range == 0.0 {
        return None;
    }

    let t = (value - in_min) / range;
    Some(lerp(out_min, out_max, t))
}

/// Returns the approximate sine and cosine of an angle in radians.
///
/// Both are NaN if the angle is not finite.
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

    // Taylor polynomials around zero.
    let sin = x
        * (1.0
            + x2 * (-1.0 / 6.0
                + x2 * (1.0 / 120.0 + x2 * (-1.0 / 5040.0 + x2 * (1.0 / 362880.0)))));

    let cos =
        1.0 + x2 * (-1.0 / 2.0 + x2 * (1.0 / 24.0 + x2 * (-1.0 / 720.0 + x2 * (1.0 / 40320.0))));

    (sin, cos * cos_sign)
}
