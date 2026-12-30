//! The kitchen in the morning, with breakfast on the go.

use super::brush::*;

const DOOR: &str = "#DDEFE6";
const EDGE: &str = "#7DB5A6";
const COPPER: &str = "#D98F6A";

pub fn wall() -> String {
    let shell = Shell {
        wall: "#9CCFC0",
        low: "#5F9C8C",
        trim: "#F6EBDD",
        floor: "#C08E6A",
        paper: (
            60.0,
            faint(
                0.55,
                &(rect(0.0, 0.0, 60.0, 3.5, 0.0, "#7DB5A6")
                    + &rect(0.0, 0.0, 3.5, 60.0, 0.0, "#7DB5A6")
                    + &rect(4.5, 4.5, 54.0, 2.5, 0.0, "#D9F2E8")
                    + &rect(4.5, 4.5, 2.5, 54.0, 0.0, "#D9F2E8")),
            ),
        ),
    };
    let cream = "#F6EBDD";
    // A short frill along the top of the window.
    let frill: String = (0..8_u8)
        .map(|i| {
            let x = 74.0 + f32::from(i) * 36.0;
            let cloth = if i % 2 == 0 { "#F0A890" } else { "#FBF3E4" };
            rect(x, 78.0, 36.0, 38.0, 0.0, cloth) + &oval(x + 18.0, 116.0, 18.0, 11.0, cloth)
        })
        .collect();
    let frill = frill
        + &rect(74.0, 78.0, 288.0, 16.0, 0.0, "url(#fall)")
        + &solid(62.0, 68.0, 312.0, 12.0, 6.0, COPPER);
    let herbs: String = [(118.0, "#6F9CB5"), (190.0, "#E8A080"), (262.0, "#E0B25E")]
        .map(|(x, colour)| {
            let leaves = [
                (-22.0, -52.0),
                (20.0, -54.0),
                (-10.0, -66.0),
                (11.0, -68.0),
                (0.0, -48.0),
            ];
            leaves
                .map(|(dx, dy)| leaf((x, 392.0), (x + dx, 416.0 + dy), 7.0, "#7DB568"))
                .concat()
                + &pot(x, 416.0, 19.0, 28.0, colour)
        })
        .concat();
    let behind = beam("morning", 98.0, 104.0, "#FFF3C4", 0.62) + &window(98.0, 104.0, cream);
    let far = hung(&frill) + &hung(&herbs) + &standing(&cupboards()) + &hung(&pans());
    let near = standing(&units()) + &standing(&fridge());
    room(&shell, &panes(98.0, 104.0), &behind, &far, &near)
}

fn door(x: f32, y: f32, wide: f32, tall: f32) -> String {
    solid(x, y, wide, tall, 5.0, DOOR)
        + &rect(
            x + 12.0,
            y + 12.0,
            wide - 24.0,
            tall - 24.0,
            3.0,
            &dark(DOOR, 0.16),
        )
        + &rect(
            x + 15.0,
            y + 15.0,
            wide - 28.0,
            tall - 28.0,
            3.0,
            &light(DOOR, 0.3),
        )
}

fn cupboards() -> String {
    let mut drawing = solid(430.0, 60.0, 420.0, 150.0, 4.0, EDGE);
    for i in 0..2_u8 {
        let x = 438.0 + f32::from(i) * 101.0;
        drawing += &door(x, 68.0, 96.0, 134.0);
        let knob = if i == 0 { x + 86.0 } else { x + 10.0 };
        drawing += &ball(knob, 168.0, 6.0, 6.0, COPPER);
    }
    // Open shelves with plates and cups.
    drawing += &rect(642.0, 68.0, 200.0, 134.0, 0.0, &dark(EDGE, 0.4));
    drawing += &rect(642.0, 68.0, 200.0, 26.0, 0.0, "url(#fall)");
    for (i, colour) in ["#F0A890", "#FBF3E4", "#6F9CB5", "#F6D58A"]
        .into_iter()
        .enumerate()
    {
        let x = 666.0 + i as f32 * 42.0;
        drawing +=
            &(ball(x, 108.0, 19.0, 19.0, colour) + &oval(x, 108.0, 11.0, 11.0, &dark(colour, 0.1)));
        let cup = &["#6F9CB5", "#F6D58A", "#F0A890", "#FBF3E4"][i];
        drawing += &stroke(
            &format!("M{} 176H{}V190H{}", x + 10.0, x + 20.0, x + 10.0),
            4.0,
            cup,
        );
        drawing += &solid(x - 14.0, 170.0, 26.0, 26.0, 6.0, cup);
    }
    drawing += &solid(642.0, 128.0, 200.0, 8.0, 0.0, EDGE);
    drawing + &solid(424.0, 206.0, 432.0, 12.0, 3.0, "#F6EBDD")
}

fn pans() -> String {
    let mut drawing = solid(440.0, 262.0, 400.0, 9.0, 4.0, "#F6EBDD");
    for (x, size, colour) in [
        (486.0, 32.0, COPPER),
        (572.0, 25.0, "#6F9CB5"),
        (650.0, 34.0, COPPER),
        (790.0, 28.0, "#E0B25E"),
    ] {
        let y = 330.0 + size;
        drawing += &solid(x - 5.0, 266.0, 10.0, 70.0, 4.0, &dark(colour, 0.3));
        drawing += &ball(x, y, size, size, colour);
        drawing += &oval(x, y, size * 0.76, size * 0.76, &dark(colour, 0.2));
        drawing += &oval(
            x - 2.0,
            y - 2.0,
            size * 0.68,
            size * 0.68,
            &light(colour, 0.16),
        );
    }
    drawing + &stroke("M722 268V330", 6.0, "#C9A27C") + &ball(722.0, 344.0, 14.0, 20.0, "#D9B48C")
}

fn units() -> String {
    let mut drawing = rect(420.0, 482.0, 460.0, 140.0, 0.0, EDGE);
    for i in 0..4_u8 {
        let x = 428.0 + f32::from(i) * 112.0;
        drawing += &door(x, 490.0, 106.0, 118.0);
        drawing += &ball(
            if i % 2 == 0 { x + 94.0 } else { x + 12.0 },
            516.0,
            6.0,
            6.0,
            COPPER,
        );
    }
    drawing += &solid(408.0, 466.0, 484.0, 20.0, 4.0, "#D9A67C");
    // A kettle, jars, a loaf and a bowl of fruit.
    drawing += &stroke("M470 428Q484 382 512 388Q540 382 552 428", 8.0, "#C2553F");
    drawing += &lit("M452 466Q448 412 511 410Q574 412 570 466Z", "#E2735A");
    drawing += &lit("M566 440L598 414L606 422L572 458Z", "#E2735A");
    drawing += &ball(511.0, 406.0, 9.0, 8.0, "#F6EBDD");
    for (x, tall, colour) in [
        (636.0, 64.0, "#E8C28A"),
        (682.0, 50.0, "#C98A6A"),
        (722.0, 40.0, "#A8C48A"),
    ] {
        drawing += &solid(x - 19.0, 466.0 - tall, 38.0, tall, 7.0, "#E6F4F2");
        drawing += &solid(
            x - 15.0,
            466.0 - tall * 0.66,
            30.0,
            tall * 0.66 - 3.0,
            4.0,
            colour,
        );
        drawing += &solid(x - 20.0, 458.0 - tall, 40.0, 11.0, 4.0, COPPER);
    }
    for (x, y, colour) in [
        (792.0, 432.0, "#E2735A"),
        (822.0, 426.0, "#F0B85A"),
        (850.0, 434.0, "#9BBF62"),
    ] {
        drawing += &ball(x, y, 18.0, 17.0, colour);
    }
    drawing
        + &lit(
            "M768 438H874Q866 466 838 466H804Q776 466 768 438Z",
            "#6F9CB5",
        )
}

fn fridge() -> String {
    let mint = "#CFE8DE";
    solid(940.0, 176.0, 200.0, 446.0, 24.0, mint)
        + &rect(940.0, 336.0, 200.0, 5.0, 0.0, &dark(mint, 0.4))
        + &rect(940.0, 341.0, 200.0, 14.0, 0.0, "url(#fall)")
        + &solid(956.0, 256.0, 13.0, 62.0, 6.0, "#F6EBDD")
        + &solid(956.0, 370.0, 13.0, 96.0, 6.0, "#F6EBDD")
        + &hung(
            &(rect(1010.0, 392.0, 76.0, 88.0, 2.0, "#FBF3E4")
                + &path(
                    "M1026 452Q1048 424 1066 452L1078 440V466L1066 456Q1048 478 1026 452Z",
                    "#6F9CB5",
                )
                + &ball(1048.0, 396.0, 7.0, 7.0, "#E2735A")),
        )
        + &ball(1050.0, 226.0, 10.0, 10.0, "#E08E9B")
        + &ball(1088.0, 250.0, 10.0, 10.0, "#E0B25E")
        + &ball(1032.0, 274.0, 10.0, 10.0, "#8C7BC0")
        + &standing(
            &(solid(980.0, 140.0, 110.0, 36.0, 6.0, "#D9B48C")
                + &[148.0, 158.0, 168.0]
                    .map(|y| rect(984.0, y, 102.0, 2.5, 0.0, "#A87E5C"))
                    .concat()),
        )
}
