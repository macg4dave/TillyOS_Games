//! Ruby's bedroom in the evening, under the fairy lights.

use super::brush::*;

const FRAME: &str = "#A9627F";
const QUILT: &str = "#9C7CC2";

pub fn wall() -> String {
    let paw = |x: f32, y: f32| {
        [
            (0.0, 5.0, 7.5, 6.0),
            (-10.0, -4.0, 3.4, 4.4),
            (-3.6, -9.0, 3.4, 4.6),
            (3.6, -9.0, 3.4, 4.6),
            (10.0, -4.0, 3.4, 4.4),
        ]
        .map(|(dx, dy, wide, tall)| oval(x + dx, y + dy, wide, tall, "#CC8BA2"))
        .concat()
    };
    let shell = Shell {
        wall: "#E0A0B4",
        low: "#A05F80",
        trim: "#FBE6EC",
        floor: "#B07A6C",
        paper: (120.0, faint(0.5, &(paw(30.0, 34.0) + &paw(90.0, 94.0)))),
    };
    let cloth = "#C4708F";
    let curtains = curtain(48.0, 92.0, 72.0, 390.0, cloth)
        + &curtain(348.0, 92.0, 72.0, 390.0, cloth)
        + &solid(30.0, 80.0, 408.0, 13.0, 6.0, "#E8C08A")
        + &solid(44.0, 300.0, 80.0, 14.0, 6.0, "#E8C08A")
        + &solid(344.0, 300.0, 80.0, 14.0, 6.0, "#E8C08A");
    let star: String = (0..10_u8)
        .map(|i| {
            let reach = if i % 2 == 0 { 46.0 } else { 20.0 };
            let turn = (f32::from(i) * 36.0 - 90.0).to_radians();
            format!(
                "{}{} {}",
                if i == 0 { "M" } else { "L" },
                75.0 + turn.cos() * reach,
                92.0 + turn.sin() * reach
            )
        })
        .collect();
    let night = rect(13.0, 13.0, 124.0, 154.0, 0.0, "#5F4A8C")
        + &path("M13 132Q50 108 84 130T137 122V167H13Z", "#8C6BB0")
        + &lit(&format!("{star}Z"), "#FFD98A")
        + &[(34.0, 36.0), (112.0, 44.0), (106.0, 140.0), (36.0, 128.0)]
            .map(|(x, y)| oval(x, y, 2.5, 2.5, "#FFF3D6"))
            .concat();
    let moon = rect(13.0, 13.0, 74.0, 74.0, 0.0, "#E8A08C")
        + &oval(50.0, 50.0, 24.0, 24.0, "#FFF3D6")
        + &oval(58.0, 45.0, 20.0, 20.0, "#E8A08C");
    let behind = beam("evening", 114.0, 140.0, "#FFC9A0", 0.42) + &window(114.0, 140.0, "#FBE6EC");
    let far = standing(&curtains)
        + &framed(690.0, 150.0, 150.0, 180.0, "#FBE6EC", &night)
        + &framed(870.0, 180.0, 100.0, 100.0, "#E8C08A", &moon)
        + &standing(&shelf());
    let near = standing(&bed()) + &bedside();
    room(&shell, &panes(114.0, 140.0), &behind, &far, &near)
}

fn shelf() -> String {
    let books = books(
        1022.0,
        1092.0,
        262.0,
        62.0,
        3,
        &["#8C6BB0", "#E8A08C", "#6FA8A8", "#E8C08A"],
    );
    // A stuffed fish beside them.
    let fish = lit(
        "M1100 240Q1124 210 1150 238L1168 222V258L1150 242Q1124 270 1100 240Z",
        "#7FB8C0",
    ) + &oval(1114.0, 237.0, 3.0, 3.0, "#4A3358")
        + &stroke("M1128 226Q1134 240 1128 254", 2.5, "#5C96A0");
    books
        + &fish
        + &solid(1006.0, 262.0, 176.0, 14.0, 4.0, FRAME)
        + &rect(1026.0, 276.0, 10.0, 24.0, 3.0, &dark(FRAME, 0.2))
        + &rect(1150.0, 276.0, 10.0, 24.0, 3.0, &dark(FRAME, 0.2))
}

fn bed() -> String {
    let quilt = "M690 498Q700 480 730 482H1060Q1100 482 1104 520V626H684Z";
    let patches: String = (0..15_u8)
        .map(|i| {
            let (column, row) = (f32::from(i % 5), f32::from(i / 5));
            let colour = ["#B79BDA", "#8767AE", "#D793B4", "#C9B0E4"][usize::from(i * 7 % 4)];
            rect(
                724.0 + column * 74.0,
                502.0 + row * 42.0,
                68.0,
                37.0,
                5.0,
                colour,
            )
        })
        .collect();
    solid(590.0, 372.0, 44.0, 260.0, 18.0, FRAME)
        + &solid(600.0, 392.0, 24.0, 220.0, 10.0, &light(FRAME, 0.15))
        + &solid(620.0, 520.0, 480.0, 90.0, 10.0, "#FBE6EC")
        + &solid(628.0, 452.0, 128.0, 66.0, 28.0, "#FFF6F2")
        + &solid(664.0, 466.0, 118.0, 60.0, 26.0, "#F6C4D2")
        + &lit(quilt, QUILT)
        + &faint(0.75, &patches)
        + &path(quilt, "url(#sheen)")
        + &solid(1096.0, 452.0, 34.0, 180.0, 14.0, FRAME)
}

fn bedside() -> String {
    let table = solid(456.0, 500.0, 116.0, 14.0, 4.0, &light(FRAME, 0.12))
        + &solid(466.0, 514.0, 96.0, 112.0, 4.0, FRAME)
        + &solid(474.0, 524.0, 80.0, 40.0, 4.0, &light(FRAME, 0.18))
        + &ball(514.0, 544.0, 6.0, 6.0, "#E8C08A")
        + &solid(474.0, 570.0, 80.0, 40.0, 4.0, &light(FRAME, 0.18))
        + &ball(514.0, 590.0, 6.0, 6.0, "#E8C08A")
        + &ball(514.0, 478.0, 20.0, 22.0, "#8C6BB0")
        + &rect(510.0, 440.0, 8.0, 20.0, 0.0, "#E8C08A");
    standing(&table)
        + &glow("bedside", 514.0, 430.0, 230.0, "#FFDDA8", 0.62)
        + &path("M490 382H538L562 446H466Z", "#FFE9BE")
        + &path("M490 382H506L492 446H466Z", "#FFF8E4")
        + &path("M466 439H562L564 446H464Z", "#EFBE86")
}
