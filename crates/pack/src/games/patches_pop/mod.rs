//! Patches Pop: Patches bats wool at the wool above, and three alike pop.

mod board;
mod levels;
mod sim;

use board::{LEFT, LINE_Y, PAW, R, RIGHT, ROW_HEIGHT, TOP};
use kit::draw::Wool;
use kit::input::{Action, held, pressed};
use kit::{
    Align, Badge, End, Game, GameInfo, HEIGHT, Kit, Points, Ruby, STEP, Sound, Start, WIDTH, draw,
    palette, props,
};
use levels::BOARDS;
use macroquad::prelude::*;
use sim::{Event, Input, Sim, Skill};

pub const INFO: GameInfo = GameInfo {
    id: "patches-pop",
    name: "Patches Pop",
    blurb: "Help Patches pop three balls of wool!",
    controls: &[
        "Pointer, or Left and Right: aim",
        "Click, Space or Up: fire",
        "Two-finger tap or Down: swap",
        "Clear 20 boards. Mind the clock!",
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
            how: "Score 400 with one shot",
        },
        Badge {
            id: "win",
            name: "Cosy catnap",
            how: "Clear all 20 boards",
        },
    ],
    start: |start| Box::new(PatchesPop::new(start)),
};

const WALL: Color = Color::from_hex(0xA58CC4);
const STRIPE: Color = Color::from_hex(0x9A80BB);
const BOX: Color = Color::from_hex(0x4B3D70);
const FAINT: Color = Color::from_hex(0x7A6AA3);

/// As wide as a ball is drawn: the picture has a little space around it.
const BALL: f32 = R * 2.0 + 2.0;
/// Where the next ball waits.
const NEXT: Vec2 = vec2(PAW.x + 130.0, 640.0);
const PATCHES_FEET: Vec2 = vec2(PAW.x - 112.0, 732.0);
/// Seconds for a new row or board to slide in.
const SLIDE: f32 = 0.25;
/// Seconds between the pops of one group.
const POP_GAP: f32 = 0.05;
const GRAVITY: f32 = 1900.0;
/// Seconds spent aiming when the game plays itself.
const DEMO_WAIT: f32 = 0.5;

const SMALL_CHEERS: &[&str] = &[
    "Not bad!",
    "Boop!",
    "Soft paws!",
    "Steady on!",
    "Tidy shot!",
    "Easy peasy!",
    "Little pop.",
    "Cute shot.",
    "Gentle tap.",
    "Warming up.",
    "Good start.",
    "One by one.",
    "Ooh, neat.",
    "Pat pat.",
    "Calm and steady.",
    "Keep going!",
    "Tiny pop!",
    "Nice and easy.",
    "That's a start.",
    "Little nibble.",
];

const NICE_CHEERS: &[&str] = &[
    "Nice, Patches!",
    "Good paw!",
    "Smooth!",
    "Clean pop!",
    "Bell-issimo!",
    "Ooh, cheeky!",
    "Right on!",
    "Snappy!",
    "Sweet aim!",
    "Pop goes wool!",
    "Cracking!",
    "Spot on!",
    "Nailed it!",
    "Too smooth!",
    "Lovely stuff!",
    "First try!",
    "Ding ding!",
    "Top-notch!",
    "Bosh!",
    "Proper job!",
    "Slick!",
    "Paw-some!",
    "Sharp eyes!",
    "Boom!",
    "Feline fine!",
    "Style points!",
];

const GREAT_CHEERS: &[&str] = &[
    "Purrfect, Patches!",
    "Super effective!",
    "Critical hit!",
    "Combo time!",
    "Cat-tastic!",
    "Hat trick!",
    "Big brain!",
    "No scope!",
    "Meow-velous!",
    "Look at that!",
    "Claw-some!",
    "High score!",
    "Wombo combo!",
    "S-rank shot!",
    "On fire!",
    "Pure skill!",
    "Mega pop!",
    "Whisker-sharp!",
    "Top bin!",
    "Brilliant!",
    "Pro gamer!",
    "1-UP!",
    "Level up!",
    "Chef's kiss!",
    "Gold bell luck!",
    "Clutch shot!",
    "Strike!",
    "Bullseye!",
];

const HUGE_CHEERS: &[&str] = &[
    "Go Patches!",
    "KO!",
    "MVP!",
    "Ultra combo!",
    "Wool-d class!",
    "Monster pop!",
    "New PB!",
    "Grand slam!",
    "Show-off!",
    "Paws of fury!",
    "Maximum purr!",
    "Boss move!",
    "Touchdown!",
    "Certified pro!",
    "What a chain!",
    "Huge drop!",
    "Massive pop!",
    "Sensational!",
];

const EPIC_CHEERS: &[&str] = &[
    "Unstoppable!",
    "Legend!",
    "Mind blown!",
    "Godlike!",
    "Jaw dropped!",
    "Absolute unit!",
    "Built different!",
    "Giga-cat!",
    "Hall of fame!",
    "No way!",
    "Unreal!",
    "Are you seeing this?!",
    "Total wipeout!",
    "Purr-fect storm!",
    "Legendary chain!",
    "Patches the GOAT!",
    "Off the charts!",
    "World record?!",
];

const TRICK_BANK_CHEERS: &[&str] = &[
    "Triple bank!",
    "Pinball wizard!",
    "Ricochet!",
    "Trick shot!",
    "Angle master!",
    "Geometry!",
    "Off the walls!",
    "Billiard pro!",
    "What a bounce!",
    "3-wall bank!",
];

const BANK_CHEERS: &[&str] = &[
    "Double bank!",
    "Off the wall!",
    "Sneaky angle!",
    "Banked it!",
    "Clean ricochet!",
    "Calculated!",
    "Sharp angle!",
    "Snooker shot!",
];

const TIGHT_GAP_CHEERS: &[&str] = &[
    "Thread the needle!",
    "Tight squeeze!",
    "Right through!",
    "How'd that fit?!",
    "Needle eye!",
    "Squeezed in!",
    "Laser aim!",
    "Pixel perfect!",
    "Through the gap!",
    "Precision!",
];

const AVALANCHE_CHEERS: &[&str] = &[
    "Avalanche!",
    "Timber!",
    "Dropped the lot!",
    "Rain of wool!",
    "Anchor snapped!",
    "Gravity wins!",
    "Down they go!",
    "Chain reaction!",
    "Clean cut!",
    "Wool waterfall!",
];

const CLEAR_CHEERS: &[&str] = &[
    "Clever Patches!",
    "GG!",
    "Flawless!",
    "Clean sweep!",
    "Checkmate!",
    "Stage clear!",
    "Victory!",
    "Mission passed!",
    "Speedrun!",
    "Board wiped!",
    "Catnap earned!",
    "GG EZ!",
    "You win that!",
    "All clear!",
    "Trophy time!",
    "Purrfect clear!",
    "Next board!",
    "Champion!",
    "Sweet victory!",
    "100% cleared!",
];

/// A ball that has left the board: waiting to pop, or falling.
struct Loose {
    at: Vec2,
    speed: Vec2,
    colour: usize,
    /// For a ball that pops: seconds until then, and its place in the group.
    pops: Option<(f32, usize)>,
}

struct PatchesPop {
    sim: Sim,
    input: Input,
    /// The aim follows the pointer only when it moves, so keys work as well.
    pointer: Option<Vec2>,
    wool: Wool,
    /// Placeholder sprite until Patches' own sheet is drawn.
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
            wool: Wool::load(),
            patches: draw::picture(include_bytes!("../../../../../assets/pictures/dusty.png")),
            ruby: Ruby::load(),
            trophy: draw::picture(include_bytes!("../../../../../assets/pictures/you-win.png")),
            loose: Vec::new(),
            points: Points::default(),
            best_shot: 0,
            clock: 0.0,
            swing: 0.0,
            fired: 10.0,
            settled: 10.0,
            nudge: Vec2::ZERO,
            slide: 0.0,
            plan: None,
        }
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
                self.points.add_score(at, points);
                self.best_shot = self.best_shot.max(points);
                match points {
                    0 => {}
                    1..60 => self.ruby.cheer_from(SMALL_CHEERS),
                    60..150 => self.ruby.cheer_from(NICE_CHEERS),
                    150..300 => self.ruby.cheer_from(GREAT_CHEERS),
                    300..600 => self.ruby.cheer_from(HUGE_CHEERS),
                    _ => self.ruby.cheer_from(EPIC_CHEERS),
                }
            }
            Event::Skill(skill) => self.ruby.cheer_from(match skill {
                Skill::TrickBank => TRICK_BANK_CHEERS,
                Skill::Bank => BANK_CHEERS,
                Skill::TightGap => TIGHT_GAP_CHEERS,
                Skill::Avalanche => AVALANCHE_CHEERS,
            }),
            Event::Tick => kit.sounds.play(Sound::Tick),
            Event::Row => {
                kit.screen.shake(6.0);
                self.slide = ROW_HEIGHT;
                kit.sounds.play(Sound::Rustle);
            }
            Event::Clear => {
                self.ruby.cheer_from(CLEAR_CHEERS);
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

    fn draw_patches(&self) {
        // She reaches out to bat the ball, then sits back. Patches is smaller than Dusty.
        let frame = if self.fired < 0.22 { 7 } else { 4 };
        let breath = 1.0 + (self.clock * 2.5).sin() * 0.008;
        let pose = draw::Pose {
            squash: breath,
            ..Default::default()
        };
        draw::standing_frame(&self.patches, frame, 9, PATCHES_FEET, 176.0, pose);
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
            draw::panel(Rect::new(34.0, 164.0, 228.0, 70.0), 20.0, palette::INK);
            props::cat_clock(dial, sim.time_left(), sim.hurry(), self.swing);
        });
        let best = kit.best(sim.score);
        write(&sim.score.to_string(), middle, 82.0, 52.0, palette::PAPER);
        write(&format!("Best {best}"), middle, 122.0, 28.0, palette::GOLD);
        let number = (sim.number + 1).min(BOARDS);
        let text = format!("Board {number} of {BOARDS}");
        write(&text, middle, 210.0, 32.0, palette::PAPER);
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
            aim: (moved && turn == 0.0).then(|| sim::angle_to(pointer)),
            fire: pressed(Action::Main),
            swap: pressed(Action::Swap),
        };
    }

    fn step(&mut self, kit: &mut Kit) {
        self.clock += STEP;
        self.swing += STEP * if self.sim.hurry() { 9.0 } else { 4.0 };
        self.fired += STEP;
        self.settled += STEP;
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
        self.ruby.draw(&kit.screen, (RIGHT + 20.0 + WIDTH) / 2.0);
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
            "shot" => self.best_shot >= 400,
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
