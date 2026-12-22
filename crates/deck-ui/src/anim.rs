#[derive(Copy, Clone, Debug)]
pub struct LerpValue {
    pub current: f32,
    pub target: f32,
    pub speed: f32,
}

impl LerpValue {
    pub const fn new(initial: f32, speed: f32) -> Self {
        Self {
            current: initial,
            target: initial,
            speed,
        }
    }

    pub fn update(&mut self, dt_secs: f32) {
        let t = (self.speed * dt_secs).clamp(0.0, 1.0);
        self.current += (self.target - self.current) * t;
    }
}

#[derive(Copy, Clone, Debug)]
pub struct SpringValue {
    pub pos: f32,
    pub vel: f32,
    pub target: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl SpringValue {
    pub const fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            pos: initial,
            vel: 0.0,
            target: initial,
            stiffness,
            damping,
        }
    }

    pub fn update(&mut self, dt_secs: f32) {
        let force = (self.target - self.pos) * self.stiffness;
        self.vel = (self.vel + force * dt_secs) * (1.0 - self.damping * dt_secs).max(0.0);
        self.pos += self.vel * dt_secs;
    }
}

/// Fast start, gentle landing. `t` is clamped to 0.0..=1.0.
pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// A fixed-length animation driven by `dt`, so headless runs stay deterministic.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Tween {
    pub elapsed: f32,
    pub duration: f32,
}

impl Tween {
    pub const fn new(duration: f32) -> Self {
        Self { elapsed: 0.0, duration }
    }

    pub fn update(&mut self, dt_secs: f32) {
        self.elapsed = (self.elapsed + dt_secs).min(self.duration);
    }

    /// Linear progress, 0.0..=1.0.
    pub fn linear(&self) -> f32 {
        if self.duration <= 0.0 {
            1.0
        } else {
            self.elapsed / self.duration
        }
    }

    /// Eased progress, 0.0..=1.0.
    pub fn eased(&self) -> f32 {
        ease_out_cubic(self.linear())
    }

    pub fn done(&self) -> bool {
        self.elapsed >= self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tween_settles_and_stays_in_range() {
        let mut tween = Tween::new(0.18);
        let mut last = 0.0;
        for _ in 0..20 {
            tween.update(1.0 / 60.0);
            let p = tween.eased();
            assert!((last..=1.0).contains(&p));
            last = p;
        }
        assert!(tween.done());
        assert_eq!(tween.eased(), 1.0);
    }

    #[test]
    fn lerp_and_spring_settle() {
        let mut lerp = LerpValue::new(0.0, 20.0);
        let mut spring = SpringValue::new(0.0, 300.0, 25.0);
        (lerp.target, spring.target) = (1.0, 1.0);
        for _ in 0..120 {
            lerp.update(1.0 / 60.0);
            spring.update(1.0 / 60.0);
        }
        assert!((lerp.current - 1.0).abs() < 1e-3);
        assert!((spring.pos - 1.0).abs() < 1e-2);
    }
}
