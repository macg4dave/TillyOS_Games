//! Yarn Pop: Dusty bats wool at the wool above, and three alike pop.

mod sim;

use kit::draw::Wool;
use kit::input::{Action, held, pressed};
use kit::{Align, End, Game, GameInfo, HEIGHT, Kit, STEP, Sound, WIDTH, draw, palette};
use macroquad::prelude::*;
use sim::{BOARDS, Event, Input, LEFT, LINE_Y, PAW, R, RIGHT, ROW_HEIGHT, Sim, TOP};

pub const INFO: GameInfo = GameInfo {
    id: "yarn-pop",
    name: "Yarn Pop",
    blurb: "Match three balls of wool!",
    controls: &[
        "Pointer, or Left and Right: aim",
        "Click, Space or Up: fire",
        "Two-finger tap or Down: swap",
        "Clear nine boards to win",
    ],
    start: |seed| Box::new(YarnPop::new(seed)),
};

const WALL: Color = Color::from_hex(0xA58CC4);
const STRIPE: Color = Color::from_hex(0x9A80BB);
const BOX: Color = Color::from_hex(0x4B3D70);
const FAINT: Color = Color::from_hex(0x7A6AA3);

/// As wide as a ball is drawn: the picture has a little space around it.
const BALL: f32 = R * 2.0 + 2.0;
/// Where the next ball waits.
const NEXT: Vec2 = vec2(PAW.x + 130.0, 640.0);
const DUSTY_FEET: Vec2 = vec2(PAW.x - 112.0, 732.0);
/// Seconds for a new row or board to slide in.
const SLIDE: f32 = 0.25;
/// Seconds between the pops of one group.
const POP_GAP: f32 = 0.05;
const GRAVITY: f32 = 1900.0;
const CHEER: f32 = 1.6;
/// Seconds spent aiming when the game plays itself.
const DEMO_WAIT: f32 = 0.5;

/// A ball that has left the board: waiting to pop, or falling.
struct Loose {
    at: Vec2,
    speed: Vec2,
    colour: usize,
    /// For a ball that pops: seconds until then, and its place in the group.
    pops: Option<(f32, usize)>,
}

/// Points floating up from where they were won.
struct Points {
    at: Vec2,
    text: String,
    left: f32,
}

struct YarnPop {
    sim: Sim,
    input: Input,
    /// The aim follows the pointer only when it moves, so keys work as well.
    pointer: Option<Vec2>,
    wool: Wool,
    dusty: Texture2D,
    ruby: Texture2D,
    trophy: Texture2D,
    loose: Vec<Loose>,
    points: Vec<Points>,
    clock: f32,
    /// Seconds since the last shot, and since a ball last settled.
    fired: f32,
    settled: f32,
    /// Where it settled, which nudges its neighbours.
    nudge: Vec2,
    /// How far above its place the board is still drawn.
    slide: f32,
    cheer: &'static str,
    cheer_left: f32,
    /// In a demo, the next shot and when it was thought of.
    plan: Option<(f32, Input)>,
}

impl YarnPop {
    fn new(seed: u64) -> YarnPop {
        YarnPop {
            sim: Sim::new(seed),
            input: Input::default(),
            pointer: None,
            wool: Wool::load(),
            dusty: draw::picture(include_bytes!("../../../../../assets/pictures/dusty.png")),
            ruby: draw::picture(include_bytes!(
                "../../../../../assets/pictures/ruby-treats.png"
            )),
            trophy: draw::picture(include_bytes!("../../../../../assets/pictures/you-win.png")),
            loose: Vec::new(),
            points: Vec::new(),
            clock: 0.0,
            fired: 10.0,
            settled: 10.0,
            nudge: Vec2::ZERO,
            slide: 0.0,
            cheer: "",
            cheer_left: 0.0,
            plan: None,
        }
    }

    fn cheer(&mut self, text: &'static str) {
        self.cheer = text;
        self.cheer_left = CHEER;
    }

    fn hear(&mut self, event: Event, kit: &mut Kit) {
        match event {
            Event::Fire => {
                self.fired = 0.0;
                kit.sounds.play(Sound::Jump);
            }
            Event::Bounce => kit.sounds.play(Sound::Land),
            Event::Swap => kit.sounds.play(Sound::Select),
            Event::Stick { at } => {
                self.settled = 0.0;
                self.nudge = at;
                kit.sounds.play(Sound::Thump);
            }
            Event::Pop { at, colour, nth } => self.loose.push(Loose {
                at,
                speed: Vec2::ZERO,
                colour,
                pops: Some((nth as f32 * POP_GAP, nth)),
            }),
            Event::Drop { at, colour } => {
                let speed = vec2(
                    rand::gen_range(-90.0, 90.0),
                    rand::gen_range(-260.0, -120.0),
                );
                self.loose.push(Loose {
                    at,
                    speed,
                    colour,
                    pops: None,
                });
            }
            Event::Scored { at, points } => {
                self.points.push(Points {
                    at,
                    text: format!("+{points}"),
                    left: 1.0,
                });
                match points {
                    0..100 => {}
                    100..200 => self.cheer("Nice!"),
                    200..400 => self.cheer("Purrfect!"),
                    _ => self.cheer("Wow!"),
                }
            }
            Event::Row => {
                self.slide = ROW_HEIGHT;
                kit.sounds.play(Sound::Rustle);
            }
            Event::Clear => {
                self.cheer("All clear!");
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
                kit.bursts.throw(ball.at, 9, 260.0, yarn(ball.colour));
                return false;
            }
            ball.speed.y += GRAVITY * STEP;
            ball.at += ball.speed * STEP;
            ball.at.y < HEIGHT + BALL
        });
    }

    /// Every ball in sight: its middle, its spin and its colour.
    fn balls(&self) -> Vec<(Vec2, f32, usize)> {
        let still = |colour: usize| colour as f32 * 0.17;
        let strength = (1.0 - self.settled / 0.18).max(0.0) * 7.0;
        let up = vec2(0.0, self.slide);
        let board = self.sim.board.balls().map(|(at, colour)| {
            let away = at - self.nudge;
            let near = (1.0 - away.length() / 110.0).max(0.0);
            let nudged = at + away.normalize_or_zero() * near * strength;
            (nudged - up, still(colour), colour)
        });
        let loose = self.loose.iter().map(|ball| {
            let spin = ball.pops.map_or(self.clock * 1.5, |_| 0.0);
            (ball.at, still(ball.colour) + spin, ball.colour)
        });
        let flying = self.sim.flying.iter().map(|(flight, colour)| {
            let spin = self.clock * 2.5;
            (flight.at, spin, *colour)
        });
        // The next ball rolls into place after a shot.
        let rolled = (self.fired / 0.18).min(1.0);
        let (loaded, next) = (self.sim.loaded, self.sim.next);
        let loaded = (NEXT.lerp(PAW, rolled), still(loaded) - rolled, loaded);
        let next = (rolled >= 1.0).then_some((NEXT, still(next), next));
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
        // The line the wool must not cross, as a row of stitches.
        for i in 0..22_u8 {
            let x = LEFT + 8.0 + f32::from(i) * 29.5;
            draw_rectangle(x, LINE_Y - 2.0, 16.0, 4.0, palette::CORAL);
        }
        draw::panel(
            Rect::new(NEXT.x - 42.0, NEXT.y - 34.0, 84.0, 100.0),
            20.0,
            FAINT,
        );
    }

    /// Dots along the flight of the loaded ball, and a ring where it settles.
    fn draw_guide(&self) {
        if !self.sim.ready() || self.slide > 0.0 {
            return;
        }
        let (path, place) = self.sim.path(self.sim.angle);
        let colour = yarn(self.sim.loaded);
        // The dots creep forward, to show which way it goes.
        let first = 8 + (self.clock * 12.0) as usize % 6;
        for dot in path.iter().skip(first).step_by(6) {
            draw_poly(dot.x, dot.y, 8, 4.0, 0.0, colour);
        }
        if let Some(at) = place {
            draw_poly(at.x, at.y, 24, R - 1.0, 0.0, colour);
            draw_poly(at.x, at.y, 24, R - 5.0, 0.0, BOX);
        }
    }

    fn draw_dusty(&self) {
        // She reaches out to bat the ball, then sits back.
        let frame = if self.fired < 0.22 { 7 } else { 4 };
        let breath = 1.0 + (self.clock * 2.5).sin() * 0.008;
        let pose = draw::Pose {
            squash: breath,
            ..Default::default()
        };
        draw::standing_frame(&self.dusty, frame, 9, DUSTY_FEET, 196.0, pose);
    }

    fn draw_status(&self, kit: &Kit) {
        let sim = &self.sim;
        let middle = (LEFT - 20.0) / 2.0;
        let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
            kit.screen.text(text, x, y, size, colour, Align::Centre);
        };
        kit.screen.opaque(|| {
            draw::panel(Rect::new(34.0, 24.0, 228.0, 118.0), 20.0, palette::INK);
            draw::panel(Rect::new(34.0, 164.0, 228.0, 70.0), 20.0, palette::INK);
            draw::panel(Rect::new(34.0, 256.0, 228.0, 108.0), 20.0, palette::INK);
            // One dot for each miss left before another row.
            let count = sim.patience();
            for i in 0..count {
                let x = middle + (i as f32 - (count - 1) as f32 / 2.0) * 25.0;
                let colour = if count == 1 {
                    palette::CORAL
                } else {
                    palette::PAPER
                };
                draw_poly(x, 336.0, 16, 8.0, 0.0, colour);
            }
        });
        let best = kit.saves.best(INFO.id).max(sim.score);
        write(&sim.score.to_string(), middle, 82.0, 52.0, palette::PAPER);
        write(&format!("Best {best}"), middle, 122.0, 28.0, palette::GOLD);
        let number = (sim.number + 1).min(BOARDS);
        let text = format!("Board {number} of {BOARDS}");
        write(&text, middle, 210.0, 32.0, palette::PAPER);
        write("Misses left", middle, 300.0, 28.0, palette::GOLD);
        if sim.streak > 1 {
            draw::panel(Rect::new(34.0, 386.0, 228.0, 64.0), 20.0, palette::GOLD);
            let text = format!("Streak x{}", sim.streak);
            write(&text, middle, 430.0, 36.0, palette::INK);
        }
        write("Next", NEXT.x, NEXT.y + 50.0, 24.0, palette::PAPER);
        for points in &self.points {
            let y = points.at.y - (1.0 - points.left) * 50.0;
            for (shift, colour) in [(3.0, palette::INK), (0.0, palette::GOLD)] {
                write(&points.text, points.at.x + shift, y + shift, 44.0, colour);
            }
        }
    }

    /// Ruby watches from the side, and cheers.
    fn draw_ruby(&self, kit: &Kit) {
        let x = (RIGHT + 20.0 + WIDTH) / 2.0;
        let hop = if self.cheer_left > 0.0 {
            (self.cheer_left * 12.0).sin().abs() * 12.0
        } else {
            0.0
        };
        let feet = vec2(x, HEIGHT + 14.0 - hop);
        draw::standing(&self.ruby, feet, 230.0, draw::Pose::default());
        if self.cheer_left <= 0.0 {
            return;
        }
        for (grow, colour) in [(5.0, palette::INK), (0.0, palette::PAPER)] {
            let bubble = Rect::new(
                x - 118.0 - grow,
                352.0 - grow,
                236.0 + grow * 2.0,
                76.0 + grow * 2.0,
            );
            draw::panel(bubble, 24.0 + grow, colour);
            let low = 426.0;
            draw_triangle(
                vec2(x - 14.0 - grow, low),
                vec2(x + 14.0 + grow, low),
                vec2(x, low + 22.0 + grow * 1.6),
                colour,
            );
        }
        kit.screen
            .text(self.cheer, x, 404.0, 42.0, palette::INK, Align::Centre);
    }
}

impl Game for YarnPop {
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
            aim: (moved && turn == 0.0).then(|| sim::angle_to(pointer)),
            fire: pressed(Action::Main),
            swap: pressed(Action::Swap),
        };
    }

    fn step(&mut self, kit: &mut Kit) {
        self.clock += STEP;
        self.fired += STEP;
        self.settled += STEP;
        self.cheer_left = (self.cheer_left - STEP).max(0.0);
        // A whole board slides as quickly as one row, so it is never in the way.
        let slid = self.slide.max(ROW_HEIGHT) * STEP / SLIDE;
        self.slide = (self.slide - slid).max(0.0);
        self.points.retain_mut(|points| {
            points.left -= STEP;
            points.left > 0.0
        });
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
            self.draw_guide();
        });
        self.draw_dusty();
        // All the wool, then all the badges, so each goes to the GPU in one go.
        let balls = self.balls();
        for (at, spin, colour) in &balls {
            self.wool.draw(*spin, *at, BALL, yarn(*colour));
        }
        kit.screen.opaque(|| {
            for (at, _, colour) in &balls {
                draw_badge(*at, *colour);
            }
            // The top of the box hides wool that is still sliding in.
            if self.slide > 0.0 {
                draw_lid();
            }
            kit.bursts.draw();
        });
        self.draw_ruby(kit);
        self.draw_status(kit);
    }

    fn score(&self) -> u32 {
        self.sim.score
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

/// A label with a shape for each colour, to tell the wool apart without it.
fn draw_badge(at: Vec2, colour: usize) {
    let Vec2 { x, y } = at;
    let ink = palette::INK;
    draw_poly(x, y, 20, 14.0, 0.0, ink);
    draw_poly(x, y, 20, 12.0, 0.0, palette::PAPER);
    match colour {
        0 => draw::heart(x, y - 1.0, 8.0, ink),
        1 => {
            for i in 0..5_u8 {
                let way = Vec2::from_angle((f32::from(i) * 72.0 - 90.0).to_radians());
                let side = way.perp() * 4.0;
                draw_triangle(at + way * 10.0, at + side, at - side, ink);
            }
        }
        2 => {
            draw_poly(x - 1.0, y, 20, 9.0, 0.0, ink);
            draw_poly(x + 3.5, y - 2.0, 20, 7.5, 0.0, palette::PAPER);
        }
        3 => draw_poly(x, y + 1.5, 3, 10.0, -90.0, ink),
        4 => draw_rectangle(x - 6.5, y - 6.5, 13.0, 13.0, ink),
        _ => {
            draw_ellipse(x, y + 3.5, 5.5, 4.5, 0.0, ink);
            for (dx, dy) in [(-7.0, -1.0), (-2.7, -5.5), (2.7, -5.5), (7.0, -1.0)] {
                draw_poly(x + dx, y + dy, 10, 2.4, 0.0, ink);
            }
        }
    }
}

/// The top of the box, which wool slides out from under.
fn draw_lid() {
    draw_rectangle(LEFT, -40.0, RIGHT - LEFT, TOP + 36.0, palette::WOOD);
    draw_rectangle(LEFT, TOP - 4.0, RIGHT - LEFT, 4.0, palette::INK);
}
