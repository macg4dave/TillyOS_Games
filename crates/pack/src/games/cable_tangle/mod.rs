//! Cable Tangle: join Ruby's PC to the socket before the power comes on.

mod board;
mod controls;
mod desk;
mod panels;
mod pieces;
mod sim;

use board::{Cell, DOWN, LEFT, RIGHT, UP};
use controls::{Repeat, Touch};
use desk::{JOINED, SIZE, middle, square_at};
use kit::cast::{self, Actor, Dusty, Trophy};
use kit::input::{Action, held, pressed};
use kit::props::Props;
use kit::{Badge, End, Game, GameInfo, Kit, Points, Ruby, STEP, Sound, Start, draw, palette};
use macroquad::prelude::*;
use sim::{Event, Input, Sim};

pub const INFO: GameInfo = GameInfo {
    id: "cable-tangle",
    name: "Cable Tangle",
    blurb: "Long cables score more!",
    controls: &[
        "Pointer or arrows: pick a square",
        "Click or Space: place, then turn",
        "Two-finger tap or X: take back, swap",
        "Press the socket to finish early",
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

struct CableTangle {
    sim: Sim,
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
}

impl CableTangle {
    fn new(start: Start) -> CableTangle {
        CableTangle {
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
        }
    }

    fn hear(&mut self, event: Event, kit: &mut Kit) {
        match event {
            Event::Move => {}
            Event::Put(place) => {
                kit.sounds.play(Sound::Thump);
                kit.bursts.throw(middle(place), 5, 120.0, pieces::PLATE);
            }
            Event::Turn(_) => kit.sounds.play(Sound::Tick),
            Event::Time { place, seconds } => {
                self.points.add(middle(place), format!("{seconds}s"));
                if seconds > 1 {
                    self.ruby.cheer("More time!");
                    kit.sounds.play(Sound::Clink);
                    kit.bursts.throw(middle(place), 16, 300.0, JOINED);
                }
            }
            Event::Lift(_) => kit.sounds.play(Sound::Rustle),
            Event::Swap => kit.sounds.play(Sound::Select),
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
                kit.screen.shake(12.0);
                kit.bursts.throw(middle(place), 30, 420.0, palette::CORAL);
            }
            Event::Lit { place, points } => {
                self.points.add(middle(place), points);
                self.ruby.cheer("It works!");
                kit.sounds.play(Sound::Power);
                kit.bursts.throw(middle(place), 30, 420.0, palette::GOLD);
            }
            Event::NextBoard => kit.sounds.play(Sound::Rustle),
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

    /// Dusty sits on the desk, in the way as ever.
    fn draw_dusty(&self) {
        let mut cells = self.sim.board.cells();
        if let Some((place, _)) = cells.find(|(_, cell)| *cell == Cell::Block(0)) {
            let feet = middle(place) + vec2(0.0, SIZE / 2.0 + 6.0);
            let bend = draw::Bend {
                squash: draw::breath(self.clock),
                ..Default::default()
            };
            draw::shadow(feet - vec2(0.0, 5.0), 84.0, 0.0);
            let pose = Dusty::resting(self.clock);
            self.dusty.draw(pose, feet, 120.0, bend);
        }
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
            swap: pressed(Action::Swap) && !pressed(Action::Down) && !tap,
        };
        self.input = touch.add_to(self.input, go);
    }

    fn step(&mut self, kit: &mut Kit) {
        self.clock += STEP;
        self.thought += STEP;
        self.swing += STEP * if self.sim.hurry() { 9.0 } else { 4.0 };
        self.ruby.step(STEP);
        self.points.step(STEP);
        kit.bursts.step(STEP, 0.0);

        // One press is one touch, however many steps this frame has.
        self.sim.step(std::mem::take(&mut self.input));
        for event in std::mem::take(&mut self.sim.events) {
            self.hear(event, kit);
        }
    }

    fn draw(&self, kit: &Kit) {
        kit.screen.opaque(desk::draw_desk);
        desk::draw_tiles(&self.sim, self.clock);
        desk::draw_ends(&self.sim, &self.props);
        desk::draw_prizes(&self.sim, self.clock);
        self.draw_dusty();
        kit.screen.opaque(|| {
            self.draw_cursor();
            kit.bursts.draw();
        });
        self.ruby.draw(&kit.screen, panels::RIGHT_X);
        panels::draw_status(kit, &self.sim, self.swing);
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
