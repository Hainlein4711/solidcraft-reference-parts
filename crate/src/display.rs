//! Display modules: the PCB with its mounting holes and the glass or bezel block on top, with
//! the viewing area as a shallow recess so the module reads the right way round.

use serde_json::{Value, json};

use crate::board::Hole;
use crate::common::{
    Block, OVERRUN, PlanError, SUFFIX, Step, block_step, choice, cylinder_step, field, object,
    round,
};

/// Depth of the viewing-area recess in the top of the glass or bezel block.
pub const WINDOW_DEPTH: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    pub id: &'static str,
    pub name: &'static str,
    /// Length (X), width (Y), thickness.
    pub pcb: [f64; 3],
    pub holes: &'static [Hole],
    /// The glass or bezel block on the PCB: [x0, y0, x1, y1, height above the PCB].
    pub top: [f64; 5],
    /// The viewing area: [x0, y0, x1, y1].
    pub window: [f64; 4],
}

const fn h(x: f64, y: f64, d: f64) -> Hole {
    Hole { x, y, d }
}

pub const DISPLAYS: &[Display] = &[
    Display {
        id: "oled-096",
        name: "0.96 inch OLED module",
        pcb: [27.3, 27.8, 1.2],
        holes: &[
            h(2.0, 2.0, 2.0),
            h(25.3, 2.0, 2.0),
            h(2.0, 25.8, 2.0),
            h(25.3, 25.8, 2.0),
        ],
        top: [0.3, 3.6, 27.0, 22.86, 1.5],
        window: [2.78, 7.8, 24.52, 18.66],
    },
    Display {
        id: "oled-130",
        name: "1.3 inch OLED module",
        pcb: [35.4, 33.5, 1.2],
        holes: &[
            h(2.5, 2.5, 3.0),
            h(32.9, 2.5, 3.0),
            h(2.5, 31.0, 3.0),
            h(32.9, 31.0, 3.0),
        ],
        top: [0.45, 4.5, 34.95, 27.5, 1.5],
        window: [2.99, 8.65, 32.41, 23.35],
    },
    Display {
        id: "lcd-1602",
        name: "16x2 character LCD module",
        pcb: [80.0, 36.0, 1.6],
        holes: &[
            h(2.5, 2.5, 2.5),
            h(77.5, 2.5, 2.5),
            h(2.5, 33.5, 2.5),
            h(77.5, 33.5, 2.5),
        ],
        top: [4.4, 5.9, 75.6, 30.1, 9.5],
        window: [7.0, 10.0, 73.0, 26.0],
    },
    Display {
        id: "lcd-2004",
        name: "20x4 character LCD module",
        pcb: [98.0, 60.0, 1.6],
        holes: &[
            h(2.5, 2.5, 3.0),
            h(95.5, 2.5, 3.0),
            h(2.5, 57.5, 3.0),
            h(95.5, 57.5, 3.0),
        ],
        top: [0.5, 10.0, 97.5, 50.0, 9.5],
        window: [11.0, 17.4, 87.0, 42.6],
    },
    Display {
        id: "tft-28",
        name: "2.8 inch SPI TFT module",
        pcb: [86.0, 50.0, 1.6],
        holes: &[
            h(3.0, 3.0, 3.0),
            h(83.0, 3.0, 3.0),
            h(3.0, 47.0, 3.0),
            h(83.0, 47.0, 3.0),
        ],
        top: [10.0, 0.0, 79.2, 50.0, 4.0],
        window: [15.8, 3.4, 73.4, 46.6],
    },
];

pub fn ids() -> Vec<&'static str> {
    DISPLAYS.iter().map(|d| d.id).collect()
}

impl Display {
    pub fn top_block(&self) -> Block {
        let t = self.top;
        Block::new([t[0], t[1], self.pcb[2]], [t[2], t[3], self.pcb[2] + t[4]])
    }

    pub fn window_block(&self) -> Block {
        let w = self.window;
        let top = self.pcb[2] + self.top[4];
        Block::new(
            [w[0], w[1], top - WINDOW_DEPTH],
            [w[2], w[3], top + OVERRUN],
        )
    }

    #[cfg(test)]
    pub fn volume(&self) -> f64 {
        let [l, w, t] = self.pcb;
        let holes: f64 = self
            .holes
            .iter()
            .map(|h| crate::common::circle_area(h.d) * t)
            .sum();
        let win = self.window;
        l * w * t - holes + self.top_block().volume()
            - (win[2] - win[0]) * (win[3] - win[1]) * WINDOW_DEPTH
    }

    pub fn height(&self) -> f64 {
        round(self.pcb[2] + self.top[4])
    }
}

pub fn request(params: &Value) -> Result<&'static Display, PlanError> {
    object(params)?;
    let id = choice(params, "preset", "lcd-1602", &ids())?;
    DISPLAYS
        .iter()
        .find(|d| d.id == id)
        .ok_or_else(|| field("preset", "is not a known display"))
}

pub fn body_name(d: &Display) -> String {
    format!("{} {SUFFIX}", d.name)
}

pub fn steps(d: &Display, origin_x: f64) -> Vec<Step> {
    let name = body_name(d);
    let [l, w, t] = d.pcb;
    let mut out = vec![block_step(
        0,
        true,
        &name,
        &Block::new([origin_x, 0.0, 0.0], [origin_x + l, w, t]),
        "new",
    )];
    for hole in d.holes {
        out.push(cylinder_step(
            0,
            false,
            &name,
            [origin_x + hole.x, hole.y, -OVERRUN],
            hole.d,
            t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }
    out.push(block_step(
        0,
        false,
        &name,
        &d.top_block().moved(origin_x, 0.0),
        "join",
    ));
    out.push(block_step(
        0,
        false,
        &name,
        &d.window_block().moved(origin_x, 0.0),
        "cut",
    ));
    out
}

pub fn reply(d: &Display, body: &str, origin_x: f64) -> Value {
    let holes: Vec<Value> = d
        .holes
        .iter()
        .map(|h| json!({"x": round(origin_x + h.x), "y": h.y, "diameter": h.d}))
        .collect();
    let win = d.window;
    json!({
        "body": body,
        "preset": d.id,
        "pcb": d.pcb,
        "height": d.height(),
        "viewing_area": [round(win[2] - win[0]), round(win[3] - win[1])],
        "mounting_holes": holes,
        "notes": ["The PCB's bottom face is on Z = 0, the display faces up; parts on the back of the PCB are not drawn."],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_consistent() {
        let ids = ids();
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[i + 1..].contains(id), "duplicate {id}");
        }
        for d in DISPLAYS {
            let [l, w, t] = d.pcb;
            assert!(l > 0.0 && w > 0.0 && t > 0.0, "{}", d.id);
            let top = d.top_block();
            assert!(top.size().iter().all(|v| *v > 0.0), "{}", d.id);
            assert!(
                top.min[0] >= 0.0 && top.max[0] <= l && top.min[1] >= 0.0 && top.max[1] <= w,
                "{} top leaves the PCB",
                d.id
            );
            let win = d.window;
            assert!(
                win[0] > top.min[0]
                    && win[2] < top.max[0]
                    && win[1] > top.min[1]
                    && win[3] < top.max[1],
                "{} window",
                d.id
            );
            assert!(d.top[4] > WINDOW_DEPTH);
            assert_eq!(d.holes.len(), 4);
            for hole in d.holes {
                let r = hole.d / 2.0;
                assert!(
                    hole.x - r > 0.0 && hole.x + r < l && hole.y - r > 0.0 && hole.y + r < w,
                    "{} hole",
                    d.id
                );
                assert!(
                    !top.covers_circle(hole.x, hole.y, hole.d),
                    "{} glass covers a hole",
                    d.id
                );
            }
            assert!(d.volume() > 0.0);
        }
    }

    #[test]
    fn sixteen_by_two_lcd_is_the_default() {
        let d = request(&json!({})).unwrap();
        assert_eq!(d.id, "lcd-1602");
        assert_eq!(
            body_name(d),
            "16x2 character LCD module (reference, do not print)"
        );
        let s = steps(d, 100.0);
        assert_eq!(s.len(), 1 + 4 + 2);
        assert_eq!(s[0].params["corner"], json!([100.0, 0.0, 0.0]));
        assert_eq!(s[6].params["operation"], json!("cut"));
        assert_eq!(s[6].params["height"], json!(0.8));
        assert_eq!(d.height(), 11.1);
        let r = reply(d, "x", 100.0);
        assert_eq!(r["viewing_area"], json!([66.0, 16.0]));
        assert_eq!(r["mounting_holes"][1]["x"], json!(177.5));
    }

    #[test]
    fn bad_input_is_refused() {
        assert!(request(&json!({"preset": "lcd-0802"})).is_err());
        assert!(request(&json!({"preset": null})).is_ok());
        assert!(request(&json!(3)).is_err());
    }
}
