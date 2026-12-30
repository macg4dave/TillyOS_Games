//! What hangs from the ceiling, nearer than the wall. The game swings each from
//! the middle of its top edge.

use super::brush::*;

pub const SIZE: (f32, f32) = (220.0, 260.0);

fn picture(drawing: &str) -> String {
    let (wide, tall) = SIZE;
    // Its cord starts out of sight, but may not touch the edge.
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{tall}"><defs><linearGradient id="sheen" x1="0" y1="0" x2="0.45" y2="1"><stop offset="0" stop-color="#FFF" stop-opacity="0.35"/><stop offset="0.45" stop-color="#FFF" stop-opacity="0"/><stop offset="0.55" stop-color="#2A1638" stop-opacity="0"/><stop offset="1" stop-color="#2A1638" stop-opacity="0.32"/></linearGradient></defs>{drawing}</svg>"##
    )
}

fn cord(down: f32, colour: &str) -> String {
    rect(108.0, 2.0, 4.0, down, 0.0, colour)
}

/// A round paper lantern.
pub fn lantern() -> String {
    let ribs: String = [-30.0, -15.0, 0.0, 15.0, 30.0]
        .map(|dy: f32| {
            let half = (44.0_f32 * 44.0 - dy * dy).sqrt();
            let y = 150.0 + dy;
            stroke(
                &format!("M{} {y}Q110 {} {} {y}", 110.0 - half, y + 9.0, 110.0 + half),
                2.0,
                "#E8B070",
            )
        })
        .concat();
    picture(
        &(glow("light", 110.0, 150.0, 104.0, "#FFDFA0", 0.6)
            + &cord(100.0, "#6B5391")
            + &oval(110.0, 150.0, 46.0, 46.0, "#FFE0A8")
            + &oval(100.0, 138.0, 28.0, 28.0, "#FFF0CC")
            + &ribs
            + &solid(94.0, 100.0, 32.0, 9.0, 4.0, "#B0607F")
            + &solid(94.0, 191.0, 32.0, 9.0, 4.0, "#B0607F")
            + &stroke("M110 200V222", 4.0, "#B0607F")),
    )
}

pub fn enamel() -> String {
    picture(
        &(glow("light", 110.0, 172.0, 84.0, "#FFF3C4", 0.7)
            + &cord(92.0, "#5F9C8C")
            + &solid(100.0, 90.0, 20.0, 22.0, 5.0, "#E0B25E")
            + &oval(110.0, 172.0, 17.0, 15.0, "#FFFBE6")
            + &lit("M98 108H122Q160 122 172 168H48Q60 122 98 108Z", "#E98F6F")
            + &rect(46.0, 162.0, 128.0, 8.0, 4.0, "#FBF3E4")),
    )
}

/// Paper stars and a moon on threads.
pub fn mobile() -> String {
    let star = |x: f32, y: f32, size: f32, colour: &str| {
        let line: String = (0..10_u8)
            .map(|i| {
                let reach = if i % 2 == 0 { size } else { size * 0.48 };
                let turn = (f32::from(i) * 36.0 - 90.0).to_radians();
                format!(
                    "{}{} {}",
                    if i == 0 { "M" } else { "L" },
                    x + turn.cos() * reach,
                    y + turn.sin() * reach
                )
            })
            .collect();
        lit(&format!("{line}Z"), colour)
    };
    let threads = stroke("M50 92V150M124 92V180M170 92V130", 2.0, "#A05F80");
    picture(
        &(cord(90.0, "#A05F80")
            + &solid(40.0, 88.0, 140.0, 8.0, 4.0, "#E8C08A")
            + &threads
            + &star(50.0, 164.0, 21.0, "#FFD98A")
            + &star(170.0, 146.0, 19.0, "#C9B0E4")
            + &lit(
                "M124 178A30 30 0 1 0 124 230A24 26 0 1 1 124 178Z",
                "#FFF0CC",
            )),
    )
}

pub fn work_light() -> String {
    picture(
        &(glow("light", 110.0, 158.0, 92.0, "#DDF0FF", 0.55)
            + &cord(100.0, "#34456A")
            + &solid(98.0, 96.0, 24.0, 28.0, 4.0, "#E0A03C")
            + &rect(38.0, 142.0, 144.0, 12.0, 6.0, "#F4FBFF")
            + &lit("M58 122H162L184 146H36Z", "#566C93")),
    )
}

pub fn basket() -> String {
    let trails: String = [
        (62.0, 214.0),
        (158.0, 220.0),
        (40.0, 176.0),
        (180.0, 178.0),
        (84.0, 232.0),
        (136.0, 236.0),
        (54.0, 122.0),
        (166.0, 120.0),
        (86.0, 104.0),
        (134.0, 104.0),
        (110.0, 96.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, to)| {
        leaf(
            (110.0, 146.0),
            to,
            11.0,
            if i % 2 == 0 { "#94BE78" } else { "#7FAE70" },
        )
    })
    .collect();
    picture(
        &(cord(46.0, "#F7F6E4")
            + &stroke("M110 46L72 146M110 46L148 146", 3.0, "#F7F6E4")
            + &trails
            + &lit("M66 142H154Q150 192 110 194Q70 192 66 142Z", "#D99C74")
            + &solid(60.0, 134.0, 100.0, 14.0, 6.0, "#E8B490")),
    )
}

pub fn bulb() -> String {
    picture(
        &(glow("light", 110.0, 148.0, 106.0, "#FFD88A", 0.75)
            + &cord(100.0, "#5E3B2A")
            + &solid(99.0, 96.0, 22.0, 26.0, 4.0, "#5E3B2A")
            + &path(
                "M100 120H120Q122 130 130 138A27 27 0 1 1 90 138Q98 130 100 120Z",
                "#FFE9A8",
            )
            + &path(
                "M100 124Q96 134 90 142A20 20 0 0 0 96 170Q88 146 108 128Z",
                "#FFF8E0",
            )
            + &stroke("M104 142L108 156L112 142L116 156", 2.5, "#F0A040")),
    )
}
