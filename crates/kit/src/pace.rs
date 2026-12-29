//! How far a game moves each frame, whatever the screen does.

/// One refresh of the laptop's screen.
pub const REFRESH: f32 = 1.0 / 60.0;

/// Decides how far the game moves each frame.
///
/// The measured times jump about (28 ms, then 5 ms) even while the screen shows
/// every frame on time. So the game moves by whole refreshes and carries the
/// difference over, which keeps scrolling even.
pub struct Pace {
    /// Time that has passed but has not been played yet.
    owed: f32,
    /// Slow average, to notice displays faster than 60 Hz.
    usual: f32,
}

impl Pace {
    pub fn new() -> Pace {
        Pace {
            owed: 0.0,
            usual: REFRESH,
        }
    }

    /// Seconds to play for a frame that took `frame_time`.
    pub fn next(&mut self, frame_time: f32) -> f32 {
        // Long stalls slow the game instead of making it jump.
        let frame_time = frame_time.min(0.05);
        self.usual += (frame_time - self.usual) * 0.02;
        if self.usual < 0.015 {
            self.owed = 0.0;
            return frame_time;
        }
        self.owed += frame_time;
        // A quarter of slack, as a missed refresh can measure a little short.
        let refreshes = (self.owed / REFRESH + 0.25).floor().max(1.0);
        // At most one refresh ahead, for a frame that came early.
        self.owed = (self.owed - refreshes * REFRESH).max(-REFRESH);
        refreshes * REFRESH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(times: &[f32]) -> Vec<f32> {
        let mut pace = Pace::new();
        times.iter().map(|time| pace.next(*time)).collect()
    }

    #[test]
    fn uneven_timing_still_moves_evenly() {
        let times = [0.0167, 0.028, 0.005, 0.0167, 0.006, 0.027].repeat(50);
        assert!(played(&times).iter().all(|time| *time == REFRESH));
    }

    #[test]
    fn the_game_keeps_time_at_any_frame_rate() {
        for hertz in [30.0, 45.0, 50.0, 60.0, 75.0, 120.0, 144.0] {
            let times = vec![1.0 / hertz; hertz as usize * 60];
            let minute: f32 = played(&times).iter().sum();
            assert!((minute - 60.0).abs() < 0.5, "{hertz} Hz played {minute} s");
        }
    }
}
