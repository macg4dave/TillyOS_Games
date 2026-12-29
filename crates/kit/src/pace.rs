//! When each frame is shown, and how far the game moves in it.

/// One refresh of the laptop's screen.
pub const REFRESH: f32 = 1.0 / 60.0;

/// Keeps frames one refresh apart.
///
/// Waiting for the screen itself is worse here: through Xwayland, a frame that
/// is a moment late waits for a whole refresh more, so the games fell to 30
/// frames a second for seconds on end with time to spare.
#[derive(Default)]
pub struct Beat {
    /// When the next frame is due, in seconds.
    due: f64,
}

impl Beat {
    /// Seconds to wait before showing a frame that is ready `now`.
    pub fn wait(&mut self, now: f64) -> f64 {
        let refresh = f64::from(REFRESH);
        let wait = (self.due - now).max(0.0);
        // A frame a little late does not delay the next. After a long stall the
        // beat starts afresh, rather than rush to catch up.
        let shown = if now - self.due > refresh {
            now
        } else {
            self.due
        };
        self.due = shown + refresh;
        wait
    }
}

/// Decides how far the game moves each frame.
///
/// The measured times jump about (28 ms, then 5 ms) even while the screen shows
/// every frame on time. So the game moves by whole refreshes and carries the
/// difference over, which keeps scrolling even.
#[derive(Default)]
pub struct Pace {
    /// Time that has passed but has not been played yet.
    owed: f32,
}

impl Pace {
    /// Seconds to play for a frame that took `frame_time`.
    pub fn next(&mut self, frame_time: f32) -> f32 {
        // Long stalls slow the game instead of making it jump.
        self.owed += frame_time.min(0.05);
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

    /// When frames are shown that each take this long to make.
    fn shown(work: &[f64]) -> Vec<f64> {
        let mut beat = Beat::default();
        let mut now = 100.0;
        work.iter()
            .map(|work| {
                now += work;
                now += beat.wait(now);
                now
            })
            .collect()
    }

    #[test]
    fn a_late_frame_does_not_hold_up_the_ones_after_it() {
        let mut work = vec![0.010; 600];
        for late in work.iter_mut().step_by(7) {
            *late = 0.022;
        }
        let times = shown(&work);
        let average = (times[599] - times[0]) / 599.0;
        assert!((average - 1.0 / 60.0).abs() < 1e-4, "{average} s a frame");
    }

    #[test]
    fn frames_do_not_rush_to_catch_up_after_a_stall() {
        let mut work = vec![0.002; 60];
        work[30] = 2.0;
        let times = shown(&work);
        for pair in times[30..].windows(2) {
            assert!((pair[1] - pair[0] - 1.0 / 60.0).abs() < 1e-4);
        }
    }

    fn played(times: &[f32]) -> Vec<f32> {
        let mut pace = Pace::default();
        times.iter().map(|time| pace.next(*time)).collect()
    }

    #[test]
    fn uneven_timing_still_moves_evenly() {
        let times = [0.0167, 0.028, 0.005, 0.0167, 0.006, 0.027].repeat(50);
        assert!(played(&times).iter().all(|time| *time == REFRESH));
    }

    #[test]
    fn the_game_keeps_time_at_any_frame_rate() {
        // `Beat` allows no more than 60.
        for hertz in [30.0, 45.0, 50.0, 60.0] {
            let times = vec![1.0 / hertz; hertz as usize * 60];
            let minute: f32 = played(&times).iter().sum();
            assert!((minute - 60.0).abs() < 0.5, "{hertz} Hz played {minute} s");
        }
    }
}
