//! What Dusty meets on the way: wool, treats, lemons and things to jump over.

use super::level::{Kind, Thing};
use kit::cast::Prop;
use kit::draw::{self, Bend, Spinner};
use kit::palette;
use kit::props::{self, Props};
use macroquad::prelude::*;
use std::f32::consts::PI;

pub const LEMON: Color = Color::from_hex(0xFFE96B);
/// Seconds for a ball of wool to turn once.
const WOOL_TURN: f32 = 1.4;

/// The pictures they need.
pub struct Pictures {
    wool: Spinner,
    props: Props,
    fish: Texture2D,
}

impl Pictures {
    pub fn load() -> Pictures {
        Pictures {
            wool: Spinner::wool(),
            props: Props::load(),
            fish: draw::picture(include_bytes!(
                "../../../../../assets/pictures/big-fish.png"
            )),
        }
    }
    fn standing(&self, prop: Prop, x: f32, y: f32) {
        draw::shadow(vec2(x + 4.0, y + 3.0), 104.0, 0.0);
        self.props.draw(prop, x, y);
    }

    /// A ball of wool around `middle`.
    pub fn wool(&self, turn: f32, middle: Vec2, wide: f32, colour: Color) {
        self.wool.draw(turn, middle, wide, colour);
    }
}

/// Draws one standing at `x`, outlined like the mascots. `clock` is seconds of
/// play, so that everything holds still while the game is paused.
pub fn draw(thing: &Thing, x: f32, pictures: &Pictures, clock: f32) {
    let y = thing.y;
    let bob = (clock * 4.0).sin() * 5.0;
    match thing.kind {
        Kind::Wool => {
            // Each ball starts its turn at a different point.
            let turn = clock / WOOL_TURN + (thing.look % 97) as f32 / 97.0;
            let colour = palette::yarn(thing.look as usize);
            pictures.wool(turn, vec2(x, y - 17.0), 50.0, colour);
        }
        Kind::Catnip => {
            let middle = y - 23.0 + bob;
            let shine = 0.6 + (clock * 5.0).sin() * 0.15;
            draw::glow(x, middle, 78.0, palette::GOLD.with_alpha(shine));
            draw::disc(x, middle, 32.0, palette::INK);
            draw::disc(x, middle, 28.0, palette::GOLD);
            for turn in [-0.9_f32, 0.0, 0.9] {
                let tip = vec2(x + turn.sin() * 22.0, middle + 8.0 - turn.cos() * 24.0);
                props::leaf(vec2(x, middle + 14.0), tip, 8.0);
            }
        }
        Kind::Lemon => {
            let middle = y - 23.0 + bob;
            draw_lemon(x, middle);
        }
        Kind::Fish => {
            draw::standing(&pictures.fish, vec2(x, y + bob), 480.0, Bend::default());
        }
        Kind::Plant => pictures.standing(Prop::Plant, x, y),
        Kind::Mug => pictures.standing(Prop::Mug, x, y),
        Kind::Books => pictures.standing(Prop::Books, x, y),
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
            draw::shape(&[middle + way * size, base + side, base - side], colour);
        }
        draw::disc(x, y, size * 0.72, colour);
    }
    for (grow, colour) in [(3.0, palette::INK), (0.0, LEMON)] {
        for side in [-1.0, 1.0] {
            draw::disc(x + side * 19.0, y - side * 5.0, 4.0 + grow, colour);
        }
        draw::oval(x, y, 18.0 + grow, 13.0 + grow, -15.0, colour);
    }
    for side in [-1.0, 1.0] {
        draw::disc(x + side * 6.0, y - 3.0, 2.2, palette::INK);
        // Mouth corners turned down.
        draw::line(x, y + 4.0, x + side * 5.0, y + 7.0, 2.5, palette::INK);
    }
}
