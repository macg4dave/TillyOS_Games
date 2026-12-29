//! Dusty's Wool Chase: an endless run over desks and shelves.

mod dusty;
mod furniture;
mod level;
mod panels;
mod rooms;
mod sim;
mod things;

use dusty::Spring;
use kit::cast::{Actor, Dusty, Ruby, Trophy};
use kit::draw::Bend;
use kit::input::{Action, held, pressed};
use kit::{
    Align, Badge, End, Game, GameInfo, HEIGHT, Kit, STEP, Sound, Start, WIDTH, draw, palette,
};
use level::{Kind, Surface};
use macroquad::prelude::*;
use rooms::Rooms;
use sim::{DUSTY_X, Event, Input, Sim, TOPSY, TURN};
use std::f32::consts::PI;
use things::{LEMON, Pictures};

pub const INFO: GameInfo = GameInfo {
    id: "wool-chase",
    name: "Dusty's Wool Chase",
    blurb: "Run, jump and grab the wool!",
    controls: &[
        "Space, Up or tap: jump",
        "Hold for a higher jump",
        "Press again in the air: double jump",
        "Down: drop faster",
    ],
    relaxed: "Bumps never cost a heart",
    music: include_bytes!("../../../../../assets/music/wool-chase.ogg"),
    badges: &[
        Badge {
            id: "streak",
            name: "Full basket",
            how: "Reach Wool x5",
        },
        Badge {
            id: "far",
            name: "Long run",
            how: "Score 20,000 points",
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

struct WoolChase {
    sim: Sim,
    rooms: Rooms,
    input: Input,
    dusty: Actor<Dusty>,
    pictures: Pictures,
    ruby: Actor<Ruby>,
    /// Seconds played. All that moves goes by this, so a pause stops it.
    clock: f32,
    spring: Spring,
    /// Seconds until Ruby is gone again.
    ruby_left: f32,
}

impl WoolChase {
    fn new(start: Start) -> WoolChase {
        WoolChase {
            sim: Sim::new(start),
            rooms: Rooms::new(start.seed),
            input: Input::default(),
            dusty: Actor::load(),
            pictures: Pictures::load(),
            ruby: Actor::load(),
            clock: 0.0,
            spring: Spring::new(),
            ruby_left: 0.0,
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

    /// Which way up the world is, for `Screen::tumble`.
    fn tall(&self) -> f32 {
        let topsy = self.sim.topsy;
        let turned = (topsy / TURN).min((TOPSY - topsy) / TURN).clamp(0.0, 1.0);
        (turned * PI).cos()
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
                drop: held(Action::Down),
                ..Input::default()
            }
        };
    }

    fn step(&mut self, kit: &mut Kit) {
        let before = self.sim.travelled;
        self.input.soft = self
            .sim
            .desk()
            .is_some_and(|desk| self.rooms.soft_at(before, desk.start, desk.end));
        self.sim.step(self.input);
        // One press is one jump, however many steps this frame has.
        self.input.jump = false;
        self.clock += STEP;
        let start = self.sim.travelled - DUSTY_X;
        self.rooms.step(STEP, start, start + WIDTH);
        self.spring.step(STEP);
        self.ruby_left = (self.ruby_left - STEP).max(0.0);
        kit.bursts.step(STEP, self.sim.travelled - before);

        let paws = vec2(DUSTY_X, self.sim.y);
        for event in std::mem::take(&mut self.sim.events) {
            match event {
                Event::Jump => {
                    self.spring.jump();
                    kit.sounds.play(Sound::Jump);
                    kit.bursts.throw(paws, 6, 160.0, FRAME);
                }
                Event::AirJump => {
                    self.spring.jump();
                    kit.sounds.play(Sound::AirJump);
                    kit.bursts.throw(paws, 12, 220.0, palette::GOLD);
                }
                Event::Land => {
                    self.spring.land();
                    kit.sounds.play(Sound::Land);
                    kit.bursts.throw(paws, 5, 130.0, FRAME);
                }
                Event::Rebound => {
                    self.spring.land();
                    kit.sounds.play(Sound::Spring);
                    kit.bursts.throw(paws, 8, 180.0, FRAME);
                }
                Event::Pick { x, y, look } => {
                    let step = (self.sim.streak.saturating_sub(1) % 6) as u8;
                    kit.sounds.play(Sound::Pick(step));
                    let at = vec2(self.on_screen(x), y - 17.0);
                    kit.bursts.throw(at, 7, 240.0, palette::yarn(look as usize));
                }
                Event::Zoomies => {
                    kit.sounds.play(Sound::Power);
                    kit.screen.shake(8.0);
                    kit.bursts.throw(paws, 30, 420.0, palette::LEAF);
                }
                Event::Treats => {
                    self.ruby_left = RUBY_STAYS;
                    kit.sounds.play(Sound::Select);
                }
                Event::Munch { x, y } => {
                    kit.sounds.play(Sound::Power);
                    let at = vec2(self.on_screen(x), y - 30.0);
                    kit.bursts.throw(at, 30, 420.0, palette::GOLD);
                }
                Event::Yuck => {
                    kit.sounds.play(Sound::Yuck);
                    kit.bursts.throw(paws, 18, 320.0, LEMON);
                }
                Event::Smash { kind, x, y } => {
                    kit.sounds.play(knock(kind));
                    kit.screen.shake(10.0);
                    let at = vec2(self.on_screen(x), y - 30.0);
                    kit.bursts.throw(at, 24, 520.0, palette::CORAL);
                }
                Event::Bump { kind } => {
                    kit.sounds.play(knock(kind));
                    kit.sounds.play(Sound::Hurt);
                    kit.screen.shake(16.0);
                    kit.bursts.throw(paws, 20, 380.0, palette::MULBERRY);
                }
                Event::Fall => {
                    kit.sounds.play(Sound::Fall);
                    kit.screen.shake(12.0);
                }
            }
        }
    }

    fn draw(&self, kit: &Kit) {
        let start = self.sim.travelled - DUSTY_X;
        // The status stays the right way up.
        kit.screen.tumble(self.tall(), || {
            self.rooms.draw(kit, start, self.clock);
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
            dusty::draw(&self.dusty, &self.sim, &self.spring);
            kit.screen.opaque(|| kit.bursts.draw());
        });
        self.draw_ruby(kit);
        panels::draw_status(kit, &self.sim);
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

/// What it sounds like to run into something.
fn knock(kind: Kind) -> Sound {
    match kind {
        Kind::Mug => Sound::Clink,
        Kind::Plant => Sound::Rustle,
        _ => Sound::Thump,
    }
}
