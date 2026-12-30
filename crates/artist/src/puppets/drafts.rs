//! Simple sheets of parts, drawn from code. They stand in until there are
//! finished ones, and show an image generator what goes where.

/// Sheets are drawn this wide and high, in three rows of three.
pub const SIZE: f32 = 900.0;
const PLACE: usize = 300;
const LINE: &str =
    r##"stroke="#0E0810" stroke-width="6" stroke-linejoin="round" stroke-linecap="round""##;

/// Puts parts, each drawn in a square of 300, on a bright green sheet.
pub fn sheet(parts: &[String]) -> String {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 900"><rect width="900" height="900" fill="#00FF00"/>"##,
    );
    for (at, part) in parts.iter().enumerate() {
        let (x, y) = (at % 3 * PLACE, at / 3 * PLACE);
        svg += &format!(r#"<g transform="translate({x} {y})">{part}</g>"#);
    }
    svg + "</svg>"
}

/// A shape with an outline.
fn shape(path: &str, fill: &str) -> String {
    format!(r#"<path d="{path}" fill="{fill}" {LINE}/>"#)
}

/// A shape in another colour that has marks on it, inside its outline.
fn marked(path: &str, fill: &str, marks: &str) -> String {
    // A name for the outline, as each must have its own.
    let name: usize = path.bytes().map(usize::from).sum();
    format!(
        r##"<clipPath id="c{name}"><path d="{path}"/></clipPath><path d="{path}" fill="{fill}"/><g clip-path="url(#c{name})">{marks}</g><path d="{path}" fill="none" {LINE}/>"##
    )
}

fn plain(path: &str, fill: &str) -> String {
    format!(r#"<path d="{path}" fill="{fill}"/>"#)
}

/// Lines without a fill.
fn lines(path: &str, colour: &str, thick: f32) -> String {
    format!(
        r#"<path d="{path}" fill="none" stroke="{colour}" stroke-width="{thick}" stroke-linecap="round"/>"#
    )
}

const INK: &str = "#0E0810";

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Happy,
    Blink,
    Worried,
    Laugh,
}

const LOOKS: [Look; 4] = [Look::Happy, Look::Blink, Look::Worried, Look::Laugh];

/// Eyes at these places, `wide` and `tall`, in the colours of the iris.
fn eyes(
    look: Look,
    places: [(f32, f32); 2],
    (wide, tall): (f32, f32),
    iris: &str,
    shut: &str,
) -> String {
    let mut svg = String::new();
    for (x, y) in places {
        svg += &match look {
            Look::Blink | Look::Laugh => {
                let rise = if look == Look::Laugh { -tall } else { tall };
                let path = format!("M{} {y}q{wide} {rise} {} 0", x - wide, wide * 2.0);
                lines(&path, shut, 6.0)
            }
            Look::Happy | Look::Worried => format!(
                r##"<ellipse cx="{x}" cy="{y}" rx="{wide}" ry="{tall}" fill="#FAEAEE" stroke="{INK}" stroke-width="4"/>
                <ellipse cx="{}" cy="{y}" rx="{}" ry="{}" fill="{iris}"/>
                <ellipse cx="{}" cy="{y}" rx="{}" ry="{}" fill="{INK}"/>
                <circle cx="{}" cy="{}" r="{}" fill="#FFF"/>"##,
                x + 3.0,
                wide * 0.75,
                tall * 0.92,
                x + 4.0,
                wide * 0.38,
                tall * 0.62,
                x - 3.0,
                y - tall * 0.4,
                wide * 0.28,
            ),
        };
    }
    if look == Look::Worried {
        let [(a, up), (b, _)] = places;
        let up = up - tall - 8.0;
        svg += &lines(
            &format!("M{} {up}l22 -9M{} {}l22 9", a - 14.0, b - 6.0, up - 9.0),
            shut,
            4.0,
        );
    }
    svg
}

/// A mouth, open or shut, with its middle here.
fn mouth(look: Look, x: f32, y: f32, colour: &str) -> String {
    match look {
        Look::Worried => lines(
            &format!("M{} {}q12 -10 24 0", x - 12.0, y + 8.0),
            colour,
            4.0,
        ),
        Look::Blink => lines(
            &format!("M{} {y}q9 10 18 0q9 10 18 0", x - 18.0),
            colour,
            4.0,
        ),
        Look::Happy | Look::Laugh => {
            let tall = if look == Look::Laugh { 40.0 } else { 28.0 };
            format!(
                r##"<path d="M{} {y}q18 7 36 0q-2 {tall} -18 {tall}q-16 0 -18 -{tall}z" fill="#972A33" stroke="{INK}" stroke-width="4" stroke-linejoin="round"/>
                <ellipse cx="{x}" cy="{}" rx="9" ry="6" fill="#FB7F8B"/>"##,
                x - 18.0,
                y + tall * 0.68,
            )
        }
    }
}

struct Coat {
    fur: &'static str,
    shade: &'static str,
    iris: &'static str,
    whiskers: &'static str,
    /// The lines of the face when it is drawn on the fur.
    face: &'static str,
    /// Patches has dark marks and a collar. Dusty is fluffy instead.
    marks: Option<&'static str>,
}

const DUSTY: Coat = Coat {
    fur: "#3D2A38",
    shade: "#2F202B",
    iris: "#A335B0",
    whiskers: "#FFFFFF",
    face: "#BF82B8",
    marks: None,
};

const PATCHES: Coat = Coat {
    fur: "#FFF3E6",
    shade: "#EAD8C8",
    iris: "#F4A925",
    whiskers: "#0E0810",
    face: "#0E0810",
    marks: Some("#383036"),
};

impl Coat {
    fn head(&self, look: Look) -> String {
        let face = "M46 160Q44 84 100 74Q150 62 202 74Q258 84 256 160L276 178L252 184Q236 240 150 240Q66 240 50 184L26 178Z";
        let (left, right) = if look == Look::Worried {
            (
                "M52 128Q8 104 14 88Q30 70 112 84Z",
                "M190 84Q272 70 286 88Q292 104 248 128Z",
            )
        } else {
            (
                "M50 126Q38 34 56 18Q80 14 130 80Z",
                "M172 80Q222 14 244 18Q264 34 252 126Z",
            )
        };
        let (pink_left, pink_right) = if look == Look::Worried {
            (
                "M58 114Q32 100 34 92Q52 86 92 90Z",
                "M208 90Q250 86 266 92Q268 100 242 114Z",
            )
        } else {
            (
                "M62 108Q54 50 64 40Q80 42 110 82Z",
                "M192 82Q222 42 236 40Q246 50 240 108Z",
            )
        };
        let mut svg = String::new();
        if self.marks.is_some() {
            svg += &shape("M88 222Q150 262 214 222L216 240Q150 280 86 240Z", "#D92B2B");
            svg += &format!(r##"<circle cx="152" cy="264" r="14" fill="#F7C43A" {LINE}/>"##);
        }
        let dark = self.marks.unwrap_or(self.fur);
        svg += &shape(left, self.fur);
        svg += &shape(right, dark);
        svg += &plain(pink_left, "#FB8694");
        svg += &plain(pink_right, "#FB8694");
        let marks = self.marks.map_or(String::new(), |dark| {
            plain(
                "M176 60Q168 110 186 150Q200 204 252 190L276 178L256 160V60Z",
                dark,
            )
        });
        svg += &marked(face, self.fur, &marks);
        if self.marks.is_none() {
            // Her fringe, with a lock that flicks up and back.
            svg += &shape(
                "M112 80Q124 38 172 34Q156 48 158 56Q192 58 196 104Q176 84 164 88Q168 104 158 120Q146 90 130 92Q122 98 120 112Q108 100 112 80Z",
                self.fur,
            );
            svg += &lines("M124 72Q134 48 156 42", self.face, 4.0);
        }
        svg += &eyes(
            look,
            [(112.0, 152.0), (206.0, 152.0)],
            (25.0, 30.0),
            self.iris,
            self.face,
        );
        // On her dark patch, a shut eye needs a pale line.
        if self.marks.is_some() && matches!(look, Look::Blink | Look::Laugh) {
            let rise = if look == Look::Laugh { -30 } else { 30 };
            svg += &lines(&format!("M181 152q25 {rise} 50 0"), "#EAD8C8", 5.0);
        }
        svg += &mouth(look, 164.0, 194.0, self.face);
        svg += r##"<path d="M155 176h18q-1 11 -9 12q-8 -1 -9 -12z" fill="#FC7C92"/>"##;
        if look == Look::Happy && self.marks.is_none() {
            svg += &plain("M151 198l8 1l-4 9z", "#FFFFFF");
        }
        svg + &lines(
            "M84 186Q56 184 34 194M86 196Q62 200 44 212M90 206Q72 214 60 228M232 186Q252 184 272 192M230 196Q250 200 264 210M226 206Q240 214 250 226",
            self.whiskers,
            3.0,
        )
    }

    fn long(&self) -> String {
        let outline = "M28 150Q24 102 72 94Q146 84 222 92Q272 96 272 148Q272 204 214 204Q148 196 88 206Q32 206 28 150Z";
        let mut marks = plain("M28 170Q150 178 272 166V220H28Z", self.shade);
        if let Some(dark) = self.marks {
            marks += &plain("M104 80Q108 132 146 130Q186 128 196 80Z", dark);
        }
        marked(outline, self.fur, &marks)
    }

    fn sitting(&self) -> String {
        let outline = "M190 34Q222 60 220 120Q222 160 226 200Q246 236 232 268H78Q50 262 60 206Q74 150 116 112Q130 60 146 34Q168 20 190 34Z";
        let mut marks = plain("M60 240Q150 252 240 236V280H60Z", self.shade);
        if let Some(dark) = self.marks {
            marks += &plain("M60 190Q112 184 124 140Q132 110 112 100L50 150Z", dark);
        }
        let haunch = lines("M110 170Q160 168 164 214Q166 236 152 246", INK, 5.0);
        let foot = shape(
            "M116 268Q104 244 134 242Q176 238 178 256Q178 268 168 268Z",
            self.fur,
        );
        marked(outline, self.fur, &marks)
            + &haunch
            + &foot
            + &lines("M152 256v9M164 256v8", INK, 4.0)
    }

    fn front_leg(&self) -> String {
        shape(
            "M112 118Q108 78 142 76Q176 78 174 118L168 186Q192 190 192 208Q192 224 174 224H128Q112 224 114 204Z",
            self.fur,
        ) + &lines("M160 208v12M174 208v11", INK, 4.0)
    }

    fn back_leg(&self) -> String {
        shape(
            "M98 118Q98 66 142 66Q188 68 186 120Q184 150 166 172L166 188Q192 192 192 210Q192 226 174 226H128Q112 226 114 206L116 178Q98 154 98 118Z",
            self.fur,
        ) + &lines("M160 210v12M174 210v11", INK, 4.0)
    }

    fn tail(&self) -> String {
        match self.marks {
            Some(dark) => marked(
                "M242 134Q160 128 84 124Q58 126 58 150Q58 174 84 174Q160 172 242 166Q254 150 242 134Z",
                self.fur,
                &plain("M50 110H122L112 132L124 150L112 166L120 190H50Z", dark),
            ),
            None => {
                shape(
                    "M242 134Q190 120 150 102Q110 92 82 110Q92 116 94 122Q66 128 52 156Q72 152 84 160Q90 182 124 194Q124 186 130 184Q180 186 242 166Q254 150 242 134Z",
                    self.fur,
                ) + &lines("M212 130Q168 112 132 108", self.face, 4.0)
            }
        }
    }

    fn parts(&self) -> Vec<String> {
        let mut parts: Vec<String> = LOOKS.iter().map(|look| self.head(*look)).collect();
        parts.extend([
            self.long(),
            self.sitting(),
            self.front_leg(),
            self.back_leg(),
            self.tail(),
        ]);
        parts
    }
}

/// The parts of a mascot, in the order that `kit` has them.
pub fn parts(name: &str) -> Vec<String> {
    match name {
        "dusty" => DUSTY.parts(),
        "patches" => PATCHES.parts(),
        _ => ruby(),
    }
}

const HAIR: &str = "#7A2A72";
const SKIN: &str = "#F7BE94";
const TOP: &str = "#7B2A8C";
const JEANS: &str = "#4A5F8F";

fn ruby_head(look: Look) -> String {
    let neck = shape("M132 226h38v46q-19 10 -38 0z", SKIN);
    let bun = shape(
        "M64 110Q52 28 150 28Q246 30 240 120Q240 176 222 206Q80 206 72 190Q60 150 64 110Z",
        HAIR,
    );
    let face = shape(
        "M84 128Q84 84 150 80Q222 84 222 140Q222 214 160 244Q150 248 138 242Q84 210 84 128Z",
        SKIN,
    );
    let fringe = shape(
        "M76 150Q70 60 150 48Q232 56 230 142Q214 122 206 98Q170 122 116 112Q92 122 76 150Z",
        HAIR,
    );
    let hoops = r##"<circle cx="78" cy="200" r="12" fill="none" stroke="#0E0810" stroke-width="10"/><circle cx="78" cy="200" r="12" fill="none" stroke="#E6E6F0" stroke-width="5"/>"##;
    let freckles = r##"<g fill="#D98C66"><circle cx="112" cy="190" r="2.5"/><circle cx="122" cy="195" r="2.5"/><circle cx="192" cy="190" r="2.5"/><circle cx="202" cy="186" r="2.5"/></g>"##;
    let eyes = eyes(
        look,
        [(122.0, 158.0), (190.0, 158.0)],
        (18.0, 23.0),
        "#8E2A2E",
        INK,
    );
    let nose = lines("M160 178q6 8 -2 10", "#C97B55", 4.0);
    bun + &neck
        + &face
        + &eyes
        + freckles
        + &nose
        + &mouth(look, 157.0, 202.0, INK)
        + &fringe
        + hoops
}

fn ruby() -> Vec<String> {
    let mut parts: Vec<String> = LOOKS.iter().map(|look| ruby_head(*look)).collect();
    let body = marked(
        "M130 40Q150 50 170 40L196 50Q214 62 206 104Q194 140 198 170Q216 206 212 244Q150 264 88 244Q84 206 102 170Q106 140 94 104Q86 62 104 50Z",
        TOP,
        &(plain("M126 30H174Q176 74 150 76Q124 74 126 30Z", SKIN)
            + &plain("M70 186Q150 200 230 186V280H70Z", JEANS)
            + &lines("M92 186Q150 200 208 186", INK, 5.0)),
    );
    let arm = shape(
        "M118 66Q120 38 142 38Q164 40 166 66L160 200Q172 214 166 236Q160 262 142 262Q122 260 120 234Q118 216 126 200Z",
        SKIN,
    ) + &lines("M136 240v14M150 240v14", INK, 4.0);
    let shoe = shape(
        "M112 246H164Q196 252 198 274Q198 284 186 284H120Q108 284 110 270Z",
        TOP,
    ) + &plain(
        "M113 274H195Q195 281 186 281H120Q112 281 113 274Z",
        "#FFFFFF",
    );
    let leg = shape(
        "M100 58Q102 20 138 20Q178 22 176 60L166 250Q140 258 112 250Z",
        JEANS,
    ) + &shoe;
    let ponytail = shape(
        "M176 30Q216 40 206 90Q222 130 196 168Q206 214 160 262Q150 276 126 276Q140 256 132 240Q104 250 88 236Q112 222 108 196Q90 190 86 172Q112 164 114 130Q112 60 176 30Z",
        HAIR,
    ) + &lines("M174 60Q180 100 160 140Q168 180 148 216", "#A8479C", 5.0);
    parts.extend([body, arm, leg, ponytail]);
    parts
}
