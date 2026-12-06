use std::time::Instant;

pub struct FrameTiming {
    last_frame: Instant,
    delta: f32,
}

impl FrameTiming {
    pub fn new() -> Self {
        Self {
            last_frame: Instant::now(),
            delta: 0.0,
        }
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        self.delta = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;
    }

    pub fn delta_secs(&self) -> f32 {
        self.delta
    }
}

impl Default for FrameTiming {
    fn default() -> Self {
        Self::new()
    }
}
