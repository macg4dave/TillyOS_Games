//! The attic at sunset, full of old things. The bulb hangs nearer by.

use super::brush::*;

const BEAM: &str = "#8F6040";
const CARD: &str = "#C8955F";

pub fn wall() -> String {
    let shell = Shell {
        wall: "#D9A878",
        low: "#94643F",
        trim: "#C08A5A",
        floor: "#A06C48",
        // Boards from floor to ceiling, with a knot here and there.
        paper: (
            120.0,
            faint(
                0.55,
                &(rect(0.0, 0.0, 60.0, 120.0, 0.0, "#CF9C6B")
                    + &rect(0.0, 0.0, 3.0, 120.0, 0.0, "#A87650")
                    + &rect(60.0, 0.0, 3.0, 120.0, 0.0, "#A87650")
                    + &rect(3.0, 0.0, 2.0, 120.0, 0.0, "#EBC398")
                    + &rect(63.0, 0.0, 2.0, 120.0, 0.0, "#EBC398")
                    + &oval(32.0, 40.0, 5.0, 8.0, "#B07C52")
                    + &oval(92.0, 96.0, 4.0, 7.0, "#B07C52")
                    + &stroke("M20 0V120M46 0V120M78 0V120M108 0V120", 1.5, "#C08E60")),
            ),
        ),
    };
    let glass = oval(250.0, 230.0, 116.0, 116.0, GLASS)
        + &rect(244.0, 112.0, 12.0, 236.0, 0.0, "#FFF")
        + &rect(132.0, 224.0, 236.0, 12.0, 0.0, "#FFF")
        + &oval(250.0, 230.0, 15.0, 15.0, "#FFF");
    let behind = sunset() + &round_window();
    let far = beams() + &standing(&shelf());
    let near =
        standing(&boxes()) + &standing(&trunk()) + &standing(&mirror()) + &standing(&gramophone());
    room(&shell, &glass, &behind, &far, &near)
}

fn sunset() -> String {
    glow("sunset", 250.0, 230.0, 330.0, "#FFB070", 0.6)
        + r##"<linearGradient id="low-sun" gradientUnits="userSpaceOnUse" x1="250" y1="200" x2="560" y2="600"><stop offset="0" stop-color="#FFD08A" stop-opacity="0.75"/><stop offset="1" stop-color="#FFB070" stop-opacity="0.12"/></linearGradient><g filter="url(#blur)"><path d="M190 330L350 170L700 470L560 600Z" fill="url(#low-sun)"/></g>"##
}

/// Four panes, like the others.
fn round_window() -> String {
    let trim = "#F3DDBE";
    hung(
        &(ball(250.0, 230.0, 136.0, 136.0, trim)
            + &oval(250.0, 230.0, 120.0, 120.0, &dark(trim, 0.35))),
    ) + &oval(250.0, 230.0, 116.0, 116.0, GLASS)
        + &rect(244.0, 112.0, 12.0, 236.0, 0.0, trim)
        + &rect(132.0, 224.0, 236.0, 12.0, 0.0, trim)
        + &ball(250.0, 230.0, 15.0, 15.0, trim)
}

fn beams() -> String {
    let mut drawing = String::new();
    for x in [470.0, 1104.0] {
        drawing += &standing(
            &(lit(
                &format!("M{} 40L{} 170V206L{} 40Z", x - 104.0, x + 2.0, x - 142.0),
                BEAM,
            ) + &solid(x, 0.0, 38.0, 612.0, 2.0, BEAM)
                + &[90.0, 260.0, 430.0]
                    .map(|y| {
                        stroke(
                            &format!(
                                "M{} {y}Q{} {} {} {}",
                                x + 12.0,
                                x + 18.0,
                                y + 40.0,
                                x + 13.0,
                                y + 90.0
                            ),
                            2.5,
                            "#74492F",
                        )
                    })
                    .concat()
                + &[24.0, 190.0]
                    .map(|y| ball(x + 19.0, y, 5.0, 5.0, "#5E3B2A"))
                    .concat()),
        );
    }
    drawing
        + &rect(0.0, 6.0, super::SPAN, 38.0, 0.0, BEAM)
        + &rect(0.0, 6.0, super::SPAN, 4.0, 0.0, "#B98660")
        + &rect(0.0, 44.0, super::SPAN, 34.0, 0.0, "url(#fall)")
}

fn shelf() -> String {
    let hat = lit("M596 226Q600 184 632 184Q664 184 668 226Z", "#8C5E70")
        + &rect(596.0, 214.0, 72.0, 10.0, 0.0, "#E0B25E")
        + &oval(632.0, 227.0, 58.0, 9.0, "#7A4E60");
    let lantern = stroke("M716 178Q732 150 748 178", 4.0, "#6E5A6C")
        + &solid(712.0, 176.0, 40.0, 11.0, 4.0, "#6E5A6C")
        + &solid(716.0, 187.0, 32.0, 38.0, 4.0, "#FFE0A0")
        + &solid(710.0, 225.0, 44.0, 10.0, 3.0, "#6E5A6C");
    let old = books(
        782.0,
        910.0,
        236.0,
        62.0,
        2,
        &["#A85A50", "#7A7FA8", "#C9A05C", "#6E8F7E"],
    );
    hat + &lantern
        + &old
        + &solid(566.0, 236.0, 366.0, 14.0, 2.0, "#B07C52")
        + &[600.0, 880.0]
            .map(|x| lit(&format!("M{x} 250H{}L{x} 282Z", x + 24.0), BEAM))
            .concat()
}

fn boxes() -> String {
    let carton = |x: f32, y: f32, wide: f32, tall: f32| {
        solid(x, y, wide, tall, 3.0, CARD)
            + &rect(x, y, wide, 12.0, 0.0, &light(CARD, 0.25))
            + &rect(x, y + 12.0, wide, 10.0, 0.0, "url(#fall)")
            + &rect(x + wide / 2.0 - 13.0, y, 26.0, tall * 0.42, 0.0, "#EBD2A8")
    };
    // Something woolly looks out of the open one.
    let wool = ball(652.0, 352.0, 24.0, 24.0, "#C98AA0")
        + &stroke(
            "M632 346Q652 334 674 350M632 356Q654 346 674 360M644 332Q664 344 662 374",
            2.5,
            "#A86880",
        )
        + &ball(694.0, 358.0, 19.0, 19.0, "#7FA8B0")
        + &stroke(
            "M678 352Q694 346 710 358M680 362Q696 354 710 366",
            2.5,
            "#5E8890",
        );
    carton(540.0, 470.0, 176.0, 146.0)
        + &carton(722.0, 500.0, 148.0, 116.0)
        + &wool
        + &lit("M604 368L586 344L620 338L640 368Z", &light(CARD, 0.14))
        + &lit("M738 368L758 342L724 340L706 368Z", &dark(CARD, 0.1))
        + &carton(604.0, 366.0, 134.0, 104.0)
        + &path(
            "M628 566C606 551 608 531 619 531Q626 531 628 539Q630 531 637 531C648 531 650 551 628 566Z",
            "#FBF3E4",
        )
        + &[546.0, 560.0, 574.0]
            .map(|y| rect(744.0, y, 58.0, 6.0, 2.0, &dark(CARD, 0.3)))
            .concat()
}

fn trunk() -> String {
    let (hide, brass) = ("#8C5E5E", "#E0B25E");
    lit("M120 530Q120 474 170 474H350Q400 474 400 530Z", &light(hide, 0.08))
        + &solid(120.0, 528.0, 280.0, 90.0, 6.0, hide)
        + &[158.0, 340.0].map(|x| solid(x, 474.0, 24.0, 144.0, 2.0, &dark(hide, 0.28))).concat()
        + &rect(120.0, 522.0, 280.0, 9.0, 0.0, brass)
        + &solid(240.0, 510.0, 40.0, 42.0, 5.0, brass)
        + &oval(260.0, 528.0, 5.0, 5.0, "#5E3B2A")
        + &rect(258.0, 528.0, 4.0, 13.0, 0.0, "#5E3B2A")
        // An old blanket over one end.
        + &lit("M330 470Q376 464 404 486L412 580Q398 588 386 578Q374 590 362 578Q350 588 338 576Z", "#6E8FA8")
        + &stroke("M337 506L406 504M340 536L409 532", 5.0, "#A8C4D0")
}

fn mirror() -> String {
    let gilt = "#D9AA62";
    solid(916.0, 604.0, 130.0, 14.0, 6.0, BEAM)
        + &solid(924.0, 400.0, 11.0, 210.0, 4.0, BEAM)
        + &solid(1026.0, 400.0, 11.0, 210.0, 4.0, BEAM)
        + &ball(980.0, 442.0, 60.0, 112.0, gilt)
        + &oval(980.0, 442.0, 49.0, 100.0, "#B9C4D0")
        + &faint(
            0.6,
            &path(
                "M946 392L976 344Q996 344 1008 362L940 480Q932 460 934 436Z",
                "#EEF2F6",
            ),
        )
}

fn gramophone() -> String {
    let brass = "#E0B25E";
    stroke("M1078 502Q1090 470 1070 452", 8.0, "#A87E44")
        + &lit(
            "M1074 462Q1034 440 1046 404Q1070 360 1112 384Q1130 420 1074 462Z",
            brass,
        )
        + &format!(
            r#"<g transform="rotate(-32 1080 398)">{}</g>"#,
            oval(1080.0, 396.0, 38.0, 20.0, "#A87E44")
        )
        + &solid(1052.0, 506.0, 80.0, 9.0, 3.0, "#5E3B2A")
        + &solid(1046.0, 514.0, 92.0, 38.0, 4.0, "#8F5546")
        + &solid(1036.0, 552.0, 112.0, 66.0, 4.0, "#B07C52")
}
