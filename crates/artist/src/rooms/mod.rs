//! The rooms of the Wool Chase: each one's far wall, what its windows look out
//! on, and what hangs from its ceiling nearer by.
//! Also the window that Patches sits in, in Patches Pop.
//!
//! The walls stay softer than what Dusty runs on and into: middling colours that
//! a black cat stands out from.

mod attic;
mod bedroom;
mod brush;
mod evenings;
mod hanging;
mod kitchen;
mod plant_room;
mod study;
mod views;
mod workshop;

use crate::canvas::Still;

/// A wall repeats after this many pixels, and goes from above the screen to
/// below it, as the screen can shake.
const SPAN: f32 = 1200.0;
const TOP: f32 = -40.0;
const TALL: f32 = 800.0;
const FLOOR: f32 = 610.0;

const fn wall(file: &'static str, svg: fn() -> String) -> Still {
    Still {
        file,
        size: (SPAN, TALL),
        width: 1800,
        svg,
    }
}

const fn view(file: &'static str, svg: fn() -> String) -> Still {
    Still {
        file,
        size: views::SIZE,
        width: 1020,
        svg,
    }
}

const fn hanging(file: &'static str, svg: fn() -> String) -> Still {
    Still {
        file,
        size: hanging::SIZE,
        width: 330,
        svg,
    }
}

const fn evening(file: &'static str, svg: fn() -> String) -> Still {
    Still {
        file,
        size: evenings::SIZE,
        width: 2040,
        svg,
    }
}

/// These fill their pictures to the edge.
pub const SCENES: [Still; 15] = [
    wall("rooms/study.png", study::wall),
    wall("rooms/kitchen.png", kitchen::wall),
    wall("rooms/bedroom.png", bedroom::wall),
    wall("rooms/workshop.png", workshop::wall),
    wall("rooms/plant-room.png", plant_room::wall),
    wall("rooms/attic.png", attic::wall),
    view("views/town.png", views::town),
    view("views/hills.png", views::hills),
    view("views/sea.png", views::sea),
    view("views/garden.png", views::garden),
    view("views/roofs.png", views::roofs),
    evening("evenings/sunset.png", evenings::sunset),
    evening("evenings/dusk.png", evenings::dusk),
    evening("evenings/moonlight.png", evenings::moonlight),
    evening("evenings/snowfall.png", evenings::snowfall),
];

pub const HANGING: [Still; 6] = [
    hanging("hanging/lantern.png", hanging::lantern),
    hanging("hanging/enamel.png", hanging::enamel),
    hanging("hanging/mobile.png", hanging::mobile),
    hanging("hanging/work-light.png", hanging::work_light),
    hanging("hanging/basket.png", hanging::basket),
    hanging("hanging/bulb.png", hanging::bulb),
];
