/// A small, fast random number generator (xorshift64*).
#[derive(Clone, Debug)]
pub(crate) struct Random(u64);

impl Random {
    pub(crate) fn new(seed: u64) -> Self {
        // Spreads similar seeds and avoids the invalid state 0.
        let mixed = (seed ^ 0x9E37_79B9_7F4A_7C15).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        Self((mixed ^ (mixed >> 31)) | 1)
    }

    #[inline]
    pub(crate) fn next(&mut self) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }

    /// Returns a value from 0 (inclusive) to 1 (exclusive).
    #[inline]
    pub(crate) fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1 << 24) as f32
    }

    #[inline]
    pub(crate) fn chance(&mut self, probability: f32) -> bool {
        probability >= 1.0 || self.unit() < probability
    }

    /// Returns -1 or 1.
    #[inline]
    pub(crate) fn sign(&mut self) -> i32 {
        if self.next() & 1 == 0 { 1 } else { -1 }
    }

    /// Returns a value in an inclusive range.
    pub(crate) fn between(&mut self, min: u8, max: u8) -> u8 {
        let span = u32::from(max.saturating_sub(min)) + 1;
        min + (self.next() % span) as u8
    }
}
