//! What Dusty runs along in the Wool Chase, built a desk at a time just ahead of
//! her: desks, shelves, obstacles, wool and treats.
//!
//! Distances are virtual pixels. `y` grows downwards, as on screen.

use macroquad::rand::RandGenerator;

/// How far ahead the level is built: far enough beyond the right of the screen
/// to clear a run-up to the next gap before it shows.
const AHEAD: f32 = 2100.0;
const BEHIND: f32 = 500.0;

/// What the level is made of, at the start and at its hardest. It moves from one
/// to the other with `hardness`. Spaces are in seconds of running.
type Ramp = (f32, f32);
/// How many gaps out of a hundred take a double jump, and a very good one.
const WIDE_GAPS: Ramp = (14.0, 28.0);
const HUGE_GAPS: Ramp = (4.0, 14.0);
/// The widest gap of each sort. A double jump lasts about 1.4 when the far side
/// is level, so even the hardest leaves some give.
const NARROW: Ramp = (0.42, 0.58);
const WIDE: Ramp = (1.0, 1.14);
const HUGE: Ramp = (1.2, 1.3);
/// Room to land before the first obstacle, then the least and most between them.
const LANDING: Ramp = (1.8, 1.2);
const CLOSEST: Ramp = (1.6, 1.0);
const FURTHEST: Ramp = (2.6, 1.5);
/// Pixels to the next lemon, at least. It can be this and a half.
const LEMONS: Ramp = (14_000.0, 8_000.0);
/// Where the first of each may be.
const FIRST_WIDE_GAP: f32 = 4000.0;
const FIRST_HUGE_GAP: f32 = 9000.0;

/// How far a paw can hang over an edge.
pub const PAW: f32 = 26.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Wool,
    Catnip,
    /// Cats cannot stand the smell: it turns the world upside down.
    Lemon,
    /// A clockwork mouse, which runs away from her.
    Mouse,
    /// A cat treat from Ruby.
    Fish,
    Plant,
    Mug,
    Books,
}

impl Kind {
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Wool => (34.0, 34.0),
            Kind::Catnip | Kind::Lemon => (46.0, 46.0),
            Kind::Mouse => (64.0, 40.0),
            Kind::Fish => (432.0, 240.0),
            Kind::Plant => (46.0, 84.0),
            Kind::Mug => (44.0, 48.0),
            Kind::Books => (84.0, 54.0),
        }
    }

    pub fn obstacle(self) -> bool {
        matches!(self, Kind::Plant | Kind::Mug | Kind::Books)
    }
}

/// Something on the way. `x` is its middle and `y` its bottom.
#[derive(Clone, Copy)]
pub struct Thing {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    /// A random number for choosing its colour.
    pub look: u32,
}

/// Something to run on. Shelves hang above desks.
#[derive(Clone, Copy)]
pub struct Surface {
    pub start: f32,
    pub end: f32,
    pub top: f32,
    pub shelf: bool,
}

impl Surface {
    /// Whether she can stand on it, or could if she came down, at `x`.
    pub fn holds(&self, x: f32) -> bool {
        self.start - PAW <= x && x <= self.end + PAW
    }
}

/// Running speed after a distance: quick to pick up, then levelling off.
pub fn pace_at(travelled: f32) -> f32 {
    420.0 + 400.0 * (1.0 - (-travelled / 32_000.0).exp())
}

/// How hard the level is after a distance, from 0 to 1. Most of it comes in the
/// first minute or so, and the rest creeps up until about when a good player
/// wins. Then it stays: she never meets anything she cannot do.
fn hardness(travelled: f32) -> f32 {
    0.75 * (1.0 - (-travelled / 20_000.0).exp()) + 0.25 * (travelled / 240_000.0).min(1.0)
}

/// What to build at one point: how fast she runs there, and how hard it is.
#[derive(Clone, Copy)]
struct Stage {
    pace: f32,
    hardness: f32,
}

impl Stage {
    fn now(self, (easy, hard): Ramp) -> f32 {
        easy + (hard - easy) * self.hardness
    }
}

pub struct Level {
    rng: RandGenerator,
    pub surfaces: Vec<Surface>,
    pub things: Vec<Thing>,
    /// Where it is built up to, and the height of its last desk.
    built: f32,
    last_top: f32,
    /// Whether the last gap built was a wide one.
    after_wide: bool,
    next_catnip: f32,
    next_lemon: f32,
    next_mouse: f32,
    /// Chance for the mice alone, so that they change nothing else in a level.
    mice: RandGenerator,
}

impl Level {
    pub fn new(seed: u64) -> Level {
        let rng = RandGenerator::new();
        rng.srand(seed);
        let mice = RandGenerator::new();
        mice.srand(seed);
        let first = Surface {
            start: -600.0,
            end: 1100.0,
            top: 560.0,
            shelf: false,
        };
        let mut level = Level {
            rng,
            surfaces: vec![first],
            things: Vec::new(),
            built: first.end,
            last_top: first.top,
            after_wide: false,
            next_catnip: 9000.0,
            next_lemon: 6000.0,
            next_mouse: 2500.0,
            mice,
        };
        level.row_of_wool(600.0, 5, 520.0);
        level.build(0.0);
        level
    }

    /// Forgets what she has left behind, and builds what comes next.
    pub fn follow(&mut self, travelled: f32) {
        let behind = travelled - BEHIND;
        self.surfaces.retain(|surface| surface.end > behind);
        self.things.retain(|thing| thing.x > behind);
        self.build(travelled);
    }

    /// The desk at `x`, unless there is a gap.
    pub fn desk_at(&self, x: f32) -> Option<&Surface> {
        self.surfaces.iter().find(|it| !it.shelf && it.holds(x))
    }

    /// The desk or shelf at `x` that is exactly this high.
    pub fn surface_at(&self, x: f32, top: f32) -> Option<&Surface> {
        self.surfaces.iter().find(|it| it.holds(x) && it.top == top)
    }

    /// Adds desks until the level reaches past the right of the screen.
    ///
    /// Spaces are measured in seconds of running, so every jump stays possible
    /// as the pace rises. A test plays many levels to prove it.
    pub fn build(&mut self, travelled: f32) {
        while self.built < travelled + AHEAD {
            let stage = Stage {
                pace: pace_at(self.built),
                hardness: hardness(self.built),
            };
            let desk = self.add_desk(stage);
            let last = self.add_obstacles(desk, stage);
            self.add_wool(desk, stage);
            self.add_treat(desk, last, stage);
            self.built = desk.end;
            self.last_top = desk.top;
        }
    }

    /// Leaves a gap, with wool over it to show the way across, and puts a desk
    /// on the far side.
    fn add_desk(&mut self, stage: Stage) -> Surface {
        let pace = stage.pace;
        // The narrowest and widest gap, then how far the next desk can be up or
        // down. After a wide one comes an easy one, to catch her breath.
        let chance = self.rng.gen_range(0.0, 100.0);
        let huge = stage.now(HUGE_GAPS);
        let wide = huge + stage.now(WIDE_GAPS);
        let huge = !self.after_wide && self.built > FIRST_HUGE_GAP && chance < huge;
        let wide = !self.after_wide && self.built > FIRST_WIDE_GAP && chance < wide;
        self.after_wide = wide;
        let (narrowest, widest, climb, drop) = if huge {
            (1.15, stage.now(HUGE), -20.0, 60.0)
        } else if wide {
            (0.8, stage.now(WIDE), -60.0, 40.0)
        } else {
            (0.25, stage.now(NARROW), -100.0, 110.0)
        };
        let gap = self.rng.gen_range(narrowest, widest) * pace;
        if wide {
            // Room to land and take off again.
            let run_up = self.built - pace;
            self.things
                .retain(|thing| !thing.kind.obstacle() || thing.x < run_up);
        }
        let start = self.built + gap;
        let desk = Surface {
            start,
            end: start + self.rng.gen_range(2.2, 4.4) * pace,
            top: (self.last_top + self.rng.gen_range(climb, drop)).clamp(440.0, 600.0),
            shelf: false,
        };
        self.surfaces.push(desk);
        let highest = self.last_top.min(desk.top);
        if wide {
            self.arc_of_wool(self.built + 0.3 * pace, highest, pace);
            self.arc_of_wool(self.built + gap * 0.72, highest - 110.0, pace);
        } else {
            self.arc_of_wool(self.built + gap / 2.0, highest, pace);
        }
        desk
    }

    /// Sets things out along a desk to jump over. Returns where the last one is,
    /// or the start of the desk.
    fn add_obstacles(&mut self, desk: Surface, stage: Stage) -> f32 {
        let pace = stage.pace;
        let mut at = desk.start + stage.now(LANDING) * pace;
        let mut last = desk.start;
        while at < desk.end - 0.6 * pace {
            let kinds = [Kind::Plant, Kind::Mug, Kind::Books];
            let kind = kinds[self.rng.gen_range(0, kinds.len() as u32) as usize];
            self.place(kind, at, desk.top);
            last = at;
            if self.rng.gen_range(0.0, 1.0) < 0.6 {
                self.arc_of_wool(at, desk.top, pace);
            }
            at += self.rng.gen_range(stage.now(CLOSEST), stage.now(FURTHEST)) * pace;
        }
        last
    }

    /// Puts a row of wool along a desk, or on a shelf above it.
    fn add_wool(&mut self, desk: Surface, stage: Stage) {
        let pace = stage.pace;
        // Only a double jump reaches a shelf. After a wide gap she has just used
        // hers, and would hit the shelf by chance.
        if !self.after_wide && self.rng.gen_range(0.0, 1.0) < 0.4 {
            let shelf = Surface {
                start: desk.start + 0.5 * pace,
                end: desk.start + 1.6 * pace,
                top: desk.top - 225.0,
                shelf: true,
            };
            self.surfaces.push(shelf);
            self.row_of_wool(shelf.start + 40.0, 8, shelf.top - 24.0);
        } else {
            self.row_of_wool(desk.start + 0.35 * pace, 4, desk.top - 30.0);
        }
    }

    /// Hangs catnip or a lemon near the end of a desk, or sets a mouse down there,
    /// when one is due.
    fn add_treat(&mut self, desk: Surface, last_obstacle: f32, stage: Stage) {
        let (x, y) = (desk.end - 0.3 * stage.pace, desk.top - 130.0);
        if desk.end > self.next_catnip {
            self.place(Kind::Catnip, x, y);
            self.next_catnip = desk.end + self.rng.gen_range(14_000.0, 22_000.0);
        } else if desk.end > self.next_lemon && desk.end - last_obstacle > 1.1 * stage.pace {
            // Clear of the last jump, so running underneath always dodges it.
            self.place(Kind::Lemon, x, y);
            self.next_lemon = desk.end + self.rng.gen_range(1.0, 1.5) * stage.now(LEMONS);
        } else if desk.end > self.next_mouse && desk.end - last_obstacle > 1.6 * stage.pace {
            // With room to run away, and nothing in the way.
            self.things.push(Thing {
                kind: Kind::Mouse,
                x: desk.end - 0.75 * stage.pace,
                y: desk.top,
                look: 0,
            });
            self.next_mouse = desk.end + self.mice.gen_range(5_000.0, 9_000.0);
        }
    }

    /// Puts a big fish just past `edge`, the right of the screen, too big and
    /// low to miss. Returns whether there was a desk for it to come on over.
    pub fn bring_fish(&mut self, edge: f32) -> bool {
        let half = Kind::Fish.size().0 / 2.0;
        let x = edge + half + 80.0;
        // Running along the desk is enough to catch it.
        let under = self
            .surfaces
            .iter()
            .find(|desk| !desk.shelf && desk.start < x - half && desk.end > x + half);
        let Some(top) = under.map(|desk| desk.top) else {
            return false;
        };
        // It would hide anything there, so that goes. What already shows stays.
        let hidden = edge + 45.0..x + half + 60.0;
        self.things.retain(|thing| !hidden.contains(&thing.x));
        self.place(Kind::Fish, x, top - 60.0);
        true
    }

    fn place(&mut self, kind: Kind, x: f32, y: f32) {
        let look = self.rng.rand();
        self.things.push(Thing { kind, x, y, look });
    }

    fn row_of_wool(&mut self, start: f32, count: u32, y: f32) {
        for i in 0..count {
            self.place(Kind::Wool, start + i as f32 * 52.0, y);
        }
    }

    /// Five balls along the path of a jump.
    fn arc_of_wool(&mut self, middle: f32, top: f32, pace: f32) {
        for i in -2..=2_i32 {
            let across = i as f32;
            let y = top - 150.0 + across * across * 14.0;
            self.place(Kind::Wool, middle + across * 0.1 * pace, y);
        }
    }
}

#[cfg(test)]
impl Level {
    /// Only these, with nothing on them and nothing to come.
    pub fn of(surfaces: Vec<Surface>) -> Level {
        Level {
            surfaces,
            things: Vec::new(),
            built: f32::INFINITY,
            ..Level::new(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_harder_steadily_then_stays_the_same() {
        // Wide gaps and obstacles for each minute or so of the level.
        let mut counts = [0; 7];
        for seed in 0..100 {
            let mut level = Level::new(seed);
            level.build(350_000.0);
            let desks: Vec<_> = level.surfaces.iter().filter(|s| !s.shelf).collect();
            let gaps = desks.windows(2).filter_map(|pair| {
                let gap = pair[1].start - pair[0].end;
                (gap > 0.7 * pace_at(pair[0].end)).then_some(pair[0].end)
            });
            let obstacles = level.things.iter().filter(|thing| thing.kind.obstacle());
            for x in gaps.chain(obstacles.map(|thing| thing.x)) {
                if let Some(count) = counts.get_mut((x / 50_000.0) as usize) {
                    *count += 1;
                }
            }
        }
        // By time, as she covers the ground faster later on.
        let rates: Vec<f32> = (0_u8..)
            .zip(counts)
            .map(|(part, count)| count as f32 * pace_at(f32::from(part) * 50_000.0 + 25_000.0))
            .collect();
        assert!(rates[0] < rates[1] && rates[1] < rates[2], "{rates:?}");
        assert!(rates[2] > rates[0] * 1.2, "{rates:?}");
        let (last, before) = (rates[6], rates[4]);
        assert!((last / before - 1.0).abs() < 0.05, "{rates:?}");
    }
}
