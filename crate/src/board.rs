//! Single-board computers and microcontroller boards: the PCB with its mounting holes and the
//! main connectors as keep-out blocks.
//!
//! Every preset is drawn in its own frame: the PCB's lower-left corner at the origin, its long
//! side along X, its bottom face on Z = 0. Sizes come from the makers' published mechanical
//! drawings; where a drawing gives only a connector's centre line, the block is a conservative
//! envelope around the part (see the README).

use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, SUFFIX, Step, block_step, boolean, choice, cylinder_step,
    extruded_profile, field, number, object, rectangle, round,
};

pub const CLEARANCE_RANGE: (f64, f64) = (0.0, 5.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    pub x: f64,
    pub y: f64,
    pub d: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub label: &'static str,
    /// [x0, y0, z0, x1, y1, z1] in the preset's frame.
    pub at: [f64; 6],
}

impl Part {
    pub fn block(&self) -> Block {
        let a = self.at;
        Block::new([a[0], a[1], a[2]], [a[3], a[4], a[5]])
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Board {
    pub id: &'static str,
    /// The name the body gets, before the "(reference, do not print)" suffix.
    pub name: &'static str,
    pub length: f64,
    pub width: f64,
    pub thickness: f64,
    pub corner_radius: f64,
    pub holes: &'static [Hole],
    pub parts: &'static [Part],
}

const fn h(x: f64, y: f64, d: f64) -> Hole {
    Hole { x, y, d }
}

const fn p(label: &'static str, at: [f64; 6]) -> Part {
    Part { label, at }
}

const PI_HOLES: [Hole; 4] = [
    h(3.5, 3.5, 2.7),
    h(61.5, 3.5, 2.7),
    h(3.5, 52.5, 2.7),
    h(61.5, 52.5, 2.7),
];

pub const BOARDS: &[Board] = &[
    Board {
        id: "rpi-5",
        name: "Raspberry Pi 5",
        length: 85.0,
        width: 56.0,
        thickness: 1.6,
        corner_radius: 3.0,
        holes: &PI_HOLES,
        parts: &[
            p("USB-C power", [6.7, -1.0, 1.6, 15.7, 7.5, 4.9]),
            p("micro HDMI 0", [22.3, -1.0, 1.6, 29.3, 7.5, 5.1]),
            p("micro HDMI 1", [35.7, -1.0, 1.6, 42.7, 7.5, 5.1]),
            p("Ethernet", [64.0, 2.2, 1.6, 88.0, 18.2, 15.1]),
            p("USB pair (lower)", [70.0, 21.8, 1.6, 87.0, 36.4, 17.6]),
            p("USB pair (upper)", [70.0, 39.7, 1.6, 87.0, 54.3, 17.6]),
            p("40-pin header", [7.1, 49.96, 1.6, 57.9, 55.04, 10.1]),
        ],
    },
    Board {
        id: "rpi-4b",
        name: "Raspberry Pi 4 Model B",
        length: 85.0,
        width: 56.0,
        thickness: 1.6,
        corner_radius: 3.0,
        holes: &PI_HOLES,
        parts: &[
            p("USB-C power", [6.7, -1.0, 1.6, 15.7, 7.5, 4.9]),
            p("micro HDMI 0", [22.5, -1.0, 1.6, 29.5, 7.5, 4.7]),
            p("micro HDMI 1", [36.0, -1.0, 1.6, 43.0, 7.5, 4.7]),
            p("audio jack", [50.0, -2.5, 1.6, 57.0, 11.5, 7.6]),
            p("USB 2.0 pair", [70.0, 1.7, 1.6, 87.1, 16.3, 17.6]),
            p("USB 3.0 pair", [70.0, 19.7, 1.6, 87.1, 34.3, 17.6]),
            p("Ethernet", [65.5, 37.75, 1.6, 88.0, 53.75, 15.1]),
            p("40-pin header", [7.1, 49.96, 1.6, 57.9, 55.04, 10.1]),
        ],
    },
    Board {
        id: "rpi-zero-2w",
        name: "Raspberry Pi Zero 2 W",
        length: 65.0,
        width: 30.0,
        thickness: 1.4,
        corner_radius: 3.0,
        holes: &[
            h(3.5, 3.5, 2.7),
            h(61.5, 3.5, 2.7),
            h(3.5, 26.5, 2.7),
            h(61.5, 26.5, 2.7),
        ],
        parts: &[
            p("mini HDMI", [6.8, -0.5, 1.4, 18.0, 7.6, 4.7]),
            p("micro USB (data)", [37.4, -1.0, 1.4, 45.4, 5.0, 4.1]),
            p("micro USB (power)", [50.0, -1.0, 1.4, 58.0, 5.0, 4.1]),
            p(
                "40-pin header (if fitted)",
                [7.1, 23.96, 1.4, 57.9, 29.04, 9.9],
            ),
        ],
    },
    Board {
        id: "rpi-pico",
        name: "Raspberry Pi Pico",
        length: 51.0,
        width: 21.0,
        thickness: 1.0,
        corner_radius: 0.0,
        holes: &[
            h(2.0, 4.8, 2.1),
            h(2.0, 16.2, 2.1),
            h(49.0, 4.8, 2.1),
            h(49.0, 16.2, 2.1),
        ],
        parts: &[
            p("micro USB", [46.8, 6.5, 1.0, 52.3, 14.5, 3.9]),
            p(
                "pin header row 1 (below)",
                [0.1, 0.34, -8.5, 50.9, 2.88, 0.0],
            ),
            p(
                "pin header row 2 (below)",
                [0.1, 18.12, -8.5, 50.9, 20.66, 0.0],
            ),
        ],
    },
    Board {
        id: "arduino-uno-r3",
        name: "Arduino Uno R3",
        length: 68.58,
        width: 53.34,
        thickness: 1.6,
        corner_radius: 0.0,
        holes: &[
            h(13.97, 2.54, 3.2),
            h(15.24, 50.8, 3.2),
            h(66.04, 7.62, 3.2),
            h(66.04, 35.56, 3.2),
        ],
        parts: &[
            p("USB-B", [-6.6, 32.0, 1.6, 9.7, 43.9, 12.5]),
            p("DC barrel jack", [-1.8, 2.8, 1.6, 12.2, 11.7, 12.6]),
            p("digital headers", [20.06, 49.53, 1.6, 67.3, 52.07, 10.1]),
            p(
                "power and analog headers",
                [25.13, 1.27, 1.6, 64.77, 3.81, 10.1],
            ),
        ],
    },
    Board {
        id: "arduino-nano",
        name: "Arduino Nano",
        length: 43.2,
        width: 18.0,
        thickness: 1.6,
        corner_radius: 0.0,
        holes: &[
            h(1.28, 1.38, 1.8),
            h(41.92, 1.38, 1.8),
            h(1.28, 16.62, 1.8),
            h(41.92, 16.62, 1.8),
        ],
        parts: &[
            p("mini USB", [35.5, 5.15, 1.6, 44.7, 12.85, 5.6]),
            p(
                "pin header row 1 (below)",
                [2.55, 0.11, -8.5, 40.65, 2.65, 0.0],
            ),
            p(
                "pin header row 2 (below)",
                [2.55, 15.35, -8.5, 40.65, 17.89, 0.0],
            ),
        ],
    },
    Board {
        id: "esp32-devkitc",
        name: "ESP32-DevKitC V4",
        length: 48.2,
        width: 27.9,
        thickness: 1.6,
        corner_radius: 0.0,
        holes: &[],
        parts: &[
            p("ESP32-WROOM-32 module", [28.9, 4.95, 1.6, 54.4, 22.95, 4.7]),
            p("micro USB", [-1.0, 10.2, 1.6, 4.5, 17.7, 4.4]),
            p("pin header row 1 (below)", [0.0, 0.0, -8.5, 48.2, 2.5, 0.0]),
            p(
                "pin header row 2 (below)",
                [0.0, 25.4, -8.5, 48.2, 27.9, 0.0],
            ),
        ],
    },
];

pub fn ids() -> Vec<&'static str> {
    BOARDS.iter().map(|b| b.id).collect()
}

pub fn find(id: &str) -> Option<&'static Board> {
    BOARDS.iter().find(|b| b.id == id)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub board: &'static Board,
    pub components: bool,
    pub clearance: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    object(params)?;
    let id = choice(params, "preset", "rpi-5", &ids())?;
    let board = find(&id).ok_or_else(|| field("preset", "is not a known board"))?;
    let components = boolean(params, "components", true)?;
    let clearance = number(params, "keepout_clearance", 0.0, CLEARANCE_RANGE)?;
    Ok(Request {
        board,
        components,
        clearance,
    })
}

/// A connector block grown by `c` on every side except the one on the PCB.
pub fn grown(block: &Block, thickness: f64, c: f64) -> Block {
    let mut b = Block::new(
        [block.min[0] - c, block.min[1] - c, block.min[2]],
        [block.max[0] + c, block.max[1] + c, block.max[2]],
    );
    if block.min[2] >= thickness - 1e-9 {
        b.max[2] += c;
    } else {
        b.min[2] -= c;
    }
    b
}

impl Request {
    pub fn body_name(&self) -> String {
        format!("{} {SUFFIX}", self.board.name)
    }

    /// The connector blocks in the preset's frame, grown by the clearance.
    pub fn blocks(&self) -> Vec<Block> {
        if !self.components {
            return Vec::new();
        }
        self.board
            .parts
            .iter()
            .map(|p| grown(&p.block(), self.board.thickness, self.clearance))
            .collect()
    }

    /// The shift that puts the whole part at X = `origin_x` and Y >= 0.
    pub fn offset(&self, origin_x: f64) -> (f64, f64) {
        let blocks = self.blocks();
        let min_x = blocks.iter().map(|b| b.min[0]).fold(0.0, f64::min);
        let min_y = blocks.iter().map(|b| b.min[1]).fold(0.0, f64::min);
        (round(origin_x - min_x), round(-min_y))
    }

    /// Mounting holes that a grown block covers from above or below.
    pub fn covered_holes(&self) -> usize {
        let blocks = self.blocks();
        self.board
            .holes
            .iter()
            .filter(|h| blocks.iter().any(|b| b.covers_circle(h.x, h.y, h.d)))
            .count()
    }

    #[cfg(test)]
    /// Exact volume while no two blocks overlap (always so without clearance).
    pub fn volume(&self) -> f64 {
        let b = self.board;
        let pcb =
            crate::common::rounded_rect_area(b.length, b.width, b.corner_radius) * b.thickness;
        let holes: f64 = b
            .holes
            .iter()
            .map(|h| crate::common::circle_area(h.d) * b.thickness)
            .sum();
        let parts: f64 = self.blocks().iter().map(Block::volume).sum();
        pcb - holes + parts
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let b = r.board;
    let name = r.body_name();
    let (dx, dy) = r.offset(origin_x);
    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        0.0,
        rectangle([dx, dy], [dx + b.length, dy + b.width], b.corner_radius),
        b.thickness,
        &name,
    ));
    for hole in b.holes {
        out.push(cylinder_step(
            0,
            false,
            &name,
            [hole.x + dx, hole.y + dy, -OVERRUN],
            hole.d,
            b.thickness + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }
    for block in r.blocks() {
        out.push(block_step(0, false, &name, &block.moved(dx, dy), "join"));
    }
    out
}

pub fn reply(r: &Request, body: &str, origin_x: f64) -> Value {
    let b = r.board;
    let (dx, dy) = r.offset(origin_x);
    let holes: Vec<Value> = b
        .holes
        .iter()
        .map(|h| json!({"x": round(h.x + dx), "y": round(h.y + dy), "diameter": h.d}))
        .collect();
    let mut notes = vec![
        "The PCB's bottom face is on Z = 0; connector blocks are keep-out envelopes, not exact shapes."
            .to_string(),
    ];
    if r.components && b.parts.iter().any(|p| p.at[5] <= 0.0) {
        notes.push("The pin headers point down, below Z = 0, as on a breadboard.".to_string());
    }
    let covered = if r.components { r.covered_holes() } else { 0 };
    if covered > 0 {
        notes.push(format!(
            "The keep-out clearance makes a connector block cover {covered} mounting hole(s)."
        ));
    }
    json!({
        "body": body,
        "preset": b.id,
        "pcb": [b.length, b.width, b.thickness],
        "mounting_holes": holes,
        "components": if r.components { b.parts.len() } else { 0 },
        "keepout_clearance": r.clearance,
        "notes": notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_ids_are_unique_and_sizes_positive() {
        let ids = ids();
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[i + 1..].contains(id), "duplicate id {id}");
        }
        for b in BOARDS {
            assert!(
                b.length > 0.0 && b.width > 0.0 && b.thickness > 0.0,
                "{}",
                b.id
            );
            assert!(b.corner_radius >= 0.0 && b.corner_radius < b.width / 2.0);
            for p in b.parts {
                let s = p.block().size();
                assert!(s.iter().all(|v| *v > 0.0), "{} {}", b.id, p.label);
            }
        }
    }

    #[test]
    fn holes_lie_inside_the_pcb() {
        for b in BOARDS {
            for h in b.holes {
                let r = h.d / 2.0;
                assert!(h.d > 0.0);
                assert!(
                    h.x - r > 0.0 && h.x + r < b.length,
                    "{} hole x {}",
                    b.id,
                    h.x
                );
                assert!(
                    h.y - r > 0.0 && h.y + r < b.width,
                    "{} hole y {}",
                    b.id,
                    h.y
                );
            }
        }
    }

    #[test]
    fn connector_blocks_sit_on_the_pcb_and_clear_the_holes() {
        for b in BOARDS {
            let blocks: Vec<Block> = b.parts.iter().map(Part::block).collect();
            for (i, p) in b.parts.iter().enumerate() {
                let k = blocks[i];
                let on_top = (k.min[2] - b.thickness).abs() < 1e-9;
                let below = k.max[2].abs() < 1e-9;
                assert!(on_top || below, "{} {} floats", b.id, p.label);
                // Over the board in plan, so it joins the PCB.
                assert!(
                    k.min[0] < b.length && k.max[0] > 0.0,
                    "{} {}",
                    b.id,
                    p.label
                );
                assert!(k.min[1] < b.width && k.max[1] > 0.0, "{} {}", b.id, p.label);
                for other in &blocks[i + 1..] {
                    assert!(!k.overlaps(other), "{} {} overlaps", b.id, p.label);
                }
                for h in b.holes {
                    assert!(
                        !k.covers_circle(h.x, h.y, h.d),
                        "{} {} covers a hole",
                        b.id,
                        p.label
                    );
                }
            }
        }
    }

    #[test]
    fn pi_boards_follow_the_published_hole_pattern() {
        for id in ["rpi-5", "rpi-4b"] {
            let b = find(id).unwrap();
            assert_eq!((b.length, b.width, b.corner_radius), (85.0, 56.0, 3.0));
            assert_eq!(b.holes[1].x - b.holes[0].x, 58.0);
            assert_eq!(b.holes[2].y - b.holes[0].y, 49.0);
        }
        let uno = find("arduino-uno-r3").unwrap();
        assert!((uno.holes[2].x - 66.04).abs() < 1e-9 && uno.holes.iter().all(|h| h.d == 3.2));
    }

    #[test]
    fn defaults_build_a_pi_5() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.board.id, "rpi-5");
        assert_eq!(r.body_name(), "Raspberry Pi 5 (reference, do not print)");
        let s = steps(&r, 0.0);
        // sketch (3) + extrude + 4 holes + 7 connectors
        assert_eq!(s.len(), 4 + 4 + 7);
        assert_eq!(s[3].command, "solid.extrude");
        assert_eq!(s[1].params["radius"], json!(3.0));
        assert!(s[4..8].iter().all(|x| x.params["operation"] == "cut"));
        assert!(s[8..].iter().all(|x| x.params["operation"] == "join"));
    }

    #[test]
    fn overhanging_connectors_shift_the_board() {
        let r = request(&json!({"preset": "arduino-uno-r3"})).unwrap();
        assert_eq!(r.offset(10.0), (16.6, 0.0));
        let r = request(&json!({"preset": "arduino-uno-r3", "components": false})).unwrap();
        assert_eq!(r.offset(10.0), (10.0, 0.0));
        assert_eq!(steps(&r, 0.0).len(), 4 + 4);
    }

    #[test]
    fn clearance_grows_blocks_away_from_the_pcb() {
        let top = Block::new([0.0, 0.0, 1.6], [2.0, 2.0, 5.0]);
        let g = grown(&top, 1.6, 0.5);
        assert_eq!(g.min, [-0.5, -0.5, 1.6]);
        assert_eq!(g.max, [2.5, 2.5, 5.5]);
        let under = Block::new([0.0, 0.0, -8.5], [2.0, 2.0, 0.0]);
        let g = grown(&under, 1.6, 0.5);
        assert_eq!((g.min[2], g.max[2]), (-9.0, 0.0));
    }

    #[test]
    fn a_large_clearance_is_reported_when_it_covers_holes() {
        let r = request(&json!({"keepout_clearance": 5.0})).unwrap();
        assert!(r.covered_holes() > 0);
        let reply = reply(&r, "x", 0.0);
        assert_eq!(reply["notes"].as_array().unwrap().len(), 2);
        let r = request(&json!({"keepout_clearance": 0.5})).unwrap();
        assert_eq!(r.covered_holes(), 0);
    }

    #[test]
    fn reply_gives_hole_positions_in_model_coordinates() {
        let r = request(&json!({"preset": "rpi-pico"})).unwrap();
        let v = reply(&r, "Pico", 20.0);
        assert_eq!(
            v["mounting_holes"][0],
            json!({"x": 22.0, "y": 4.8, "diameter": 2.1})
        );
        assert_eq!(v["components"], json!(3));
        assert_eq!(v["notes"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn volumes_used_by_the_host_cases() {
        let v = |p: Value| request(&p).unwrap().volume();
        // PCB 85 x 56 x 1.6 with R3 corners, four 2.7 mm holes, seven blocks.
        let pi5 = v(json!({}));
        let pcb = (85.0 * 56.0 - (4.0 - std::f64::consts::PI) * 9.0) * 1.6;
        let holes = 4.0 * std::f64::consts::PI * 1.35 * 1.35 * 1.6;
        assert!(pi5 > pcb - holes);
        assert!((v(json!({"components": false, "preset": "rpi-5"})) - (pcb - holes)).abs() < 1e-6);
        println!("rpi-5 {pi5:.3}");
        println!(
            "arduino-uno-r3 {:.3}",
            v(json!({"preset": "arduino-uno-r3"}))
        );
        println!("esp32-devkitc {:.3}", v(json!({"preset": "esp32-devkitc"})));
    }

    #[test]
    fn bad_input_is_refused() {
        assert!(request(&json!({"preset": "rpi-3"})).is_err());
        assert!(request(&json!({"preset": 5})).is_err());
        assert!(request(&json!({"keepout_clearance": -1.0})).is_err());
        assert!(request(&json!({"keepout_clearance": 5.5})).is_err());
        assert!(request(&json!({"components": "yes"})).is_err());
        assert!(request(&json!("rpi-5")).is_err());
    }
}
