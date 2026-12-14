/// Resource controlling when narrow-phase checks use Rayon.
///
/// It only affects builds with the `parallel` feature enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParallelCollisionConfig {
    minimum_candidate_count: usize,
}

impl ParallelCollisionConfig {
    /// Creates a configuration with the candidate count required for parallel work.
    pub const fn new(minimum_candidate_count: usize) -> Self {
        Self {
            minimum_candidate_count,
        }
    }

    /// Returns the minimum candidate count that enables parallel narrow-phase checks.
    pub const fn minimum_candidate_count(self) -> usize {
        self.minimum_candidate_count
    }

    /// Changes the minimum candidate count that enables parallel narrow-phase checks.
    pub fn set_minimum_candidate_count(&mut self, minimum_candidate_count: usize) {
        self.minimum_candidate_count = minimum_candidate_count;
    }
}

impl Default for ParallelCollisionConfig {
    fn default() -> Self {
        Self::new(64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_threshold_can_be_tuned() {
        let mut config = ParallelCollisionConfig::default();
        assert_eq!(config.minimum_candidate_count(), 64);
        config.set_minimum_candidate_count(12);
        assert_eq!(config.minimum_candidate_count(), 12);
    }
}
