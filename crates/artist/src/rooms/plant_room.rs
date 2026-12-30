//! The plant room on a sunny day. Everything green is pale, so that Dusty and
//! the wool stand out.

use super::brush::*;

const LEAF: &str = "#94BE78";
const DEEP: &str = "#7FAE70";
const CLAY: &str = "#D99C74";

pub fn wall() -> String {
    let shell = Shell {
        wall: "#BFD79A",
        low: "#7C9E5C",
        trim: "#F7F6E4",
        floor: "#C4966C",
        paper: (
            100.0,
            faint(
                0.55,
                &(rect(0.0, 0.0, 50.0, 100.0, 0.0, "#B2CC8C")
                    + &leaf((25.0, 70.0), (25.0, 34.0), 6.0, "#CBE0AC")
                    + &leaf((25.0, 62.0), (12.0, 46.0), 4.0, "#CBE0AC")
                    + &leaf((25.0, 62.0), (38.0, 46.0), 4.0, "#CBE0AC")),
            ),
        ),
    };
    let sun = "#FFF6C0";
    let sills: String = [
        (92.0, "#6FA8A8"),
        (156.0, CLAY),
        (250.0, "#E8C878"),
        (470.0, CLAY),
        (590.0, "#6FA8A8"),
    ]
    .map(|(x, colour)| {
        [
            (-20.0, -58.0),
            (20.0, -56.0),
            (0.0, -74.0),
            (-28.0, -38.0),
            (28.0, -38.0),
        ]
        .map(|(dx, dy)| leaf((x, 384.0), (x + dx, 402.0 + dy), 6.0, DEEP))
        .concat()
            + &pot(x, 402.0, 17.0, 24.0, colour)
    })
    .concat();
    let behind = beam("sun-one", 60.0, 90.0, sun, 0.72)
        + &beam("sun-two", 400.0, 90.0, sun, 0.72)
        + &window(60.0, 90.0, "#F7F6E4")
        + &window(400.0, 90.0, "#F7F6E4");
    let far = hung(&sills);
    let near = standing(&trellis())
        + &standing(&stand())
        + &standing(&(tall(360.0, 172.0) + &fern(480.0) + &can()))
        + &standing(&tall(152.0, 128.0));
    room(
        &shell,
        &(panes(60.0, 90.0) + &panes(400.0, 90.0)),
        &behind,
        &far,
        &near,
    )
}

/// A climbing plant on a frame.
fn trellis() -> String {
    let wood = "#D9B48C";
    let mut drawing = String::new();
    for i in 0..4_u8 {
        drawing += &solid(1080.0 + f32::from(i) * 28.0, 70.0, 7.0, 480.0, 2.0, wood);
    }
    for i in 0..8_u8 {
        drawing += &solid(1070.0, 90.0 + f32::from(i) * 58.0, 110.0, 7.0, 2.0, wood);
    }
    drawing += &stroke(
        "M1120 550Q1080 460 1130 390T1110 230T1140 90",
        7.0,
        "#7C9E5C",
    );
    for i in 0..15_u8 {
        let y = 110.0 + f32::from(i) * 29.0;
        let x = 1122.0 + (y / 48.0).sin() * 17.0;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        drawing += &leaf(
            (x, y + 10.0),
            (x + side * 36.0, y - 12.0),
            10.0,
            if i % 3 == 0 { DEEP } else { LEAF },
        );
        if i % 4 == 1 {
            drawing += &flower(x - side * 14.0, y, 8.0, "#F6C4D2");
        }
    }
    drawing + &pot(1122.0, 610.0, 46.0, 62.0, CLAY)
}

fn flower(x: f32, y: f32, size: f32, colour: &str) -> String {
    let petals: String = (0..5_u8)
        .map(|i| {
            let turn = f32::from(i) * 1.2566;
            oval(
                x + turn.cos() * size * 0.8,
                y + turn.sin() * size * 0.8,
                size * 0.62,
                size * 0.62,
                colour,
            )
        })
        .collect();
    petals + &oval(x, y, size * 0.45, size * 0.45, "#F6D06A")
}

/// Shelves of small plants, each of another sort.
fn stand() -> String {
    let wood = "#C99A70";
    let mut drawing = String::new();
    for x in [718.0, 1022.0] {
        drawing += &solid(x, 150.0, 15.0, 476.0, 2.0, wood);
    }
    for (row, y) in [250.0, 368.0, 486.0].into_iter().enumerate() {
        for i in 0..4_usize {
            let x = 768.0 + i as f32 * 73.0;
            let colour = [CLAY, "#6FA8A8", "#E8C878", "#E8A898"][(i * 3 + row) % 4];
            drawing += &match (i + row * 2) % 5 {
                // Spiky, round, flowering, trailing and upright.
                0 => [
                    (-28.0, -56.0),
                    (28.0, -54.0),
                    (-14.0, -74.0),
                    (15.0, -72.0),
                    (0.0, -82.0),
                ]
                .map(|(dx, dy)| leaf((x, y - 26.0), (x + dx, y + dy), 5.0, LEAF))
                .concat(),
                1 => {
                    ball(x, y - 48.0, 24.0, 26.0, DEEP)
                        + &[-10.0, 0.0, 10.0]
                            .map(|dx| {
                                stroke(
                                    &format!(
                                        "M{} {}Q{} {} {} {}",
                                        x + dx * 0.6,
                                        y - 70.0,
                                        x + dx * 1.6,
                                        y - 48.0,
                                        x + dx * 0.6,
                                        y - 28.0
                                    ),
                                    2.0,
                                    "#A9CF92",
                                )
                            })
                            .concat()
                        + &flower(x, y - 74.0, 7.0, "#F0A0B8")
                }
                2 => {
                    [(-22.0, -40.0), (22.0, -40.0)]
                        .map(|(dx, dy)| leaf((x, y - 24.0), (x + dx, y + dy), 7.0, DEEP))
                        .concat()
                        + &[(-15.0, -60.0), (14.0, -64.0), (0.0, -78.0)]
                            .map(|(dx, dy)| {
                                stroke(
                                    &format!("M{x} {}L{} {}", y - 26.0, x + dx, y + dy),
                                    3.0,
                                    "#7C9E5C",
                                ) + &flower(
                                    x + dx,
                                    y + dy,
                                    11.0,
                                    ["#F6C4D2", "#FBF3E4", "#F6B48A"][row],
                                )
                            })
                            .concat()
                }
                3 => [
                    (-34.0, -8.0),
                    (34.0, -4.0),
                    (-26.0, -46.0),
                    (26.0, -48.0),
                    (0.0, -58.0),
                ]
                .map(|(dx, dy)| leaf((x, y - 30.0), (x + dx, y + dy), 9.0, LEAF))
                .concat(),
                _ => [(-16.0, -66.0), (17.0, -62.0), (0.0, -84.0)]
                    .map(|(dx, dy)| leaf((x, y - 26.0), (x + dx, y + dy), 11.0, DEEP))
                    .concat(),
            };
            drawing += &pot(x, y, 21.0, 30.0, colour);
        }
        drawing += &solid(706.0, y, 340.0, 13.0, 3.0, wood);
    }
    // Sacks and spare pots below.
    drawing
        + &lit(
            "M752 610Q744 540 762 532Q790 524 820 534Q836 552 828 610Z",
            "#D9C29A",
        )
        + &flower(790.0, 574.0, 14.0, "#94BE78")
        + &pot(900.0, 612.0, 30.0, 34.0, CLAY)
        + &pot(900.0, 596.0, 30.0, 30.0, CLAY)
        + &pot(972.0, 612.0, 24.0, 42.0, "#6FA8A8")
}

/// A tall plant in a pot on the floor, with leaves like a banana.
fn tall(x: f32, reach: f32) -> String {
    let base = 540.0;
    let leaves: String = [-3_i8, 3, -2, 2, -1, 1, 0]
        .map(|i| {
            let turn = f32::from(i) * 0.34;
            let long = reach * (1.0 - f32::from(i.abs()) * 0.06);
            leaf(
                (x, base),
                (x + turn.sin() * long, base - turn.cos() * long),
                15.0,
                if i % 2 == 0 { LEAF } else { DEEP },
            )
        })
        .concat();
    leaves + &pot(x, 616.0, 42.0, 74.0, CLAY)
}

fn fern(x: f32) -> String {
    let leaves: String = (0..11_i8)
        .map(|i| {
            let turn = f32::from(i - 5) * 0.3;
            leaf(
                (x, 566.0),
                (x + turn.sin() * 74.0, 566.0 - turn.cos() * 82.0),
                6.0,
                if i % 2 == 0 { DEEP } else { LEAF },
            )
        })
        .collect();
    leaves + &pot(x, 616.0, 32.0, 46.0, "#E8C878")
}

fn can() -> String {
    let tin = "#6FA8A8";
    stroke("M600 566Q650 520 656 580", 7.0, tin)
        + &lit("M560 584L524 548L516 556L556 606Z", tin)
        + &solid(552.0, 556.0, 84.0, 64.0, 8.0, tin)
        + &rect(552.0, 574.0, 84.0, 7.0, 0.0, &light(tin, 0.35))
}
