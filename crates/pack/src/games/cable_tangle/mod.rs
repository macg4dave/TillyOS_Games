//! Cable Tangle: join Ruby's PC to the socket before the power comes on.

mod board;
mod pieces;
mod sim;

use board::{BOARDS, COLUMNS, Cell, DOWN, LEFT, Leg, Place, RIGHT, ROWS, Side, UP};
use kit::cast::{self, Actor, Dusty, Prop, Trophy};
use kit::input::{Action, held, pressed};
use kit::props::Props;
use kit::{
    Align, Badge, End, Game, GameInfo, HEIGHT, Kit, Points, Ruby, STEP, Sound, Start, WIDTH, draw,
    palette,
};
use macroquad::prelude::*;
use sim::{Event, FUSES, Input, QUEUE, Sim};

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

const WALL: Color = Color::from_hex(0x7FB0AC);
const STRIPE: Color = Color::from_hex(0x74A4A0);
const DESK: Color = Color::from_hex(0x3A2F58);
const SQUARE: Color = Color::from_hex(0x4B3D70);
/// The tile in hand, shown where it would go.
const GHOST: Color = Color::from_hex(0x6F609A);
const SCREWED: Color = Color::from_hex(0xCB8C5C);
const JOINED: Color = Color::from_hex(0x4FD6CC);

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

/// Lets a held arrow key repeat, after a moment.
#[derive(Default)]
struct Repeat {
    /// When a held key next counts.
    again: f32,
}

impl Repeat {
    /// Which way to move now, from the arrows just pressed and those held.
    fn next(&mut self, now: f32, pressed: Option<Side>, held: Option<Side>) -> Option<Side> {
        if pressed.is_some() {
            self.again = now + HOLD;
            pressed
        } else if now >= self.again {
            self.again = now + REPEAT;
            held
        } else {
            None
        }
    }
}

/// What the player did in one frame, besides the arrows.
#[derive(Clone, Copy, Default)]
struct Touch {
    /// The square under the pointer, and whether the pointer has moved.
    under: Option<Place>,
    moved: bool,
    click: bool,
    /// With two fingers.
    tap: bool,
    confirm: bool,
    swap: bool,
}

impl Touch {
    /// Adds this to `waiting`, which a frame without a step has not used yet.
    fn add_to(self, waiting: Input, go: Option<Side>) -> Input {
        // A click acts on the square under the pointer, wherever the cursor has
        // gone since, and beside the board it does nothing.
        let touch = (self.click || self.tap) && self.under.is_some();
        let press = self.confirm || self.click && touch;
        let lift = self.swap || self.tap && touch;
        Input {
            point: self.under.filter(|_| self.moved || touch).or(waiting.point),
            go: go.or(waiting.go),
            press: waiting.press || press,
            lift: waiting.lift || lift,
        }
    }
}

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
            pieces::tile(middle(sim.cursor), SIZE * 0.86, *tile, GHOST);
        }
        for (place, cell) in sim.board.cells() {
            if let Cell::Tile(tile) = cell {
                let plate = if tile.fixed { SCREWED } else { pieces::PLATE };
                pieces::tile(middle(place), SIZE, tile, plate);
            }
        }
        // The cable from the socket: a light stripe along what is joined, and
        // sparks along what has power.
        let legs = sim.board.cable().legs;
        let cable = |i: usize, leg: &Leg| {
            let (at, run) = (middle(leg.place), (leg.from, leg.to));
            pieces::run(at, SIZE, run, 1.0, JOINED);
            let power = sim.power - i as f32;
            if sim.live() && power > 0.0 {
                pieces::run(at, SIZE, run, power.min(1.0), palette::GOLD);
            }
        };
        for (i, leg) in legs.iter().enumerate() {
            cable(i, leg);
        }
        // The upper cable of a crossing goes on again, over the lower one.
        for (i, leg) in legs.iter().enumerate() {
            if let Cell::Tile(tile) = sim.board.get(leg.place)
                && tile.runs().count() == 2
                && matches!(leg.from, Some(LEFT | RIGHT))
            {
                pieces::outline(middle(leg.place), SIZE, (leg.from, leg.to), 0.55);
                cable(i, leg);
            }
        }
        if sim.live() {
            for (i, leg) in legs.iter().enumerate().take(sim.power as usize + 1) {
                let head = (sim.power - i as f32).min(1.0);
                let along = (self.clock * 1.6).fract();
                if along < head {
                    let spark =
                        pieces::along_run(middle(leg.place), SIZE, (leg.from, leg.to), along);
                    draw::poly(spark.x, spark.y, 8, 6.0, 0.0, WHITE);
                }
                if head < 1.0 {
                    let tip = pieces::along_run(middle(leg.place), SIZE, (leg.from, leg.to), head);
                    let size = 16.0 + (self.clock * 30.0).sin() * 3.0;
                    pieces::spark(tip, size + 5.0, palette::INK);
                    pieces::spark(tip, size, palette::PAPER);
                }
            }
        }
    }

    fn draw_ends(&self) {
        let sim = &self.sim;
        for leg in sim.board.ends() {
            let at = middle(leg.place);
            if leg.from.is_none() {
                pieces::socket(at, sim.live());
            } else {
                // The plug at the back of the PC.
                pieces::outline(at, SIZE, (leg.from, None), 1.0);
                let colour = if sim.lit() {
                    palette::GOLD
                } else {
                    pieces::OFF
                };
                pieces::run(at, SIZE, (leg.from, None), 1.0, colour);
                pieces::pc(at, sim.lit());
            }
        }
        for (place, cell) in sim.board.cells() {
            let foot = middle(place) + vec2(0.0, SIZE / 2.0 - 6.0);
            match cell {
                Cell::Block(0) => {}
                Cell::Block(look) if look % 3 == 1 => {
                    self.props.draw(Prop::Plant, foot.x, foot.y + 4.0)
                }
                Cell::Block(look) if look % 3 == 2 => {
                    self.props.draw(Prop::Books, foot.x, foot.y - 10.0)
                }
                Cell::Block(_) => self.props.draw(Prop::Mug, foot.x, foot.y - 10.0),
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
            pieces::fish(at, size);
        }
        // More time is no use once the power is on.
        if let Some(place) = sim.board.alarm.filter(|_| !sim.live()) {
            let (at, size) = spot(place);
            pieces::alarm(at, size);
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

    fn draw_status(&self, kit: &Kit) {
        let sim = &self.sim;
        let dial = vec2(LEFT_X, 440.0);
        let side = |x: f32, y: f32, tall: f32| {
            let area = Rect::new(x - 102.0, y, 204.0, tall);
            draw::panel(area, 20.0, palette::INK);
        };
        let waiting = |i: usize| vec2(RIGHT_X + (i as f32 - 2.0) * 64.0, 244.0);
        {
            side(LEFT_X, 24.0, 118.0);
            side(LEFT_X, 154.0, 104.0);
            side(LEFT_X, 612.0, 90.0);
            side(RIGHT_X, 24.0, 264.0);
            for i in 0..FUSES {
                let x = LEFT_X + (i as f32 - 1.0) * 58.0;
                pieces::fuse(vec2(x, 230.0), i < sim.fuses);
            }
            for (i, tile) in sim.queue.iter().enumerate().take(QUEUE) {
                match i {
                    0 => pieces::tile(vec2(RIGHT_X, 120.0), SIZE, *tile, pieces::PLATE),
                    _ => pieces::tile(waiting(i), 56.0, *tile, pieces::PLATE),
                }
            }
        }
        kit.clock
            .draw(dial, sim.time_left(), sim.hurry(), self.swing);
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
        kit.screen.opaque(|| self.draw_desk());
        self.draw_tiles();
        self.draw_ends();
        self.draw_prizes();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_arrow_waits_and_then_repeats() {
        let mut repeat = Repeat::default();
        let mut moves = Vec::new();
        assert_eq!(repeat.next(1.0, Some(UP), Some(UP)), Some(UP));
        for frame in 1..=60_u8 {
            let time = f32::from(frame) / 60.0;
            if repeat.next(1.0 + time, None, Some(UP)).is_some() {
                moves.push(time);
            }
        }
        assert!((HOLD..HOLD + 0.03).contains(&moves[0]), "{moves:?}");
        assert!((7..=8).contains(&moves.len()), "{moves:?}");
        // Another press counts at once, and letting go stops.
        assert_eq!(repeat.next(2.01, Some(LEFT), Some(LEFT)), Some(LEFT));
        assert_eq!(repeat.next(3.0, None, None), None);
    }

    #[test]
    fn a_click_or_tap_beside_the_board_does_nothing() {
        for (click, tap) in [(true, false), (false, true)] {
            let touch = Touch {
                moved: true,
                click,
                tap,
                ..Touch::default()
            };
            let input = touch.add_to(Input::default(), None);
            assert!(!input.press && !input.lift && input.point.is_none());
            let on_board = Touch {
                under: Some((2, 3)),
                moved: false,
                ..touch
            };
            let input = on_board.add_to(Input::default(), None);
            assert_eq!((input.press, input.lift), (click, tap));
            assert_eq!(input.point, Some((2, 3)));
        }
    }

    #[test]
    fn a_resting_pointer_does_not_hold_the_cursor() {
        let mut touch = Touch {
            under: Some((2, 3)),
            confirm: true,
            ..Touch::default()
        };
        let input = touch.add_to(Input::default(), Some(UP));
        assert_eq!((input.point, input.go, input.press), (None, Some(UP), true));
        touch.moved = true;
        assert_eq!(touch.add_to(input, None).point, Some((2, 3)));
    }

    #[test]
    fn a_press_waits_for_the_next_step() {
        let press = Touch {
            under: Some((2, 3)),
            click: true,
            ..Touch::default()
        };
        let waiting = press.add_to(Input::default(), Some(LEFT));
        let input = Touch::default().add_to(waiting, None);
        assert!(input.press);
        assert_eq!((input.point, input.go), (Some((2, 3)), Some(LEFT)));
    }

    #[test]
    fn the_pointer_finds_every_square_and_nothing_beside_them() {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                assert_eq!(square_at(middle((row, column))), Some((row, column)));
            }
        }
        let far = CORNER + vec2(COLUMNS as f32, ROWS as f32) * SIZE;
        for beside in [CORNER - vec2(1.0, -5.0), CORNER - vec2(-5.0, 1.0), far] {
            assert_eq!(square_at(beside), None);
        }
    }
}
