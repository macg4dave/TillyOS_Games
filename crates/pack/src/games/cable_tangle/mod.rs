//! Cable Tangle: join Ruby's PC to the socket before the power comes on.

mod sim;

use kit::input::{Action, held, pressed};
use kit::{
    Align, Badge, End, Game, GameInfo, HEIGHT, Kit, Points, Ruby, STEP, Sound, Start, WIDTH, draw,
    palette, props,
};
use macroquad::prelude::*;
use sim::{
    BOARDS, COLUMNS, Cell, DOWN, Event, FUSES, Input, LEFT, Place, QUEUE, RIGHT, ROWS, Side, Sim,
    Tile, UP, opposite,
};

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
    music: include_bytes!("../../../../../assets/music/cable-tangle.ogg"),
    badges: &[
        Badge {
            id: "long",
            name: "Long way round",
            how: "Power 20 tiles of cable",
        },
        Badge {
            id: "cross",
            name: "Criss-cross",
            how: "Cross a cable over itself",
        },
        Badge {
            id: "safe",
            name: "Safe hands",
            how: "Win from board 1 with no blown fuse",
        },
    ],
    start: |start| Box::new(CableTangle::new(start)),
};

const WALL: Color = Color::from_hex(0x7FB0AC);
const STRIPE: Color = Color::from_hex(0x74A4A0);
const DESK: Color = Color::from_hex(0x3A2F58);
const SQUARE: Color = Color::from_hex(0x4B3D70);
const PLATE: Color = Color::from_hex(0xD9CDE8);
/// The tile in hand, shown where it would go.
const GHOST: Color = Color::from_hex(0x6F609A);
const SCREWED: Color = Color::from_hex(0xCB8C5C);
const OFF: Color = Color::from_hex(0x8B7FA8);
const JOINED: Color = Color::from_hex(0x4FD6CC);
const DARK_SCREEN: Color = Color::from_hex(0x3D4460);

/// The width of a square.
const SIZE: f32 = 88.0;
const CORNER: Vec2 = vec2(
    (WIDTH - COLUMNS as f32 * SIZE) / 2.0,
    (HEIGHT - ROWS as f32 * SIZE) / 2.0,
);
/// The middles of the panels on either side.
const LEFT_X: f32 = CORNER.x / 2.0;
const RIGHT_X: f32 = WIDTH - LEFT_X;
/// Seconds between one touch and the next when the game plays itself.
const DEMO_WAIT: f32 = 0.3;
/// Seconds an arrow key is held before it repeats, and between repeats.
const HOLD: f32 = 0.28;
const REPEAT: f32 = 0.09;

struct CableTangle {
    sim: Sim,
    input: Input,
    /// The cursor follows the pointer only when it moves, so keys work as well.
    pointer: Option<Vec2>,
    dusty: Texture2D,
    ruby: Ruby,
    trophy: Texture2D,
    points: Points,
    /// The longest cable powered, and whether one has crossed itself.
    longest: usize,
    crossed: bool,
    /// Whether this game began at the first board and no fuse has blown.
    unhurt: bool,
    clock: f32,
    /// How far the tail of the cat clock has swung. It speeds up near the end.
    swing: f32,
    /// In a demo, seconds since the last touch.
    thought: f32,
    /// When a held arrow key next moves the cursor.
    again: f32,
}

fn middle((row, column): Place) -> Vec2 {
    CORNER + (vec2(column as f32, row as f32) + 0.5) * SIZE
}

fn square_at(point: Vec2) -> Option<Place> {
    let at = (point - CORNER) / SIZE;
    let on_board = at.x >= 0.0 && at.y >= 0.0 && at.x < COLUMNS as f32 && at.y < ROWS as f32;
    on_board.then_some((at.y as usize, at.x as usize))
}

impl CableTangle {
    fn new(start: Start) -> CableTangle {
        CableTangle {
            sim: Sim::new(start),
            input: Input::default(),
            pointer: None,
            dusty: draw::picture(include_bytes!("../../../../../assets/pictures/dusty.png")),
            ruby: Ruby::load(),
            trophy: draw::picture(include_bytes!("../../../../../assets/pictures/you-win.png")),
            points: Points::default(),
            longest: 0,
            crossed: false,
            unhurt: start.board == 0,
            clock: 0.0,
            swing: 0.0,
            thought: 0.0,
            again: 0.0,
        }
    }

    fn hear(&mut self, event: Event, kit: &mut Kit) {
        match event {
            Event::Move => {}
            Event::Put(place) => {
                kit.sounds.play(Sound::Thump);
                kit.bursts.throw(middle(place), 5, 120.0, PLATE);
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
                self.longest = self.longest.max(nth);
                self.crossed |= crossing;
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
                self.unhurt = false;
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

    fn draw_desk(&self) {
        // Side by side rather than in layers, as this GPU is slow to paint over.
        let tall = HEIGHT + 80.0;
        let edge = CORNER.x - 14.0;
        for (side, inward) in [(-40.0, edge), (WIDTH - edge, WIDTH + 40.0)] {
            draw_rectangle(side, -40.0, inward - side, tall, WALL);
            for i in 0..4_u8 {
                let x = side + 20.0 + f32::from(i) * 70.0;
                draw_rectangle(x, -40.0, 30.0, tall, STRIPE);
            }
        }
        let wide = WIDTH - edge * 2.0;
        draw_rectangle(edge, -40.0, wide, CORNER.y + 26.0, palette::WOOD);
        let low = HEIGHT - CORNER.y + 14.0;
        draw_rectangle(edge, low, wide, CORNER.y + 26.0, palette::WOOD);
        // One fill with lines over it, rather than a desk under 63 squares.
        draw_rectangle(edge, CORNER.y - 14.0, wide, low - CORNER.y + 14.0, SQUARE);
        let board = vec2(COLUMNS as f32, ROWS as f32) * SIZE;
        for column in 0..=COLUMNS {
            let x = CORNER.x + column as f32 * SIZE - 2.0;
            draw_rectangle(x, CORNER.y, 4.0, board.y, DESK);
        }
        for row in 0..=ROWS {
            let y = CORNER.y + row as f32 * SIZE - 2.0;
            draw_rectangle(CORNER.x, y, board.x, 4.0, DESK);
        }
    }

    fn draw_tiles(&self) {
        let sim = &self.sim;
        let empty = sim.board.get(sim.cursor) == Cell::Empty;
        if let Some(tile) = sim.queue.front().filter(|_| empty && !sim.resting()) {
            draw_tile(middle(sim.cursor), SIZE * 0.86, *tile, GHOST);
        }
        for (place, cell) in sim.board.cells() {
            if let Cell::Tile(tile) = cell {
                let plate = if tile.fixed { SCREWED } else { PLATE };
                draw_tile(middle(place), SIZE, tile, plate);
            }
        }
        // The cable from the socket: a light stripe along what is joined, and
        // sparks along what has power.
        let legs = sim.board.cable().legs;
        for (i, leg) in legs.iter().enumerate() {
            let at = middle(leg.place);
            draw_run(at, SIZE, (leg.from, leg.to), 1.0, JOINED);
            let power = if sim.live() {
                sim.power - i as f32
            } else {
                0.0
            };
            if power > 0.0 {
                draw_run(at, SIZE, (leg.from, leg.to), power.min(1.0), palette::GOLD);
            }
        }
        // The upper cable of a crossing goes on again, over the lower one.
        for (i, leg) in legs.iter().enumerate() {
            if let Cell::Tile(tile) = sim.board.get(leg.place)
                && tile.runs().count() == 2
                && matches!(leg.from, Some(LEFT | RIGHT))
            {
                let power = if sim.live() {
                    sim.power - i as f32
                } else {
                    0.0
                };
                let at = middle(leg.place);
                draw_outline(at, SIZE, (leg.from, leg.to), 0.55);
                draw_run(at, SIZE, (leg.from, leg.to), 1.0, JOINED);
                if power > 0.0 {
                    draw_run(at, SIZE, (leg.from, leg.to), power.min(1.0), palette::GOLD);
                }
            }
        }
        if sim.live() {
            for (i, leg) in legs.iter().enumerate().take(sim.power as usize + 1) {
                let head = (sim.power - i as f32).min(1.0);
                let along = (self.clock * 1.6).fract();
                if along < head {
                    let spark = along_run(middle(leg.place), SIZE, (leg.from, leg.to), along);
                    draw_poly(spark.x, spark.y, 8, 6.0, 0.0, WHITE);
                }
                if head < 1.0 {
                    let tip = along_run(middle(leg.place), SIZE, (leg.from, leg.to), head);
                    let size = 16.0 + (self.clock * 30.0).sin() * 3.0;
                    draw_spark(tip, size + 5.0, palette::INK);
                    draw_spark(tip, size, palette::PAPER);
                }
            }
        }
    }

    fn draw_ends(&self) {
        let sim = &self.sim;
        for leg in sim.board.ends() {
            let at = middle(leg.place);
            if leg.from.is_none() {
                draw_socket(at, sim.live());
            } else {
                // The plug at the back of the PC.
                draw_outline(at, SIZE, (leg.from, None), 1.0);
                let colour = if sim.lit() { palette::GOLD } else { OFF };
                draw_run(at, SIZE, (leg.from, None), 1.0, colour);
                draw_pc(at, sim.lit());
            }
        }
        for (place, cell) in sim.board.cells() {
            let foot = middle(place) + vec2(0.0, SIZE / 2.0 - 6.0);
            match cell {
                Cell::Block(0) => {}
                Cell::Block(look) if look % 3 == 1 => props::plant(foot.x, foot.y + 4.0),
                Cell::Block(look) if look % 3 == 2 => props::books(foot.x, foot.y - 10.0),
                Cell::Block(_) => props::mug(foot.x, foot.y - 10.0),
                _ => {}
            }
        }
    }

    /// Fish and an alarm clock on the desk. One under a tile peeks out of the
    /// corner until it is won.
    fn draw_prizes(&self) {
        let sim = &self.sim;
        let spot = |place: Place| {
            if sim.board.get(place) == Cell::Empty {
                let bob = (self.clock * 3.0).sin() * 2.0;
                (middle(place) + vec2(0.0, bob), 1.0)
            } else {
                (middle(place) + vec2(SIZE, -SIZE) * 0.27, 0.55)
            }
        };
        for place in sim
            .board
            .treats
            .iter()
            .filter(|place| !sim.powered(**place))
        {
            let (at, size) = spot(*place);
            draw_fish(at, size);
        }
        // More time is no use once the power is on.
        if let Some(place) = sim.board.alarm.filter(|_| !sim.live()) {
            let (at, size) = spot(place);
            draw_alarm(at, size);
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
            let pose = draw::Pose {
                squash: 1.0 + (self.clock * 2.5).sin() * 0.012,
                ..Default::default()
            };
            draw::standing_frame(&self.dusty, 4, 9, feet, 100.0, pose);
        }
    }

    fn draw_status(&self, kit: &Kit) {
        let sim = &self.sim;
        let dial = vec2(LEFT_X, 440.0);
        let side = |x: f32, y: f32, tall: f32| {
            let area = Rect::new(x - 102.0, y, 204.0, tall);
            draw::panel(area, 20.0, palette::INK);
        };
        let waiting = |i: usize| vec2(RIGHT_X + (i as f32 - 2.0) * 64.0, 244.0);
        kit.screen.opaque(|| {
            side(LEFT_X, 24.0, 118.0);
            side(LEFT_X, 154.0, 104.0);
            side(LEFT_X, 612.0, 90.0);
            side(RIGHT_X, 24.0, 264.0);
            for i in 0..FUSES {
                let x = LEFT_X + (i as f32 - 1.0) * 58.0;
                draw_fuse(vec2(x, 230.0), i < sim.fuses);
            }
            for (i, tile) in sim.queue.iter().enumerate().take(QUEUE) {
                match i {
                    0 => draw_tile(vec2(RIGHT_X, 120.0), SIZE, *tile, PLATE),
                    _ => draw_tile(waiting(i), 56.0, *tile, PLATE),
                }
            }
            props::cat_clock(dial, sim.time_left(), sim.hurry(), self.swing);
        });
        let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
            kit.screen.text(text, x, y, size, colour, Align::Centre);
        };
        let best = kit.best(sim.score);
        write(&sim.score.to_string(), LEFT_X, 82.0, 52.0, palette::PAPER);
        write(&format!("Best {best}"), LEFT_X, 122.0, 28.0, palette::GOLD);
        let number = (sim.number + 1).min(BOARDS);
        let text = format!("Board {number} of {BOARDS}");
        write(&text, LEFT_X, 194.0, 30.0, palette::PAPER);
        let text = if sim.live() {
            "ON".to_owned()
        } else if sim.relaxed {
            "Zzz".to_owned()
        } else {
            sim.clock().ceil().to_string()
        };
        write(&text, dial.x, dial.y + 12.0, 36.0, palette::INK);

        let (tiles, worth) = sim.board.cable().length();
        write(
            &format!("Cable: {tiles}"),
            LEFT_X,
            648.0,
            30.0,
            palette::PAPER,
        );
        write(
            &format!("Worth {worth}"),
            LEFT_X,
            684.0,
            28.0,
            palette::GOLD,
        );
        write("Now", RIGHT_X, 60.0, 28.0, palette::PAPER);
        write("Next", RIGHT_X, 200.0, 24.0, palette::PAPER);
        self.points.draw(&kit.screen);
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
        let under = square_at(pointer);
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
        let mut go = side_for(pressed);
        if go.is_some() {
            self.again = self.clock + HOLD;
        } else if self.clock >= self.again {
            go = side_for(held);
            self.again = self.clock + REPEAT;
        }
        // Up and Down also work the main buttons of other games. Here they only
        // move, which leaves the space bar and the touchpad.
        let press = pressed(Action::Confirm) || pressed(Action::Main) && !pressed(Action::Up);
        self.input = Input {
            // Keeps what a frame without a step has not used yet.
            point: under.filter(|_| moved).or(self.input.point),
            go: go.or(self.input.go),
            press: self.input.press || press,
            lift: self.input.lift || pressed(Action::Swap) && !pressed(Action::Down),
        };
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
        kit.screen.opaque(|| {
            self.draw_desk();
            self.draw_tiles();
            self.draw_ends();
            self.draw_prizes();
        });
        self.draw_dusty();
        kit.screen.opaque(|| {
            self.draw_cursor();
            kit.bursts.draw();
        });
        self.ruby.draw(&kit.screen, RIGHT_X);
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
            "long" => self.longest >= 20,
            "cross" => self.crossed,
            "safe" => self.sim.won() && self.unhurt,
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

/// The sides a piece of cable joins. With one missing, it ends in the middle.
type Run = (Option<Side>, Option<Side>);

fn way(side: Side) -> Vec2 {
    [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][side % 4]
}

/// The point `along` a piece of cable, from 0 to 1.
fn along_run(at: Vec2, size: f32, (from, to): Run, along: f32) -> Vec2 {
    let edge = |side: Option<Side>| side.map_or(Vec2::ZERO, way) * size / 2.0;
    match (from, to) {
        (Some(from), Some(to)) if to != opposite(from) => {
            // A quarter turn around the corner between the two sides.
            let turn = along * std::f32::consts::FRAC_PI_2;
            let corner = edge(Some(from)) + edge(Some(to));
            at + corner - edge(Some(to)) * turn.cos() - edge(Some(from)) * turn.sin()
        }
        _ => at + edge(from).lerp(edge(to), along),
    }
}

/// Draws a piece of cable between two points along it.
fn draw_strip(at: Vec2, size: f32, run: Run, (start, end): (f32, f32), wide: f32, colour: Color) {
    let bend = match run {
        (Some(from), Some(to)) if to != opposite(from) => {
            Some(at + (way(from) + way(to)) * size / 2.0)
        }
        _ => None,
    };
    let across = (along_run(at, size, run, 1.0) - along_run(at, size, run, 0.0)).perp();
    // Both edges of the cable, cut off square so that tiles meet exactly.
    let edges = |along: f32| {
        let point = along_run(at, size, run, along);
        let side = bend.map_or(across, |corner| point - corner);
        let side = side.normalize_or_zero() * wide / 2.0;
        (point - side, point + side)
    };
    let parts = if bend.is_some() { 10_u8 } else { 1 };
    let mut last = edges(start);
    for part in 1..=parts {
        let next = edges(start + (end - start) * f32::from(part) / f32::from(parts));
        draw_triangle(last.0, last.1, next.0, colour);
        draw_triangle(last.1, next.0, next.1, colour);
        last = next;
    }
}

/// The dark line around a cable, over the middle `share` of it.
fn draw_outline(at: Vec2, size: f32, run: Run, share: f32) {
    let gap = (1.0 - share) / 2.0;
    draw_strip(at, size, run, (gap, 1.0 - gap), size * 0.34, palette::INK);
}

/// Draws the first `share` of a piece of cable.
fn draw_run(at: Vec2, size: f32, run: Run, share: f32, colour: Color) {
    draw_strip(at, size, run, (0.0, share), size * 0.23, colour);
    if colour != OFF {
        draw_strip(at, size, run, (0.0, share), size * 0.06, palette::PAPER);
    }
}

fn draw_tile(at: Vec2, size: f32, tile: Tile, plate: Color) {
    let edge = size - 4.0;
    let corner = at - edge / 2.0;
    draw::panel(
        Rect::new(corner.x, corner.y, edge, edge),
        size * 0.12,
        plate,
    );
    if tile.fixed {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let screw = at + vec2(x, y) * size * 0.37;
            draw_poly(screw.x, screw.y, 12, size * 0.065, 0.0, palette::INK);
            let slot = vec2(size * 0.04, size * 0.04);
            let (a, b) = (screw - slot, screw + slot);
            draw_line(a.x, a.y, b.x, b.y, 2.0, plate);
        }
    }
    // Upright first, so that the level cable goes over it at a crossing.
    let mut runs: Vec<_> = tile.runs().collect();
    runs.reverse();
    for (from, to) in runs {
        draw_outline(at, size, (Some(from), Some(to)), 1.0);
        draw_run(at, size, (Some(from), Some(to)), 1.0, OFF);
    }
}

fn draw_spark(at: Vec2, size: f32, colour: Color) {
    for i in 0..4_u8 {
        let way = Vec2::from_angle(f32::from(i) * std::f32::consts::FRAC_PI_2);
        let side = way.perp() * size * 0.34;
        draw_triangle(at + way * size, at + side, at - side, colour);
    }
    draw_poly(at.x, at.y, 8, size * 0.5, 0.0, colour);
}

/// A wall socket with three holes and a switch.
fn draw_socket(at: Vec2, on: bool) {
    let ink = palette::INK;
    draw::panel(Rect::new(at.x - 33.0, at.y - 33.0, 66.0, 66.0), 12.0, ink);
    draw::panel(
        Rect::new(at.x - 29.0, at.y - 29.0, 58.0, 58.0),
        9.0,
        palette::PAPER,
    );
    draw_rectangle(at.x - 14.0, at.y - 21.0, 7.0, 15.0, ink);
    for x in [-22.0, -6.0] {
        draw_rectangle(at.x + x, at.y + 5.0, 13.0, 7.0, ink);
    }
    // The switch rocks down when it is on, and shows a mark.
    draw_rectangle(at.x + 10.0, at.y - 19.0, 15.0, 36.0, ink);
    let (y, colour) = if on {
        (at.y - 1.0, palette::GOLD)
    } else {
        (at.y - 17.0, palette::CORAL)
    };
    draw_rectangle(at.x + 12.0, y, 11.0, 16.0, colour);
}

/// Ruby's PC: asleep until the power reaches it.
fn draw_pc(at: Vec2, lit: bool) {
    let ink = palette::INK;
    draw_rectangle(at.x - 7.0, at.y + 12.0, 14.0, 12.0, ink);
    draw::panel(Rect::new(at.x - 19.0, at.y + 20.0, 38.0, 8.0), 4.0, ink);
    draw::panel(Rect::new(at.x - 31.0, at.y - 28.0, 62.0, 44.0), 8.0, ink);
    let (screen, face) = if lit {
        (palette::LAVENDER, palette::PAPER)
    } else {
        (DARK_SCREEN, OFF)
    };
    draw_rectangle(at.x - 26.0, at.y - 23.0, 52.0, 34.0, screen);
    if lit {
        draw::heart(at.x, at.y - 7.0, 13.0, palette::GOLD);
        return;
    }
    for side in [-1.0, 1.0] {
        let eye = at + vec2(side * 11.0, -8.0);
        draw_line(eye.x - 6.0, eye.y, eye.x + 6.0, eye.y, 3.0, face);
    }
    draw_line(at.x - 4.0, at.y + 2.0, at.x + 4.0, at.y + 2.0, 3.0, face);
}

/// A glass fuse with its wire whole, or blown apart.
fn draw_fuse(at: Vec2, whole: bool) {
    let glass = if whole { palette::PAPER } else { DARK_SCREEN };
    draw_rectangle(at.x - 16.0, at.y - 9.0, 32.0, 18.0, glass);
    for x in [-23.0, 14.0] {
        draw_rectangle(at.x + x, at.y - 11.0, 9.0, 22.0, OFF);
    }
    if whole {
        draw_line(at.x - 14.0, at.y, at.x + 14.0, at.y, 4.0, palette::CORAL);
    } else {
        draw_line(at.x - 14.0, at.y, at.x - 6.0, at.y + 5.0, 3.0, OFF);
        draw_line(at.x + 14.0, at.y, at.x + 6.0, at.y - 5.0, 3.0, OFF);
    }
}

/// A fish treat, about 50 pixels long at full `size`.
fn draw_fish(at: Vec2, size: f32) {
    for (grow, colour) in [(3.0, palette::INK), (0.0, palette::GOLD)] {
        let tail = at + vec2(14.0 * size, 0.0);
        let (long, tall) = (15.0 * size + grow * 1.6, 13.0 * size + grow);
        draw_triangle(
            tail - vec2(6.0 * size + grow, 0.0),
            tail + vec2(long, -tall),
            tail + vec2(long, tall),
            colour,
        );
        let (long, tall) = (20.0 * size + grow, 13.0 * size + grow);
        draw_ellipse(at.x - 5.0 * size, at.y, long, tall, 0.0, colour);
    }
    draw_poly(
        at.x - 15.0 * size,
        at.y - 3.0 * size,
        10,
        2.8 * size,
        0.0,
        palette::INK,
    );
}

/// An alarm clock with two bells, about 50 pixels tall at full `size`.
fn draw_alarm(at: Vec2, size: f32) {
    let ink = palette::INK;
    let circle = |x: f32, y: f32, radius: f32, colour: Color| {
        draw_poly(at.x + x * size, at.y + y * size, 28, radius, 0.0, colour);
    };
    for side in [-1.0, 1.0] {
        let foot = at + vec2(side * 15.0, 25.0) * size;
        draw_line(at.x, at.y, foot.x, foot.y, 7.0 * size, ink);
        circle(side * 14.0, -18.0, 8.0 * size + 3.0, ink);
        circle(side * 14.0, -18.0, 8.0 * size, palette::CORAL);
    }
    circle(0.0, 2.0, 21.0 * size + 3.0, ink);
    circle(0.0, 2.0, 21.0 * size, palette::CORAL);
    circle(0.0, 2.0, 15.0 * size, palette::PAPER);
    let middle = at + vec2(0.0, 2.0) * size;
    for hand in [vec2(0.0, -11.0), vec2(8.0, 0.0)] {
        let tip = middle + hand * size;
        draw_line(middle.x, middle.y, tip.x, tip.y, 3.5 * size, ink);
    }
}
