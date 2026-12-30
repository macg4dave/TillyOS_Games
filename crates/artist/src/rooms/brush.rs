//! What the rooms are painted with. Light comes from the upper left, as in the
//! mascots' `STYLE.md`, and nothing has a dark outline: that is for what Dusty
//! can touch.

use super::{FLOOR, SPAN, TALL, TOP};

/// Marks glass in a mask. It is left clear, for the game to show the view through.
pub const GLASS: &str = "#000";
/// The size of a window's glass, and of its glazing bars.
const WINDOW: (f32, f32) = (240.0, 300.0);
const BAR: f32 = 14.0;

/// Gradients and shadows that every picture here uses.
pub const DEFS: &str = r##"<defs>
<linearGradient id="sheen" x1="0" y1="0" x2="0.45" y2="1"><stop offset="0" stop-color="#FFF" stop-opacity="0.3"/><stop offset="0.45" stop-color="#FFF" stop-opacity="0"/><stop offset="0.55" stop-color="#2A1638" stop-opacity="0"/><stop offset="1" stop-color="#2A1638" stop-opacity="0.3"/></linearGradient>
<linearGradient id="fall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2A1638" stop-opacity="0.4"/><stop offset="1" stop-color="#2A1638" stop-opacity="0"/></linearGradient>
<linearGradient id="rise" x1="0" y1="1" x2="0" y2="0"><stop offset="0" stop-color="#2A1638" stop-opacity="0.34"/><stop offset="1" stop-color="#2A1638" stop-opacity="0"/></linearGradient>
<filter id="drop" x="-30%" y="-30%" width="170%" height="170%"><feDropShadow dx="12" dy="14" stdDeviation="9" flood-color="#2A1638" flood-opacity="0.38"/></filter>
<filter id="near" x="-30%" y="-30%" width="170%" height="170%"><feDropShadow dx="4" dy="5" stdDeviation="3" flood-color="#2A1638" flood-opacity="0.36"/></filter>
<filter id="blur" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="12"/></filter>
</defs>"##;

/// A colour part of the way to another.
pub fn mix(from: &str, to: &str, amount: f32) -> String {
    let part = |colour: &str, at: usize| {
        let digits = colour.get(at..at + 2);
        digits
            .and_then(|digits| u8::from_str_radix(digits, 16).ok())
            .map_or(0.0, f32::from)
    };
    let [red, green, blue] = [1, 3, 5].map(|at| {
        let from = part(from, at);
        (from + (part(to, at) - from) * amount).round() as u8
    });
    format!("#{red:02X}{green:02X}{blue:02X}")
}

pub fn dark(colour: &str, amount: f32) -> String {
    mix(colour, "#2A1638", amount)
}

pub fn light(colour: &str, amount: f32) -> String {
    mix(colour, "#FFF6E0", amount)
}

pub fn rect(x: f32, y: f32, wide: f32, tall: f32, round: f32, fill: &str) -> String {
    format!(r#"<rect x="{x}" y="{y}" width="{wide}" height="{tall}" rx="{round}" fill="{fill}"/>"#)
}

pub fn path(line: &str, fill: &str) -> String {
    format!(r#"<path d="{line}" fill="{fill}"/>"#)
}

pub fn oval(x: f32, y: f32, wide: f32, tall: f32, fill: &str) -> String {
    format!(r#"<ellipse cx="{x}" cy="{y}" rx="{wide}" ry="{tall}" fill="{fill}"/>"#)
}

pub fn stroke(line: &str, thick: f32, colour: &str) -> String {
    format!(
        r#"<path d="{line}" fill="none" stroke="{colour}" stroke-width="{thick}" stroke-linecap="round" stroke-linejoin="round"/>"#
    )
}

/// A box that the light catches: brighter at its top left, with a thin edge.
pub fn solid(x: f32, y: f32, wide: f32, tall: f32, round: f32, colour: &str) -> String {
    let edge = light(colour, 0.45);
    let edge = stroke(
        &format!(
            "M{} {}H{}",
            x + round + 1.5,
            y + 1.5,
            x + wide - round - 1.5
        ),
        2.0,
        &edge,
    );
    [
        rect(x, y, wide, tall, round, colour),
        rect(x, y, wide, tall, round, "url(#sheen)"),
        edge,
    ]
    .concat()
}

pub fn lit(line: &str, colour: &str) -> String {
    path(line, colour) + &path(line, "url(#sheen)")
}

pub fn ball(x: f32, y: f32, wide: f32, tall: f32, colour: &str) -> String {
    let shine = oval(
        x - wide * 0.35,
        y - tall * 0.4,
        wide * 0.28,
        tall * 0.2,
        "#FFF",
    );
    oval(x, y, wide, tall, colour) + &oval(x, y, wide, tall, "url(#sheen)") + &faint(0.35, &shine)
}

pub fn faint(solid: f32, drawing: &str) -> String {
    format!(r#"<g opacity="{solid}">{drawing}</g>"#)
}

/// Stands away from the wall, and throws a soft shadow on it.
pub fn standing(drawing: &str) -> String {
    format!(r#"<g filter="url(#drop)">{drawing}</g>"#)
}

/// Hangs close to the wall, with a small shadow.
pub fn hung(drawing: &str) -> String {
    format!(r#"<g filter="url(#near)">{drawing}</g>"#)
}

/// A pool of light. `name` must be its own in the picture.
pub fn glow(name: &str, x: f32, y: f32, reach: f32, colour: &str, solid: f32) -> String {
    format!(
        r##"<radialGradient id="{name}"><stop offset="0" stop-color="{colour}" stop-opacity="{solid}"/><stop offset="0.45" stop-color="{colour}" stop-opacity="{}"/><stop offset="1" stop-color="{colour}" stop-opacity="0"/></radialGradient><circle cx="{x}" cy="{y}" r="{reach}" fill="url(#{name})"/>"##,
        solid * 0.35
    )
}

/// Light that falls from a window, down and to the right.
pub fn beam(name: &str, x: f32, y: f32, colour: &str, solid: f32) -> String {
    let (wide, tall) = WINDOW;
    let low = FLOOR - 20.0;
    let patches: String = [0.0, wide / 2.0 + BAR / 2.0]
        .map(|left| {
            let (left, right) = (x + left, x + left + wide / 2.0 - BAR / 2.0);
            let line = format!(
                "M{left} {}L{right} {}L{} {low}L{} {low}Z",
                y + 60.0,
                y + 20.0,
                right + 250.0,
                left + 220.0
            );
            path(&line, &format!("url(#{name})"))
        })
        .concat();
    format!(
        r##"<linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="0" y1="{}" x2="0" y2="{low}"><stop offset="0" stop-color="{colour}" stop-opacity="{solid}"/><stop offset="1" stop-color="{colour}" stop-opacity="{}"/></linearGradient><g filter="url(#blur)">{patches}</g>"##,
        y + tall * 0.3,
        solid * 0.25,
    )
}

/// Where the four panes of a window are, for the glass of `room`.
pub fn panes(x: f32, y: f32) -> String {
    let (wide, tall) = WINDOW;
    let (across, down) = ((wide - BAR) / 2.0, (tall - BAR) / 2.0);
    [
        (0.0, 0.0),
        (across + BAR, 0.0),
        (0.0, down + BAR),
        (across + BAR, down + BAR),
    ]
    .map(|(left, top)| rect(x + left, y + top, across, down, 0.0, GLASS))
    .concat()
}

/// A window with four panes, its glass starting at `x` and `y`. The game knows
/// where it is too: see `windows` in the Wool Chase's `walls.rs`.
pub fn window(x: f32, y: f32, trim: &str) -> String {
    let (wide, tall) = WINDOW;
    let deep = dark(trim, 0.3);
    let mut drawing = solid(x - 22.0, y - 22.0, wide + 44.0, tall + 40.0, 5.0, trim);
    drawing += &rect(x - 6.0, y - 6.0, wide + 12.0, tall + 12.0, 2.0, &deep);
    drawing += &rect(x, y, wide, tall, 0.0, trim);
    let (across, down) = ((wide - BAR) / 2.0, (tall - BAR) / 2.0);
    for left in [x, x + across + BAR] {
        for top in [y, y + down + BAR] {
            drawing += &rect(left - 2.0, top - 2.0, across + 4.0, down + 4.0, 0.0, &deep);
        }
    }
    drawing += &solid(x - 36.0, y + tall + 12.0, wide + 72.0, 20.0, 5.0, trim);
    hung(&drawing)
        + &rect(
            x - 26.0,
            y + tall + 32.0,
            wide + 52.0,
            22.0,
            0.0,
            "url(#fall)",
        )
}

/// One curtain, gathered into folds, hanging from a rail at `top`.
pub fn curtain(x: f32, top: f32, wide: f32, tall: f32, colour: &str) -> String {
    let folds = (wide / 18.0).round().max(2.0);
    let each = wide / folds;
    let mut drawing = rect(x, top, wide, tall, 4.0, colour);
    for fold in 0..folds as u8 {
        let left = x + f32::from(fold) * each;
        drawing += &rect(left, top, each * 0.32, tall, 2.0, &light(colour, 0.22));
        drawing += &rect(
            left + each * 0.68,
            top,
            each * 0.32,
            tall,
            2.0,
            &dark(colour, 0.24),
        );
        drawing += &oval(
            left + each / 2.0,
            top + tall,
            each / 2.0,
            7.0,
            &dark(colour, 0.1),
        );
    }
    drawing + &rect(x, top, wide, 50.0, 0.0, "url(#fall)")
}

/// A framed picture. What is in it is drawn from its top left corner.
pub fn framed(x: f32, y: f32, wide: f32, tall: f32, frame: &str, inside: &str) -> String {
    let mount = solid(x, y, wide, tall, 4.0, frame)
        + &rect(
            x + 10.0,
            y + 10.0,
            wide - 20.0,
            tall - 20.0,
            0.0,
            &dark(frame, 0.4),
        )
        + &rect(x + 13.0, y + 13.0, wide - 26.0, tall - 26.0, 0.0, "#FBF3E4");
    let glass = format!(
        "M{} {}H{}L{} {}H{}Z",
        x + 13.0,
        y + 13.0,
        x + wide * 0.55,
        x + wide * 0.25,
        y + tall - 13.0,
        x + 13.0
    );
    hung(&format!(
        r#"{mount}<g transform="translate({x} {y})">{inside}</g>{}"#,
        faint(0.14, &path(&glass, "#FFF"))
    ))
}

/// Pots, jars and other round things that stand at `y`.
pub fn pot(x: f32, y: f32, half: f32, tall: f32, colour: &str) -> String {
    let foot = half * 0.7;
    let top = y - tall;
    let body = format!(
        "M{} {top}H{}L{} {y}H{}Z",
        x - half,
        x + half,
        x + foot,
        x - foot
    );
    let rim = solid(
        x - half - 4.0,
        top - 6.0,
        half * 2.0 + 8.0,
        14.0,
        4.0,
        colour,
    );
    lit(&body, colour)
        + &rect(
            x - half + 2.0,
            top + 8.0,
            half * 2.0 - 4.0,
            9.0,
            0.0,
            "url(#fall)",
        )
        + &rim
}

/// A leaf with a light side and a dark side, bowed out by `bow`.
pub fn leaf(from: (f32, f32), to: (f32, f32), bow: f32, colour: &str) -> String {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(1.0);
    let (side_x, side_y) = (-dy / long * bow, dx / long * bow);
    let (x, y) = (from.0 + dx * 0.45, from.1 + dy * 0.45);
    let half = |sign: f32| {
        format!(
            "M{} {}Q{} {} {} {}L{} {}Z",
            from.0,
            from.1,
            x + side_x * 2.0 * sign,
            y + side_y * 2.0 * sign,
            to.0,
            to.1,
            from.0,
            from.1
        )
    };
    path(&half(1.0), &dark(colour, 0.16)) + &path(&half(-1.0), &light(colour, 0.12))
}

/// Books in a row that end at `right`, standing at `y`. `mix` changes them.
pub fn books(left: f32, right: f32, y: f32, tall: f32, mix: usize, colours: &[&str]) -> String {
    let mut drawing = String::new();
    let (mut x, mut at) = (left, mix);
    loop {
        // A fixed pattern that looks unplanned.
        let odd = (at * 7 + mix * 3) % 11;
        let wide = 15.0 + (odd % 4) as f32 * 4.0;
        if x + wide > right {
            return drawing;
        }
        let high = tall * (0.7 + (odd % 5) as f32 * 0.07);
        let colour = colours[(at * 5 + mix) % colours.len()];
        if odd == 6 {
            // One leans on its neighbour.
            let book = solid(x + 4.0, y - high, wide, high, 2.0, colour);
            drawing += &format!(r#"<g transform="rotate(-9 {x} {y})">{book}</g>"#);
            x += 14.0;
        } else {
            drawing += &solid(x, y - high, wide, high, 2.0, colour);
            let band = light(colour, 0.5);
            drawing += &rect(x + 2.0, y - high + 10.0, wide - 4.0, 4.0, 0.0, &band);
            if odd.is_multiple_of(3) {
                drawing += &rect(x + 2.0, y - 18.0, wide - 4.0, 7.0, 0.0, &band);
            }
        }
        x += wide + 1.0;
        at += 1;
    }
}

/// The colours of an empty room.
pub struct Shell {
    pub wall: &'static str,
    pub low: &'static str,
    pub trim: &'static str,
    pub floor: &'static str,
    /// One tile of the wallpaper. It must fit the span: 60, 80, 100 or 120.
    pub paper: (f32, String),
}

/// Paints a room: its wall with what is `behind` the glass cut out of it, `far`
/// flat against it, the skirting and floor, then
/// what stands `near`. A little haze over it all keeps it behind the game.
pub fn room(shell: &Shell, glass: &str, behind: &str, far: &str, near: &str) -> String {
    let Shell {
        wall,
        low,
        trim,
        floor,
        paper: (tile, paper),
    } = shell;
    let (high, bright) = (mix(wall, low, 0.55), light(wall, 0.2));
    let boards: String = (0..5_u8)
        .map(|row| {
            let y = FLOOR + 6.0 + f32::from(row) * f32::from(row + 4) * 4.6;
            let next = FLOOR + 6.0 + f32::from(row + 1) * f32::from(row + 5) * 4.6;
            let line = rect(0.0, y, SPAN, 2.5, 0.0, &dark(floor, 0.32));
            let joins: String = (0..4_u8)
                .map(|join| {
                    let x = f32::from(join) * 300.0 + f32::from(row * 7 % 5) * 55.0 + 20.0;
                    rect(x, y, 2.5, next - y, 0.0, &dark(floor, 0.32))
                })
                .collect();
            line + &joins
        })
        .collect();
    let bottom = TOP + TALL;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SPAN}" height="{TALL}">{DEFS}
<linearGradient id="wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{high}"/><stop offset="0.4" stop-color="{wall}"/><stop offset="1" stop-color="{bright}"/></linearGradient>
<pattern id="paper" width="{tile}" height="{tile}" patternUnits="userSpaceOnUse">{paper}</pattern>
<linearGradient id="floor" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>
<mask id="walls" maskUnits="userSpaceOnUse" x="0" y="{TOP}" width="{SPAN}" height="{TALL}"><rect y="{TOP}" width="{SPAN}" height="{TALL}" fill="#FFF"/>{glass}</mask>
<g transform="translate(0 {})"><g mask="url(#walls)">
<rect y="{TOP}" width="{SPAN}" height="{TALL}" fill="url(#wall)"/><rect y="{TOP}" width="{SPAN}" height="{TALL}" fill="url(#paper)"/>
<rect y="0" width="{SPAN}" height="120" fill="url(#fall)"/>
<rect y="{TOP}" width="{SPAN}" height="44" fill="{}"/><rect y="-8" width="{SPAN}" height="9" fill="{trim}"/><rect y="1" width="{SPAN}" height="5" fill="{}"/>
{behind}</g>{far}
<rect y="{}" width="{SPAN}" height="170" fill="url(#rise)"/>
<rect y="{}" width="{SPAN}" height="38" fill="{}"/><rect y="{}" width="{SPAN}" height="5" fill="{}"/><rect y="{}" width="{SPAN}" height="5" fill="{}"/>
<rect y="{FLOOR}" width="{SPAN}" height="{}" fill="url(#floor)"/>{boards}<rect y="{FLOOR}" width="{SPAN}" height="26" fill="url(#fall)"/>
{near}
<rect y="{TOP}" width="{SPAN}" height="{TALL}" fill="{wall}" opacity="0.15" mask="url(#walls)"/>
</g></svg>"##,
        light(floor, 0.12),
        dark(floor, 0.35),
        -TOP,
        mix(trim, low, 0.35),
        dark(trim, 0.35),
        FLOOR - 170.0,
        FLOOR - 38.0,
        mix(trim, wall, 0.25),
        FLOOR - 38.0,
        light(trim, 0.5),
        FLOOR - 28.0,
        dark(trim, 0.22),
        bottom - FLOOR,
    )
}
