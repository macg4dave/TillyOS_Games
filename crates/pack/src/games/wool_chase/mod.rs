//! Dusty's Wool Chase: an endless run over desks and shelves.

mod furniture;
mod rooms;
mod sim;

use kit::draw::Sheet;
use kit::input::{Action, held, pressed};
use kit::{Align, End, Game, GameInfo, HEIGHT, Kit, STEP, Sound, WIDTH, draw, palette};
use macroquad::prelude::*;
use rooms::Rooms;
use sim::{DUSTY_X, Event, Input, Kind, Sim, Surface, TOPSY, TURN, Thing, ZOOMIES};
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

const EMPTY: Color = Color::from_hex(0x6A5B78);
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
const LEMON: Color = Color::from_hex(0xFFE96B);
/// How long Ruby stays, and how long she takes to pop up or down.
const RUBY_STAYS: f32 = 3.0;
const RUBY_POPS: f32 = 0.25;
const WOOL_FRAMES: usize = 24;
/// Seconds for a ball of wool to turn once.
const WOOL_TURN: f32 = 1.4;

struct WoolChase {
    sim: Sim,
    rooms: Rooms,
    input: Input,
    dusty: Texture2D,
    wool: Sheet,
    fish: Texture2D,
    ruby: Texture2D,
    trophy: Texture2D,
    /// Seconds played, which keeps the wool turning.
    clock: f32,
    /// Seconds since the last landing or jump, for squash and stretch.
    landed: f32,
    jumped: f32,
    /// Seconds until Ruby is gone again.
    ruby_left: f32,
}

impl WoolChase {
    fn new(seed: u64) -> WoolChase {
        WoolChase {
            sim: Sim::new(seed),
            rooms: Rooms::new(seed),
            input: Input::default(),
            dusty: draw::picture(include_bytes!("../../../../../assets/pictures/dusty.png")),
            wool: Sheet::new(
                include_bytes!("../../../../../assets/pictures/wool.png"),
                8,
                WOOL_FRAMES / 8,
            ),
            fish: draw::picture(include_bytes!(
                "../../../../../assets/pictures/big-fish.png"
            )),
            ruby: draw::picture(include_bytes!(
                "../../../../../assets/pictures/ruby-treats.png"
            )),
            trophy: draw::picture(include_bytes!("../../../../../assets/pictures/you-win.png")),
            clock: 0.0,
            landed: 1.0,
            jumped: 1.0,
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
            });
        } else {
            self.rooms.furnish(start, from, end, top);
        }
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
        draw::standing(&self.ruby, feet, 180.0, draw::Pose::default());

        let bubble = Rect::new(feet.x - 306.0, feet.y - 138.0, 186.0, 76.0);
        let (edge, middle) = (bubble.right(), bubble.center().y);
        for (grow, colour) in [(5.0, palette::INK), (0.0, palette::PAPER)] {
            let area = Rect::new(
                bubble.x - grow,
                bubble.y - grow,
                bubble.w + grow * 2.0,
                bubble.h + grow * 2.0,
            );
            draw::panel(area, 24.0 + grow, colour);
            draw_triangle(
                vec2(edge - 2.0, middle - 12.0 - grow),
                vec2(edge - 2.0, middle + 12.0 + grow),
                vec2(edge + 22.0 + grow * 1.6, middle),
                colour,
            );
        }
        let x = bubble.center().x;
        kit.screen.text(
            "Treats",
            x,
            middle + 15.0,
            46.0,
            palette::INK,
            Align::Centre,
        );
    }

    fn draw_status(&self, kit: &Kit) {
        let sim = &self.sim;
        for i in 0..sim.hearts {
            let colour = if i < sim.lives {
                palette::MULBERRY
            } else {
                EMPTY
            };
            draw_heart(50.0 + i as f32 * 48.0, 46.0, colour);
        }
        // On a dark plate, to stay readable in every room.
        draw::panel(
            Rect::new(WIDTH - 204.0, 14.0, 190.0, 94.0),
            20.0,
            palette::INK,
        );
        let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
            kit.screen.text(text, x, y, size, colour, Align::Centre);
        };
        let best = kit.saves.best(INFO.id).max(sim.score());
        let right = WIDTH - 109.0;
        write(&sim.score().to_string(), right, 64.0, 52.0, palette::PAPER);
        write(&format!("Best {best}"), right, 95.0, 26.0, palette::GOLD);

        let middle = WIDTH / 2.0;
        let mood = if sim.zoomies > 0.0 {
            Some(("ZOOMIES!", sim.zoomies / ZOOMIES, palette::GOLD))
        } else if sim.topsy > 0.0 {
            Some(("YUCK! LEMON!", sim.topsy / TOPSY, LEMON))
        } else {
            None
        };
        if let Some((text, left, colour)) = mood {
            draw::panel(
                Rect::new(middle - 176.0, 14.0, 352.0, 78.0),
                20.0,
                palette::INK,
            );
            write(text, middle, 58.0, 42.0, colour);
            draw_rectangle(middle - 160.0, 70.0, 320.0 * left, 12.0, colour);
        } else if sim.multiplier() > 1 {
            draw::panel(
                Rect::new(middle - 96.0, 14.0, 192.0, 58.0),
                20.0,
                palette::INK,
            );
            let text = format!("Wool x{}", sim.multiplier());
            write(&text, middle, 55.0, 38.0, palette::PAPER);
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
        let start = self.sim.travelled - DUSTY_X;
        self.rooms.step(STEP, start, start + WIDTH);
        self.landed += STEP;
        self.jumped += STEP;
        self.ruby_left = (self.ruby_left - STEP).max(0.0);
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
            kit.screen.opaque(|| {
                self.rooms.draw(kit, start, self.clock);
                for surface in &self.sim.surfaces {
                    let left = self.on_screen(surface.start);
                    if left < WIDTH + 40.0 {
                        self.draw_surface(surface, start);
                    }
                }
            });
            for thing in &self.sim.things {
                let x = self.on_screen(thing.x);
                let reach = thing.kind.size().0 / 2.0 + 60.0;
                if (-reach..WIDTH + reach).contains(&x) {
                    draw_thing(thing, x, &self.wool, &self.fish, self.clock);
                }
            }
            self.draw_dusty();
            kit.screen.opaque(|| kit.bursts.draw());
        });
        self.draw_ruby(kit);
        self.draw_status(kit);
    }

    fn score(&self) -> u32 {
        self.sim.score()
    }

    fn end(&self) -> Option<End<'_>> {
        if self.sim.won() {
            Some(End::Won(&self.trophy))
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

/// A random colour for a ball of wool.
fn yarn(look: u32) -> Color {
    YARNS[look as usize % YARNS.len()]
}

/// Draws an obstacle or treat standing at `x`, outlined like the mascots.
fn draw_thing(thing: &Thing, x: f32, wool: &Sheet, fish: &Texture2D, clock: f32) {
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
        Kind::Lemon => {
            let middle = y - 23.0 + (get_time() as f32 * 4.0).sin() * 5.0;
            draw_lemon(x, middle);
        }
        Kind::Fish => {
            let bob = (get_time() as f32 * 4.0).sin() * 5.0;
            draw::standing(fish, vec2(x, y + bob), 480.0, draw::Pose::default());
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
            draw_circle_lines(x + 20.0, y - 24.0, 15.0, 8.0, palette::INK);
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

/// A sulky lemon on a spiky badge, so it never looks like a treat.
fn draw_lemon(x: f32, y: f32) {
    let middle = vec2(x, y);
    for (size, colour) in [(40.0, palette::INK), (34.0, palette::MULBERRY)] {
        for i in 0..10_u8 {
            let way = Vec2::from_angle(f32::from(i) * PI / 5.0 + 0.3);
            let side = way.perp() * size * 0.3;
            let base = middle + way * size * 0.6;
            draw_triangle(middle + way * size, base + side, base - side, colour);
        }
        draw_circle(x, y, size * 0.72, colour);
    }
    for (grow, colour) in [(3.0, palette::INK), (0.0, LEMON)] {
        for side in [-1.0, 1.0] {
            draw_circle(x + side * 19.0, y - side * 5.0, 4.0 + grow, colour);
        }
        draw_ellipse(x, y, 18.0 + grow, 13.0 + grow, -15.0, colour);
    }
    for side in [-1.0, 1.0] {
        draw_circle(x + side * 6.0, y - 3.0, 2.2, palette::INK);
        // Mouth corners turned down.
        draw_line(x, y + 4.0, x + side * 5.0, y + 7.0, 2.5, palette::INK);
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
