//! What recent triggers do to a pixel cloud: it swells and flashes where each one starts,
//! and a playhead runs forward from there, leaving a fading trail.

/// Seconds a trigger stays visible.
pub const TAIL_SECS: f32 = 0.7;
/// Positions the effect is worked out at, so it is not recomputed for every point.
const BINS: usize = 192;

/// One trigger's effect on the material at `u`: `(push outwards, extra light)`.
fn hit(u: f32, start: f32, brightness: f32, travel: f32, travel_secs: f32) -> (f32, f32) {
    let age = 1.0 - brightness.clamp(0.0, 1.0);
    let fade = brightness * brightness;
    let d = u - start;
    let swell = (-d * d / 0.0015).exp() * fade;
    let mut push = swell * 1.3 * (age * 9.0).cos().abs();
    let mut light = swell * 0.7;
    // The playhead reads `travel` of the source in `travel_secs`, wrapping at the end.
    let head = travel * (age * TAIL_SECS / travel_secs.max(0.001)).min(1.0);
    let ahead = d.rem_euclid(1.0);
    if ahead <= head {
        let trail = (-(head - ahead) / 0.035).exp() * brightness;
        light += trail * 1.3;
        push += trail * 0.25;
    }
    (push, light)
}

/// The strongest effect of all triggers along a lane.
pub struct Hits {
    bins: [(f32, f32); BINS],
}

impl Hits {
    /// `marks` are `(start, brightness)`, brightness falling from 1 to 0 over `TAIL_SECS`.
    pub fn new(marks: &[(f32, f32)], travel: f32, travel_secs: f32) -> Self {
        let mut bins = [(0.0f32, 0.0f32); BINS];
        for &(start, brightness) in marks {
            for (i, bin) in bins.iter_mut().enumerate() {
                let (push, light) = hit((i as f32 + 0.5) / BINS as f32, start, brightness, travel, travel_secs);
                *bin = (bin.0.max(push), bin.1.max(light));
            }
        }
        Self { bins }
    }

    pub fn at(&self, u: f32) -> (f32, f32) {
        self.bins[((u * BINS as f32) as usize).min(BINS - 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trigger_swells_its_start_then_the_playhead_moves_on_and_fades() {
        let fresh = Hits::new(&[(0.3, 1.0)], 0.2, 0.35);
        assert!(fresh.at(0.3).0 > 1.0 && fresh.at(0.8) == (0.0, 0.0));
        // Half way through the tail the head has covered the whole grain.
        let later = Hits::new(&[(0.3, 0.5)], 0.2, 0.35);
        assert!(later.at(0.498).1 > later.at(0.42).1);
        assert_eq!(Hits::new(&[(0.3, 0.0)], 0.2, 0.35).at(0.3), (0.0, 0.0));
    }
}
