//! Patches Pop: Patches bats wool at the wool above, and three alike pop.

mod board;
mod cheers;
mod levels;
mod sim;

use board::{Ball, Kind, LEFT, LINE_Y, PAW, R, RIGHT, ROW_HEIGHT, TOP};
use kit::draw::Wool;
use kit::input::{Action, held, pressed};
use kit::{
    Align, Badge, End, Game, GameInfo, HEIGHT, Kit, Points, Ruby, STEP, Sound, Start, WIDTH, draw,
    palette, props,
};
use levels::BOARDS;
use macroquad::prelude::*;
use sim::{Event, Input, Sim};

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
    music: include_bytes!("../../../../../assets/music/patches-pop.ogg"),
    badges: &[
        Badge {
            id: "streak",
            name: "Bell ringer",
            how: "Build a streak of x5",
        },
        Badge {
            id: "shot",
            name: "Sharp eyes",
            how: "Score 2000 with one shot",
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
const TWINE: Color = Color::from_hex(0xE9DDF3);
const TIN: Color = Color::from_hex(0xA9B4C4);

/// As wide as a ball is drawn: the picture has a little space around it.
const BALL: f32 = R * 2.0 + 2.0;
/// Where the next ball waits.
const NEXT: Vec2 = vec2(PAW.x + 130.0, 640.0);
const PATCHES_FEET: Vec2 = vec2(PAW.x - 112.0, 712.0);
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
    wool: Wool,
    /// Eight-frame sheet: sit, blink, windup, bat, follow, chase, pounce, worried.
    /// Placeholder: frames 1, 2, 4, 6 reuse sit/bat/chase until art/todo/patches-pop-extra.txt is done.
    patches: Texture2D,
    ruby: Ruby,
    trophy: Texture2D,
    loose: Vec<Loose>,
    points: Points,
    /// The most points won with one shot.
    best_shot: u32,
    clock: f32,
    /// How far the tail of the cat clock has swung. It speeds up near the end.
    swing: f32,
    /// Seconds since the last shot, and since a ball last settled.
    fired: f32,
    settled: f32,
    /// Seconds left in Patches's excited chase pose for special balls.
    chasing: f32,
    /// Patches's current and target horizontal offset when chasing special balls.
    chase_x: f32,
    chase_target: f32,
    /// Whether Patches is currently facing left (mirrored via `flip_x`).
    facing_left: bool,
    /// Active frame clip for multi-step animations.
    clip: Option<draw::Clip>,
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
            wool: Wool::ball(),
            patches: draw::picture(include_bytes!("../../../../../assets/pictures/patches.png")),
            ruby: Ruby::with_picture(
                draw::picture(include_bytes!(
                    "../../../../../assets/pictures/ruby-cheer.png"
                )),
                150.0,
            ),
            trophy: draw::picture(include_bytes!("../../../../../assets/pictures/you-win.png")),
            loose: Vec::new(),
            points: Points::default(),
            best_shot: 0,
            clock: 0.0,
            swing: 0.0,
            fired: 10.0,
            settled: 10.0,
            chasing: 0.0,
            chase_x: 0.0,
            chase_target: 0.0,
            facing_left: false,
            clip: None,
            nudge: Vec2::ZERO,
            slide: 0.0,
            plan: None,
        }
    }

    fn hear(&mut self, event: Event, kit: &mut Kit) {
        match event {
            Event::Fire => {
                self.fired = 0.0;
                // windup (2) -> bat (3) -> follow (4)
                self.clip = Some(draw::Clip::once(&[(2, 0.05), (3, 0.17), (4, 0.14)]));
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
                    self.start_chase(at.x);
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
                    self.start_chase(at.x);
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
                self.start_chase(at.x);
                kit.bursts.throw(at, 6, 160.0, TWINE);
                kit.sounds.play(Sound::Rustle);
            }
            Event::Time { at, seconds } => {
                self.start_chase(at.x);
                self.points.add(at, format!("{seconds}s"));
                kit.sounds.play(Sound::Clink);
            }
            Event::Dye { at, colour } => {
                self.start_chase(at.x);
                kit.bursts.throw(at, 8, 200.0, yarn(colour));
                kit.sounds.play(Sound::Spring);
            }
            Event::Scored { at, points, skill } => {
                self.points.add_score(at, points);
                self.best_shot = self.best_shot.max(points);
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

    /// Every ball in sight: its middle, its spin and what it is.
    fn balls(&self) -> Vec<(Vec2, f32, Ball)> {
        let still = |colour: usize| colour as f32 * 0.17;
        let strength = (1.0 - self.settled / 0.18).max(0.0) * 7.0;
        let up = vec2(0.0, self.slide);
        let board = self.sim.board.balls().map(|(at, ball)| {
            let away = at - self.nudge;
            let near = (1.0 - away.length() / 110.0).max(0.0);
            let nudged = at + away.normalize_or_zero() * near * strength;
            (nudged - up, still(ball.colour), ball)
        });
        let loose = self.loose.iter().map(|loose| {
            let spin = loose.pops.map_or(self.clock * 1.5, |_| 0.0);
            (loose.at, still(loose.ball.colour) + spin, loose.ball)
        });
        let flying = self.sim.flying.iter().map(|(flight, colour)| {
            let spin = self.clock * 2.5;
            (flight.at, spin, Ball::plain(*colour))
        });
        // The next ball rolls into place after a shot.
        let rolled = (self.fired / 0.18).min(1.0);
        let (loaded, next) = (self.sim.loaded, self.sim.next);
        let place = NEXT.lerp(PAW, rolled);
        let loaded = (place, still(loaded) - rolled, Ball::plain(loaded));
        let next = (rolled >= 1.0).then_some((NEXT, still(next), Ball::plain(next)));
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
            draw_poly(dot.x, dot.y, 8, 4.0, 0.0, yarn(self.sim.loaded));
        }
    }

    /// Sends Patches darting playfully toward a special ball's column.
    fn start_chase(&mut self, ball_x: f32) {
        let min_x = LEFT + 76.0;
        let max_x = RIGHT - 76.0;
        self.chase_target = ball_x.clamp(min_x, max_x) - PATCHES_FEET.x;
        self.chasing = 0.9;
        // chase (5) <-> pounce (6)
        self.clip = Some(draw::Clip::looping(&[(5, 0.22), (6, 0.18)]));
    }

    fn draw_patches(&self) {
        let breath = (self.clock * 2.5).sin() * 0.012;
        let (frame, squash, tilt, hop, shiver, flip_x) = if self.fired < 0.36 {
            let frame = self.clip.map_or(3, |c| c.frame());
            // Anticipation squash, energetic stretch on bat, then smooth follow-through.
            let (squash, tilt, hop) = if self.fired < 0.05 {
                (1.10, -0.06, 0.0)
            } else if self.fired < 0.22 {
                (0.92, 0.08, 6.0)
            } else {
                let t = (self.fired - 0.22) / 0.14;
                (1.0 + (1.0 - t) * 0.05, (1.0 - t) * 0.03, 0.0)
            };
            (frame, squash, tilt, hop, 0.0, false)
        } else if self.chasing > 0.0 || self.chase_x.abs() > 3.0 {
            let frame = if self.chasing > 0.0 {
                self.clip.map_or(5, |c| c.frame())
            } else {
                5
            };
            let arc = (self.clock * 14.0).sin().abs();
            let squash = 1.08 - arc * 0.18;
            let tilt = if self.facing_left { -0.06 } else { 0.06 };
            (frame, squash, tilt, arc * 16.0, 0.0, self.facing_left)
        } else if self.sim.danger() {
            (
                7,
                1.04 + breath,
                0.0,
                0.0,
                (self.clock * 45.0).sin() * 1.5,
                false,
            )
        } else {
            // Subtle aim-tracking lean and periodic happy blink (frame 1).
            let aim_tilt = (self.sim.angle + std::f32::consts::FRAC_PI_2) * 0.08;
            let frame = usize::from(self.clock.rem_euclid(4.2) > 4.04);
            (frame, 1.0 + breath, aim_tilt, 0.0, 0.0, false)
        };
        let pose = draw::Pose {
            squash,
            tilt,
            flip_x,
            ..Default::default()
        };
        let feet = PATCHES_FEET + vec2(self.chase_x + shiver, -hop);
        draw::standing_frame(&self.patches, frame, 8, feet, 152.0, pose);
    }

    /// Says what the special wool on this board does.
    fn draw_key(&self, kit: &Kit) {
        let middle = (RIGHT + 20.0 + WIDTH) / 2.0;
        let lines = [
            (Kind::Bell, "Pops all", "around it", "but not if it falls"),
            (
                Kind::Knotted,
                "Pop beside",
                "it twice",
                "or ring a bell by it",
            ),
            (Kind::Tin, "Never pops", "so drop it", "bells cannot help"),
            (Kind::Clock, "Drop it for", "more time", "popping wastes it"),
            (
                Kind::Dye,
                "Pop it to dye",
                "all around it",
                "but not if it falls",
            ),
            (
                Kind::TwoTone,
                "Swaps colour",
                "every shot",
                "small label is next",
            ),
        ];
        let here = |kind| {
            let mut balls = self.sim.board.balls();
            balls.any(|(_, ball)| {
                ball.kind == kind || (kind == Kind::Knotted && ball.kind == Kind::Tangled)
            })
        };
        let lines = lines.into_iter().filter(|(kind, ..)| here(*kind));
        for ((kind, first, second, third), y) in lines.zip([24.0, 130.0, 236.0]) {
            let ball = Ball {
                kind,
                next: usize::from(kind == Kind::TwoTone),
                ..Ball::plain(0)
            };
            let balls = [(vec2(middle - 78.0, y + 48.0), 0.0, ball)];
            kit.screen.opaque(|| {
                let area = Rect::new(middle - 116.0, y, 232.0, 98.0);
                draw::panel(area, 20.0, palette::INK);
            });
            self.draw_wool(&balls);
            kit.screen.opaque(|| draw_marks(&balls));
            for (text, y, size) in [
                (first, y + 34.0, 23.0),
                (second, y + 59.0, 23.0),
                (third, y + 83.0, 17.0),
            ] {
                let x = middle + 32.0;
                let colour = palette::PAPER;
                kit.screen.text(text, x, y, size, colour, Align::Centre);
            }
        }
    }

    fn draw_wool(&self, balls: &[(Vec2, f32, Ball)]) {
        for (at, spin, ball) in balls.iter().filter(|(.., ball)| ball.kind != Kind::Tin) {
            self.wool.draw(*spin, *at, BALL, yarn(ball.colour));
        }
    }

    fn draw_status(&self, kit: &Kit) {
        let sim = &self.sim;
        let middle = (LEFT - 20.0) / 2.0;
        let dial = vec2(middle, 424.0);
        let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
            kit.screen.text(text, x, y, size, colour, Align::Centre);
        };
        kit.screen.opaque(|| {
            draw::panel(Rect::new(34.0, 24.0, 228.0, 118.0), 20.0, palette::INK);
            draw::panel(Rect::new(34.0, 158.0, 228.0, 92.0), 20.0, palette::INK);
            props::cat_clock(dial, sim.time_left(), sim.hurry(), self.swing);
        });
        let best = kit.best(sim.score);
        write(&sim.score.to_string(), middle, 82.0, 52.0, palette::PAPER);
        write(&format!("Best {best}"), middle, 122.0, 28.0, palette::GOLD);
        let number = (sim.number + 1).min(BOARDS);
        let text = format!("Board {number} of {BOARDS}");
        write(&text, middle, 198.0, 32.0, palette::PAPER);
        let text = format!("Shots {}, par {}", sim.shots, sim.par);
        let colour = if sim.shots <= sim.par {
            palette::GOLD
        } else {
            palette::PAPER
        };
        write(&text, middle, 234.0, 25.0, colour);
        // Rounded up, so the row comes as it reaches nothing.
        let seconds = if sim.relaxed {
            "Zzz".to_owned()
        } else {
            sim.clock.ceil().to_string()
        };
        write(&seconds, dial.x, dial.y + 12.0, 36.0, palette::INK);
        if sim.pace > 1 {
            draw::panel(Rect::new(34.0, 550.0, 228.0, 58.0), 20.0, palette::CORAL);
            let text = format!("Quick x{}", sim.pace);
            write(&text, middle, 591.0, 34.0, palette::PAPER);
        }
        if sim.streak > 1 {
            draw::panel(Rect::new(34.0, 622.0, 228.0, 64.0), 20.0, palette::GOLD);
            let text = format!("Streak x{}", sim.streak);
            write(&text, middle, 666.0, 36.0, palette::INK);
        }
        write("Next", NEXT.x, NEXT.y + 50.0, 24.0, palette::PAPER);
        self.points.draw(&kit.screen);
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
        self.chasing = (self.chasing - STEP).max(0.0);
        if let Some(clip) = &mut self.clip {
            clip.step(STEP);
            if clip.done() || (self.chasing <= 0.0 && self.fired >= 0.36) {
                self.clip = None;
            }
        }
        let target = if self.chasing > 0.0 {
            self.chase_target
        } else {
            0.0
        };
        let diff = target - self.chase_x;
        if diff.abs() > 2.0 {
            self.facing_left = diff < 0.0;
            self.chase_x += diff * (STEP * 8.0).min(1.0);
        } else {
            self.chase_x = target;
            self.facing_left = false;
        }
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
        self.draw_patches();
        // Over Patches, who would hide a shot to the left.
        kit.screen.opaque(|| self.draw_guide());
        // All the wool, then all the badges, so each goes to the GPU in one go.
        let balls = self.balls();
        self.draw_wool(&balls);
        kit.screen.opaque(|| {
            draw_marks(&balls);
            // The top of the box hides wool that is still sliding in.
            if self.slide > 0.0 {
                draw_lid();
            }
            kit.bursts.draw();
        });
        self.ruby.draw(&kit.screen, (RIGHT + 20.0 + WIDTH) / 2.0);
        self.draw_key(kit);
        self.draw_status(kit);
    }

    fn score(&self) -> u32 {
        self.sim.score
    }

    fn reached(&self) -> Option<(usize, u32)> {
        Some((self.sim.number, self.sim.score)).filter(|_| !self.sim.won())
    }

    fn earned(&self, badge: &str) -> bool {
        match badge {
            "streak" => self.sim.streak >= 5,
            "shot" => self.best_shot >= 2000,
            "win" => self.sim.won(),
            _ => false,
        }
    }

    fn end(&self) -> Option<End<'_>> {
        if self.sim.won() {
            Some(End::Won(&self.trophy))
        } else {
            self.sim.over().then_some(End::Lost)
        }
    }
}

/// The wool for each colour in the rules, the most different ones first.
fn yarn(colour: usize) -> Color {
    palette::yarn([0, 2, 5, 3, 1, 6][colour % 6])
}

/// What tells one ball from another: the label for its colour, and string, a
/// bell, a drop of dye or a second label for what is special about it.
fn draw_marks(balls: &[(Vec2, f32, Ball)]) {
    for (at, _, ball) in balls {
        match ball.kind {
            Kind::Tin => {
                draw_tin(*at);
                continue;
            }
            Kind::Knotted => {
                // The second string goes round the edge.
                for (size, thick, colour) in [(21.0, 7.0, palette::INK), (22.5, 4.0, TWINE)] {
                    draw_poly_lines(at.x, at.y, 24, size, 0.0, thick, colour);
                }
                draw_string(*at);
            }
            Kind::Tangled => draw_string(*at),
            _ => {}
        }
        draw_badge(*at, ball.colour, 1.0);
    }
    // Last, as they hang over the balls beside them.
    for (at, _, ball) in balls {
        match ball.kind {
            Kind::Bell => draw_bell(*at + vec2(15.0, 12.0)),
            Kind::Clock => draw_clock(*at + vec2(15.0, 13.0)),
            Kind::Dye => draw_drop(*at + vec2(15.0, 13.0), yarn(ball.colour)),
            Kind::TwoTone => {
                let at = *at + vec2(14.0, 14.0);
                draw_poly(at.x, at.y, 20, 13.0, 0.0, palette::INK);
                draw_poly(at.x, at.y, 20, 11.0, 0.0, yarn(ball.next));
                draw_badge(at, ball.next, 0.6);
            }
            _ => {}
        }
    }
}

/// A tin of cat food, seen from above.
fn draw_tin(at: Vec2) {
    let Vec2 { x, y } = at;
    let ink = palette::INK;
    for (size, colour) in [(24.5, ink), (22.0, TIN), (17.0, ink), (15.5, TWINE)] {
        draw_poly(x, y, 24, size, 0.0, colour);
    }
    draw_ellipse(x - 2.0, y, 8.5, 5.0, 0.0, ink);
    let tail = [vec2(4.0, 0.0), vec2(11.0, -5.5), vec2(11.0, 5.5)];
    draw_triangle(at + tail[0], at + tail[1], at + tail[2], ink);
    draw_poly(x - 6.0, y - 1.0, 8, 1.4, 0.0, palette::PAPER);
}

/// A little clock with a dark outline.
fn draw_clock(at: Vec2) {
    let Vec2 { x, y } = at;
    let ink = palette::INK;
    draw_poly(x, y, 20, 12.5, 0.0, ink);
    draw_poly(x, y, 20, 9.5, 0.0, palette::GOLD);
    draw_line(x, y, x, y - 6.0, 2.5, ink);
    draw_line(x, y, x + 4.5, y + 2.0, 2.5, ink);
}

/// A drop of dye with a dark outline.
fn draw_drop(at: Vec2, dye: Color) {
    let Vec2 { x, y } = at;
    for (grow, colour) in [(3.0, palette::INK), (0.0, dye)] {
        let side = 7.0 + grow;
        draw_poly(x, y + 2.0, 16, 7.5 + grow, 0.0, colour);
        let tip = vec2(x, y - 13.0 - grow * 1.6);
        draw_triangle(tip, vec2(x - side, y), vec2(x + side, y), colour);
    }
    draw_poly(x - 2.5, y + 2.0, 8, 2.0, 0.0, palette::PAPER);
}

/// String tied around a ball like a parcel.
fn draw_string(at: Vec2) {
    for (thick, colour) in [(7.0, palette::INK), (4.0, TWINE)] {
        for turn in 0..4_u8 {
            let out = Vec2::from_angle(f32::from(turn) * std::f32::consts::FRAC_PI_2 + 0.35);
            let (middle, along) = (at + out * 11.0, out.perp() * 22.0);
            let (a, b) = (middle - along, middle + along);
            draw_line(a.x, a.y, b.x, b.y, thick, colour);
        }
    }
}

/// A little gold bell with a dark outline.
fn draw_bell(at: Vec2) {
    let Vec2 { x, y } = at;
    for (grow, colour) in [(2.5, palette::INK), (0.0, palette::GOLD)] {
        draw_poly(x, y + 9.0, 10, 3.5 + grow, 0.0, colour);
        draw_poly(x, y - 3.0, 16, 7.5 + grow, 0.0, colour);
        let (top, low) = (7.5 + grow, 11.0 + grow);
        let (a, b) = (vec2(x - top, y - 3.0), vec2(x + top, y - 3.0));
        let (c, d) = (vec2(x + low, y + 7.0 + grow), vec2(x - low, y + 7.0 + grow));
        draw_triangle(a, b, c, colour);
        draw_triangle(a, c, d, colour);
    }
    draw_rectangle(x - 9.0, y + 3.0, 18.0, 1.5, palette::INK);
}

/// A label with a shape for each colour, to tell the wool apart without it.
fn draw_badge(at: Vec2, colour: usize, scale: f32) {
    let Vec2 { x, y } = at;
    let ink = palette::INK;
    let dot = |dx: f32, dy: f32, size: f32, colour: Color| {
        draw_poly(
            x + dx * scale,
            y + dy * scale,
            20,
            size * scale,
            0.0,
            colour,
        );
    };
    dot(0.0, 0.0, 14.0, ink);
    dot(0.0, 0.0, 12.0, palette::PAPER);
    match colour {
        0 => draw::heart(x, y - scale, 8.0 * scale, ink),
        1 => {
            for i in 0..5_u8 {
                let way = Vec2::from_angle((f32::from(i) * 72.0 - 90.0).to_radians()) * scale;
                let side = way.perp() * 4.0;
                draw_triangle(at + way * 10.0, at + side, at - side, ink);
            }
        }
        2 => {
            dot(-1.0, 0.0, 9.0, ink);
            dot(3.5, -2.0, 7.5, palette::PAPER);
        }
        3 => draw_poly(x, y + 1.5 * scale, 3, 10.0 * scale, -90.0, ink),
        4 => {
            let half = 6.5 * scale;
            draw_rectangle(x - half, y - half, half * 2.0, half * 2.0, ink);
        }
        _ => {
            draw_ellipse(x, y + 3.5 * scale, 5.5 * scale, 4.5 * scale, 0.0, ink);
            for (dx, dy) in [(-7.0, -1.0), (-2.7, -5.5), (2.7, -5.5), (7.0, -1.0)] {
                dot(dx, dy, 2.4, ink);
            }
        }
    }
}

/// The top of the box, which wool slides out from under.
fn draw_lid() {
    draw_rectangle(LEFT, -40.0, RIGHT - LEFT, TOP + 36.0, palette::WOOD);
    draw_rectangle(LEFT, TOP - 4.0, RIGHT - LEFT, 4.0, palette::INK);
}
