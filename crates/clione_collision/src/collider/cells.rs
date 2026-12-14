use clione_core::Vec2i;
use std::collections::HashSet;

/// collection of cells which are used for collision detection. It contains a vector of `Vec2i` representing the positions of the cells and a `HashSet` for quick lookup of cell positions.
/// Vec2i is position of the top-left corner of each cell.
pub struct Cells {
    /// A vector of `Vec2i` representing the positions of the cells.
    /// Each `Vec2i` represents the position of the top-left corner of a cell
    pub cells: Vec<Vec2i>,
    /// A `HashSet` for quick lookup of cell positions.
    /// This allows for efficient checking of whether a given position is occupied by a cell.
    pub cell_set: HashSet<Vec2i>,
}

impl Cells {
    /// Creates a new `Cells` instance from a vector of `Vec2i` positions.
    /// It initializes the `cell_set` for quick lookup of cell positions.
    pub fn new(cells: &[Vec2i]) -> Self {
        let cells = cells.to_vec();
        let cell_set = cells.iter().cloned().collect();
        Cells { cells, cell_set }
    }

    /// Checks if a given position is occupied by a cell.
    /// Returns `true` if the position is occupied, otherwise returns `false`.
    pub fn contains(&self, position: Vec2i) -> bool {
        self.cell_set.contains(&position)
    }

    /// Adds a cell at the given position.
    pub fn add_cell(&mut self, position: Vec2i) {
        if !self.cell_set.contains(&position) {
            self.cells.push(position);
            self.cell_set.insert(position);
        }
    }

    /// Removes a cell at the given position.
    pub fn remove_cell(&mut self, position: Vec2i) {
        if self.cell_set.remove(&position) {
            self.cells.retain(|&cell| cell != position);
        }
    }
}
