//! A game that plays itself for a while, for checks and screenshots.

use crate::Screen;
use crate::pace::REFRESH;
use macroquad::prelude::*;
use std::path::PathBuf;

/// What to play for how long, and where to put a picture of the end.
pub struct Demo {
    pub seconds: f32,
    pub shot: Option<PathBuf>,
}

/// The first frames include opening the window, so they are not measured.
const WARM_UP: usize = 30;
/// The most of one frame that counts. A window that is slow to open, or hidden
/// for a while, stops the frames, and must not use up the demo.
const STALL: f32 = 0.25;

/// A demo on its way.
pub struct Run {
    demo: Demo,
    played: f32,
    frame_times: Vec<f32>,
}

impl Run {
    pub fn new(demo: Demo) -> Run {
        Run {
            demo,
            played: 0.0,
            frame_times: Vec::new(),
        }
    }

    pub fn frame(&mut self, time: f32) {
        self.played += time.min(STALL);
        self.frame_times.push(time);
    }

    pub fn done(&self) -> bool {
        self.played >= self.demo.seconds && self.frame_times.len() > WARM_UP
    }

    /// Saves the picture and prints the frame times.
    pub fn report(&self, screen: &Screen) {
        if let Some(shot) = &self.demo.shot {
            screen.picture().export_png(&shot.to_string_lossy());
            println!("Saved {}", shot.display());
        }
        let mut times: Vec<f32> = self.frame_times.iter().skip(WARM_UP).copied().collect();
        times.sort_by(f32::total_cmp);
        let Some(slowest) = times.last() else {
            return;
        };
        let total = times.iter().sum::<f32>();
        let average = total / times.len() as f32;
        let refreshes = (total / REFRESH).round();
        let missed = (refreshes - times.len() as f32).max(0.0);
        let nearly_all = times[times.len() * 99 / 100];
        println!(
            "{} frames at {}x{}: average {:.1} ms, 99% within {:.1} ms, slowest {:.1} ms, \
             missed {missed} of {refreshes} refreshes",
            times.len(),
            screen_width(),
            screen_height(),
            average * 1000.0,
            nearly_all * 1000.0,
            slowest * 1000.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_slow_to_open_does_not_use_up_the_demo() {
        let mut run = Run::new(Demo {
            seconds: 5.0,
            shot: None,
        });
        run.frame(14.0);
        let mut frames = 0;
        while !run.done() {
            run.frame(REFRESH);
            frames += 1;
        }
        assert!((280..=300).contains(&frames), "ended after {frames} frames");
    }

    #[test]
    fn even_a_short_demo_has_frames_to_measure() {
        let mut run = Run::new(Demo {
            seconds: 0.1,
            shot: None,
        });
        while !run.done() {
            run.frame(1.0);
        }
        assert!(run.frame_times.len() > WARM_UP);
    }
}
