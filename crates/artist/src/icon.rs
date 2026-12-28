//! The icon for the app menu: a ball of wool on a rounded square.

use crate::wool;

/// The wool's greys, and what they become in mulberry.
const DYE: [(&str, &str); 4] = [
    ("#CFCFCF", "#BC557D"),
    ("stroke=\"#FFFFFF\"", "stroke=\"#E58BAE\""),
    ("#3A3040", "#5A2039"),
    ("#555", "#5A2039"),
];

pub fn draw() -> String {
    let ball = DYE.iter().fold(wool::draw(0), |ball, (grey, colour)| {
        ball.replace(grey, colour)
    });
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128"><rect x="6" y="6" width="116" height="116" rx="28" fill="#8054AD" stroke="#0E0810" stroke-width="4"/><path d="M92 90Q112 98 104 112" fill="none" stroke="#0E0810" stroke-width="9" stroke-linecap="round"/><path d="M92 90Q112 98 104 112" fill="none" stroke="#E58BAE" stroke-width="4" stroke-linecap="round"/><g transform="translate(16 14)">{ball}</g></svg>
"##
    )
}
