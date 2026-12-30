//! Things around the house: the cat clock, a plant, a mug, some books and a
//! clockwork mouse.
//!
//! Each is designed at the size it is drawn in the games, and painted 1.5 times
//! as large. Things that stand have their foot 2 above the bottom.

use crate::canvas::Still;
use crate::prizes::head;

pub const ALL: [Still; 6] = [
    Still {
        file: "mouse.png",
        size: (96.0, 70.0),
        width: 144,
        svg: mouse,
    },
    Still {
        file: "clock/calm.png",
        size: (170.0, 264.0),
        width: 255,
        svg: || clock(false),
    },
    Still {
        file: "clock/hurry.png",
        size: (170.0, 264.0),
        width: 255,
        svg: || clock(true),
    },
    Still {
        file: "props/plant.png",
        size: (100.0, 104.0),
        width: 150,
        svg: plant,
    },
    Still {
        file: "props/mug.png",
        size: (80.0, 60.0),
        width: 120,
        svg: mug,
    },
    Still {
        file: "props/books.png",
        size: (96.0, 66.0),
        width: 144,
        svg: books,
    },
];

const LINE: &str = "#0E0810";

/// The golds of the trophy, and what they become in Dusty's fur.
const FUR: [(&str, &str); 4] = [
    ("#DE9A2E", "#2C1E29"),
    ("#FFD166", "#3D2A38"),
    ("#F2B845", "#3D2A38"),
    ("#FFF3C9", "#8A5C84"),
];

/// Dusty's head on a round body, with room for the dial at (85, 182). The game
/// draws the dial and the tail, which move. Her pupils grow in a `hurry`.
fn clock(hurry: bool) -> String {
    let face = FUR
        .iter()
        .fold(head(), |face, (gold, fur)| face.replace(gold, fur));
    let face = if hurry {
        face.replace(r#"rx="12" ry="23""#, r#"rx="20" ry="28""#)
    } else {
        face
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="170" height="264">
<circle cx="85" cy="182" r="72" fill="#2C1E29" stroke="{LINE}" stroke-width="4"/><circle cx="82" cy="179" r="66" fill="#3D2A38"/>
<path d="M20 164A68 68 0 0 1 34 136" fill="none" stroke="#8A5C84" stroke-width="3" stroke-linecap="round"/>
<g transform="translate(-1.4 -1.4) scale(0.36)">{face}</g>
</svg>"##
    )
}

fn plant() -> String {
    // Each leaf's tip, and how far its sides bow out, from the back.
    let leaves: String = [
        (20.0, 48.0, 12.0),
        (80.0, 46.0, 12.0),
        (50.0, 12.0, 15.0),
        (33.0, 20.0, 13.0),
        (68.0, 21.0, 13.0),
    ]
    .map(|(x, y, bow)| {
        let (root_x, root_y) = (50.0, 74.0);
        let (middle_x, middle_y) = ((root_x + x) / 2.0, (root_y + y) / 2.0 - 4.0);
        let long = f32::hypot(x - root_x, y - root_y);
        let (side_x, side_y) = ((root_y - y) / long * bow, (x - root_x) / long * bow);
        let leaf = format!(
            "M{root_x} {root_y}Q{} {} {x} {y}Q{} {} {root_x} {root_y}Z",
            middle_x - side_x * 1.4,
            middle_y - side_y * 1.4,
            middle_x + side_x * 1.4,
            middle_y + side_y * 1.4,
        );
        let light = format!(
            "M{root_x} {root_y}Q{} {} {x} {y}Q{middle_x} {middle_y} {root_x} {root_y}Z",
            middle_x - side_x * 1.4,
            middle_y - side_y * 1.4,
        );
        format!(
            r##"<path d="{leaf}" fill="#4B8A2E"/><path d="{light}" fill="#6DB845"/><path d="{leaf}" fill="none" stroke="{LINE}" stroke-width="3.5" stroke-linejoin="round"/>"##
        )
    })
    .concat();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="104">{leaves}
<clipPath id="pot"><path d="M29 72H71L67 100H33Z"/></clipPath>
<path d="M29 72H71L67 100H33Z" fill="#B9A3D0"/><g clip-path="url(#pot)"><path d="M29 72H60L56 100H33Z" fill="#E9DDF3"/><path d="M28 84H72V90H28Z" fill="#8054AD"/></g>
<path d="M29 72H71L67 100H33Z" fill="none" stroke="{LINE}" stroke-width="4" stroke-linejoin="round"/>
<rect x="25" y="64" width="50" height="11" rx="4" fill="#E9DDF3" stroke="{LINE}" stroke-width="4"/><path d="M30 68H54" stroke="#FFF" stroke-width="2.5" stroke-linecap="round"/>
</svg>"##
    )
}

fn mug() -> String {
    const BODY: &str = "M12 13H54V48Q54 56 46 56H20Q12 56 12 48Z";
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="60">
<g fill="none"><path d="M52 22H58Q69 22 69 33Q69 44 58 44H52" stroke="{LINE}" stroke-width="13"/><path d="M52 22H58Q69 22 69 33Q69 44 58 44H52" stroke="#348B85" stroke-width="5.5"/></g>
<clipPath id="body"><path d="{BODY}"/></clipPath>
<path d="{BODY}" fill="#26706B"/><path d="M12 13H45V48Q45 56 37 56H12Z" fill="#3E9C95" clip-path="url(#body)"/><path d="M18 24V44" stroke="#8FD6CF" stroke-width="3.5" stroke-linecap="round"/>
<path d="{BODY}" fill="none" stroke="{LINE}" stroke-width="4" stroke-linejoin="round"/>
<ellipse cx="33" cy="12" rx="21" ry="6" fill="#5B3426" stroke="{LINE}" stroke-width="4"/>
<path d="M34 47C22 39 23 28 29 28Q33 28 34 32Q35 28 39 28C45 28 46 39 34 47Z" fill="#F7F3FA"/>
</svg>"##
    )
}

fn books() -> String {
    // From the bottom: left edge, width, the cover and its light side.
    let books: String = [
        (6.0, 84.0, "#6A4394", "#8E63BC"),
        (13.0, 70.0, "#B95B45", "#E28A6A"),
        (9.0, 78.0, "#26706B", "#46A59E"),
    ]
    .iter()
    .zip([44.0, 26.0, 8.0])
    .map(|((x, wide, cover, light), y)| {
        let pages = x + wide - 24.0;
        format!(
            r##"<rect x="{x}" y="{y}" width="{wide}" height="18" rx="5" fill="{cover}"/><path d="M{} {}H{}" stroke="{light}" stroke-width="5" stroke-linecap="round"/><rect x="{pages}" y="{}" width="24" height="10" fill="#F7F3FA"/><path d="M{} {}H{}" stroke="#C9BBD6" stroke-width="1.5"/><path d="M{} {y}V{}" stroke="#FFD166" stroke-width="3"/><rect x="{x}" y="{y}" width="{wide}" height="18" rx="5" fill="none" stroke="{LINE}" stroke-width="4"/>"##,
            x + 7.0,
            y + 6.0,
            pages - 6.0,
            y + 4.0,
            pages + 3.0,
            y + 9.0,
            x + wide - 3.0,
            x + 13.0,
            y + 18.0,
        )
    })
    .collect();
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="66">{books}</svg>"##)
}

/// Running to the right, on wheels, with a key in its back. The game draws the
/// tail, which waves.
fn mouse() -> String {
    const BODY: &str = "M14 56C10 32 30 20 50 22C70 24 86 40 90 52Q91 57 84 57H18Q14 58 14 56Z";
    let wheels: String = [32.0, 66.0]
        .map(|x| {
            format!(
                r##"<circle cx="{x}" cy="58" r="8" fill="#FFD166" stroke="{LINE}" stroke-width="4"/><circle cx="{x}" cy="58" r="2" fill="{LINE}"/>"##
            )
        })
        .concat();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="70">
<path d="M34 26V14" stroke="{LINE}" stroke-width="9" stroke-linecap="round"/><path d="M34 26V14" stroke="#DE9A2E" stroke-width="3"/>
<g fill="#FFD166" stroke="{LINE}" stroke-width="3.5"><ellipse cx="26" cy="10" rx="8" ry="6"/><ellipse cx="42" cy="10" rx="8" ry="6"/></g>
<clipPath id="body"><path d="{BODY}"/></clipPath>
<path d="{BODY}" fill="#7E8FB0"/><path d="M8 48C6 26 30 14 52 18C70 22 84 36 88 46C60 36 30 38 8 60Z" fill="#A9B8D6" clip-path="url(#body)"/>
<path d="{BODY}" fill="none" stroke="{LINE}" stroke-width="4" stroke-linejoin="round"/>
<circle cx="58" cy="27" r="11" fill="#A9B8D6" stroke="{LINE}" stroke-width="4"/><circle cx="59" cy="28" r="5.5" fill="#F29BB8"/>
<ellipse cx="74" cy="42" rx="3.6" ry="4.6" fill="{LINE}"/><circle cx="73" cy="40" r="1.4" fill="#FFF"/>
<circle cx="90" cy="51" r="4" fill="#F29BB8" stroke="{LINE}" stroke-width="2.5"/>{wheels}
</svg>"##
    )
}
