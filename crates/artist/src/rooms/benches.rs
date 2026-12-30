//! Ruby's corner for tinkering, behind the board of Cable Tangle: by day, in the
//! evening and at night. What is played with lies in the framed board, so its
//! squares stay plain and the light on them soft.

use super::brush::*;
use super::evenings::{EDGE, SIZE};
use super::workshop::neon;

/// The squares of the board. The game knows where they are too: see
/// `cable_tangle/desk.rs`.
const LEFT: f32 = 244.0;
const TOP: f32 = 52.0;
const SQUARE: f32 = 88.0;
const COLUMNS: u8 = 9;
const ROWS: u8 = 7;
/// How wide the frame is, and the lining between it and the squares.
const FRAME: f32 = 18.0;
const LINING: f32 = 8.0;
/// The top of the workbench along the wall, and of the shelf over it.
const BENCH: f32 = 606.0;
const SHELF: f32 = 478.0;

struct Corner {
    wall: &'static str,
    paper: &'static str,
    wood: &'static str,
    lining: &'static str,
    square: &'static str,
    /// The cables that hang about.
    cables: [&'static str; 2],
    /// What stands on the shelf, and what lights it from behind.
    shelf: String,
    light: String,
}

pub fn day() -> String {
    paint(&Corner {
        wall: "#86B5AE",
        paper: "#78A7A1",
        wood: "#B0744A",
        lining: "#3A2F58",
        square: "#5D4F88",
        cables: ["#D9745C", "#E0B04C"],
        shelf: reel(1122.0, SHELF, 84.0, 66.0, "#D9745C")
            + &reel(1122.0, SHELF - 66.0, 66.0, 46.0, "#E0B04C")
            + &toolbox(1222.0),
        light: glow("lamp", 1170.0, 330.0, 330.0, "#FFF0C8", 0.5),
    })
}

pub fn evening() -> String {
    let books = books(
        1078.0,
        1160.0,
        SHELF,
        92.0,
        3,
        &["#7A5C9C", "#B5566E", "#4F8C8A", "#D9A650"],
    );
    let leaves = [
        (-40.0, -50.0),
        (-18.0, -74.0),
        (16.0, -72.0),
        (40.0, -48.0),
        (0.0, -56.0),
    ]
    .map(|(x, y)| {
        let root = SHELF - 40.0;
        leaf((1240.0, root), (1240.0 + x, root + y), 8.0, "#6E9A68")
    })
    .concat();
    paint(&Corner {
        wall: "#C9937A",
        paper: "#BA846D",
        wood: "#8A5440",
        lining: "#20394A",
        square: "#41708A",
        cables: ["#4F8C8A", "#E0B04C"],
        shelf: books
            + &reel(1184.0, SHELF, 48.0, 54.0, "#4F8C8A")
            + &leaves
            + &pot(1240.0, SHELF, 24.0, 38.0, "#D9745C"),
        light: glow("lamp", 1170.0, 300.0, 380.0, "#FFD79A", 0.75),
    })
}

pub fn night() -> String {
    let sign = format!(
        r#"<g transform="translate(358 271) scale(0.76)">{}</g>"#,
        neon()
    );
    paint(&Corner {
        wall: "#6C76B2",
        paper: "#5E68A4",
        wood: "#6E4A66",
        lining: "#2E1D3C",
        square: "#6A4C80",
        cables: ["#E07AB0", "#E0B04C"],
        shelf: sign,
        light: glow("lamp", 1170.0, 390.0, 340.0, "#FF9ED8", 0.42),
    })
}

/// A reel of cable standing at `y`.
fn reel(x: f32, y: f32, wide: f32, tall: f32, colour: &str) -> String {
    let (left, top) = (x - wide / 2.0, y - tall);
    let turns: String = (0..5_u8)
        .map(|turn| {
            let each = (tall - 18.0) / 5.0;
            let from = top + 9.0 + f32::from(turn) * each;
            solid(left + 7.0, from, wide - 14.0, each, each / 2.0, colour)
        })
        .collect();
    let flange = |y: f32| solid(left, y, wide, 10.0, 4.0, "#D9B98C");
    turns + &flange(top) + &flange(y - 10.0)
}

fn toolbox(x: f32) -> String {
    let red = "#C9584E";
    stroke(
        &format!(
            "M{} {}V{}H{}V{}",
            x - 22.0,
            SHELF - 62.0,
            SHELF - 84.0,
            x + 22.0,
            SHELF - 62.0
        ),
        8.0,
        "#4A4460",
    ) + &solid(x - 48.0, SHELF - 62.0, 96.0, 62.0, 7.0, red)
        + &rect(x - 48.0, SHELF - 40.0, 96.0, 4.0, 0.0, &dark(red, 0.35))
        + &solid(x - 30.0, SHELF - 46.0, 13.0, 18.0, 3.0, "#E6D2A8")
        + &solid(x + 17.0, SHELF - 46.0, 13.0, 18.0, 3.0, "#E6D2A8")
}

/// A cable with a light side, close to the wall.
fn cable(line: &str, colour: &str) -> String {
    hung(&(stroke(line, 9.0, colour) + &stroke(line, 2.5, &light(colour, 0.4))))
}

/// A plug at the end of a cable that hangs down.
fn plug(x: f32, y: f32) -> String {
    hung(
        &(solid(x - 7.0, y + 14.0, 4.0, 13.0, 1.0, "#E6D2A8")
            + &solid(x + 3.0, y + 14.0, 4.0, 13.0, 1.0, "#E6D2A8")
            + &solid(x - 11.0, y, 22.0, 18.0, 5.0, "#4A4460")),
    )
}

fn board(corner: &Corner) -> String {
    let Corner {
        wood,
        lining,
        square,
        ..
    } = corner;
    let (wide, tall) = (f32::from(COLUMNS) * SQUARE, f32::from(ROWS) * SQUARE);
    let rim = |by: f32| (LEFT - by, TOP - by, wide + by * 2.0, tall + by * 2.0);
    let (x, y, across, down) = rim(LINING + FRAME);
    let grain: String = [6.0, 15.0]
        .map(|at| {
            let (right, low) = (x + across - at, y + down - at);
            let (left, top) = (x + at, y + at);
            faint(
                0.3,
                &stroke(
                    &format!("M{left} {top}H{right}V{low}H{left}Z"),
                    2.0,
                    &dark(wood, 0.3),
                ),
            )
        })
        .concat();
    let frame = standing(&solid(x, y, across, down, 14.0, wood)) + &grain;
    let (x, y, across, down) = rim(LINING);
    let inside = rect(
        x - 3.0,
        y - 3.0,
        across + 6.0,
        down + 6.0,
        8.0,
        &dark(wood, 0.5),
    ) + &rect(x, y, across, down, 6.0, lining);
    let squares: String = (0..ROWS * COLUMNS)
        .map(|i| {
            let (column, row) = (i % COLUMNS, i / COLUMNS);
            let x = LEFT + f32::from(column) * SQUARE + 3.0;
            let y = TOP + f32::from(row) * SQUARE + 3.0;
            let each = SQUARE - 6.0;
            // Every other one is a little lighter, which helps with counting.
            let shade = if (column + row) % 2 == 0 {
                light(square, 0.05)
            } else {
                (*square).to_owned()
            };
            rect(x, y, each, each, 11.0, &dark(square, 0.42))
                + &rect(x, y + 3.0, each, each - 3.0, 11.0, &light(square, 0.2))
                + &rect(x, y + 3.0, each, each - 5.0, 11.0, &shade)
        })
        .collect();
    // The lamp shines on it from the upper left, and the corners stay darker.
    let shine = format!(
        r##"<radialGradient id="shine" cx="0.3" cy="0.2" r="0.95"><stop offset="0" stop-color="#FFF0D0" stop-opacity="0.15"/><stop offset="0.45" stop-color="#FFF0D0" stop-opacity="0.04"/><stop offset="0.6" stop-color="#1A0E2A" stop-opacity="0"/><stop offset="1" stop-color="#1A0E2A" stop-opacity="0.34"/></radialGradient>{}"##,
        rect(x, y, across, down, 6.0, "url(#shine)")
    );
    frame + &inside + &squares + &shine + &rect(x, y, across, 16.0, 6.0, "url(#fall)")
}

/// The workbench along the foot of the wall, with drawers.
fn bench(wood: &str) -> String {
    let front = dark(wood, 0.2);
    let drawers: String = [-30.0, 106.0, 1068.0, 1204.0]
        .map(|x| {
            solid(x, BENCH + 30.0, 124.0, 56.0, 5.0, &front)
                + &solid(x + 40.0, BENCH + 52.0, 44.0, 10.0, 5.0, "#E0C08C")
        })
        .concat();
    rect(-EDGE, BENCH + 14.0, SIZE.0, 200.0, 0.0, &dark(wood, 0.32))
        + &drawers
        + &rect(-EDGE, BENCH + 18.0, SIZE.0, 18.0, 0.0, "url(#fall)")
        + &solid(-EDGE, BENCH, SIZE.0, 18.0, 3.0, &light(wood, 0.1))
}

fn paint(corner: &Corner) -> String {
    let Corner {
        wall,
        paper,
        wood,
        cables: [first, second],
        shelf,
        light: lamp,
        ..
    } = corner;
    let (wide, tall) = SIZE;
    let whole = |fill: &str| rect(-EDGE, -EDGE, wide, tall, 0.0, fill);
    let left = cable(
        "M8 -40C8 120 26 240 14 380S30 560 120 578S196 560 222 604",
        first,
    );
    let right = cable("M1272 -40C1260 90 1280 210 1261 352", second) + &plug(1261.0, 350.0);
    let shelf = shelf.clone()
        + &solid(1052.0, SHELF, 240.0, 14.0, 4.0, wood)
        + &rect(1078.0, SHELF + 14.0, 10.0, 22.0, 3.0, &dark(wood, 0.25))
        + &rect(1246.0, SHELF + 14.0, 10.0, 22.0, 3.0, &dark(wood, 0.25));
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{tall}">{DEFS}<defs>
<linearGradient id="wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="0.45" stop-color="{wall}"/><stop offset="1" stop-color="{}"/></linearGradient>
<pattern id="paper" width="64" height="64" patternUnits="userSpaceOnUse"><g fill="none" stroke="{paper}" stroke-width="4" stroke-linecap="round"><path d="M0 16H20Q32 16 32 28V36Q32 48 44 48H64"/><path d="M0 48H10"/><path d="M54 16H64"/></g><circle cx="16" cy="48" r="5" fill="{paper}"/><circle cx="48" cy="16" r="5" fill="{paper}"/></pattern>
</defs><g transform="translate({EDGE} {EDGE})">{}{}{lamp}{}{left}{right}{}{}{}</g></svg>"##,
        dark(wall, 0.36),
        dark(wall, 0.1),
        whole("url(#wall)"),
        whole("url(#paper)"),
        rect(-EDGE, BENCH - 120.0, wide, 120.0, 0.0, "url(#rise)"),
        standing(&bench(wood)),
        standing(&shelf),
        board(corner),
    )
}
