use std::collections::HashSet;

use clione_core::{Size, Vec2i};
use clione_render::Image;

/// A collection of unit cells used by a cell-based collider.
///
/// Each coordinate identifies the top-left corner of a cell in local space.
/// The vector preserves insertion order while the set provides quick lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cells {
    cells: Vec<Vec2i>,
    cell_set: HashSet<Vec2i>,
}

impl Cells {
    /// Creates a cell collection from local cell coordinates.
    ///
    /// Repeated coordinates are ignored.
    pub fn new(cells: &[Vec2i]) -> Self {
        let mut unique_cells = Vec::with_capacity(cells.len());
        let mut cell_set = HashSet::with_capacity(cells.len());
        for &cell in cells {
            if cell_set.insert(cell) {
                unique_cells.push(cell);
            }
        }
        Self {
            cells: unique_cells,
            cell_set,
        }
    }

    /// Builds a collider from every non-transparent cell in an image.
    ///
    /// Image coordinates are copied directly into local cell coordinates.
    /// Cells beyond the image's declared dimensions are ignored.
    pub fn from_image(image: &Image) -> Self {
        let Size { width, height } = image.size;
        if width == 0 || height == 0 {
            return Self::new(&[]);
        }

        let image_len = usize::from(width) * usize::from(height);
        let width = usize::from(width);
        let mut cells = Vec::new();
        let mut cell_set = HashSet::new();
        for (index, cell) in image.cells.iter().take(image_len).enumerate() {
            if !cell.is_transparent() {
                let position = Vec2i::new((index % width) as i32, (index / width) as i32);
                cells.push(position);
                cell_set.insert(position);
            }
        }

        Self { cells, cell_set }
    }

    /// Returns the cells in insertion order.
    pub fn cells(&self) -> &[Vec2i] {
        &self.cells
    }

    /// Returns the number of cells.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Returns whether the collection contains no cells.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Checks whether a local cell coordinate is occupied.
    pub fn contains(&self, position: Vec2i) -> bool {
        self.cell_set.contains(&position)
    }

    /// Adds a cell at the given local coordinate.
    pub fn add_cell(&mut self, position: Vec2i) {
        if self.cell_set.insert(position) {
            self.cells.push(position);
        }
    }

    /// Removes a cell at the given local coordinate.
    pub fn remove_cell(&mut self, position: Vec2i) {
        if self.cell_set.remove(&position) {
            self.cells.retain(|&cell| cell != position);
        }
    }
}

impl From<&Image> for Cells {
    fn from(image: &Image) -> Self {
        Self::from_image(image)
    }
}

impl From<Image> for Cells {
    fn from(image: Image) -> Self {
        Self::from_image(&image)
    }
}

#[cfg(test)]
mod tests {
    use clione_core::{Cell, Color, Size};
    use clione_render::Image;

    use super::*;

    #[test]
    fn from_image_includes_only_nontransparent_cells() {
        let image = Image {
            size: Size::new(3, 2),
            cells: vec![
                Cell::new('A'),
                Cell::transparent(),
                Cell::default().background(Color::Rgb { r: 1, g: 2, b: 3 }),
                Cell::transparent(),
                Cell::new('B'),
            ],
        };
        let cells = Cells::from_image(&image);
        assert_eq!(
            cells.cells(),
            &[Vec2i::new(0, 0), Vec2i::new(2, 0), Vec2i::new(1, 1),]
        );
        assert_eq!(Cells::from(image.clone()), cells);
        let collider = crate::Collider::from_image(&image);
        let crate::ColliderShape::Cells(collider_cells) = collider.shape else {
            panic!("image conversion must create a cell collider");
        };
        assert_eq!(collider_cells, cells);
    }
}
