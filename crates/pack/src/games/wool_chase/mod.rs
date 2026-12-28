//! Dusty's Wool Chase: an endless run over desks and shelves.

mod sim;

use kit::draw::Sheet;
use kit::input::{Action, held, pressed};
use kit::{Align, Game, GameInfo, HEIGHT, Kit, STEP, Sound, WIDTH, draw, palette};
use macroquad::prelude::*;
use sim::{Event, Input, Kind, LIVES, Sim, Surface, Thing, ZOOMIES};
use std::f32::consts::PI;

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
    start: |seed| Box::new(WoolChase::new(seed)),
};

/// Where Dusty runs on the screen.
const DUSTY_X: f32 = 270.0;
const WALL: Color = Color::from_hex(0xA58CC4);
const WALL_PATTERN: Color = Color::from_hex(0x9A80BB);
const WALL_LOW: Color = Color::from_hex(0x7F66A3);
const NIGHT: Color = Color::from_hex(0x2B2350);
const FRAME: Color = Color::from_hex(0xE9DDF3);
/// Bright enough to stay clear once the grey wool shades them.
const YARNS: [Color; 7] = [
    Color::from_hex(0xFF6FB5),
    Color::from_hex(0xFF8A5C),
    Color::from_hex(0xFFD04F),
    Color::from_hex(0x7EDB6A),
    Color::from_hex(0x4FD6CC),
    Color::from_hex(0x6FB4FF),
    Color::from_hex(0xC78BFF),
];
const WOOL_FRAMES: usize = 24;
/// Seconds for a ball of wool to turn once.
const WOOL_TURN: f32 = 1.4;

struct WoolChase {
    sim: Sim,
    input: Input,
    dusty: Texture2D,
    wool: Sheet,
    /// Seconds played, which keeps the wool turning.
    clock: f32,
    /// Seconds since the last landing or jump, for squash and stretch.
    landed: f32,
    jumped: f32,
}

impl WoolChase {
    fn new(seed: u64) -> WoolChase {
        WoolChase {
            sim: Sim::new(seed),
            input: Input::default(),
            dusty: draw::picture(include_bytes!("../../../../../assets/pictures/dusty.png")),
            wool: Sheet::new(
                include_bytes!("../../../../../assets/pictures/wool.png"),
                8,
                WOOL_FRAMES / 8,
            ),
            clock: 0.0,
            landed: 1.0,
            jumped: 1.0,
        }
    }

    /// Level position to screen position.
    fn on_screen(&self, x: f32) -> f32 {
        x - self.sim.travelled + DUSTY_X
    }

    fn draw_room(&self) {
        draw_rectangle(-40.0, -40.0, WIDTH + 80.0, HEIGHT + 80.0, WALL);
        for x in tiles(self.sim.travelled * 0.2, 80.0) {
            draw_rectangle(x, -40.0, 34.0, HEIGHT, WALL_PATTERN);
        }
        for x in tiles(self.sim.travelled * 0.2, 900.0) {
            draw_window(x + 200.0, 90.0);
            draw_bookcase(x + 590.0, 250.0);
        }
        draw_rectangle(-40.0, 610.0, WIDTH + 80.0, 150.0, WALL_LOW);
        draw_rectangle(-40.0, 604.0, WIDTH + 80.0, 10.0, FRAME);
    }

    fn draw_dusty(&self) {
        let sim = &self.sim;
        // She blinks while a bump cannot hurt her, but not during zoomies.
        if sim.zoomies <= 0.0 && sim.safe > 0.0 && (sim.safe * 12.0) as u32 % 2 == 1 {
            return;
        }
        let frame = if sim.grounded {
            ((sim.travelled / 48.0) as usize) % 6
        } else if sim.rise < -220.0 {
            7
        } else if sim.rise <= 220.0 {
            8
        } else {
            3
        };
        let tilt = if sim.grounded {
            0.0
        } else {
            (-sim.rise / 3600.0).clamp(-0.18, 0.18)
        };
        let settle = |since: f32, amount: f32| amount * (1.0 - since / 0.18).max(0.0);
        let squash = 1.0 + settle(self.landed, 0.14) - settle(self.jumped, 0.12);
        let feet = vec2(DUSTY_X, sim.y + 36.0);
        if sim.zoomies > 0.0 {
            for (i, colour) in [palette::GOLD, palette::MULBERRY].into_iter().enumerate() {
                let back = vec2(46.0 * (i + 1) as f32, 0.0);
                let tint = colour.with_alpha(0.5);
                draw::standing_frame(
                    &self.dusty,
                    frame,
                    9,
                    feet - back,
                    196.0,
                    draw::Pose { squash, tilt, tint },
                );
            }
        }
        let pose = draw::Pose {
            squash,
            tilt,
            tint: WHITE,
        };
        draw::standing_frame(&self.dusty, frame, 9, feet, 196.0, pose);
    }

    fn draw_status(&self, kit: &Kit) {
        let sim = &self.sim;
        for i in 0..LIVES {
            let colour = if i < sim.lives {
                palette::MULBERRY
            } else {
                WALL_LOW
            };
            draw_heart(50.0 + i as f32 * 50.0, 46.0, colour);
        }
        let score = sim.score().to_string();
        kit.screen
            .text(&score, WIDTH - 32.0, 66.0, 54.0, palette::INK, Align::Right);
        let best = format!("Best {}", kit.saves.best(INFO.id).max(sim.score()));
        kit.screen
            .text(&best, WIDTH - 32.0, 98.0, 26.0, palette::INK, Align::Right);

        if sim.zoomies > 0.0 {
            let full = Rect::new(WIDTH / 2.0 - 160.0, 62.0, 320.0, 18.0);
            kit.screen.text(
                "ZOOMIES!",
                WIDTH / 2.0,
                50.0,
                44.0,
                palette::INK,
                Align::Centre,
            );
            draw_rectangle(full.x, full.y, full.w, full.h, palette::INK);
            let left = (full.w - 6.0) * sim.zoomies / ZOOMIES;
            draw_rectangle(
                full.x + 3.0,
                full.y + 3.0,
                left,
                full.h - 6.0,
                palette::GOLD,
            );
        } else if sim.multiplier() > 1 {
            let text = format!("Wool x{}", sim.multiplier());
            kit.screen
                .text(&text, WIDTH / 2.0, 58.0, 40.0, palette::INK, Align::Centre);
        }
    }
}

impl Game for WoolChase {
    fn input(&mut self, demo: bool) {
        self.input = if demo {
            self.sim.autopilot()
        } else {
            Input {
                jump: pressed(Action::Main),
                hold: held(Action::Main),
                drop: held(Action::Down),
            }
        };
    }

    fn step(&mut self, kit: &mut Kit) {
        let before = self.sim.travelled;
        self.sim.step(self.input);
        // One press is one jump, however many steps this frame has.
        self.input.jump = false;
        self.clock += STEP;
        self.landed += STEP;
        self.jumped += STEP;
        kit.bursts.step(STEP, self.sim.travelled - before);

        let paws = vec2(DUSTY_X, self.sim.y);
        for event in std::mem::take(&mut self.sim.events) {
            match event {
                Event::Jump => {
                    self.jumped = 0.0;
                    kit.sounds.play(Sound::Jump);
                    kit.bursts.throw(paws, 6, 160.0, FRAME);
                }
                Event::AirJump => {
                    self.jumped = 0.0;
                    kit.sounds.play(Sound::AirJump);
                    kit.bursts.throw(paws, 12, 220.0, palette::GOLD);
                }
                Event::Land => {
                    self.landed = 0.0;
                    kit.sounds.play(Sound::Land);
                    kit.bursts.throw(paws, 5, 130.0, FRAME);
                }
                Event::Pick { x, y, look } => {
                    let step = (self.sim.streak.saturating_sub(1) % 6) as u8;
                    kit.sounds.play(Sound::Pick(step));
                    let at = vec2(self.on_screen(x), y - 17.0);
                    kit.bursts.throw(at, 7, 240.0, yarn(look));
                }
                Event::Zoomies => {
                    kit.sounds.play(Sound::Power);
                    kit.screen.shake(8.0);
                    kit.bursts.throw(paws, 30, 420.0, palette::LEAF);
                }
                Event::Smash { x, y } => {
                    kit.sounds.play(Sound::Smash);
                    kit.screen.shake(10.0);
                    let at = vec2(self.on_screen(x), y - 30.0);
                    kit.bursts.throw(at, 24, 520.0, palette::CORAL);
                }
                Event::Hurt => {
                    kit.sounds.play(Sound::Hurt);
                    kit.screen.shake(16.0);
                    kit.bursts.throw(paws, 20, 380.0, palette::MULBERRY);
                }
            }
        }
    }

    fn draw(&self, kit: &Kit) {
        self.draw_room();
        for surface in &self.sim.surfaces {
            let left = self.on_screen(surface.start);
            if left < WIDTH + 40.0 {
                draw_surface(surface, left);
            }
        }
        for thing in &self.sim.things {
            let x = self.on_screen(thing.x);
            if (-80.0..WIDTH + 80.0).contains(&x) {
                draw_thing(thing, x, &self.wool, self.clock);
            }
        }
        self.draw_dusty();
        self.draw_status(kit);
    }

    fn score(&self) -> u32 {
        self.sim.score()
    }

    fn over(&self) -> bool {
        self.sim.over()
    }
}

/// Left edges of tiles that cover the screen once `scroll` has passed.
fn tiles(scroll: f32, width: f32) -> impl Iterator<Item = f32> {
    let first = -scroll.rem_euclid(width) - width;
    let count = (WIDTH / width) as u32 + 4;
    (0..count).map(move |i| first + i as f32 * width)
}

/// A random colour for a ball of wool.
fn yarn(look: u32) -> Color {
    YARNS[look as usize % YARNS.len()]
}

fn draw_window(x: f32, y: f32) {
    draw_rectangle(x - 14.0, y - 14.0, 268.0, 318.0, FRAME);
    draw_rectangle(x, y, 240.0, 290.0, NIGHT);
    draw_circle(x + 172.0, y + 70.0, 34.0, palette::PAPER);
    draw_circle(x + 158.0, y + 62.0, 30.0, NIGHT);
    for (dx, dy) in [
        (40.0, 50.0),
        (90.0, 120.0),
        (36.0, 210.0),
        (200.0, 190.0),
        (150.0, 250.0),
    ] {
        draw_poly(x + dx, y + dy, 4, 5.0, 0.0, palette::PAPER);
    }
    draw_rectangle(x + 115.0, y, 10.0, 290.0, FRAME);
    draw_rectangle(x, y + 140.0, 240.0, 10.0, FRAME);
    draw_rectangle(x - 26.0, y + 300.0, 292.0, 16.0, FRAME);
}

fn draw_bookcase(x: f32, y: f32) {
    draw_rectangle(x, y, 250.0, 400.0, WALL_LOW);
    for row in 0..3_u8 {
        let base = y + 112.0 + f32::from(row) * 120.0;
        draw_rectangle(
            x + 12.0,
            base - 100.0,
            226.0,
            100.0,
            Color::from_hex(0x6A5290),
        );
        for book in 0..8_u8 {
            // A fixed pattern that looks unplanned.
            let mix = (row * 5 + book * 3) % 7;
            let tall = 56.0 + f32::from(mix) * 5.0;
            let shade = [WALL, WALL_LOW, Color::from_hex(0x8C6BB0)][usize::from(mix % 3)];
            let left = x + 20.0 + f32::from(book) * 25.0;
            draw_rectangle(left, base - tall, 21.0, tall, shade);
        }
    }
}

fn draw_surface(surface: &Surface, left: f32) {
    let width = surface.end - surface.start;
    let top = surface.top;
    if surface.shelf {
        for x in [left + 40.0, left + width - 52.0] {
            draw_triangle(
                vec2(x, top + 14.0),
                vec2(x + 12.0, top + 14.0),
                vec2(x + 6.0, top + 48.0),
                palette::INK,
            );
        }
    } else {
        for x in [left + 26.0, left + width - 54.0] {
            draw_rectangle(x - 4.0, top + 20.0, 36.0, 400.0, palette::INK);
            draw_rectangle(x, top + 20.0, 28.0, 400.0, palette::DARK_WOOD);
        }
    }
    let thick = if surface.shelf { 18.0 } else { 34.0 };
    draw_rectangle(
        left - 4.0,
        top - 4.0,
        width + 8.0,
        thick + 8.0,
        palette::INK,
    );
    draw_rectangle(left, top, width, thick, palette::DARK_WOOD);
    draw_rectangle(left, top, width, thick * 0.55, palette::WOOD);
    draw_rectangle(left, top, width, 5.0, Color::from_hex(0xCB8C5C));
}

/// Draws an obstacle or treat standing at `x`, outlined like the mascots.
fn draw_thing(thing: &Thing, x: f32, wool: &Sheet, clock: f32) {
    let y = thing.y;
    match thing.kind {
        Kind::Wool => {
            // Each ball starts its turn at a different point.
            let turn = clock / WOOL_TURN + (thing.look % 97) as f32 / 97.0;
            let frame = (turn.fract() * WOOL_FRAMES as f32) as usize % WOOL_FRAMES;
            wool.draw(frame, vec2(x, y - 17.0), 50.0, yarn(thing.look));
        }
        Kind::Catnip => {
            let middle = y - 23.0 + (get_time() as f32 * 4.0).sin() * 5.0;
            draw_circle(x, middle, 32.0, palette::INK);
            draw_circle(x, middle, 28.0, palette::GOLD);
            for turn in [-0.9_f32, 0.0, 0.9] {
                let tip = vec2(x + turn.sin() * 22.0, middle + 8.0 - turn.cos() * 24.0);
                draw_leaf(vec2(x, middle + 14.0), tip, 8.0);
            }
        }
        Kind::Plant => {
            for (dx, dy) in [
                (-30.0, -56.0),
                (30.0, -58.0),
                (-16.0, -84.0),
                (17.0, -82.0),
                (0.0, -70.0),
            ] {
                draw_leaf(vec2(x, y - 32.0), vec2(x + dx, y + dy), 13.0);
            }
            pot(x, y, 25.0, 38.0, palette::INK);
            pot(x, y - 3.0, 21.0, 32.0, FRAME);
            draw_rectangle(x - 20.0, y - 30.0, 40.0, 7.0, palette::LAVENDER);
        }
        Kind::Mug => {
            draw_circle(x + 20.0, y - 24.0, 15.0, palette::INK);
            draw_circle(x + 20.0, y - 24.0, 7.0, WALL);
            draw_rectangle(x - 24.0, y - 48.0, 44.0, 48.0, palette::INK);
            draw_rectangle(x - 20.0, y - 44.0, 36.0, 40.0, palette::TEAL);
            draw_heart(x - 2.0, y - 24.0, palette::PAPER);
        }
        Kind::Books => {
            let books = [
                (84.0, palette::LAVENDER),
                (70.0, palette::CORAL),
                (78.0, palette::TEAL),
            ];
            for (i, (width, colour)) in books.into_iter().enumerate() {
                let top = y - 18.0 * (i + 1) as f32;
                draw_rectangle(x - width / 2.0, top, width, 18.0, palette::INK);
                draw_rectangle(x - width / 2.0 + 3.0, top + 3.0, width - 6.0, 13.0, colour);
                draw_rectangle(x + width / 2.0 - 14.0, top + 5.0, 11.0, 9.0, palette::PAPER);
            }
        }
    }
}

/// A tapered pot standing at `y`.
fn pot(x: f32, y: f32, half: f32, tall: f32, colour: Color) {
    let foot = half * 0.72;
    let (a, b) = (vec2(x - half, y - tall), vec2(x + half, y - tall));
    let (c, d) = (vec2(x + foot, y), vec2(x - foot, y));
    draw_triangle(a, b, c, colour);
    draw_triangle(a, c, d, colour);
}

fn draw_leaf(stem: Vec2, tip: Vec2, half: f32) {
    let middle = stem.lerp(tip, 0.6);
    let side = (tip - stem).normalize_or_zero().perp();
    for (grow, colour) in [(4.0, palette::INK), (0.0, palette::LEAF)] {
        let end = tip + (tip - stem).normalize_or_zero() * grow;
        let (left, right) = (middle + side * (half + grow), middle - side * (half + grow));
        draw_triangle(stem, left, right, colour);
        draw_triangle(end, left, right, colour);
    }
}

fn draw_heart(x: f32, y: f32, colour: Color) {
    let heart = |size: f32, colour: Color| {
        let bump = size * 0.5;
        for side in [-1.0, 1.0] {
            draw_circle(x + side * bump * 0.9, y - bump * 0.4, bump * 1.05, colour);
        }
        let low = (PI / 4.0).sin() * size;
        draw_triangle(
            vec2(x - size * 0.92, y),
            vec2(x + size * 0.92, y),
            vec2(x, y + low * 1.25),
            colour,
        );
    };
    let size = if colour == palette::PAPER { 11.0 } else { 18.0 };
    if colour != palette::PAPER {
        heart(size + 5.0, palette::INK);
    }
    heart(size, colour);
}
