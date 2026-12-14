/// A circle defined by its radius.
///
/// The circle is centered at the collider's local origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    /// The radius of the circle.
    pub radius: f32,
}

impl Circle {
    /// Creates a circle with the given radius.
    pub const fn new(radius: f32) -> Self {
        Self { radius }
    }
}
