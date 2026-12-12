use std::time::Instant;

pub struct FrameTiming {
    last_frame: Instant,
    /// Actual time between last frame
    raw_delta: f32,
    /// Time between last frame, limited to 100ms
    delta: f32,
}

impl FrameTiming {
    pub fn new() -> Self {
        Self {
            last_frame: Instant::now(),
            raw_delta: 0.0,
            delta: 0.0,
        }
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        self.raw_delta = (now - self.last_frame).as_secs_f32();
        self.delta = self.raw_delta.min(0.1);
        self.last_frame = now;
    }

    pub fn delta(&self) -> f32 {
        self.delta
    }
}

impl Default for FrameTiming {
    fn default() -> Self {
        Self::new()
    }
}
