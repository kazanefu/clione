use std::fmt;

/// Why a spatial hash cell size was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialHashConfigError {
    /// The cell size must be a finite number.
    NonFinite,
    /// The cell size must be greater than zero.
    NonPositive,
}

impl fmt::Display for SpatialHashConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite => formatter.write_str("spatial hash cell size must be finite"),
            Self::NonPositive => formatter.write_str("spatial hash cell size must be positive"),
        }
    }
}

impl std::error::Error for SpatialHashConfigError {}

/// A resource that sets the cell size of the grid used to find nearby colliders.
///
/// It only affects speed, not results. A cell size close to the size of a typical
/// collider is a good start; the default is `1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialHashConfig {
    cell_size: f32,
}

impl SpatialHashConfig {
    /// Creates a configuration with a positive, finite cell size.
    pub fn new(cell_size: f32) -> Result<Self, SpatialHashConfigError> {
        validate_cell_size(cell_size)?;
        Ok(Self { cell_size })
    }

    /// Returns the cell size in world units.
    pub const fn cell_size(self) -> f32 {
        self.cell_size
    }

    /// Sets the cell size, which must be positive and finite.
    ///
    /// On error, the existing value is retained.
    pub fn set_cell_size(&mut self, cell_size: f32) -> Result<(), SpatialHashConfigError> {
        validate_cell_size(cell_size)?;
        self.cell_size = cell_size;
        Ok(())
    }
}

impl Default for SpatialHashConfig {
    fn default() -> Self {
        Self { cell_size: 1.0 }
    }
}

fn validate_cell_size(cell_size: f32) -> Result<(), SpatialHashConfigError> {
    if !cell_size.is_finite() {
        Err(SpatialHashConfigError::NonFinite)
    } else if cell_size <= 0.0 {
        Err(SpatialHashConfigError::NonPositive)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_positive_finite_cell_sizes_are_accepted() {
        assert_eq!(
            SpatialHashConfig::new(0.0),
            Err(SpatialHashConfigError::NonPositive)
        );
        assert_eq!(
            SpatialHashConfig::new(f32::INFINITY),
            Err(SpatialHashConfigError::NonFinite)
        );

        let mut config = SpatialHashConfig::default();
        assert!(config.set_cell_size(2.5).is_ok());
        assert_eq!(config.cell_size(), 2.5);
        assert!(config.set_cell_size(-1.0).is_err());
        assert_eq!(config.cell_size(), 2.5);
    }
}
