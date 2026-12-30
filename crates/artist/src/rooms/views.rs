//! What the windows look out on. The top half of each picture is the sky, and
//! the bottom half the land in front of it, so that they can move apart. Both
//! repeat after `REPEATS`, and go on for the width of a window after that.

use super::brush::*;

const REPEATS: f32 = 420.0;
const HIGH: f32 = 300.0;
pub const SIZE: (f32, f32) = (680.0, HIGH * 2.0);

/// Draws something at every place it is seen, so that it repeats.
pub fn again(drawing: &str) -> String {
    (-1..=2_i8)
        .map(|i| {
            format!(
                r#"<g transform="translate({} 0)">{drawing}</g>"#,
                f32::from(i) * REPEATS
            )
        })
        .collect()
}

/// The sky goes from its first colour, at the top, to its last.
fn view(sky: [&str; 3], above: &str, land: &str) -> String {
    let (wide, tall) = SIZE;
    let [high, middle, low] = sky;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{tall}"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{high}"/><stop offset="0.6" stop-color="{middle}"/><stop offset="1" stop-color="{low}"/></linearGradient><linearGradient id="haze" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{low}" stop-opacity="0"/><stop offset="1" stop-color="{low}" stop-opacity="0.55"/></linearGradient><clipPath id="top"><path d="M0 0H{wide}V{HIGH}H0Z"/></clipPath><clipPath id="bottom"><path d="M0 0H{wide}V{HIGH}H0Z"/></clipPath></defs>
<g clip-path="url(#top)"><rect width="{wide}" height="{HIGH}" fill="url(#sky)"/>{}</g><g transform="translate(0 {HIGH})"><g clip-path="url(#bottom)">{}</g></g></svg>"##,
        again(above),
        again(land)
    )
}

pub fn cloud(x: f32, y: f32, size: f32, colour: &str) -> String {
    let puffs = [
        (0.0, 0.0, 20.0),
        (24.0, -13.0, 25.0),
        (54.0, -7.0, 22.0),
        (76.0, 3.0, 15.0),
    ];
    let puff = |dy: f32, colour: &str| -> String {
        puffs
            .map(|(dx, up, wide)| {
                oval(
                    x + dx * size,
                    y + (up + dy) * size,
                    wide * size,
                    wide * size * 0.8,
                    colour,
                )
            })
            .concat()
    };
    puff(5.0, &dark(colour, 0.12)) + &puff(0.0, colour)
}

/// Rolling ground that meets itself again at the other side.
pub fn ground(y: f32, swell: f32, turn: f32, colour: &str) -> String {
    let line: String = (0..=42_u8)
        .map(|i| {
            let x = f32::from(i) * 10.0;
            let angle = x / REPEATS * std::f32::consts::TAU;
            let y = y + ((angle + turn).sin() + (angle * 2.0 + turn * 1.7).sin() * 0.4) * swell;
            format!("L{x} {y}")
        })
        .collect();
    path(&format!("M-1 {HIGH}{line}h1V{HIGH}Z"), colour)
}

pub fn house(x: f32, y: f32, wide: f32, tall: f32, wall: &str, roof: &str, panes: &str) -> String {
    let mut drawing = rect(x, y, wide, HIGH - y, 0.0, wall)
        + &rect(
            x + wide * 0.7,
            y,
            wide * 0.3,
            HIGH - y,
            0.0,
            &dark(wall, 0.18),
        )
        + &path(
            &format!(
                "M{} {y}L{} {}L{} {y}Z",
                x - 7.0,
                x + wide / 2.0,
                y - tall,
                x + wide + 7.0
            ),
            roof,
        );
    for i in 0..4_u8 {
        if (i32::from(i) + x as i32) % 3 != 0 {
            let (left, top) = (
                x + 9.0 + f32::from(i % 2) * (wide - 32.0),
                y + 14.0 + f32::from(i / 2) * 32.0,
            );
            drawing += &rect(left, top, 14.0, 18.0, 1.0, panes);
        }
    }
    drawing
}

pub fn tree(x: f32, y: f32, size: f32, colour: &str) -> String {
    rect(
        x - 3.0 * size,
        y - 10.0 * size,
        6.0 * size,
        24.0 * size,
        0.0,
        "#8A6048",
    ) + &oval(
        x,
        y - 32.0 * size,
        22.0 * size,
        27.0 * size,
        &dark(colour, 0.15),
    ) + &oval(
        x - 5.0 * size,
        y - 36.0 * size,
        16.0 * size,
        20.0 * size,
        colour,
    )
}

/// A town asleep, or nearly.
pub fn town() -> String {
    let stars: String = (0..26_u16)
        .map(|i| {
            let (x, y) = (
                f32::from(i * i * 37 % 419),
                f32::from(i * i * 29 % 211) + 6.0,
            );
            let size = 1.2 + f32::from(i % 3) * 0.7;
            oval(x, y, size, size, "#FFF6E0")
        })
        .collect();
    let above = stars
        + &faint(
            0.55,
            &(cloud(60.0, 150.0, 0.9, "#6B5FA0") + &cloud(270.0, 90.0, 0.7, "#6B5FA0")),
        );
    let moon = glow("moon", 290.0, 80.0, 90.0, "#DDE4FF", 0.5)
        + &oval(290.0, 80.0, 31.0, 31.0, "#FFF6E0")
        + &[(280.0, 72.0, 7.0), (300.0, 90.0, 5.0), (298.0, 66.0, 3.5)]
            .map(|(x, y, size)| oval(x, y, size, size, "#E6DCC8"))
            .concat();
    let lit = "#FFD58A";
    let far = ground(224.0, 10.0, 0.4, "#443A78");
    let near = house(12.0, 218.0, 62.0, 34.0, "#3A2F66", "#2C2350", lit)
        + &house(92.0, 196.0, 56.0, 40.0, "#44376F", "#2C2350", lit)
        + &house(162.0, 232.0, 74.0, 30.0, "#352A5E", "#271E48", lit)
        + &house(252.0, 206.0, 58.0, 42.0, "#40346C", "#2C2350", lit)
        + &house(328.0, 226.0, 72.0, 32.0, "#392E64", "#271E48", lit);
    view(
        ["#1E1A48", "#3A3070", "#6A549C"],
        &above,
        &(moon + &far + &near),
    )
}

pub fn hills() -> String {
    let above = cloud(40.0, 90.0, 1.0, "#FFFFFF")
        + &cloud(230.0, 50.0, 0.7, "#FFFFFF")
        + &cloud(300.0, 140.0, 0.85, "#FFF6EC");
    let sun =
        glow("sun", 90.0, 90.0, 100.0, "#FFF0B0", 0.85) + &oval(90.0, 90.0, 27.0, 27.0, "#FFE38A");
    let land = ground(206.0, 16.0, 0.6, "#A9D4B0")
        + &ground(232.0, 13.0, 2.5, "#93C889")
        + &house(286.0, 218.0, 48.0, 28.0, "#FBF3E4", "#D9745C", "#8FC4DC")
        + &tree(250.0, 246.0, 0.9, "#7DB568")
        + &tree(362.0, 244.0, 1.1, "#7DB568")
        + &tree(60.0, 252.0, 0.8, "#86BE70")
        + &ground(262.0, 9.0, 4.4, "#7FBC6C");
    view(["#8FD0F0", "#BFE6F5", "#F4F2D8"], &above, &(sun + &land))
}

pub fn sea() -> String {
    let above = cloud(30.0, 70.0, 0.9, "#E8A8C0")
        + &cloud(210.0, 110.0, 1.1, "#F2B0A8")
        + &cloud(330.0, 46.0, 0.6, "#C890C0");
    let sun = glow("sun", 210.0, 188.0, 130.0, "#FFE0A0", 0.85)
        + &oval(210.0, 188.0, 34.0, 34.0, "#FFE9B8");
    let ripples: String = (0..12_u8)
        .map(|i| {
            let y = 204.0 + f32::from(i) * 7.5;
            let wide = 26.0 + f32::from(i * 5 % 7) * 7.0;
            faint(
                0.6,
                &rect(
                    210.0 - wide / 2.0 + f32::from(i % 3) * 8.0 - 8.0,
                    y,
                    wide,
                    3.0,
                    1.5,
                    "#FFE0B0",
                ),
            )
        })
        .collect();
    let boat = path("M306 218H346L338 230H314Z", "#8C4F74")
        + &path("M326 180V214H350Z", "#FFF0E0")
        + &path("M322 188V214H306Z", "#F6C4B0");
    let land = rect(-1.0, 196.0, REPEATS + 2.0, 104.0, 0.0, "#8E6AAE")
        + &rect(-1.0, 196.0, REPEATS + 2.0, 104.0, 0.0, "url(#haze)")
        + &ripples
        + &boat
        + &ground(278.0, 10.0, 1.2, "#6E4F8C");
    view(["#7A62B4", "#D088B0", "#FFC49C"], &above, &(sun + &land))
}

pub fn garden() -> String {
    let above = cloud(50.0, 60.0, 0.9, "#FFFFFF") + &cloud(220.0, 110.0, 1.15, "#FFFFFF");
    let bushes: String = (0..7_u8)
        .map(|i| {
            let x = 30.0 + f32::from(i) * 60.0;
            let size = 30.0 + f32::from(i * 3 % 4) * 5.0;
            oval(x, 250.0, size + 6.0, size, "#8CC07A")
                + &oval(x - 7.0, 243.0, size * 0.72, size * 0.66, "#A2CF8C")
        })
        .collect();
    let blooms: String = (0..16_u16)
        .map(|i| {
            let (x, y) = (f32::from(i * 61 % 410) + 5.0, 268.0 + f32::from(i * 7 % 22));
            oval(
                x,
                y,
                4.0,
                4.0,
                ["#F6C4D2", "#FFF6E0", "#F6D06A"][usize::from(i % 3)],
            )
        })
        .collect();
    let land = ground(214.0, 12.0, 1.0, "#B4DCB4")
        + &tree(110.0, 238.0, 1.5, "#96C880")
        + &tree(330.0, 236.0, 1.3, "#96C880")
        + &bushes
        + &ground(272.0, 5.0, 3.0, "#94C878")
        + &blooms;
    view(["#A0DAF4", "#C8EAF6", "#F0F6DC"], &above, &land)
}

/// Roofs and chimneys as the sun goes down.
pub fn roofs() -> String {
    let above = cloud(20.0, 80.0, 1.0, "#F0A088")
        + &cloud(240.0, 50.0, 0.8, "#E88C88")
        + &cloud(320.0, 130.0, 0.9, "#FFC090");
    let sun = glow("sun", 200.0, 150.0, 130.0, "#FFE89A", 0.9)
        + &oval(200.0, 150.0, 42.0, 42.0, "#FFE9A8");
    let land = ground(206.0, 12.0, 2.0, "#C46C78")
        + &rect(66.0, 186.0, 14.0, 40.0, 0.0, "#7A4462")
        + &rect(290.0, 180.0, 14.0, 40.0, 0.0, "#7A4462")
        + &house(20.0, 236.0, 84.0, 40.0, "#A0566E", "#7A4462", "#FFD58A")
        + &house(126.0, 246.0, 70.0, 34.0, "#94506C", "#6E3C5C", "#FFD58A")
        + &house(226.0, 232.0, 90.0, 44.0, "#A0566E", "#7A4462", "#FFD58A")
        + &house(334.0, 248.0, 68.0, 32.0, "#94506C", "#6E3C5C", "#FFD58A");
    view(["#C8607E", "#F58F6B", "#FFD08A"], &above, &(sun + &land))
}
