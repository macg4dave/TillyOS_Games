//! Dusty's Wool Chase: an endless run over desks and shelves.

mod dusty;
mod furniture;
mod level;
mod panels;
mod rooms;
mod sim;
mod things;

use dusty::Spring;
use kit::cast::{Actor, Ruby, Trophy};
use kit::draw::Bend;
use kit::input::{Action, held, pressed};
use kit::puppet::{Doll, cats};
use kit::{
    Align, Badge, End, Game, GameInfo, Ground, HEIGHT, Kit, Points, STEP, Sound, Start, WIDTH,
    draw, palette,
};
use level::{Kind, Surface, pace_at};
use macroquad::prelude::*;
use macroquad::rand::RandGenerator;
use rooms::{Rooms, Scene};
use sim::{DUSTY_X, Event, Input, SMASH_POINTS, Sim, TOPSY, TREAT_POINTS, TURN};
use std::f32::consts::PI;
use things::{Falling, LEMON, Pictures};

pub const INFO: GameInfo = GameInfo {
    id: "wool-chase",
    name: "Dusty's Wool Chase",
    blurb: "Run, jump and grab the wool!",
    controls: &[
        "{main}, {up}, Up or tap: jump",
        "Hold for a higher jump",
        "Press again in the air: double jump",
        "{down} or Down: dive, and pounce",
    ],
    relaxed: "Bumps never cost a heart",
    boards: 0,
    music: include_bytes!("../../../../../assets/music/wool-chase.ogg"),
    badges: &[
        Badge {
            id: "start",
            name: "First steps",
            how: "Score 2,000 points",
        },
        Badge {
            id: "far",
            name: "Long run",
            how: "Score 20,000 points",
        },
        Badge {
            id: "marathon",
            name: "Marathon cat",
            how: "Score 50,000 points",
        },
        Badge {
            id: "clean",
            name: "Light paws",
            how: "Score 10,000 without losing a heart",
        },
        Badge {
            id: "streak",
            name: "Full basket",
            how: "Reach Wool x5",
        },
        Badge {
            id: "wool",
            name: "Wool mountain",
            how: "Grab 500 balls of wool in a game",
        },
        Badge {
            id: "fish",
            name: "Fish supper",
            how: "Eat a big fish",
        },
        Badge {
            id: "catnip",
            name: "Zoom zoom",
            how: "Find catnip 5 times in a game",
        },
        Badge {
            id: "smash",
            name: "Bull in a wool shop",
            how: "Smash 10 things with the zoomies",
        },
        Badge {
            id: "bounce",
            name: "Bouncy cat",
            how: "Bounce 20 times in a game",
        },
        Badge {
            id: "lemon",
            name: "Sour face",
            how: "Run into a lemon",
        },
        Badge {
            id: "win",
            name: "Nine lives",
            how: "Collect nine lives",
        },
    ],
    start: |start| Box::new(WoolChase::new(start)),
};

const FRAME: Color = Color::from_hex(0xE9DDF3);
/// How long Ruby stays, and how long she takes to pop up or down.
const RUBY_STAYS: f32 = 3.0;
const RUBY_POPS: f32 = 0.25;
/// How often paws on a piano press a key.
const KEY_CHANCE: f32 = 0.05;

struct WoolChase {
    sim: Sim,
    rooms: Rooms,
    scenes: Vec<Scene>,
    /// Chance in what is heard, apart from the level so it cannot change it.
    rng: RandGenerator,
    input: Input,
    dusty: Doll,
    pictures: Pictures,
    ruby: Actor<Ruby>,
    /// Seconds played. All that moves goes by this, so a pause stops it.
    clock: f32,
    spring: Spring,
    /// Seconds until Ruby is gone again.
    ruby_left: f32,
    points: Points,
    /// What she has knocked off the furniture.
    falling: Vec<Falling>,
    /// Seconds since the wool was last worth more.
    worth_more: f32,
}

impl WoolChase {
    fn new(start: Start) -> WoolChase {
        let rng = RandGenerator::new();
        rng.srand(start.seed);
        WoolChase {
            sim: Sim::new(start),
            rooms: Rooms::new(start.seed),
            scenes: rooms::scenes(),
            rng,
            input: Input::default(),
            dusty: Doll::load(&cats::DUSTY),
            pictures: Pictures::load(),
            ruby: Actor::load(),
            clock: 0.0,
            spring: Spring::new(),
            ruby_left: 0.0,
            points: Points::default(),
            falling: Vec::new(),
            worth_more: f32::MAX,
        }
    }

    /// Level position to screen position.
    fn on_screen(&self, x: f32) -> f32 {
        x - self.sim.travelled + DUSTY_X
    }

    fn draw_surface(&self, surface: &Surface, start: f32) {
        let Surface {
            start: from,
            end,
            top,
            shelf,
        } = *surface;
        if shelf {
            furniture::shelf(furniture::Spot {
                left: from - start,
                top,
                wide: end - from,
                fabric: palette::WOOD,
                shade: palette::DARK_WOOD,
                clock: self.clock,
            });
        } else {
            self.rooms.furnish(start, from, end, top, self.clock);
        }
    }

    /// Sends something off the furniture. `speed` across is in shares of her pace.
    fn knock_off(&mut self, kind: Kind, foot: Vec2, speed: Vec2) {
        let speed = vec2(speed.x * pace_at(self.sim.travelled), speed.y);
        self.falling.push(Falling::new(kind, foot, speed));
    }

    /// Ruby pops up in the corner to announce a big fish, below where it comes on.
    fn draw_ruby(&self, kit: &Kit) {
        let left = self.ruby_left;
        if left <= 0.0 {
            return;
        }
        let up = (left / RUBY_POPS)
            .min((RUBY_STAYS - left) / RUBY_POPS)
            .clamp(0.0, 1.0);
        let feet = vec2(WIDTH - 104.0, HEIGHT + 210.0 * (1.0 - up));
        self.ruby.draw(Ruby::Treats, feet, 180.0, Bend::default());

        let bubble = Rect::new(feet.x - 306.0, feet.y - 138.0, 186.0, 76.0);
        draw::bubble(bubble, Vec2::X);
        let Vec2 { x, y } = bubble.center();
        kit.screen
            .text("Treats", x, y + 15.0, 46.0, palette::INK, Align::Centre);
    }
}

impl Game for WoolChase {
    fn input(&mut self, _kit: &Kit, demo: bool) {
        self.input = if demo {
            self.sim.autopilot()
        } else {
            Input {
                // A fast screen can show a frame without a step, which must not
                // lose the press.
                jump: self.input.jump || pressed(Action::Main),
                hold: held(Action::Main),
                // Down, or two fingers on the touchpad.
                drop: held(Action::Swap),
                ..Input::default()
            }
        };
    }

    fn step(&mut self, kit: &mut Kit) {
        let before = self.sim.travelled;
        let worth = self.sim.multiplier();
        self.input.soft = self
            .sim
            .desk()
            .is_some_and(|desk| self.rooms.ground_at(before, desk.start, desk.end) == Ground::Soft);
        self.sim.step(self.input);
        // One press is one jump, however many steps this frame has.
        self.input.jump = false;
        self.clock += STEP;
        let start = self.sim.travelled - DUSTY_X;
        self.rooms.step(STEP, start, start + WIDTH);
        self.spring.step(STEP, &self.sim);
        self.ruby_left = (self.ruby_left - STEP).max(0.0);
        self.points.step(STEP);
        self.falling.retain_mut(|falling| {
            let landed = falling.step(STEP);
            if landed {
                kit.sounds.play(knock(falling.kind()));
            }
            !landed
        });
        self.worth_more += STEP;
        kit.bursts.step(STEP, self.sim.travelled - before);

        let ground = underfoot(&self.sim, &self.rooms);
        if let Some(ground) = ground
            && dusty::paws_land(before, self.sim.travelled)
        {
            kit.sounds.play(paw_sound(ground, &self.rng));
            kit.bursts
                .puff(vec2(DUSTY_X - 20.0, self.sim.y), 2, 60.0, FRAME);
        }

        if self.sim.multiplier() > worth {
            self.worth_more = 0.0;
        }

        let paws = vec2(DUSTY_X, self.sim.y);
        for event in std::mem::take(&mut self.sim.events) {
            match event {
                Event::Jump => {
                    self.spring.jump();
                    kit.sounds.play(Sound::Jump);
                    kit.bursts.puff(paws, 6, 110.0, FRAME);
                }
                Event::AirJump => {
                    self.spring.jump();
                    kit.sounds.play(Sound::AirJump);
                    kit.bursts.ring(paws, 58.0, palette::PAPER);
                    kit.bursts.throw(paws, 12, 220.0, palette::GOLD);
                }
                Event::Land => {
                    self.spring.land();
                    kit.sounds.play(Sound::Land);
                    if let Some(ground) = ground {
                        kit.sounds.play(paw_sound(ground, &self.rng));
                    }
                    kit.bursts.puff(paws, 9, 170.0, FRAME);
                }
                Event::Rebound => {
                    self.spring.land();
                    kit.sounds.play(Sound::Spring);
                    kit.bursts.puff(paws, 9, 170.0, FRAME);
                }
                Event::Pick { x, y, look } => {
                    let step = (self.sim.streak.saturating_sub(1) % 6) as u8;
                    kit.sounds.play(Sound::Pick(step));
                    let at = vec2(self.on_screen(x), y - 17.0);
                    let colour = palette::yarn(look as usize);
                    kit.bursts.ring(at, 46.0, colour);
                    kit.bursts.throw(at, 7, 240.0, colour);
                }
                Event::Zoomies => {
                    kit.sounds.play(Sound::Power);
                    kit.bursts.ring(paws, 210.0, palette::GOLD);
                    kit.bursts.throw(paws, 30, 420.0, palette::LEAF);
                }
                Event::Treats => {
                    self.ruby_left = RUBY_STAYS;
                    kit.sounds.play(Sound::Select);
                }
                Event::Munch { x, y } => {
                    kit.sounds.play(Sound::Power);
                    let at = vec2(self.on_screen(x), y - 30.0);
                    kit.bursts.ring(at, 260.0, palette::GOLD);
                    kit.bursts.throw(at, 30, 420.0, palette::GOLD);
                    self.points.add_score(at, TREAT_POINTS, "");
                }
                Event::Yuck => {
                    kit.sounds.play(Sound::Yuck);
                    kit.bursts.throw(paws, 18, 320.0, LEMON);
                }
                Event::Smash { kind, x, y } => {
                    kit.sounds.play(knock(kind));
                    let at = vec2(self.on_screen(x), y - 30.0);
                    kit.bursts.throw(at, 24, 520.0, palette::CORAL);
                    self.points.add(at, SMASH_POINTS);
                    self.knock_off(kind, vec2(x, y), vec2(2.1, -820.0));
                }
                Event::Bump { kind, x, y, hurts } => {
                    kit.sounds.play(knock(kind));
                    self.knock_off(kind, vec2(x, y), vec2(1.5, -430.0));
                    if hurts {
                        kit.sounds.play(Sound::Hurt);
                        kit.screen.shake(5.0);
                        kit.bursts.throw(paws, 20, 380.0, palette::MULBERRY);
                    }
                }
                Event::Pounce { kind, x, y, points } => {
                    self.spring.land();
                    kit.sounds.play(knock(kind));
                    kit.sounds.play(Sound::Spring);
                    let at = vec2(self.on_screen(x), y - 60.0);
                    kit.bursts.ring(at, 80.0, palette::PAPER);
                    kit.bursts.throw(at, 16, 380.0, palette::GOLD);
                    self.points.add(at, points);
                    self.knock_off(kind, vec2(x, y), vec2(0.5, -260.0));
                }
                Event::Catch { x, y, points } => {
                    kit.sounds.play(Sound::Skill);
                    let at = vec2(self.on_screen(x), y - 40.0);
                    kit.bursts.ring(at, 90.0, palette::GOLD);
                    // Springs and cogs.
                    kit.bursts.throw(at, 22, 460.0, palette::GOLD);
                    self.points.add(at, points);
                }
                Event::Fall => {
                    kit.sounds.play(Sound::Fall);
                    kit.screen.shake(4.0);
                }
            }
        }
    }

    fn draw(&self, kit: &Kit) {
        let start = self.sim.travelled - DUSTY_X;
        // The status stays the right way up.
        kit.screen.tumble(tall(self.sim.topsy, kit.calm()), || {
            self.rooms.draw(kit, &self.scenes, start, self.clock);
            for surface in &self.sim.level.surfaces {
                let left = self.on_screen(surface.start);
                if left < WIDTH + 40.0 {
                    self.draw_surface(surface, start);
                }
            }

            for thing in &self.sim.level.things {
                let x = self.on_screen(thing.x);
                let reach = thing.kind.size().0 / 2.0 + 60.0;
                if (-reach..WIDTH + reach).contains(&x) {
                    things::draw(thing, x, &self.pictures, self.clock);
                }
            }
            if self.sim.zoomies > 0.0 && !kit.calm() {
                draw_wind(self.clock);
            }
            for falling in &self.falling {
                falling.draw(self.on_screen(falling.at.x), &self.pictures);
            }
            dusty::draw(&self.dusty, &self.sim, &self.spring, self.clock);
            kit.screen.opaque(|| kit.bursts.draw());
            self.points.draw(&kit.screen);
        });
        self.draw_ruby(kit);
        panels::draw_status(kit, &self.sim, &self.pictures, self.clock, self.worth_more);
    }

    fn score(&self) -> u32 {
        self.sim.score()
    }

    fn reached(&self) -> Option<(usize, u32)> {
        None
    }

    fn earned(&self, badge: &str) -> bool {
        self.sim.earned(badge)
    }

    fn end(&self) -> Option<End> {
        if self.sim.won() {
            Some(End::Won(Trophy::Dusty))
        } else {
            self.sim.over().then_some(End::Lost)
        }
    }
}

/// Which way up the world is, for `Screen::tumble`. With calm motion, a lemon
/// only makes her pull a face.
fn tall(topsy: f32, calm: bool) -> f32 {
    if calm {
        return 1.0;
    }
    let turned = (topsy / TURN).min((TOPSY - topsy) / TURN).clamp(0.0, 1.0);
    (turned * PI).cos()
}

/// Streaks of wind that rush past while she has the zoomies.
fn draw_wind(clock: f32) {
    const STREAKS: u8 = 12;
    for i in 0..STREAKS {
        let i = f32::from(i);
        let long = 160.0 + (i * 67.0) % 140.0;
        let gone = clock * (2300.0 + (i * 131.0) % 700.0) + i * 613.0;
        let x = WIDTH - gone.rem_euclid(WIDTH + long * 2.0) + long;
        let y = 128.0 + (i * 149.0) % (HEIGHT - 250.0);
        let (right, low) = (x + long, y + 4.0);
        // Bright at the front, on the left, and fading out behind.
        let corners = [vec2(x, low), vec2(x, y), vec2(right, y), vec2(right, low)];
        let white = palette::PAPER;
        draw::blend(corners, white.with_alpha(0.6), white.with_alpha(0.0));
    }
}

/// What Dusty is running along, unless she is in the air.
fn underfoot(sim: &Sim, rooms: &Rooms) -> Option<Ground> {
    let surface = sim
        .level
        .surface_at(sim.travelled, sim.y)
        .filter(|_| sim.grounded)?;
    Some(if surface.shelf {
        Ground::Wood
    } else {
        rooms.ground_at(sim.travelled, surface.start, surface.end)
    })
}

/// What paws coming down sound like. On a piano, they sometimes press a key.
fn paw_sound(ground: Ground, rng: &RandGenerator) -> Sound {
    if ground == Ground::Piano && rng.gen_range(0.0, 1.0) < KEY_CHANCE {
        Sound::Key
    } else {
        Sound::Step(ground)
    }
}

/// What it sounds like to run into something.
fn knock(kind: Kind) -> Sound {
    match kind {
        Kind::Mug => Sound::Clink,
        Kind::Plant => Sound::Rustle,
        _ => Sound::Thump,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use level::Level;

    #[test]
    fn paws_sound_like_what_she_runs_on_and_are_silent_in_the_air() {
        let desk = Surface {
            start: 0.0,
            end: 600.0,
            top: 560.0,
            shelf: false,
        };
        let shelf = Surface {
            top: 335.0,
            shelf: true,
            ..desk
        };
        let mut heard = Vec::new();
        for seed in 0..60 {
            let rooms = Rooms::new(seed);
            let mut sim = Sim::new(Start::default());
            // Each start brings another piece of furniture.
            let start = seed as f32;
            let end = start + 600.0;
            sim.level = Level::of(vec![
                Surface { start, end, ..desk },
                Surface {
                    start,
                    end,
                    ..shelf
                },
            ]);
            sim.travelled = 300.0;
            let ground = underfoot(&sim, &rooms);
            assert_eq!(ground, Some(rooms.ground_at(300.0, start, end)));
            heard.extend(ground.filter(|ground| !heard.contains(ground)));

            sim.y = shelf.top;
            assert_eq!(underfoot(&sim, &rooms), Some(Ground::Wood));
            sim.grounded = false;
            assert_eq!(underfoot(&sim, &rooms), None);
        }
        assert_eq!(heard.len(), 6, "only {heard:?}");
    }

    #[test]
    fn about_one_step_in_twenty_on_a_piano_plays_a_key_and_none_elsewhere() {
        let rng = RandGenerator::new();
        rng.srand(1);
        let keys = |ground| {
            (0..10_000)
                .filter(|_| paw_sound(ground, &rng) == Sound::Key)
                .count()
        };
        let on_piano = keys(Ground::Piano);
        assert!((400..=600).contains(&on_piano), "{on_piano} of 10,000");
        assert_eq!(keys(Ground::Wood), 0);
    }

    #[test]
    fn a_lemon_never_turns_the_world_over_with_calm_motion() {
        assert_eq!((tall(3.0, false), tall(0.0, false)), (-1.0, 1.0));
        for topsy in [TOPSY, 5.8, 3.0, 0.2, 0.0] {
            assert_eq!(tall(topsy, true), 1.0);
        }
    }
}
