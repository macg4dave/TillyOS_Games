//! The workshop, full of computers. The game draws what is on the screens, and
//! the lights on the machines: see `workshop` in the Wool Chase's `scenery.rs`.

use super::brush::*;

const METAL: &str = "#566C93";
const DARK: &str = "#34456A";

pub fn wall() -> String {
    let shell = Shell {
        wall: "#8FA6C9",
        low: "#556C96",
        trim: "#DCE6F4",
        floor: "#6F7890",
        paper: (
            120.0,
            faint(
                0.6,
                &(rect(0.0, 0.0, 120.0, 3.0, 0.0, "#7088B0")
                    + &rect(0.0, 60.0, 120.0, 3.0, 0.0, "#7088B0")
                    + &rect(0.0, 0.0, 3.0, 60.0, 0.0, "#7088B0")
                    + &rect(60.0, 60.0, 3.0, 60.0, 0.0, "#7088B0")
                    + &rect(4.0, 4.0, 116.0, 2.5, 0.0, "#A9BDDC")
                    + &rect(0.0, 64.0, 58.0, 2.5, 0.0, "#A9BDDC")
                    + &rect(64.0, 64.0, 56.0, 2.5, 0.0, "#A9BDDC")),
            ),
        ),
    };
    let far = standing(&pegboard()) + &neon();
    let near = standing(&rack())
        + &standing(&desk())
        + &standing(&shelves())
        + &glow("screen-one", 505.0, 400.0, 190.0, "#9FD8FF", 0.24)
        + &glow("screen-two", 745.0, 400.0, 190.0, "#C7B0FF", 0.24);
    room(&shell, "", "", &far, &near)
}

fn rack() -> String {
    let mut drawing = solid(60.0, 110.0, 230.0, 516.0, 12.0, METAL);
    drawing += &rect(74.0, 126.0, 202.0, 470.0, 4.0, "#22304A");
    for shelf in 0..7_u8 {
        let y = 132.0 + f32::from(shelf) * 66.0;
        drawing += &solid(78.0, y, 194.0, 56.0, 5.0, DARK);
        for vent in 0..6_u8 {
            drawing += &rect(
                190.0 + f32::from(vent) * 12.0,
                y + 14.0,
                6.0,
                28.0,
                3.0,
                "#22304A",
            );
        }
        for light in 0..4_u8 {
            drawing += &oval(
                98.0 + f32::from(light) * 20.0,
                y + 28.0,
                7.5,
                7.5,
                "#22304A",
            );
        }
    }
    drawing
}

fn pegboard() -> String {
    let board = "#C9B79C";
    let holes: String = (0..90_u8)
        .map(|i| {
            let (column, row) = (f32::from(i % 18), f32::from(i / 18));
            oval(
                392.0 + column * 27.0,
                98.0 + row * 34.0,
                2.4,
                2.4,
                "#94806A",
            )
        })
        .collect();
    let steel = "#A8B8D0";
    let tools = [
        // A screwdriver, a spanner, a coil of cable, a hammer, a saw and pliers.
        solid(404.0, 104.0, 18.0, 52.0, 8.0, "#D9745C") + &solid(410.0, 156.0, 6.0, 60.0, 2.0, steel),
        lit("M452 96Q440 112 454 128L456 196Q452 214 464 216Q476 214 472 196L474 128Q488 112 476 96L474 114H454Z", steel),
        stroke("M560 118A40 40 0 1 1 559 118", 12.0, "#8E6CB8")
            + &stroke("M560 125A33 33 0 1 1 559 125", 2.5, "#B79BDA")
            + &stroke("M590 184Q606 200 600 220", 9.0, "#8E6CB8"),
        solid(668.0, 126.0, 13.0, 98.0, 5.0, "#D9A05C") + &lit("M640 102H700L712 112L700 128H640Z", steel),
        lit("M738 124L848 150V166L738 176Z", steel) + &solid(728.0, 116.0, 32.0, 66.0, 12.0, "#D9745C")
            + &rect(738.0, 132.0, 11.0, 34.0, 5.0, "#C9B79C"),
    ]
    .map(|tool| hung(&tool))
    .concat();
    solid(368.0, 76.0, 500.0, 172.0, 6.0, "#DCE6F4")
        + &rect(378.0, 86.0, 480.0, 152.0, 0.0, board)
        + &holes
        + &rect(378.0, 86.0, 480.0, 20.0, 0.0, "url(#fall)")
        + &tools
}

/// A paw in pink neon.
pub fn neon() -> String {
    let paw = "M1036 208Q1036 178 1060 178Q1084 178 1084 208Q1084 226 1060 222Q1036 226 1036 208Z";
    let toes = [
        (1022.0, 172.0),
        (1044.0, 150.0),
        (1076.0, 150.0),
        (1098.0, 172.0),
    ]
    .map(|(x, y)| {
        format!(
            "M{} {y}A9 12 0 1 1 {} {y}A9 12 0 1 1 {} {y}",
            x - 9.0,
            x + 9.0,
            x - 9.0
        )
    });
    let line = toes.concat() + paw;
    glow("neon", 1060.0, 184.0, 170.0, "#FF8AD0", 0.55)
        + &hung(&solid(986.0, 110.0, 148.0, 140.0, 16.0, "#46587F"))
        + &format!(
            r#"<g filter="url(#blur)">{}</g>"#,
            stroke(&line, 14.0, "#FF7AC8")
        )
        + &stroke(&line, 8.0, "#FF9ED8")
        + &stroke(&line, 3.0, "#FFF0FA")
}

fn desk() -> String {
    let mut drawing = String::new();
    // The screens are dark: the game lights them.
    for x in [390.0, 630.0] {
        drawing += &solid(x + 96.0, 470.0, 38.0, 44.0, 0.0, DARK);
        drawing += &solid(x + 58.0, 506.0, 114.0, 12.0, 5.0, DARK);
        drawing += &solid(x, 318.0, 230.0, 158.0, 12.0, METAL);
        drawing += &rect(x + 11.0, 329.0, 208.0, 130.0, 5.0, "#1F2A4C");
    }
    drawing += &solid(420.0, 500.0, 164.0, 18.0, 5.0, "#DCE6F4");
    for key in 0..12_u8 {
        drawing += &rect(
            427.0 + f32::from(key) * 12.6,
            504.0,
            9.0,
            7.0,
            2.0,
            "#8CA0C4",
        );
    }
    drawing += &solid(790.0, 474.0, 34.0, 44.0, 7.0, "#E2735A");
    drawing += &stroke("M824 486H836V504H824", 5.0, "#E2735A");
    drawing += &solid(356.0, 518.0, 530.0, 20.0, 4.0, "#C99A6C");
    drawing += &solid(372.0, 538.0, 26.0, 88.0, 0.0, METAL);
    drawing += &solid(716.0, 538.0, 150.0, 88.0, 4.0, METAL);
    drawing
        + &solid(724.0, 546.0, 134.0, 34.0, 4.0, &light(METAL, 0.12))
        + &solid(770.0, 558.0, 42.0, 8.0, 4.0, "#DCE6F4")
        + &solid(724.0, 586.0, 134.0, 34.0, 4.0, &light(METAL, 0.12))
}

fn shelves() -> String {
    let mut drawing = String::new();
    for x in [940.0, 1152.0] {
        drawing += &solid(x, 300.0, 16.0, 326.0, 2.0, METAL);
    }
    for (y, colours) in [
        (390.0, ["#E0A03C", "#6FA8A8", "#D9745C"]),
        (490.0, ["#8E6CB8", "#E0A03C", "#7FA8D8"]),
        (590.0, ["#D9745C", "#8E6CB8", "#6FA8A8"]),
    ] {
        for (i, colour) in colours.into_iter().enumerate() {
            let x = 962.0 + i as f32 * 64.0;
            drawing += &solid(x, y - 54.0, 58.0, 54.0, 5.0, colour);
            drawing += &rect(x + 14.0, y - 38.0, 30.0, 15.0, 2.0, "#F4F0E6");
            drawing += &rect(x + 18.0, y - 33.0, 20.0, 4.0, 1.0, "#8CA0C4");
        }
        drawing += &solid(934.0, y, 240.0, 12.0, 2.0, "#A8B8D0");
    }
    drawing
}
