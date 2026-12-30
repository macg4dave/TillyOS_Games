//! Shows everything the mascots can do, put together live from their parts.
//!
//! `cargo run --release -p kit --example puppets`
//!
//! Left and right choose the mascot, F her face, and up and down how fast she
//! moves. Her eyes follow the pointer. For a picture instead, add the mascot, her
//! face, a moment in seconds
//! and a file: `puppets dusty worried 1.5 target/dusty.png`.

use kit::draw::{self, Bend};
use kit::puppet::face::{FACES, Face};
use kit::puppet::{ALL, Doll, Puppet};
use macroquad::prelude::*;

/// Beats in a second.
const RATE: f32 = 12.0;
const ACROSS: usize = 4;

fn show(puppet: &Puppet, doll: &Doll, face: Face, beat: f32, eyes_on: Option<Vec2>) {
    clear_background(Color::from_hex(0xA58CC4));
    let title = format!("{}: {}   (arrows, F)", puppet.name, face.name);
    draw_text(&title, 24.0, 40.0, 36.0, BLACK);
    let rows = puppet.actions.len().div_ceil(ACROSS);
    let cell = vec2(
        screen_width() / ACROSS as f32,
        (screen_height() - 60.0) / rows as f32,
    );
    let size = (cell.x.min(cell.y) / 256.0).min(1.5);
    for (at, action) in puppet.actions.iter().enumerate() {
        let place = vec2((at % ACROSS) as f32 + 0.5, (at / ACROSS) as f32 + 1.0);
        let feet = place * cell + vec2(0.0, 36.0);
        // One that ends waits a little, then plays again.
        let beat = if action.looping {
            beat
        } else {
            beat % (action.beats() + 6.0)
        };
        draw::shadow(feet, 150.0 * size, 0.0);
        let gaze = eyes_on.map_or(vec2(1.0, 0.0), |at| (at - feet) / 250.0 + vec2(0.0, 0.4));
        let face = face.looking((gaze.x, -gaze.y));
        doll.draw(&action.at(beat), &face, feet, size, Bend::default());
        draw_text(action.name, feet.x - 30.0, feet.y + 18.0, 22.0, BLACK);
    }
}

async fn run(args: Vec<String>) {
    let dolls = ALL.map(Doll::load);
    let named = |name: &String| ALL.iter().position(|puppet| puppet.name == name);
    let mut who = args.first().and_then(named).unwrap_or(0);
    let named = |name: &String| FACES.iter().position(|face| face.name == name);
    let mut face = args.get(1).and_then(named).unwrap_or(0);
    let moment = args.get(2).and_then(|seconds| seconds.parse::<f32>().ok());
    let (mut beat, mut speed) = (moment.unwrap_or(0.0) * RATE, 1.0_f32);
    // The first frames of a window may not be drawn whole.
    let mut frames = 0;
    loop {
        let file = args.get(3);
        let eyes_on = file.is_none().then(|| mouse_position().into());
        show(ALL[who], &dolls[who], FACES[face], beat, eyes_on);
        if let Some(file) = file {
            frames += 1;
            if frames > 5 {
                let mut picture = get_screen_data();
                for pixel in picture.get_image_data_mut() {
                    pixel[3] = 255;
                }
                picture.export_png(file);
                return;
            }
        } else {
            beat += get_frame_time() * RATE * speed;
            who += usize::from(is_key_pressed(KeyCode::Right));
            who += (ALL.len() - 1) * usize::from(is_key_pressed(KeyCode::Left));
            who %= ALL.len();
            face = (face + usize::from(is_key_pressed(KeyCode::F))) % FACES.len();
            speed *= 1.0 + 0.25 * f32::from(u8::from(is_key_pressed(KeyCode::Up)));
            speed *= 1.0 - 0.2 * f32::from(u8::from(is_key_pressed(KeyCode::Down)));
            if is_key_pressed(KeyCode::Escape) {
                return;
            }
        }
        next_frame().await;
    }
}

fn main() {
    let args = std::env::args().skip(1).collect();
    let conf = Conf {
        window_title: "Puppets".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    };
    macroquad::Window::from_config(conf, run(args));
}
