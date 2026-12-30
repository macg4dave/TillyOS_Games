//! Patches Pop: Patches bats wool at the wool above, and three alike pop.

use std::collections::VecDeque;

mod board;
mod cheers;
mod drawings;
mod evenings;
mod layout;
mod levels;
mod panels;
mod patches;
mod sim;
mod wool;

use board::{Ball, Kind, LEFT, LINE_Y, PAW, RAINBOW, RIGHT, ROW_HEIGHT};
use kit::cast::{self, Actor, Patches, Trophy};
use kit::draw::Spinner;
use kit::input::{Action, held, pressed};
use kit::{
    Backdrop, Badge, End, Game, GameInfo, HEIGHT, Kit, Points, Ruby, STEP, Sound, Start, WIDTH,
    draw, palette,
};
use macroquad::prelude::*;
use panels::NEXT;
use patches::Moves;
use sim::{Event, Input, Sim, Skill};
use wool::{BALL, Seen, TWINE, yarn};

pub const INFO: GameInfo = GameInfo {
    id: "patches-pop",
    name: "Patches Pop",
    blurb: "Help Patches pop three balls of wool!",
    controls: &[
        "Pointer, {left} and {right}, or arrows: aim",
        "Click, {main} or Up: fire",
        "Two-finger tap, {swap} or Down: swap",
        "Fireflies help earn rainbow wool",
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

/// Seconds for a new row or board to slide in.
const SLIDE: f32 = 0.25;
/// Seconds between the pops of one group.
const POP_GAP: f32 = 0.05;
const GRAVITY: f32 = 1900.0;
/// Where falling balls bounce once, on the window seat.
const SEAT: f32 = 684.0;
/// Seconds of fireworks for an empty board, and between two of them.
const PARTY: f32 = 1.3;
const ROCKET: f32 = 0.2;
/// Steps that a ball leaves behind it as a trail.
const TRAIL: usize = 16;
/// Seconds spent aiming when the game plays itself.
const DEMO_WAIT: f32 = 0.5;

/// A ball that has left the board: waiting to pop, or falling.
struct Loose {
    at: Vec2,
    speed: Vec2,
    ball: Ball,
    /// For a ball that pops: seconds until then, and its place in the group.
    pops: Option<(f32, usize)>,
    bounced: bool,
}

struct PatchesPop {
    sim: Sim,
    input: Input,
    /// The aim follows the pointer only when it moves, so keys work as well.
    pointer: Option<Vec2>,
    room: Backdrop,
    wool: Spinner,
    patches: Actor<Patches>,
    ruby: Ruby,
    loose: Vec<Loose>,
    /// Where the ball in the air has just been, the latest first.
    trail: VecDeque<Vec2>,
    /// Seconds of fireworks left, for an empty board.
    party: f32,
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
            room: Backdrop::new(&evenings::PICTURES, evenings::evening_of(start.board)),
            wool: Spinner::ball(),
            patches: Actor::load(),
            ruby: Ruby::new(cast::Ruby::Cheer, 150.0),
            loose: Vec::new(),
            trail: VecDeque::new(),
            party: 0.0,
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
                    bounced: false,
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
                    bounced: false,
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
                self.points
                    .add_score(at, points, skill.map_or("", Skill::name));
                self.ruby.cheer_from(cheers::for_shot(points, skill));
                if skill.is_some() {
                    kit.sounds.play(Sound::Skill);
                }
                if points >= cheers::HUGE_SCORE {
                    kit.screen.shake(7.0);
                    kit.bursts.ring(at, 190.0, palette::GOLD);
                }
            }
            Event::Firefly { at, points } => {
                self.points.add(at, points);
                self.ruby.cheer_from(cheers::FIREFLY);
                kit.bursts.throw(at, 14, 320.0, palette::GOLD);
                kit.bursts.ring(at, 70.0, palette::GOLD);
                kit.sounds.play(Sound::Clink);
            }
            Event::Rainbow => {
                self.ruby.cheer_from(cheers::RAINBOW);
                for colour in 0..RAINBOW {
                    kit.bursts.throw(NEXT, 4, 300.0, yarn(colour));
                }
                kit.bursts.ring(NEXT, 80.0, palette::PAPER);
                kit.sounds.play(Sound::Power);
            }
            Event::Tick => kit.sounds.play(Sound::Tick),
            Event::Row => {
                kit.screen.shake(6.0);
                self.slide = ROW_HEIGHT;
                kit.sounds.play(Sound::Rustle);
            }
            Event::Clear { points, few_shots } => {
                self.party = PARTY;
                let feat = if few_shots {
                    "So few shots"
                } else {
                    "All clear"
                };
                self.points
                    .add_score(vec2(WIDTH / 2.0, 300.0), points, feat);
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
                let colour = yarn(ball.ball.colour);
                kit.bursts.throw(ball.at, 8, 280.0, colour);
                let light = draw::mix(colour, palette::PAPER, 0.4);
                kit.bursts.ring(ball.at, 38.0, light);
                if ball.ball.kind == Kind::Bell {
                    kit.bursts.throw(ball.at, 12, 420.0, palette::GOLD);
                    kit.bursts.ring(ball.at, 96.0, palette::GOLD);
                    kit.sounds.play(Sound::Clink);
                }
                return false;
            }
            ball.speed.y += GRAVITY * STEP;
            ball.at += ball.speed * STEP;
            let inside = ball.at.x.clamp(LEFT + BALL / 2.0, RIGHT - BALL / 2.0);
            if inside != ball.at.x {
                ball.at.x = inside;
                ball.speed.x = -ball.speed.x;
            }
            if ball.at.y > SEAT && !ball.bounced {
                ball.bounced = true;
                ball.speed.y *= -0.35;
                ball.at.y = SEAT;
                let dust = draw::mix(yarn(ball.ball.colour), palette::PAPER, 0.5);
                kit.bursts
                    .puff(ball.at + vec2(0.0, BALL / 2.0), 2, 90.0, dust);
            }
            ball.at.y < HEIGHT + BALL
        });
    }

    /// Sets off fireworks over an empty board.
    fn step_party(&mut self, kit: &mut Kit) {
        let before = self.party;
        self.party = (self.party - STEP).max(0.0);
        if (before / ROCKET).ceil() > (self.party / ROCKET).ceil() {
            let x = rand::gen_range(LEFT + 90.0, RIGHT - 90.0);
            let at = vec2(x, rand::gen_range(90.0, 380.0));
            let colour = yarn(rand::gen_range(0, RAINBOW));
            kit.bursts.throw(at, 22, 420.0, colour);
            kit.bursts.ring(at, 120.0, colour);
            kit.sounds.play(Sound::Pick(rand::gen_range(0, 6)));
        }
    }

    /// A tail behind the ball in the air, which is longer in a good streak.
    fn draw_trail(&self) {
        let long = 6 + 2 * self.sim.streak as usize;
        let colour = self.sim.flying.map(|(_, colour)| colour);
        for (i, at) in self.trail.iter().enumerate().take(long).skip(1).step_by(2) {
            let left = 1.0 - i as f32 / long as f32;
            let colour = match colour {
                Some(RAINBOW) => wool::rainbow(self.clock * 2.5 - i as f32 * 0.07),
                Some(colour) => yarn(colour),
                None => palette::PAPER,
            };
            draw_circle(at.x, at.y, 17.0 * left, colour);
        }
    }

    /// Every ball in sight.
    fn balls(&self) -> Vec<Seen> {
        let still = |colour: usize| colour as f32 * 0.17;
        // A rainbow ball goes through its colours while it waits.
        let turning = |colour: usize| {
            if colour == RAINBOW {
                self.clock * 0.4
            } else {
                still(colour)
            }
        };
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
            spin: turning(loaded) - rolled,
            ball: Ball::plain(loaded),
        };
        let next = (rolled >= 1.0).then_some(Seen {
            at: NEXT,
            spin: turning(next),
            ball: Ball::plain(next),
        });
        board
            .chain(loose)
            .chain(flying)
            .chain([loaded])
            .chain(next)
            .collect()
    }

    /// Dots along the start of the loaded ball's flight. The rest is up to you.
    fn draw_guide(&self) {
        if !self.sim.ready() || self.slide > 0.0 {
            return;
        }
        // The dots creep forward, to show which way it goes.
        let first = 8 + (self.clock * 12.0) as usize % 6;
        for dot in self.sim.guide().iter().skip(first).step_by(6) {
            draw::disc(dot.x, dot.y, 5.6, palette::INK);
            draw::disc(dot.x, dot.y, 4.0, yarn(self.sim.loaded));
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
        self.step_party(kit);
        self.room.step(evenings::evening_of(self.sim.number), STEP);
        match self.sim.flying {
            Some((flight, _)) => self.trail.push_front(flight.at),
            None => _ = self.trail.pop_back(),
        }
        self.trail.truncate(TRAIL);
    }

    fn draw(&self, kit: &Kit) {
        evenings::draw_evening(&self.room, &kit.screen, self.clock);
        kit.screen
            .opaque(|| evenings::draw_line_of_stitches(self.sim.danger(), self.clock));
        panels::draw_coming(kit, &self.sim, self.clock);
        if let Some(firefly) = self.sim.firefly {
            evenings::draw_firefly(firefly.at(), self.clock);
        }
        let aim = self.sim.angle + std::f32::consts::FRAC_PI_2;
        self.moves.draw(&self.patches, self.sim.danger(), aim);
        // Over Patches, who would hide a shot to the left.
        self.draw_guide();
        kit.screen.opaque(|| self.draw_trail());
        // All the wool, then all the badges, so each goes to the GPU in one go.
        let balls = self.balls();
        wool::draw_wool(&self.wool, &balls);
        wool::draw_marks(&balls);
        kit.screen.opaque(|| {
            // The top of the box hides wool that is still sliding in.
            if self.slide > 0.0 {
                evenings::draw_lid(&self.room);
            }
            kit.bursts.draw();
        });
        self.ruby.draw(&kit.screen, panels::RIGHT_WALL);
        panels::draw_key(kit, &self.sim.board, &self.wool);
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
            Some(End::Won(Trophy::Patches))
        } else {
            self.sim.over().then_some(End::Lost)
        }
    }
}
