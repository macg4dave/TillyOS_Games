//! Writes the SVG for one frame.

use crate::shape::{P, V, closed};
use std::fmt::Write;

pub const LINE: &str = "#0E0810";
pub const FUR: &str = "#3D2A38";
pub const FUR_LOW: &str = "#2F202C";
pub const FAR_FUR: &str = "#2C1E29";
pub const RIM: &str = "#BF82B8";
pub const RIM_SOFT: &str = "#6B4766";

#[derive(Default)]
pub struct Svg {
    body: String,
    names: u32,
}

/// How a piece of fur is shaded.
#[derive(Clone, Copy)]
pub struct Fur {
    pub near: bool,
    /// Width of the lit edge. 0 for none.
    pub rim: f32,
    /// Width of the line around it.
    pub line: f32,
}

impl Svg {
    fn name(&mut self) -> u32 {
        self.names += 1;
        self.names
    }

    pub fn add(&mut self, markup: &str) {
        self.body.push_str(markup);
    }

    /// Fur lit from the upper left: the shape is filled with the rim colour,
    /// then covered by copies of itself pushed away from the light.
    pub fn fur(&mut self, points: &[P], Fur { near, rim, line }: Fur) {
        let path = closed(points);
        let id = self.name();
        let (top, low) = if near {
            (FUR, FUR_LOW)
        } else {
            (FAR_FUR, "#21161F")
        };
        let (soft, bright) = if near {
            (RIM_SOFT, RIM)
        } else {
            ("#4A3246", RIM_SOFT)
        };
        let _ = write!(
            self.body,
            r##"<linearGradient id="g{id}" x1="0" y1="0" x2="0.25" y2="1"><stop offset="0.35" stop-color="{top}"/><stop offset="1" stop-color="{low}"/></linearGradient>
<clipPath id="c{id}"><path d="{path}"/></clipPath>
<path d="{path}" fill="{top}" stroke="{LINE}" stroke-width="{}" stroke-linejoin="round"/>
<g clip-path="url(#c{id})"><path d="{path}" fill="{bright}"/>
<path d="{path}" fill="{soft}" transform="translate({} {})"/>
<path d="{path}" fill="url(#g{id})" transform="translate({} {})"/></g>"##,
            line * 2.0,
            rim * 0.35,
            rim * 0.6,
            rim * 0.9,
            rim * 1.5,
        );
    }

    /// Draws `inside` so that it fades in downwards between two heights. Limbs
    /// use it to grow out of the body without a line across the top.
    pub fn fading(&mut self, from: f32, to: f32, inside: impl FnOnce(&mut Svg)) {
        let id = self.name();
        let _ = write!(
            self.body,
            r##"<linearGradient id="g{id}" gradientUnits="userSpaceOnUse" x1="0" y1="{from}" x2="0" y2="{to}"><stop offset="0" stop-color="#000"/><stop offset="1" stop-color="#FFF"/></linearGradient>
<mask id="m{id}" maskUnits="userSpaceOnUse" x="-200" y="-200" width="1000" height="1000"><rect x="-200" y="-200" width="1000" height="1000" fill="url(#g{id})"/></mask><g mask="url(#m{id})">"##
        );
        inside(self);
        self.body.push_str("</g>");
    }

    pub fn shape(&mut self, points: &[P], fill: &str, line: f32) {
        let path = closed(points);
        let _ = write!(
            self.body,
            r##"<path d="{path}" fill="{fill}" stroke="{LINE}" stroke-width="{line}" stroke-linejoin="round"/>"##
        );
    }

    /// A curved stroke that is thickest in the middle and pointed at the ends.
    pub fn tapered(&mut self, from: V, bend: V, to: V, width: f32, colour: &str) {
        let out = (to - from).unit().left() * (width * 0.5);
        let (a, b) = (bend + out, bend - out);
        let _ = write!(
            self.body,
            r##"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="{colour}" stroke="{colour}" stroke-width="1.2" stroke-linejoin="round"/>"##,
            from.0, from.1, a.0, a.1, to.0, to.1, b.0, b.1, from.0, from.1
        );
    }

    /// Everything inside is moved and turned together.
    pub fn placed(&mut self, at: V, degrees: f32, scale: V, inside: impl FnOnce(&mut Svg)) {
        let _ = write!(
            self.body,
            r##"<g transform="translate({} {}) rotate({degrees}) scale({} {})">"##,
            at.0, at.1, scale.0, scale.1
        );
        inside(self);
        self.body.push_str("</g>");
    }

    pub fn finish(self, width: f32, height: f32) -> String {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{}</svg>"##,
            self.body
        )
    }
}
