//! The trophies for winning, with a cat's face, and the big fish Ruby hands out.
//!
//! Light comes from the upper left, so highlights are never mirrored.

use crate::Failure;
use crate::canvas::paint;
use resvg::tiny_skia::Pixmap;

pub struct Prize {
    /// Where it goes in `assets/pictures`.
    pub file: &'static str,
    /// The size it is designed at, which is also its size in pixels.
    size: (f32, f32),
    svg: fn() -> String,
}

pub const ALL: [Prize; 3] = [
    Prize {
        file: "trophy/dusty.png",
        size: (480.0, 570.0),
        svg: || trophy(&DUSTY),
    },
    Prize {
        file: "trophy/patches.png",
        size: (480.0, 570.0),
        svg: || trophy(&PATCHES),
    },
    Prize {
        file: "big-fish.png",
        size: (720.0, 400.0),
        svg: fish,
    },
];

impl Prize {
    pub fn paint(&self) -> Result<Pixmap, Failure> {
        paint(&(self.svg)(), self.size, self.size.0 as u32)
    }
}

/// What makes a trophy look like one cat and not the other.
struct Face {
    /// The dark and bright ends of the colour of her eyes.
    iris: [&'static str; 2],
    /// Drawn over the gold of her head, inside its outline.
    fur: &'static str,
    /// Colour of the ear on the right of the picture.
    ear: &'static str,
    /// Drawn on top of her head.
    top: &'static str,
    /// Drawn around the stem.
    neck: &'static str,
}

const DUSTY: Face = Face {
    iris: ["#5A1078", "#E95BE2"],
    fur: "",
    ear: "#F2B845",
    top: r##"<path d="M176 112C190 72 226 44 282 46C266 56 260 66 262 78C286 72 308 80 322 100C300 98 288 108 282 130C272 118 262 118 254 144C244 124 232 122 222 142C214 124 200 114 176 112Z" fill="#F2B845" stroke="#0E0810" stroke-width="8" stroke-linejoin="round"/><path d="M198 100C210 76 230 60 256 55" fill="none" stroke="#FFF3C9" stroke-width="6" stroke-linecap="round"/>"##,
    neck: r##"<rect x="194" y="374" width="92" height="24" rx="12" fill="#FFD166" stroke="#0E0810" stroke-width="8"/><path d="M208 383H238" stroke="#FFF3C9" stroke-width="5" stroke-linecap="round"/>"##,
};

/// Placeholder: drawn from code until art/todo/patches-trophy.txt is done.
const PATCHES: Face = Face {
    iris: ["#B5651D", "#FFD659"],
    fur: r##"<path d="M250 90C262 130 250 170 262 214C280 262 330 262 372 236L380 90Z" fill="#8A5A2B"/>"##,
    ear: "#8A5A2B",
    top: "",
    neck: r##"<rect x="190" y="366" width="100" height="26" rx="13" fill="#D92B2B" stroke="#0E0810" stroke-width="8"/><circle cx="240" cy="396" r="18" fill="#F7C43A" stroke="#0E0810" stroke-width="7"/><path d="M225 394H255M240 402V408" stroke="#0E0810" stroke-width="5" stroke-linecap="round"/>"##,
};

fn trophy(face: &Face) -> String {
    let Face {
        iris: [dark, bright],
        fur,
        ear,
        top,
        neck,
    } = face;
    const HEAD: &str = "M240 98C302 96 346 122 358 176C363 198 365 214 362 230Q376 244 396 248Q380 259 364 260Q370 276 384 286Q364 292 344 286C328 328 290 354 240 354C190 354 152 328 136 286Q116 292 96 286Q110 276 116 260Q100 259 84 248Q104 244 118 230C115 214 117 198 122 176C134 122 178 96 240 98Z";
    const EAR: &str = "M126 196C106 136 106 78 124 44Q133 28 150 37C186 56 214 86 226 116Z";
    const EAR_INSIDE: &str = "M140 166C128 124 130 88 141 64C166 78 188 100 200 122Z";
    const EAR_TUFT: &str =
        "M158 150Q160 124 152 108Q170 114 176 126Q178 116 174 104Q194 114 206 130L176 160Z";
    const HANDLES: &str = "M160 332C84 356 32 312 34 250C36 196 82 176 116 204M320 332C396 356 448 312 446 250C444 196 398 176 364 204";
    const STEM: &str = "M204 340H276C266 384 270 408 298 436H182C210 408 214 384 204 340Z";

    let eyes: String = [(186.0, -1.0), (294.0, 1.0)]
        .map(|(x, out)| {
            format!(
                r##"<ellipse cx="{x}" cy="212" rx="35" ry="43" fill="#FAEAEE" stroke="#0E0810" stroke-width="6"/>
<ellipse cx="{iris}" cy="217" rx="25" ry="34" fill="url(#iris)"/><ellipse cx="{iris}" cy="215" rx="12" ry="23" fill="#1E0628"/>
<circle cx="{shine}" cy="199" r="9" fill="#FFF"/>
<path d="M{inner} 184Q{x} 152 {outer} 190L{lash} 180M{outer} 194L{lash} 196" fill="none" stroke="#0E0810" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/>"##,
                iris = x - out * 4.0,
                shine = x - out * 4.0 - 9.0,
                inner = x - out * 26.0,
                outer = x + out * 34.0,
                lash = x + out * 48.0,
            )
        })
        .concat();
    let whiskers: String = [-1.0, 1.0]
        .iter()
        .flat_map(|side| [(244.0, 226.0), (258.0, 256.0), (272.0, 288.0)].map(|ends| (side, ends)))
        .map(|(side, (from, to))| {
            let (root, tip) = (240.0 + side * 88.0, 240.0 + side * 176.0);
            let bend = 240.0 + side * 134.0;
            let middle = (from + to) / 2.0 - 5.0;
            format!(
                r##"<path d="M{root} {}Q{bend} {} {tip} {to}Q{bend} {} {root} {}Z" fill="#FFF" stroke="#0E0810" stroke-width="3" stroke-linejoin="round"/>"##,
                from - 3.0,
                middle - 3.0,
                middle + 3.0,
                from + 3.0,
            )
        })
        .collect();

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="480" height="570">
<linearGradient id="iris" x1="0" y1="0" x2="0" y2="1"><stop offset="0.15" stop-color="{dark}"/><stop offset="1" stop-color="{bright}"/></linearGradient>
<clipPath id="head"><path d="{HEAD}"/></clipPath><clipPath id="stem"><path d="{STEM}"/></clipPath><clipPath id="base"><rect x="112" y="462" width="256" height="94" rx="18"/></clipPath>
<g fill="none" stroke-linecap="round"><path d="{HANDLES}" stroke="#0E0810" stroke-width="40"/><path d="{HANDLES}" stroke="#DE9A2E" stroke-width="21"/><path d="M130 332C80 340 40 304 42 250C44 214 70 198 96 206M330 326C390 344 438 306 438 250C436 214 410 192 380 202" stroke="#FFD166" stroke-width="9"/><path d="M41 238C46 212 64 201 82 201M386 200C394 196 404 197 412 201" stroke="#FFF3C9" stroke-width="5"/></g>
<path d="{STEM}" fill="#DE9A2E"/><path d="M200 336H244C236 390 238 410 246 440H180Z" fill="#FFD166" clip-path="url(#stem)"/><path d="{STEM}" fill="none" stroke="#0E0810" stroke-width="10" stroke-linejoin="round"/>
{neck}
<g stroke="#0E0810" stroke-linejoin="round"><g><path d="{EAR}" fill="#F2B845" stroke-width="10"/><path d="{EAR_INSIDE}" fill="#FB8694" stroke-width="6"/><path d="{EAR_TUFT}" fill="#DE9A2E" stroke="none"/></g><g transform="translate(480 0) scale(-1 1)"><path d="{EAR}" fill="{ear}" stroke-width="10"/><path d="{EAR_INSIDE}" fill="#FB8694" stroke-width="6"/><path d="{EAR_TUFT}" fill="#DE9A2E" stroke="none"/></g></g>
<path d="M121 138C114 100 118 68 131 48" fill="none" stroke="#FFF3C9" stroke-width="6" stroke-linecap="round"/>
<path d="{HEAD}" fill="#DE9A2E"/><g clip-path="url(#head)"><ellipse cx="222" cy="196" rx="146" ry="136" fill="#FFD166"/><path d="M129 214C124 158 160 114 226 108" fill="none" stroke="#FFF3C9" stroke-width="9" stroke-linecap="round"/>{fur}</g><path d="{HEAD}" fill="none" stroke="#0E0810" stroke-width="10" stroke-linejoin="round"/>
{top}
{whiskers}{eyes}
<path d="M210 282Q240 294 270 282C270 316 258 332 240 332C222 332 210 316 210 282Z" fill="#972A33" stroke="#0E0810" stroke-width="6" stroke-linejoin="round"/><path d="M222 319Q240 296 258 319Q250 329 240 329Q230 329 222 319Z" fill="#FB7F8B"/><path d="M217 286L223 301L230 288Z" fill="#FFF"/>
<path d="M200 274Q222 294 240 272Q258 294 280 274" fill="none" stroke="#0E0810" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/><path d="M228 257Q240 251 252 257Q250 268 240 273Q230 268 228 257Z" fill="#FC7C92" stroke="#0E0810" stroke-width="5" stroke-linejoin="round"/>
<rect x="152" y="432" width="176" height="36" rx="12" fill="#DE9A2E" stroke="#0E0810" stroke-width="10"/><path d="M166 445H286" stroke="#FFD166" stroke-width="10" stroke-linecap="round"/>
<g clip-path="url(#base)"><rect x="112" y="462" width="256" height="94" fill="#5F3A87"/><rect x="100" y="450" width="256" height="92" rx="18" fill="#8054AD"/><path d="M126 510V486Q126 475 138 475H214" fill="none" stroke="#BF82B8" stroke-width="7" stroke-linecap="round"/></g><rect x="112" y="462" width="256" height="94" rx="18" fill="none" stroke="#0E0810" stroke-width="10"/>
<g fill="#FFD166" stroke="#0E0810" stroke-width="5"><path d="M240 507C256 507 268 522 264 534C260 545 249 540 240 540C231 540 220 545 216 534C212 522 224 507 240 507Z"/><ellipse cx="210" cy="511" rx="8" ry="10"/><ellipse cx="229" cy="495" rx="8.5" ry="11"/><ellipse cx="251" cy="495" rx="8.5" ry="11"/><ellipse cx="270" cy="511" rx="8" ry="10"/></g>
</svg>"##
    )
}

fn fish() -> String {
    const BODY: &str = "M34 214C66 112 184 62 304 66C408 70 492 122 562 196C494 288 402 344 290 344C168 344 68 298 34 214Z";
    const TAIL: &str = "M524 198C572 132 622 76 676 56Q698 50 692 74C684 104 654 118 662 142Q644 150 640 198Q646 244 664 256C656 282 684 296 692 326Q698 350 674 342C620 320 570 262 524 198Z";
    const BACK_FIN: &str = "M206 92C232 44 300 22 372 32Q362 44 370 54Q404 52 424 72Q416 80 424 90Q448 98 466 128L300 130Z";
    const LOW_FIN: &str =
        "M292 330C312 356 344 376 392 376Q384 362 390 352Q412 350 428 332Q418 322 424 296Z";
    const SIDE_FIN: &str = "M312 222C348 194 404 196 446 226Q428 234 430 246Q436 258 428 268Q412 266 404 278Q360 282 312 222Z";
    let scales: String = [
        (318.0, 128.0),
        (372.0, 146.0),
        (426.0, 168.0),
        (396.0, 108.0),
        (480.0, 196.0),
        (352.0, 300.0),
        (462.0, 240.0),
        (298.0, 178.0),
    ]
    .map(|(x, y)| format!("M{x} {y}q22 16 0 34"))
    .concat();

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="720" height="400">
<linearGradient id="iris" x1="0" y1="0" x2="0" y2="1"><stop offset="0.15" stop-color="#14514F"/><stop offset="1" stop-color="#4FD6CC"/></linearGradient>
<clipPath id="body"><path d="{BODY}"/></clipPath>
<g fill="#D87858" stroke="#0E0810" stroke-width="12" stroke-linejoin="round"><path d="{TAIL}"/><path d="{BACK_FIN}"/><path d="{LOW_FIN}" fill="#B95B45"/></g>
<g fill="none" stroke="#0E0810" stroke-width="7" stroke-linecap="round"><path d="M588 172Q616 136 646 112M592 198H618M588 224Q616 262 644 286M286 58Q298 46 316 44M356 72Q372 64 388 68M340 356Q350 350 356 344"/></g>
<path d="M578 144Q622 92 670 69M230 80Q262 48 318 40" fill="none" stroke="#FFB08A" stroke-width="7" stroke-linecap="round"/>
<path d="{BODY}" fill="#DD7F42"/><g clip-path="url(#body)"><ellipse cx="270" cy="168" rx="286" ry="144" fill="#F9A65A"/><path d="{scales}" fill="none" stroke="#C9682F" stroke-width="7" stroke-linecap="round"/><path d="M58 184C94 118 180 82 290 79" fill="none" stroke="#FFDDA6" stroke-width="12" stroke-linecap="round"/></g><path d="{BODY}" fill="none" stroke="#0E0810" stroke-width="12" stroke-linejoin="round"/>
<path d="M244 116Q292 204 236 296" fill="none" stroke="#0E0810" stroke-width="8" stroke-linecap="round"/>
<path d="{SIDE_FIN}" fill="#D87858" stroke="#0E0810" stroke-width="9" stroke-linejoin="round"/><path d="M344 222Q376 212 408 226M356 242Q380 240 398 252" fill="none" stroke="#0E0810" stroke-width="6" stroke-linecap="round"/>
<ellipse cx="206" cy="238" rx="22" ry="13" fill="#FB8694"/>
<ellipse cx="152" cy="172" rx="42" ry="48" fill="#FAEAEE" stroke="#0E0810" stroke-width="8"/><ellipse cx="145" cy="177" rx="29" ry="37" fill="url(#iris)"/><ellipse cx="144" cy="175" rx="15" ry="25" fill="#0E0810"/><circle cx="133" cy="158" r="10" fill="#FFF"/>
<path d="M112 142Q150 104 192 146" fill="none" stroke="#0E0810" stroke-width="10" stroke-linecap="round"/>
<path d="M74 238Q116 258 158 240C154 276 134 290 114 284C94 278 80 262 74 238Z" fill="#972A33" stroke="#0E0810" stroke-width="8" stroke-linejoin="round"/><path d="M98 268Q120 250 142 268Q130 281 116 279Q106 276 98 268Z" fill="#FB7F8B"/>
</svg>"##
    )
}
