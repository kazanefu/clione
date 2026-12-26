/// A resource that controls when collision checks run on several threads.
///
/// It has no effect unless the `parallel` feature is enabled. Below the minimum
/// number of candidate pairs, by default 64, the checks run on one thread because
/// distributing them would cost more than it saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParallelCollisionConfig {
    minimum_candidate_count: usize,
}

impl ParallelCollisionConfig {
    /// Creates a configuration with the given minimum number of candidate pairs.
    pub const fn new(minimum_candidate_count: usize) -> Self {
        Self {
            minimum_candidate_count,
        }
    }

    /// Returns the number of candidate pairs from which checks run in parallel.
    pub const fn minimum_candidate_count(self) -> usize {
        self.minimum_candidate_count
    }

    /// Sets the number of candidate pairs from which checks run in parallel.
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
