//! Cable Tangle: join Ruby's PC to the socket before the power comes on.

mod board;
mod controls;
mod desk;
mod gadgets;
mod panels;
mod pieces;
mod sim;
mod wishes;

use board::{Cell, DOWN, LEFT, Place, RIGHT, UP};
use controls::{Repeat, Touch};
use desk::{JOINED, LAID, Moment, SIZE, middle, square_at};
use kit::cast::{self, Actor, Dusty, Trophy};
use kit::input::{Action, held, pressed};
use kit::props::Props;
use kit::{
    Backdrop, Badge, End, Game, GameInfo, Kit, Points, Ruby, STEP, Sound, Start, draw, palette,
};
use macroquad::prelude::*;
use sim::{Event, Input, Sim};
use std::collections::VecDeque;
use std::f32::consts::PI;

pub const INFO: GameInfo = GameInfo {
    id: "cable-tangle",
    name: "Cable Tangle",
    blurb: "Five stars mend a fuse!",
    controls: &[
        "Pointer or {up}{left}{down}{right}: pick.  {turn-left} and {turn-right}: turn",
        "Click or {main}: place it for good",
        "Two-finger tap or {swap}: turn, or patch",
        "Socket: finish early. Dusty: shoo!",
    ],
    relaxed: "No clock, no rush",
    boards: 0,
    music: include_bytes!("../../../../../assets/music/cable-tangle.ogg"),
    badges: &[
        Badge {
            id: "first",
            name: "Power up",
            how: "Switch on the PC",
        },
        Badge {
            id: "five",
            name: "Halfway there",
            how: "Reach board 5",
        },
        Badge {
            id: "long",
            name: "Long way round",
            how: "Power 20 tiles of cable",
        },
        Badge {
            id: "longer",
            name: "Scenic route",
            how: "Power 30 tiles of cable",
        },
        Badge {
            id: "cross",
            name: "Criss-cross",
            how: "Cross a cable over itself",
        },
        Badge {
            id: "knot",
            name: "Cat's cradle",
            how: "Cross one cable 3 times",
        },
        Badge {
            id: "fish",
            name: "Fish finder",
            how: "Power 10 fish in a game",
        },
        Badge {
            id: "alarm",
            name: "Wide awake",
            how: "Reach an alarm clock",
        },
        Badge {
            id: "early",
            name: "Can't wait",
            how: "Switch on with 15 seconds left",
        },
        Badge {
            id: "score",
            name: "Bright spark",
            how: "Score 5,000 points",
        },
        Badge {
            id: "win",
            name: "Master of wires",
            how: "Clear all nine boards",
        },
        Badge {
            id: "safe",
            name: "Safe hands",
            how: "Win from board 1 with no blown fuse",
        },
    ],
    start: |start| Box::new(CableTangle::new(start)),
};

/// Seconds between one touch and the next when the game plays itself.
const DEMO_WAIT: f32 = 0.3;
/// Seconds that Dusty takes to hop to another square.
const HOP: f32 = 0.42;
/// Seconds between glints when they run along a cable that works.
const GLINT: f32 = 0.05;

struct CableTangle {
    sim: Sim,
    room: Backdrop,
    input: Input,
    /// The cursor follows the pointer only when it moves, so keys work as well.
    pointer: Option<Vec2>,
    dusty: Actor<Dusty>,
    props: Props,
    ruby: Ruby,
    points: Points,
    clock: f32,
    /// How far the tail of the cat clock has swung. It speeds up near the end.
    swing: f32,
    /// In a demo, seconds since the last touch.
    thought: f32,
    repeat: Repeat,
    /// Seconds since the board was laid out.
    laid: f32,
    /// The square touched last, and seconds since then.
    touched: (Place, f32),
    /// Where Dusty hopped from, and seconds since then.
    hopped: (Place, f32),
    /// Where glints are still to come, along a cable that works, and seconds to
    /// the next one.
    glints: VecDeque<Vec2>,
    glint: f32,
}

impl CableTangle {
    fn new(start: Start) -> CableTangle {
        let mut game = CableTangle {
            room: Backdrop::new(&desk::PICTURES, desk::picture_of(start.board)),
            sim: Sim::new(start),
            input: Input::default(),
            pointer: None,
            dusty: Actor::load(),
            props: Props::load(),
            ruby: Ruby::new(cast::Ruby::Treats, 230.0),
            points: Points::default(),
            clock: 0.0,
            swing: 0.0,
            thought: 0.0,
            repeat: Repeat::default(),
            laid: 0.0,
            touched: ((0, 0), 9.0),
            hopped: ((0, 0), 9.0),
            glints: VecDeque::new(),
            glint: 0.0,
        };
        game.lay_out();
        game
    }

    fn hear(&mut self, event: Event, kit: &mut Kit) {
        match event {
            Event::Move => {}
            Event::Put(place) => {
                self.touched = (place, 0.0);
                kit.sounds.play(Sound::Thump);
                kit.bursts.throw(middle(place), 5, 120.0, pieces::PLATE);
            }
            Event::Turn => kit.sounds.play(Sound::Tick),
            Event::Time { place, seconds } => {
                self.points.add(middle(place), format!("{seconds}s"));
                if seconds > 1 {
                    self.ruby.cheer("More time!");
                    kit.sounds.play(Sound::Clink);
                    kit.bursts.throw(middle(place), 16, 300.0, JOINED);
                }
            }
            Event::Patched(place) => {
                self.ruby
                    .cheer_from(&["Patched up!", "All mended!", "Good as new!"]);
                kit.sounds.play(Sound::Rustle);
                kit.bursts.throw(middle(place), 12, 260.0, pieces::CLOTH);
                kit.bursts.ring(middle(place), 64.0, pieces::CLOTH);
            }
            Event::Hop { from, .. } => {
                self.hopped = (from, 0.0);
                self.ruby
                    .cheer_from(&["Shoo, Dusty!", "Off you hop!", "Mind the cat!"]);
                kit.sounds.play(Sound::Jump);
            }
            Event::SwitchOn(place) => self.switch_on(place, kit),
            Event::Granted { stars, points } => {
                let at = panels::last_star(stars);
                kit.bursts.throw(at, 12, 240.0, palette::GOLD);
                kit.bursts.ring(at, 60.0, palette::GOLD);
                if points > 0 {
                    self.points.add(at + vec2(0.0, 90.0), points);
                }
                self.ruby.cheer_from(&[
                    "My wish! A star!",
                    "Just what I wished!",
                    "You remembered!",
                ]);
                kit.sounds.play(Sound::Skill);
            }
            Event::Mended => {
                let at = panels::mended_fuse(self.sim.fuses);
                kit.bursts.throw(at, 16, 260.0, palette::GOLD);
                kit.bursts.ring(at, 70.0, palette::GOLD);
                self.ruby.cheer("Good as new!");
                kit.sounds.play(Sound::Power);
            }
            Event::Refuse => kit.sounds.play(Sound::Land),
            Event::Joined => {
                self.ruby.cheer("It reaches!");
                kit.sounds.play(Sound::Clink);
            }
            Event::Tick => kit.sounds.play(Sound::Tick),
            Event::PowerOn => {
                self.ruby.cheer("Power on!");
                kit.sounds.play(Sound::Jump);
            }
            Event::Powered {
                place,
                points,
                nth,
                crossing,
                treat,
            } => {
                let at = middle(place);
                // At full speed they would pile up, and the PC shows the total.
                if !self.sim.fast() {
                    self.points.add(at, points);
                }
                kit.sounds.play(Sound::Pick((nth - 1) as u8 % 6));
                kit.bursts.throw(at, 4, 160.0, palette::GOLD);
                match (nth, crossing) {
                    _ if treat => self.ruby.cheer("Yum, fish!"),
                    (_, true) => self.ruby.cheer("Criss-cross!"),
                    (10, _) => self.ruby.cheer("So long!"),
                    (20, _) => self.ruby.cheer("Purrfect!"),
                    (30, _) => self.ruby.cheer("Wow!"),
                    _ => {}
                }
            }
            Event::Blown(place) => {
                self.ruby.cheer("Oh no!");
                kit.sounds.play(Sound::Zap);
                kit.screen.shake(7.0);
                kit.bursts.ring(middle(place), 110.0, palette::CORAL);
                kit.bursts.throw(middle(place), 30, 420.0, palette::CORAL);
            }
            Event::Lit { place, points } => {
                let at = middle(place);
                self.points.add_score(at, points, "");
                self.ruby.cheer_from(&[
                    "It works!",
                    "We have power!",
                    "Bright idea!",
                    "Lights on!",
                ]);
                kit.sounds.play(Sound::Power);
                kit.bursts.throw(at, 30, 420.0, palette::GOLD);
                kit.bursts.ring(at, 150.0, palette::GOLD);
                let legs = self.sim.board.cable().legs;
                self.glints = legs.iter().map(|leg| middle(leg.place)).collect();
            }
            Event::NextBoard => {
                self.lay_out();
                kit.sounds.play(Sound::Rustle);
            }
        }
    }

    /// Begins on a new board, and says what Ruby would like.
    fn lay_out(&mut self) {
        self.laid = 0.0;
        self.glints.clear();
        self.ruby.cheer(self.sim.wish.asked());
    }

    /// A gadget comes on.
    fn switch_on(&mut self, place: Place, kit: &mut Kit) {
        let (cheer, sound) = match self.sim.board.get(place) {
            Cell::Block(1) => ("Let there be light!", Sound::Clink),
            Cell::Block(2) => ("Ooh, music!", Sound::Key),
            _ => ("Lovely breeze!", Sound::Rustle),
        };
        self.ruby.cheer(cheer);
        kit.sounds.play(sound);
        kit.bursts.throw(middle(place), 10, 240.0, palette::PAPER);
        kit.bursts.ring(middle(place), 64.0, palette::GOLD);
    }

    /// Glints run from the socket to the PC once it works.
    fn step_glints(&mut self, kit: &mut Kit) {
        self.glint -= STEP;
        if self.glint > 0.0 {
            return;
        }
        if let Some(at) = self.glints.pop_front() {
            self.glint = GLINT;
            kit.bursts.throw(at, 3, 200.0, palette::PAPER);
            kit.bursts.ring(at, 40.0, palette::GOLD);
        }
    }

    /// Corners around the square that the keys and clicks act on.
    fn draw_cursor(&self) {
        let at = middle(self.sim.cursor);
        let reach = SIZE / 2.0 + (self.clock * 5.0).sin() * 1.5;
        for (grow, colour) in [(3.0, palette::INK), (0.0, palette::GOLD)] {
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let corner = at + vec2(x, y) * reach;
                let (wide, long) = (6.0 + grow * 2.0, 26.0 + grow * 2.0);
                let start = corner + vec2(x, y) * (3.0 + grow);
                let bar = |w: f32, h: f32| {
                    let left = if x > 0.0 { start.x - w } else { start.x };
                    let top = if y > 0.0 { start.y - h } else { start.y };
                    draw_rectangle(left, top, w, h, colour);
                };
                bar(long, wide);
                bar(wide, long);
            }
        }
    }

    /// Dusty sits on the board, in the way as ever, or hops out of it.
    fn draw_dusty(&self) {
        let mut cells = self.sim.board.cells();
        let Some((place, _)) = cells.find(|(_, cell)| *cell == Cell::DUSTY) else {
            return;
        };
        let foot = vec2(0.0, SIZE / 2.0 + 2.0);
        let feet = middle(place) + foot;
        let (from, since) = self.hopped;
        if since < HOP {
            let along = since / HOP;
            let from = middle(from) + foot;
            let ground = from.lerp(feet, along);
            let high = (along * PI).sin() * 58.0;
            draw::shadow(ground, 84.0, high);
            let bend = draw::Bend {
                flip_x: feet.x < from.x,
                ..Default::default()
            };
            let up = ground - vec2(0.0, high);
            self.dusty.draw(Dusty::Leap, up, 124.0, bend);
            return;
        }
        let bend = draw::Bend {
            squash: draw::breath(self.clock),
            ..Default::default()
        };
        // A little light behind her, as she is as dark as the shadows.
        let light = palette::PAPER.with_alpha(0.32);
        draw::glow(feet.x, feet.y - 44.0, 50.0, light);
        draw::shadow(feet - vec2(0.0, 5.0), 84.0, 0.0);
        let pose = Dusty::resting(self.clock);
        self.dusty.draw(pose, feet, 116.0, bend);
    }
}

impl Game for CableTangle {
    fn input(&mut self, kit: &Kit, demo: bool) {
        if demo {
            self.input = Input::default();
            if self.thought >= DEMO_WAIT {
                self.thought = 0.0;
                self.input = self.sim.autopilot();
            }
            return;
        }
        let pointer = kit.screen.mouse();
        let moved = self
            .pointer
            .replace(pointer)
            .is_some_and(|last| last != pointer);
        let arrows = [
            (Action::Right, RIGHT),
            (Action::Down, DOWN),
            (Action::Left, LEFT),
            (Action::Up, UP),
        ];
        let side_for = |on: fn(Action) -> bool| {
            let mut arrows = arrows.into_iter();
            arrows.find_map(|(action, side)| on(action).then_some(side))
        };
        let go = self
            .repeat
            .next(self.clock, side_for(pressed), side_for(held));
        let tap = is_mouse_button_pressed(MouseButton::Right);
        let touch = Touch {
            under: square_at(pointer),
            moved,
            click: is_mouse_button_pressed(MouseButton::Left),
            tap,
            // Up and Down also work the main buttons of other games. Here they
            // only move, which leaves the space bar and the touchpad.
            confirm: pressed(Action::Confirm),
            turn: usize::from(pressed(Action::TurnRight))
                + 3 * usize::from(pressed(Action::TurnLeft)),
            patch: pressed(Action::Swap) && !pressed(Action::Down) && !tap,
        };
        self.input = touch.add_to(self.input, go);
    }

    fn step(&mut self, kit: &mut Kit) {
        self.clock += STEP;
        self.thought += STEP;
        self.laid += STEP;
        self.touched.1 += STEP;
        self.hopped.1 += STEP;
        self.room.step(desk::picture_of(self.sim.number), STEP);
        self.swing += STEP * if self.sim.hurry() { 9.0 } else { 4.0 };
        self.ruby.step(STEP);
        self.points.step(STEP);
        kit.bursts.step(STEP, 0.0);

        // One press is one touch, however many steps this frame has.
        self.sim.step(std::mem::take(&mut self.input));
        for event in std::mem::take(&mut self.sim.events) {
            self.hear(event, kit);
        }
        if kit.calm() {
            // Everything is in its place at once.
            self.laid = self.laid.max(LAID);
        }
        self.step_glints(kit);
    }

    fn draw(&self, kit: &Kit) {
        self.room.draw(&kit.screen);
        desk::draw_lights(&self.sim, self.clock);
        let now = Moment {
            clock: self.clock,
            laid: self.laid,
            touched: self.touched,
        };
        desk::draw_tiles(&self.sim, &now);
        desk::draw_ends(&self.sim, &self.props, &now);
        desk::draw_prizes(&self.sim, &now);
        if self.laid >= LAID {
            self.draw_dusty();
        }
        kit.screen.opaque(|| {
            self.draw_cursor();
            kit.bursts.draw();
        });
        self.ruby.draw(&kit.screen, panels::RIGHT_X);
        panels::draw_status(kit, &self.sim, self.swing);
        panels::draw_wish(kit, &self.sim);
        self.points.draw(&kit.screen);
    }

    fn score(&self) -> u32 {
        self.sim.score
    }

    fn reached(&self) -> Option<(usize, u32)> {
        self.sim.reached()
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
