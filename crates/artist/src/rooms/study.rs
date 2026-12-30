//! The study at night: books to the ceiling and one warm lamp.

use super::brush::*;

const OAK: &str = "#8A5F86";
const SPINES: [&str; 7] = [
    "#B0607F", "#6C6BB0", "#C58A5C", "#5C8F96", "#8E63A8", "#CDA868", "#A04F6B",
];

pub fn wall() -> String {
    let paper = "#8D73B0";
    let shell = Shell {
        wall: "#A58CC4",
        low: "#6B5391",
        trim: "#D9C8E8",
        floor: "#7E5670",
        paper: (
            100.0,
            faint(
                0.5,
                &(rect(0.0, 0.0, 50.0, 100.0, 0.0, "#9A80BB")
                    + &path("M25 34L33 50L25 66L17 50Z", "#B59DD1")
                    + &path(
                        "M75 -14L82 0L75 14L68 0ZM75 86L82 100L75 114L68 100Z",
                        paper,
                    )),
            ),
        ),
    };
    let night = beam("moonlight", 130.0, 90.0, "#C9D6FF", 0.3);
    let curtains = curtain(74.0, 44.0, 64.0, 420.0, "#9C4A78")
        + &curtain(362.0, 44.0, 64.0, 420.0, "#9C4A78")
        + &solid(56.0, 34.0, 388.0, 13.0, 6.0, "#D9B06A")
        + &ball(54.0, 40.0, 11.0, 11.0, "#E6C27E")
        + &ball(446.0, 40.0, 11.0, 11.0, "#E6C27E");
    // The game swings the pendulum of the clock, in the dark of its case.
    let clock = solid(480.0, 130.0, 84.0, 250.0, 14.0, OAK)
        + &path("M474 134L522 96L570 134Z", &light(OAK, 0.15))
        + &rect(492.0, 226.0, 60.0, 142.0, 8.0, "#3E2A4C")
        + &ball(522.0, 180.0, 34.0, 34.0, "#D9B06A")
        + &oval(522.0, 180.0, 27.0, 27.0, "#FBF3E4")
        + &stroke("M522 180V161M522 180L534 188", 4.0, "#4A3358")
        + &oval(522.0, 180.0, 4.0, 4.0, "#4A3358");
    let fish = path("M0 0H134V94H0Z", "#6FA5B8")
        + &path("M0 60Q34 46 67 60T134 60V94H0Z", "#4F8AA2")
        + &path("M28 48Q58 16 92 48L112 32V66L92 50Q58 80 28 48Z", "#F0A070")
        + &path("M40 46Q60 30 84 46Q60 40 40 46Z", "#FBC89C")
        + &oval(44.0, 45.0, 3.5, 3.5, "#33203C");
    let picture = framed(
        950.0,
        120.0,
        160.0,
        120.0,
        "#D9B06A",
        &format!(r#"<g transform="translate(13 13)">{fish}</g>"#),
    );
    let behind = night + &window(130.0, 90.0, "#E9DDF3");
    let far = standing(&curtains) + &hung(&clock) + &picture;

    let near = standing(&bookcase()) + &standing(&armchair()) + &lamp();
    room(&shell, &panes(130.0, 90.0), &behind, &far, &near)
}

fn bookcase() -> String {
    let (x, wide) = (610.0, 290.0);
    let mut drawing = solid(x, 70.0, wide, 560.0, 6.0, OAK);
    drawing += &solid(x - 12.0, 56.0, wide + 24.0, 22.0, 5.0, &light(OAK, 0.1));
    for row in 0..5_u8 {
        let base = 184.0 + f32::from(row) * 106.0;
        let inside = rect(x + 14.0, base - 92.0, wide - 28.0, 92.0, 0.0, "#4C3560");
        drawing += &(inside
            + &match row {
                0 => {
                    books(x + 20.0, x + 180.0, base, 78.0, 1, &SPINES)
                        + &ball(x + 226.0, base - 40.0, 28.0, 28.0, "#5C8F96")
                        + &path(
                            "M842 126Q850 134 838 144Q826 150 822 138Q830 124 842 126Z",
                            "#9DBB84",
                        )
                        + &stroke("M812 122A32 32 0 0 0 850 170", 4.0, "#D9B06A")
                        + &solid(x + 210.0, base - 8.0, 32.0, 8.0, 3.0, "#D9B06A")
                }
                1 => {
                    pot(x + 56.0, base, 18.0, 28.0, "#C58A5C")
                        + &[
                            (-26.0, -72.0),
                            (26.0, -70.0),
                            (0.0, -88.0),
                            (-38.0, -50.0),
                            (38.0, -48.0),
                        ]
                        .map(|(dx, dy)| {
                            leaf(
                                (x + 56.0, base - 30.0),
                                (x + 56.0 + dx, base + dy),
                                8.0,
                                "#7DA682",
                            )
                        })
                        .concat()
                        + &books(x + 108.0, x + wide - 16.0, base, 82.0, 4, &SPINES)
                }
                2 => books(x + 20.0, x + wide - 16.0, base, 84.0, 2, &SPINES),
                3 => {
                    books(x + 20.0, x + 130.0, base, 80.0, 6, &SPINES)
                        + &solid(x + 150.0, base - 20.0, 108.0, 20.0, 3.0, "#A04F6B")
                        + &solid(x + 160.0, base - 38.0, 90.0, 18.0, 3.0, "#5C8F96")
                        + &solid(x + 154.0, base - 54.0, 98.0, 16.0, 3.0, "#CDA868")
                }
                _ => books(x + 20.0, x + wide - 16.0, base, 80.0, 5, &SPINES),
            }
            + &rect(x + 14.0, base - 92.0, wide - 28.0, 26.0, 0.0, "url(#fall)")
            + &solid(x + 8.0, base, wide - 16.0, 12.0, 2.0, &light(OAK, 0.12)));
    }
    drawing
}

fn armchair() -> String {
    let (cloth, deep) = ("#B0607F", "#8E4668");
    solid(972.0, 400.0, 150.0, 200.0, 40.0, cloth)
        + &[1010.0, 1047.0, 1084.0]
            .map(|x| oval(x, 446.0, 4.5, 4.5, deep) + &oval(x - 18.0, 474.0, 4.5, 4.5, deep))
            .concat()
        + &solid(982.0, 516.0, 130.0, 40.0, 16.0, &light(cloth, 0.12))
        + &solid(944.0, 484.0, 48.0, 130.0, 22.0, cloth)
        + &solid(1102.0, 484.0, 48.0, 130.0, 22.0, cloth)
        + &rect(990.0, 554.0, 112.0, 56.0, 0.0, deep)
        + &rect(958.0, 610.0, 16.0, 18.0, 4.0, "#5B3A4E")
        + &rect(1120.0, 610.0, 16.0, 18.0, 4.0, "#5B3A4E")
}

/// Stands beside the armchair, and lights that end of the room.
fn lamp() -> String {
    let stand = rect(918.0, 330.0, 8.0, 290.0, 3.0, "#D9B06A")
        + &solid(892.0, 616.0, 60.0, 12.0, 6.0, "#D9B06A");
    let shade = "M894 262H950L976 334H868Z";
    standing(&stand)
        + &glow("lamplight", 922.0, 330.0, 270.0, "#FFD9A0", 0.62)
        + &path(shade, "#FFE3B0")
        + &path("M894 262H912L896 334H868Z", "#FFF3D6")
        + &path("M868 326H976L979 334H865Z", "#E8B878")
}
