use std::time::Duration;

/// Real elapsed time, unaffected by pausing or time scaling.
#[derive(Debug, Clone, Copy)]
pub struct Time {
    delta: Duration,
    elapsed: Duration,
}

impl Time {
    /// Creates a zeroed clock.
    pub const fn zero() -> Self {
        Self {
            delta: Duration::ZERO,
            elapsed: Duration::ZERO,
        }
    }

    /// Returns the elapsed time since the application started.
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Returns the duration since the previous application update.
    pub const fn delta(&self) -> Duration {
        self.delta
    }

    pub(crate) fn advance(&mut self, delta: Duration) {
        self.delta = delta;
        self.elapsed += delta;
    }
}

impl Default for Time {
    fn default() -> Self {
        Self::zero()
    }
}

/// Game time that can be scaled and paused.
///
/// It also drives [`FixedTime`], so pausing it stops `FixedUpdate` systems.
#[derive(Debug, Clone, Copy)]
pub struct VirtualTime {
    delta: Duration,
    elapsed: Duration,
    speed: f32,
    paused: bool,
}

impl VirtualTime {
    /// Creates an active clock with a speed of `1.0`.
    pub const fn new() -> Self {
        Self {
            delta: Duration::ZERO,
            elapsed: Duration::ZERO,
            speed: 1.0,
            paused: false,
        }
    }

    /// Returns the scaled duration for the current update.
    pub const fn delta(&self) -> Duration {
        self.delta
    }

    /// Returns the scaled elapsed time.
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Sets the time scale from the next tick on. Values below zero are treated as zero.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.max(0.0);
    }

    /// Returns the current time scale.
    pub const fn speed(&self) -> f32 {
        self.speed
    }

    /// Pauses or resumes virtual time from the next tick on.
    pub const fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Returns whether virtual time is paused.
    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    pub(crate) fn advance(&mut self, real_delta: Duration) {
        self.delta = if self.paused {
            Duration::ZERO
        } else {
            real_delta.mul_f32(self.speed)
        };
        self.elapsed += self.delta;
    }
}

impl Default for VirtualTime {
    fn default() -> Self {
        Self::new()
    }
}

/// The timestep of the `FixedUpdate` stage and the time not yet simulated.
///
/// The default timestep is 16 milliseconds. A tick runs `FixedUpdate` as many times
/// as needed to catch up with [`VirtualTime`]. There is no upper limit unless
/// [`set_max_steps`](Self::set_max_steps) sets one.
#[derive(Debug, Clone, Copy)]
pub struct FixedTime {
    step: Duration,
    accumulator: Duration,
    delta: Duration,
    max_steps: Option<u32>,
}

impl FixedTime {
    /// Creates a fixed clock with the supplied timestep, which must not be zero.
    pub const fn new(step: Duration) -> Self {
        Self {
            step,
            accumulator: Duration::ZERO,
            delta: step,
            max_steps: None,
        }
    }

    /// Returns the configured fixed timestep.
    pub const fn step(&self) -> Duration {
        self.step
    }

    /// Changes the fixed timestep. Zero is replaced by one nanosecond.
    pub fn set_step(&mut self, step: Duration) {
        self.step = step.max(Duration::from_nanos(1));
    }

    /// Limits how many timesteps a single tick may run.
    ///
    /// Time beyond the limit is dropped, so the simulation slows down instead of
    /// blocking the game when it cannot keep up or after a long pause. At least one
    /// step per tick is always allowed.
    pub fn set_max_steps(&mut self, max_steps: Option<u32>) {
        self.max_steps = max_steps;
    }

    /// Returns the timestep visible to FixedUpdate systems.
    pub const fn delta(&self) -> Duration {
        self.delta
    }

    pub(crate) fn accumulate(&mut self, delta: Duration) {
        self.accumulator += delta;
        if let Some(max_steps) = self.max_steps {
            let limit = self.step.saturating_mul(max_steps.max(1));
            self.accumulator = self.accumulator.min(limit);
        }
    }

    /// Takes one timestep from the accumulated time, if there is enough.
    pub(crate) fn consume_step(&mut self) -> bool {
        if self.accumulator < self.step {
            return false;
        }
        self.accumulator -= self.step;
        self.delta = self.step;
        true
    }
}

impl Default for FixedTime {
    fn default() -> Self {
        Self::new(Duration::from_millis(16))
    }
}

/// A resource that limits how many ticks [`App::run`](crate::App::run) executes per
/// second.
///
/// [`App::new`](crate::App::new) inserts it without a limit. It has no effect on
/// [`App::update`](crate::App::update).
///
/// ```
/// use clione_core::{App, FrameRateLimit};
///
/// let mut app = App::new();
/// app.insert_resource(FrameRateLimit::fps(30.0));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameRateLimit {
    /// The minimum time between the starts of two ticks. Zero means no limit.
    pub min_interval: Duration,
}

impl FrameRateLimit {
    /// Runs ticks back to back.
    pub const UNLIMITED: Self = Self {
        min_interval: Duration::ZERO,
    };

    /// Limits the number of ticks per second.
    ///
    /// # Panics
    ///
    /// Panics if the value is not finite and positive or is too small to represent.
    pub fn fps(ticks_per_second: f64) -> Self {
        assert!(
            ticks_per_second.is_finite() && ticks_per_second > 0.0,
            "the frame rate limit must be finite and positive"
        );
        Self {
            min_interval: Duration::from_secs_f64(1.0 / ticks_per_second),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_time_drops_time_beyond_the_step_limit() {
        let mut time = FixedTime::new(Duration::from_millis(10));
        time.set_max_steps(Some(3));
        time.accumulate(Duration::from_secs(5));
        let steps = std::iter::from_fn(|| time.consume_step().then_some(())).count();
        assert_eq!(steps, 3);
    }

    #[test]
    fn run_respects_the_frame_rate_limit() {
        let mut app = crate::App::new();
        app.insert_resource(FrameRateLimit::fps(100.0));
        app.insert_resource(0_u32);
        app.add_systems(crate::ScheduleStage::Update, |world: &mut crate::World| {
            let ticks = world.resource_mut::<u32>().unwrap();
            *ticks += 1;
            if *ticks == 5 {
                world.resource_mut::<crate::AppExit>().unwrap().request();
            }
        });
        let start = std::time::Instant::now();
        app.run();
        assert!(start.elapsed() >= Duration::from_millis(40));
    }
}
