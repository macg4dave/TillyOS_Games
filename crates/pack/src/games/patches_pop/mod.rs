//! Patches Pop: Patches bats wool at the wool above, and three alike pop.

mod board;
mod cheers;
mod drawings;
mod layout;
mod levels;
mod panels;
mod patches;
mod sim;
mod wool;

use board::{Ball, Kind, LEFT, LINE_Y, PAW, RIGHT, ROW_HEIGHT, TOP};
use kit::cast::{self, Actor, Patches, Trophy};
use kit::draw::Spinner;
use kit::input::{Action, held, pressed};
use kit::{
    Align, Badge, End, Game, GameInfo, HEIGHT, Kit, Points, Ruby, STEP, Sound, Start, WIDTH, draw,
    palette,
};
use macroquad::prelude::*;
use patches::Moves;
use sim::{Event, Input, Sim};
use wool::{BALL, Seen, TWINE, yarn};

pub const INFO: GameInfo = GameInfo {
    id: "patches-pop",
    name: "Patches Pop",
    blurb: "Help Patches pop three balls of wool!",
    controls: &[
        "Pointer, or Left and Right: aim",
        "Click, Space or Up: fire",
        "Two-finger tap or Down: swap",
        "Quick, few and clever shots pay",
    ],
    relaxed: "No clock, no rush",
    boards: levels::BOARDS,
    music: include_bytes!("../../../../../assets/music/patches-pop.ogg"),
    badges: &[
        Badge {
            id: "first",
            name: "Warm paws",
            how: "Clear a board",
        },
        Badge {
            id: "nine",
            name: "Getting cosy",
            how: "Reach board 9",
        },
        Badge {
            id: "half",
            name: "Halfway to bed",
            how: "Reach board 17",
        },
        Badge {
            id: "streak",
            name: "Bell ringer",
            how: "Build a streak of x5",
        },
        Badge {
            id: "quick",
            name: "Quick paws",
            how: "Reach Quick x4",
        },
        Badge {
            id: "few",
            name: "Thrifty paws",
            how: "Clear 5 boards in half of par",
        },
        Badge {
            id: "bank",
            name: "Off the walls",
            how: "Pop after three wall bounces",
        },
        Badge {
            id: "gap",
            name: "Tight squeeze",
            how: "Pop through a tight gap",
        },
        Badge {
            id: "clock",
            name: "Time flies",
            how: "Drop 3 clocks in a game",
        },
        Badge {
            id: "shot",
            name: "Sharp eyes",
            how: "Score 2,000 with one shot",
        },
        Badge {
            id: "score",
            name: "Wool tycoon",
            how: "Score 100,000 points",
        },
        Badge {
            id: "win",
            name: "Cosy catnap",
            how: "Clear all 32 boards",
        },
    ],
    start: |start| Box::new(PatchesPop::new(start)),
};

const WALL: Color = Color::from_hex(0xA58CC4);
const STRIPE: Color = Color::from_hex(0x9A80BB);
const BOX: Color = Color::from_hex(0x4B3D70);
const FAINT: Color = Color::from_hex(0x7A6AA3);

/// Where the next ball waits.
const NEXT: Vec2 = vec2(PAW.x + 130.0, 640.0);
/// Seconds for a new row or board to slide in.
const SLIDE: f32 = 0.25;
/// Seconds between the pops of one group.
const POP_GAP: f32 = 0.05;
const GRAVITY: f32 = 1900.0;
/// Seconds spent aiming when the game plays itself.
const DEMO_WAIT: f32 = 0.5;

/// A ball that has left the board: waiting to pop, or falling.
struct Loose {
    at: Vec2,
    speed: Vec2,
    ball: Ball,
    /// For a ball that pops: seconds until then, and its place in the group.
    pops: Option<(f32, usize)>,
}

struct PatchesPop {
    sim: Sim,
    input: Input,
    /// The aim follows the pointer only when it moves, so keys work as well.
    pointer: Option<Vec2>,
    wool: Spinner,
    patches: Actor<Patches>,
    ruby: Ruby,
    loose: Vec<Loose>,
    points: Points,
    clock: f32,
    /// How far the tail of the cat clock has swung. It speeds up near the end.
    swing: f32,
    /// Seconds since the last shot, and since a ball last settled.
    fired: f32,
    settled: f32,
    moves: Moves,
    /// Where it settled, which nudges its neighbours.
    nudge: Vec2,
    /// How far above its place the board is still drawn.
    slide: f32,
    /// In a demo, the next shot and when it was thought of.
    plan: Option<(f32, Input)>,
}

impl PatchesPop {
    fn new(start: Start) -> PatchesPop {
        PatchesPop {
            sim: Sim::new(start),
            input: Input::default(),
            pointer: None,
            wool: Spinner::ball(),
            patches: Actor::load(),
            ruby: Ruby::new(cast::Ruby::Cheer, 150.0),
            loose: Vec::new(),
            points: Points::default(),
            clock: 0.0,
            swing: 0.0,
            fired: 10.0,
            settled: 10.0,
            moves: Moves::new(),
            nudge: Vec2::ZERO,
            slide: 0.0,
            plan: None,
        }
    }

    fn hear(&mut self, event: Event, kit: &mut Kit) {
        match event {
            Event::Fire => {
                self.fired = 0.0;
                self.moves.swat();
                kit.sounds.play(Sound::Jump);
            }
            Event::Bounce => kit.sounds.play(Sound::Land),
            Event::Swap => kit.sounds.play(Sound::Select),
            Event::Stick { at } => {
                self.settled = 0.0;
                self.nudge = at;
                kit.sounds.play(Sound::Thump);
            }
            Event::Pop { at, ball, nth } => {
                if ball.kind != Kind::Plain {
                    self.moves.chase(at.x);
                }
                self.loose.push(Loose {
                    at,
                    speed: Vec2::ZERO,
                    ball,
                    pops: Some((nth as f32 * POP_GAP, nth)),
                });
            }
            Event::Drop { at, ball } => {
                if ball.kind != Kind::Plain {
                    self.moves.chase(at.x);
                }
                let speed = vec2(
                    rand::gen_range(-90.0, 90.0),
                    rand::gen_range(-260.0, -120.0),
                );
                self.loose.push(Loose {
                    at,
                    speed,
                    ball,
                    pops: None,
                });
            }
            Event::Loosen { at } => {
                self.moves.chase(at.x);
                kit.bursts.throw(at, 6, 160.0, TWINE);
                kit.sounds.play(Sound::Rustle);
            }
            Event::Time { at, seconds } => {
                self.moves.chase(at.x);
                self.points.add(at, format!("{seconds}s"));
                kit.sounds.play(Sound::Clink);
            }
            Event::Dye { at, colour } => {
                self.moves.chase(at.x);
                kit.bursts.throw(at, 8, 200.0, yarn(colour));
                kit.sounds.play(Sound::Spring);
            }
            Event::Scored { at, points, skill } => {
                self.points.add_score(at, points);
                self.ruby.cheer_from(cheers::for_shot(points, skill));
                if skill.is_some() {
                    kit.sounds.play(Sound::Skill);
                }
            }
            Event::Tick => kit.sounds.play(Sound::Tick),
            Event::Row => {
                kit.screen.shake(6.0);
                self.slide = ROW_HEIGHT;
                kit.sounds.play(Sound::Rustle);
            }
            Event::Clear { points, few_shots } => {
                self.points.add_score(vec2(WIDTH / 2.0, 300.0), points);
                self.ruby.cheer_from(if few_shots {
                    cheers::FEW_SHOTS
                } else {
                    cheers::CLEAR
                });
                kit.sounds.play(Sound::Power);
            }
            Event::NextBoard => self.slide = LINE_Y,
        }
    }

    /// Pops or drops the balls that have left the board.
    fn step_loose(&mut self, kit: &mut Kit) {
        self.loose.retain_mut(|ball| {
            if let Some((wait, nth)) = &mut ball.pops {
                *wait -= STEP;
                if *wait > 0.0 {
                    return true;
                }
                kit.sounds.play(Sound::Pick(*nth as u8 % 6));
                kit.bursts.throw(ball.at, 9, 260.0, yarn(ball.ball.colour));
                if ball.ball.kind == Kind::Bell {
                    kit.bursts.throw(ball.at, 12, 420.0, palette::GOLD);
                    kit.sounds.play(Sound::Clink);
                }
                return false;
            }
            ball.speed.y += GRAVITY * STEP;
            ball.at += ball.speed * STEP;
            ball.at.y < HEIGHT + BALL
        });
    }

    /// Every ball in sight.
    fn balls(&self) -> Vec<Seen> {
        let still = |colour: usize| colour as f32 * 0.17;
        let strength = (1.0 - self.settled / 0.18).max(0.0) * 7.0;
        let up = vec2(0.0, self.slide);
        let board = self.sim.board.balls().map(|(at, ball)| {
            let away = at - self.nudge;
            let near = (1.0 - away.length() / 110.0).max(0.0);
            Seen {
                at: at + away.normalize_or_zero() * near * strength - up,
                spin: still(ball.colour),
                ball,
            }
        });
        let loose = self.loose.iter().map(|loose| Seen {
            at: loose.at,
            spin: still(loose.ball.colour) + loose.pops.map_or(self.clock * 1.5, |_| 0.0),
            ball: loose.ball,
        });
        let flying = self.sim.flying.iter().map(|(flight, colour)| Seen {
            at: flight.at,
            spin: self.clock * 2.5,
            ball: Ball::plain(*colour),
        });
        // The next ball rolls into place after a shot.
        let rolled = (self.fired / 0.18).min(1.0);
        let (loaded, next) = (self.sim.loaded, self.sim.next);
        let loaded = Seen {
            at: NEXT.lerp(PAW, rolled),
            spin: still(loaded) - rolled,
            ball: Ball::plain(loaded),
        };
        let next = (rolled >= 1.0).then_some(Seen {
            at: NEXT,
            spin: still(next),
            ball: Ball::plain(next),
        });
        board
            .chain(loose)
            .chain(flying)
            .chain([loaded])
            .chain(next)
            .collect()
    }

    fn draw_room(&self) {
        // Side by side rather than in layers, as this GPU is slow to paint over.
        let tall = HEIGHT + 80.0;
        for (side, inward) in [(-40.0, LEFT - 20.0), (RIGHT + 20.0, WIDTH + 40.0)] {
            draw_rectangle(side, -40.0, inward - side, tall, WALL);
            for i in 0..4_u8 {
                let x = side + 20.0 + f32::from(i) * 80.0;
                draw_rectangle(x, -40.0, 34.0, tall, STRIPE);
            }
        }
        // The wool box, in a wooden frame.
        draw_rectangle(LEFT, TOP, RIGHT - LEFT, tall, BOX);
        for edge in [LEFT - 20.0, RIGHT] {
            draw_rectangle(edge, -40.0, 20.0, tall, palette::INK);
            draw_rectangle(edge + 4.0, -40.0, 12.0, tall, palette::WOOD);
        }
        draw_lid();
        // The line the wool must not cross, as a row of stitches. It
        // wobbles when the wool comes near.
        for i in 0..22_u8 {
            let x = LEFT + 8.0 + f32::from(i) * 29.5;
            let (lift, thick, colour) = if self.sim.danger() {
                let wave = (self.clock * 9.0 + f32::from(i) * 0.9).sin();
                (wave * 5.0, 7.0, palette::GOLD)
            } else {
                (0.0, 4.0, palette::CORAL)
            };
            draw_rectangle(x, LINE_Y + lift - thick / 2.0, 16.0, thick, colour);
        }
        draw::panel(
            Rect::new(NEXT.x - 42.0, NEXT.y - 34.0, 84.0, 100.0),
            20.0,
            FAINT,
        );
    }

    /// Dots along the start of the loaded ball's flight. The rest is up to you.
    fn draw_guide(&self) {
        if !self.sim.ready() || self.slide > 0.0 {
            return;
        }
        // The dots creep forward, to show which way it goes.
        let first = 8 + (self.clock * 12.0) as usize % 6;
        for dot in self.sim.guide().iter().skip(first).step_by(6) {
            draw::poly(dot.x, dot.y, 8, 4.0, 0.0, yarn(self.sim.loaded));
        }
    }
}

impl Game for PatchesPop {
    fn input(&mut self, kit: &Kit, demo: bool) {
        if demo {
            self.input = Input::default();
            if self.sim.ready() {
                let plan = || (self.clock, self.sim.autopilot());
                let (since, plan) = *self.plan.get_or_insert_with(plan);
                let go = self.clock - since > DEMO_WAIT;
                self.input = Input {
                    fire: plan.fire && go,
                    swap: plan.swap && go,
                    ..plan
                };
            } else {
                self.plan = None;
            }
            return;
        }
        let pointer = kit.screen.mouse();
        let moved = self.pointer.replace(pointer) != Some(pointer);
        let turn = f32::from(held(Action::Right)) - f32::from(held(Action::Left));
        self.input = Input {
            turn,
            aim: if turn == 0.0 {
                moved.then(|| sim::angle_to(pointer)).or(self.input.aim)
            } else {
                None
            },
            // Keeps a press from a frame without a step.
            fire: self.input.fire || pressed(Action::Main),
            swap: self.input.swap || pressed(Action::Swap),
        };
    }

    fn step(&mut self, kit: &mut Kit) {
        self.clock += STEP;
        self.swing += STEP * if self.sim.hurry() { 9.0 } else { 4.0 };
        self.fired += STEP;
        self.settled += STEP;
        self.moves.step(STEP);
        self.ruby.step(STEP);
        // A whole board slides as quickly as one row, so it is never in the way.
        let slid = self.slide.max(ROW_HEIGHT) * STEP / SLIDE;
        self.slide = (self.slide - slid).max(0.0);
        self.points.step(STEP);
        kit.bursts.step(STEP, 0.0);

        self.sim.step(self.input);
        // One press is one shot, however many steps this frame has.
        self.input = Input {
            turn: self.input.turn,
            ..Input::default()
        };
        for event in std::mem::take(&mut self.sim.events) {
            self.hear(event, kit);
        }
        self.step_loose(kit);
    }

    fn draw(&self, kit: &Kit) {
        kit.screen.opaque(|| {
            self.draw_room();
        });
        let aim = self.sim.angle + std::f32::consts::FRAC_PI_2;
        self.moves.draw(&self.patches, self.sim.danger(), aim);
        // Over Patches, who would hide a shot to the left.
        self.draw_guide();
        // All the wool, then all the badges, so each goes to the GPU in one go.
        let balls = self.balls();
        wool::draw_wool(&self.wool, &balls);
        wool::draw_marks(&balls);
        kit.screen.opaque(|| {
            // The top of the box hides wool that is still sliding in.
            if self.slide > 0.0 {
                draw_lid();
            }
            kit.bursts.draw();
        });
        self.ruby.draw(&kit.screen, panels::RIGHT_WALL);
        panels::draw_key(kit, &self.sim.board, &self.wool);
        panels::draw_status(kit, &self.sim, self.swing);
        let (x, y) = (NEXT.x, NEXT.y + 50.0);
        kit.screen
            .text("Next", x, y, 24.0, palette::PAPER, Align::Centre);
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
            Some(End::Won(Trophy::Patches))
        } else {
            self.sim.over().then_some(End::Lost)
        }
    }
}

/// The top of the box, which wool slides out from under.
fn draw_lid() {
    draw_rectangle(LEFT, -40.0, RIGHT - LEFT, TOP + 36.0, palette::WOOD);
    draw_rectangle(LEFT, TOP - 4.0, RIGHT - LEFT, 4.0, palette::INK);
}
