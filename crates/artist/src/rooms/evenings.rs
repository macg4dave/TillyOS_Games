//! The window that Patches sits in, from sunset to deep in the night. The wool
//! hangs in front of the glass, so the sky stays dark and plain.

use super::brush::*;
use super::views::{again, cloud, ground, house, tree};

/// The whole screen, and what shows past its edges when it shakes.
pub const EDGE: f32 = 40.0;
pub const SIZE: (f32, f32) = (1280.0 + EDGE * 2.0, 720.0 + EDGE * 2.0);
/// The glass. The game knows where it is too: see `patches_pop/board.rs`.
const LEFT: f32 = 315.0;
const RIGHT: f32 = 965.0;
const TOP: f32 = 20.0;
const SEAT: f32 = 672.0;
const LOW: f32 = 760.0;
/// How far down the land begins. It is drawn 300 tall, like the other views.
const LAND: f32 = 390.0;

struct Evening {
    wall: &'static str,
    paper: &'static str,
    wood: &'static str,
    cloth: &'static str,
    cushion: &'static str,
    /// From the top of the glass to the land.
    sky: [&'static str; 3],
    /// Drawn from the top left of the glass.
    above: String,
    land: String,
    /// How brightly the lamp shines, as it gets darker outside.
    lamp: f32,
}

pub fn sunset() -> String {
    let above = glow("sun", 470.0, 545.0, 330.0, "#FFB070", 0.75)
        + &oval(470.0, 548.0, 40.0, 40.0, "#FFD79A")
        + &faint(
            0.5,
            &(cloud(60.0, 330.0, 1.5, "#A25A86")
                + &cloud(420.0, 400.0, 1.1, "#C46C80")
                + &cloud(250.0, 170.0, 1.2, "#6C4788")),
        );
    let land = ground(196.0, 14.0, 0.6, "#7C4A78")
        + &ground(224.0, 11.0, 2.5, "#643C6C")
        + &house(286.0, 220.0, 48.0, 28.0, "#59365F", "#432A50", "#FFD58A")
        + &house(90.0, 226.0, 56.0, 30.0, "#523259", "#3E274B", "#FFD58A")
        + &tree(250.0, 246.0, 0.9, "#54365F")
        + &tree(372.0, 244.0, 1.1, "#54365F")
        + &ground(256.0, 8.0, 4.4, "#4A2F58");
    paint(&Evening {
        wall: "#C9899B",
        paper: "#BA7990",
        wood: "#A8683F",
        cloth: "#D98A5C",
        cushion: "#8C5AA8",
        sky: ["#33265C", "#5E3A76", "#B5627A"],
        above,
        land,
        lamp: 0.35,
    })
}

pub fn dusk() -> String {
    let above = stars(40, 300.0)
        + &faint(
            0.45,
            &(cloud(380.0, 330.0, 1.5, "#5A5C98") + &cloud(90.0, 420.0, 1.2, "#75639C")),
        )
        + &path("M112 92a34 34 0 1 0 36 46a28 28 0 1 1 -36 -46Z", "#FFF3D0");
    let land = ground(200.0, 15.0, 1.4, "#4C4A80")
        + &tree(40.0, 240.0, 1.4, "#3A3C6C")
        + &tree(96.0, 246.0, 1.0, "#3A3C6C")
        + &tree(330.0, 240.0, 1.5, "#3A3C6C")
        + &house(190.0, 222.0, 62.0, 34.0, "#38365F", "#2A294E", "#FFD58A")
        + &ground(252.0, 9.0, 3.4, "#33335E");
    paint(&Evening {
        wall: "#7FA3A8",
        paper: "#70949B",
        wood: "#9A6545",
        cloth: "#C96F80",
        cushion: "#3F8C8A",
        sky: ["#232A5A", "#36427A", "#76639C"],
        above,
        land,
        lamp: 0.5,
    })
}

pub fn moonlight() -> String {
    let moon = glow("moon", 520.0, 130.0, 210.0, "#C9D6FF", 0.5)
        + &oval(520.0, 130.0, 52.0, 52.0, "#E9E6F2")
        + &[
            (502.0, 116.0, 11.0),
            (538.0, 146.0, 8.0),
            (532.0, 106.0, 6.0),
        ]
        .map(|(x, y, size)| oval(x, y, size, size, "#CFCBE0"))
        .concat();
    let above = stars(70, 470.0)
        + &moon
        + &faint(
            0.4,
            &(cloud(60.0, 300.0, 1.6, "#4A4A8C") + &cloud(400.0, 380.0, 1.3, "#4A4A8C")),
        );
    let lit = "#FFD58A";
    let land = ground(206.0, 10.0, 0.4, "#3C3A78")
        + &house(12.0, 218.0, 62.0, 34.0, "#322F66", "#262350", lit)
        + &house(92.0, 196.0, 56.0, 40.0, "#38346E", "#262350", lit)
        + &house(162.0, 232.0, 74.0, 30.0, "#2E2A5E", "#221E48", lit)
        + &house(252.0, 206.0, 58.0, 42.0, "#36326B", "#262350", lit)
        + &house(328.0, 226.0, 72.0, 32.0, "#302C62", "#221E48", lit)
        + &ground(272.0, 5.0, 2.0, "#26224E");
    paint(&Evening {
        wall: "#8C7FBE",
        paper: "#7D70B0",
        wood: "#865640",
        cloth: "#4F6FB0",
        cushion: "#B8587E",
        sky: ["#171C46", "#262C64", "#4A4688"],
        above,
        land,
        lamp: 0.62,
    })
}

pub fn snowfall() -> String {
    let ribbon = |name: &str, line: &str, colour: &str| {
        format!(
            r##"<linearGradient id="{name}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{colour}" stop-opacity="0"/><stop offset="0.7" stop-color="{colour}" stop-opacity="0.4"/><stop offset="1" stop-color="{colour}" stop-opacity="0"/></linearGradient><path d="{line}" fill="url(#{name})" filter="url(#blur)"/>"##
        )
    };
    let above = stars(60, 460.0)
        + &ribbon(
            "green",
            "M-20 160Q120 60 270 170T670 110V330Q520 400 330 330T-20 380Z",
            "#4FC7A8",
        )
        + &ribbon(
            "violet",
            "M-20 260Q180 190 340 280T670 230V420Q480 480 320 420T-20 470Z",
            "#8A6AD8",
        );
    let pine = |x: f32, y: f32, size: f32| {
        (0..3_u8)
            .map(|i| {
                let (up, wide) = (
                    f32::from(i) * 19.0 * size,
                    (24.0 - f32::from(i) * 5.0) * size,
                );
                let (low, tip) = (y - up, y - up - 34.0 * size);
                path(
                    &format!("M{} {low}L{x} {tip}L{} {low}Z", x - wide, x + wide),
                    "#2B4A6A",
                ) + &path(
                    &format!(
                        "M{} {}L{x} {tip}L{} {}Z",
                        x - wide * 0.55,
                        low - 15.0 * size,
                        x + wide * 0.55,
                        low - 15.0 * size
                    ),
                    "#A9BEDC",
                )
            })
            .collect::<String>()
    };
    let land = ground(196.0, 16.0, 0.9, "#4E6498")
        + &pine(40.0, 250.0, 1.3)
        + &pine(92.0, 256.0, 0.9)
        + &pine(384.0, 252.0, 1.2)
        + &house(200.0, 226.0, 70.0, 34.0, "#3A3868", "#A9BEDC", "#FFD58A")
        + &ground(252.0, 9.0, 3.0, "#8197C4");
    paint(&Evening {
        wall: "#6C7FAE",
        paper: "#5F72A2",
        wood: "#7A4F3E",
        cloth: "#B04F62",
        cushion: "#C98A4A",
        sky: ["#101A3C", "#1C2C5A", "#3A5284"],
        above,
        land,
        lamp: 0.75,
    })
}

/// Stars down to `low`, scattered but always the same.
fn stars(count: u32, low: f32) -> String {
    (1..=count)
        .map(|i| {
            // A different number from 0 to 1 for each `salt`.
            let share = |salt: u32| {
                let mixed = (i * 977 + salt).wrapping_mul(0x9E37_79B1);
                let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x85EB_CA77);
                f32::from(((mixed ^ (mixed >> 13)) >> 16) as u16) / 65536.0
            };
            let size = 0.9 + share(1) * 1.3;
            let star = oval(share(2) * 650.0, share(3) * low, size, size, "#FFF6E0");
            faint(0.35 + share(4) * 0.5, &star)
        })
        .collect()
}

/// A ball of wool that is not for playing with.
fn wool(x: f32, y: f32, size: f32, colour: &str) -> String {
    let strand = |line: String| stroke(&line, size * 0.09, &dark(colour, 0.22));
    let (left, right, up, down) = (x - size, x + size, y - size, y + size);
    let strands: String = [0.25_f32, 0.6, 0.95]
        .map(|at| {
            let (a, b) = (left + size * at, up + size * at);
            strand(format!(
                "M{a} {}Q{x} {b} {} {}",
                y + size * (0.72 - at * 0.35),
                right - size * at * 0.4,
                y - size * (0.55 - at * 0.5)
            ))
        })
        .concat();
    ball(x, y, size, size, colour)
        + &format!(
            r#"<clipPath id="w{x}-{y}"><circle cx="{x}" cy="{y}" r="{size}"/></clipPath><g clip-path="url(#w{x}-{y})">{strands}{}</g>"#,
            strand(format!("M{left} {y}Q{x} {down} {right} {}", y + size * 0.2)),
        )
}

const WOOLS: [&str; 5] = ["#C96A92", "#D9A650", "#5FA39A", "#8C6BB0", "#D58260"];

fn shelves(wood: &str) -> String {
    let shelf = |y: f32| {
        solid(1050.0, y, 214.0, 14.0, 4.0, wood)
            + &rect(1072.0, y + 14.0, 10.0, 22.0, 3.0, &dark(wood, 0.25))
            + &rect(1232.0, y + 14.0, 10.0, 22.0, 3.0, &dark(wood, 0.25))
    };
    let top = wool(1080.0, 114.0, 24.0, WOOLS[0])
        + &wool(1130.0, 116.0, 22.0, WOOLS[2])
        + &wool(1106.0, 76.0, 21.0, WOOLS[1])
        + &pot(1212.0, 138.0, 24.0, 38.0, "#D58260")
        + &[
            (-34.0, -44.0),
            (-14.0, -62.0),
            (12.0, -60.0),
            (34.0, -40.0),
            (0.0, -46.0),
        ]
        .map(|(x, y)| leaf((1212.0, 96.0), (1212.0 + x, 96.0 + y), 7.0, "#5F9470"))
        .concat();
    let low = books(
        1062.0,
        1176.0,
        268.0,
        70.0,
        2,
        &["#8C6BB0", "#C96A92", "#5FA39A", "#D9A650"],
    ) + &wool(1222.0, 243.0, 25.0, WOOLS[3]);
    standing(&(top + &shelf(138.0) + &low + &shelf(268.0)))
}

/// A basket of wool on the floor.
fn basket(x: f32, wide: f32) -> String {
    let (top, low, half) = (652.0, 748.0, wide / 2.0);
    let heap: String = (0..5_u8)
        .map(|i| {
            let at = f32::from(i);
            let up = [4.0, 24.0, 14.0, 28.0, 2.0][usize::from(i)];
            wool(
                x - half * 0.72 + at * half * 0.36,
                top - up,
                27.0,
                WOOLS[usize::from(i)],
            )
        })
        .collect();
    let body = format!(
        "M{} {top}H{}L{} {low}H{}Z",
        x - half,
        x + half,
        x + half * 0.82,
        x - half * 0.82
    );
    let weave: String = (0..4_u8)
        .map(|row| {
            let y = top + 22.0 + f32::from(row) * 21.0;
            stroke(
                &format!("M{} {y}H{}", x - half * 0.92, x + half * 0.92),
                4.0,
                "#9A6B42",
            )
        })
        .collect();
    standing(
        &(heap
            + &lit(&body, "#C08A55")
            + &weave
            + &solid(x - half - 8.0, top - 8.0, wide + 16.0, 20.0, 9.0, "#CD9A62")),
    )
}

fn paint(evening: &Evening) -> String {
    let Evening {
        wall,
        paper,
        wood,
        cloth,
        cushion,
        sky: [high, middle, low],
        above,
        land,
        lamp,
    } = evening;
    let (wide, tall) = SIZE;
    let glass = RIGHT - LEFT;
    let walls = rect(-EDGE, -EDGE, wide, tall, 0.0, "url(#wall)")
        + &rect(-EDGE, -EDGE, wide, tall, 0.0, "url(#paper)");
    // Boards along the foot of the wall.
    let panel = dark(wall, 0.22);
    let boards: String = [-30.0, 62.0, 154.0, 1034.0, 1126.0, 1218.0]
        .map(|x| {
            solid(x, 612.0, 80.0, 110.0, 4.0, &panel)
                + &rect(x + 8.0, 620.0, 64.0, 94.0, 2.0, &dark(&panel, 0.14))
        })
        .concat();
    let foot = rect(-EDGE, 588.0, wide, 172.0, 0.0, &panel)
        + &boards
        + &solid(-EDGE, 580.0, wide, 13.0, 3.0, &light(&panel, 0.25))
        + &rect(-EDGE, 593.0, wide, 12.0, 0.0, "url(#fall)");
    let outside = format!(
        r##"<clipPath id="glass"><rect x="{LEFT}" y="{TOP}" width="{glass}" height="{}"/></clipPath><g clip-path="url(#glass)"><rect x="{LEFT}" y="{TOP}" width="{glass}" height="{}" fill="url(#sky)"/><g transform="translate({LEFT} {TOP})">{above}</g><g transform="translate({LEFT} {LAND})">{}</g>{}</g>"##,
        LOW - TOP,
        LOW - TOP,
        again(land),
        // The frame shades the glass beside it.
        rect(LEFT, TOP, glass, 60.0, 0.0, "url(#fall)")
            + &rect(LEFT, TOP, 26.0, LOW, 0.0, "url(#inward)")
            + &format!(
                r#"<g transform="translate({} 0) scale(-1 1)">{}</g>"#,
                RIGHT * 2.0,
                rect(RIGHT, TOP, 26.0, LOW, 0.0, "url(#inward)")
            ),
    );
    let post = |x: f32| {
        solid(x, -EDGE, 24.0, tall, 2.0, wood)
            + &rect(x + 7.0, -EDGE, 3.0, tall, 0.0, &dark(wood, 0.2))
            + &rect(x + 14.0, -EDGE, 2.0, tall, 0.0, &light(wood, 0.2))
    };
    let frame = post(LEFT - 24.0)
        + &post(RIGHT)
        + &solid(LEFT - 24.0, -EDGE, glass + 48.0, EDGE + TOP, 2.0, wood)
        + &rect(LEFT, TOP - 7.0, glass, 7.0, 0.0, &dark(wood, 0.35));
    let seat = format!(
        "M{} {}Q{} {SEAT} {} {SEAT}H{}Q{} {SEAT} {} {}V{LOW}H{}Z",
        LEFT,
        SEAT + 26.0,
        LEFT + 2.0,
        LEFT + 34.0,
        RIGHT - 34.0,
        RIGHT - 2.0,
        RIGHT,
        SEAT + 26.0,
        LEFT
    );
    let buttons: String = (0..6_u8)
        .map(|i| {
            let x = LEFT + 60.0 + f32::from(i) * 106.0;
            ball(x, SEAT + 22.0, 7.0, 4.5, &dark(cushion, 0.2))
        })
        .collect();
    let seat = path(&seat, cushion)
        + &rect(LEFT, SEAT + 44.0, glass, 60.0, 0.0, &dark(cushion, 0.24))
        + &stroke(
            &format!("M{LEFT} {}H{RIGHT}", SEAT + 44.0),
            5.0,
            &light(cushion, 0.3),
        )
        + &stroke(
            &format!("M{} {}H{}", LEFT + 34.0, SEAT + 2.0, RIGHT - 34.0),
            3.0,
            &light(cushion, 0.3),
        )
        + &buttons;
    let curtains = curtain(236.0, 0.0, 58.0, 640.0, cloth)
        + &curtain(986.0, 0.0, 58.0, 640.0, cloth)
        + &solid(228.0, 396.0, 70.0, 15.0, 6.0, "#E8C08A")
        + &solid(982.0, 396.0, 70.0, 15.0, 6.0, "#E8C08A")
        + &solid(214.0, -8.0, 852.0, 13.0, 6.0, "#E8C08A");
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{tall}">{DEFS}<defs>
<linearGradient id="wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="0.5" stop-color="{wall}"/><stop offset="1" stop-color="{}"/></linearGradient>
<pattern id="paper" width="48" height="64" patternUnits="userSpaceOnUse"><rect width="22" height="64" fill="{paper}" opacity="0.6"/><path d="M35 24l5 8l-5 8l-5 -8Z" fill="{}" opacity="0.6"/></pattern>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{high}"/><stop offset="0.45" stop-color="{middle}"/><stop offset="0.78" stop-color="{low}"/></linearGradient>
<linearGradient id="inward" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#2A1638" stop-opacity="0.45"/><stop offset="1" stop-color="#2A1638" stop-opacity="0"/></linearGradient>
</defs><g transform="translate({EDGE} {EDGE})">{walls}{}{foot}{}{}{}{}{outside}{seat}{}</g></svg>"##,
        dark(wall, 0.38),
        dark(wall, 0.08),
        light(wall, 0.35),
        glow("lamp", 1150.0, 180.0, 420.0, "#FFDDA8", *lamp),
        shelves(wood),
        basket(148.0, 190.0),
        basket(1136.0, 200.0),
        standing(&curtains),
        frame,
    )
}
