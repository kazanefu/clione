use clione_core::{Layer, Rect, Vec2, Vec2i};
use std::collections::HashSet;

/// A component that shows a part of the world in a part of the output frame.
///
/// The entity also needs a [`Transform`](clione_core::Transform), whose translation
/// moves the view. The default camera shows nothing because its
/// [`target_rect`](Self::target_rect) is empty.
///
/// ```
/// use clione_core::{Rect, Size, Transform, Vec2, Vec2i, World};
/// use clione_render::Camera;
///
/// let view = Size::new(80, 24);
/// let mut world = World::new();
/// let camera = world.spawn();
/// world.insert(
///     camera,
///     Camera {
///         // Keep the camera position in the middle of the view.
///         center: Vec2::new(40.0, 12.0),
///         target_rect: Rect::new(Vec2i::new(0, 0), view),
///         ..Default::default()
///     },
/// );
/// world.insert(camera, Transform::default());
/// ```
#[derive(Debug, Clone)]
pub struct Camera {
    /// Offset from the view's top-left corner to the camera transform's
    /// translation, in world coordinates. `(0, 0)` aligns the top-left with
    /// the camera transform.
    pub center: Vec2,
    /// The area of the output frame this camera draws into.
    ///
    /// Its size is also the size of the visible part of the world.
    pub target_rect: Rect,
    /// The layers shown by this camera, by default only `Layer(0)`.
    pub layer: HashSet<Layer>,
    /// The drawing order. Cameras with a higher order draw over others.
    pub order: i32,
    /// Whether the camera draws anything.
    pub is_active: bool,
}

impl Camera {
    /// Returns the world position of the top-left corner of a cell of the output frame.
    ///
    /// `camera_position` is the translation of the camera's
    /// [`GlobalTransform`](clione_core::GlobalTransform). The result is only visible to
    /// this camera if [`target_rect`](Self::target_rect) contains the cell.
    ///
    /// Together with the mouse position, this tells what the mouse points at.
    ///
    /// ```
    /// use clione_core::{Rect, Size, Vec2, Vec2i};
    /// use clione_render::Camera;
    ///
    /// let camera = Camera {
    ///     target_rect: Rect::new(Vec2i::new(10, 0), Size::new(40, 20)),
    ///     ..Default::default()
    /// };
    /// let position = camera.frame_to_world(Vec2::new(100.0, 50.0), Vec2i::new(12, 3));
    /// assert_eq!(position, Vec2::new(102.0, 53.0));
    /// ```
    pub fn frame_to_world(&self, camera_position: Vec2, cell: Vec2i) -> Vec2 {
        let offset = Vec2::from(cell) - Vec2::from(self.target_rect.min);
        camera_position - self.center + offset
    }
}

impl Default for Camera {
    fn default() -> Self {
        let mut layers = HashSet::new();
        layers.insert(Layer(0));
        Self {
            center: Vec2::default(),
            target_rect: Rect::default(),
            layer: layers,
            order: 0,
            is_active: true,
        }
    }
}
