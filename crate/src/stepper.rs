//! NEMA stepper motors: square body with chamfered corners, pilot boss, shaft with an optional
//! D-flat and the four mounting holes. The motor stands on its back face, shaft up.

use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, SUFFIX, Step, block_step, boolean, choice, cylinder_step,
    extruded_profile, field, number, object, polygon, round,
};

/// How far the D-flat goes into the shaft, and its longest length.
pub const FLAT_DEPTH: f64 = 0.5;
pub const FLAT_LENGTH: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nema {
    pub id: &'static str,
    pub name: &'static str,
    pub face: f64,
    pub hole_spacing: f64,
    pub hole_diameter: f64,
    /// Depth of the tapped holes; `None` for holes through the flange.
    pub hole_depth: Option<f64>,
    /// Leg of the 45° corner chamfer.
    pub chamfer: f64,
    pub pilot_diameter: f64,
    pub pilot_height: f64,
    pub shaft_diameter: f64,
    /// Shaft length measured from the mounting face.
    pub shaft_length: f64,
    pub body_length: f64,
}

pub const MOTORS: &[Nema] = &[
    Nema {
        id: "nema-14",
        name: "NEMA 14 stepper",
        face: 35.2,
        hole_spacing: 26.0,
        hole_diameter: 3.0,
        hole_depth: Some(3.5),
        chamfer: 3.0,
        pilot_diameter: 22.0,
        pilot_height: 2.0,
        shaft_diameter: 5.0,
        shaft_length: 20.0,
        body_length: 34.0,
    },
    Nema {
        id: "nema-17",
        name: "NEMA 17 stepper",
        face: 42.3,
        hole_spacing: 31.0,
        hole_diameter: 3.0,
        hole_depth: Some(4.5),
        chamfer: 4.0,
        pilot_diameter: 22.0,
        pilot_height: 2.0,
        shaft_diameter: 5.0,
        shaft_length: 24.0,
        body_length: 40.0,
    },
    Nema {
        id: "nema-23",
        name: "NEMA 23 stepper",
        face: 56.4,
        hole_spacing: 47.14,
        hole_diameter: 5.0,
        hole_depth: None,
        chamfer: 5.0,
        pilot_diameter: 38.1,
        pilot_height: 1.6,
        shaft_diameter: 6.35,
        shaft_length: 21.0,
        body_length: 56.0,
    },
];

pub const SHAFTS: &[&str] = &["standard", "5", "6.35", "8"];

pub fn ids() -> Vec<&'static str> {
    MOTORS.iter().map(|m| m.id).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub motor: &'static Nema,
    pub body_length: f64,
    pub shaft_diameter: f64,
    pub shaft_length: f64,
    pub d_flat: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    object(params)?;
    let id = choice(params, "preset", "nema-17", &ids())?;
    let motor = MOTORS
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| field("preset", "is not a known motor"))?;
    let body = number(params, "body_length", 0.0, (0.0, 150.0))?;
    let body_length = if body == 0.0 {
        motor.body_length
    } else if body < 15.0 {
        return Err(field(
            "body_length",
            "must be 0 (standard) or at least 15 mm",
        ));
    } else {
        body
    };
    let shaft = choice(params, "shaft", "standard", SHAFTS)?;
    let shaft_diameter = if shaft == "standard" {
        motor.shaft_diameter
    } else {
        shaft
            .parse()
            .map_err(|_| field("shaft", "is not a number"))?
    };
    let length = number(params, "shaft_length", 0.0, (0.0, 60.0))?;
    let shaft_length = if length == 0.0 {
        motor.shaft_length
    } else if length < motor.pilot_height + 3.0 {
        return Err(field(
            "shaft_length",
            format!(
                "must be 0 (standard) or at least {} mm",
                motor.pilot_height + 3.0
            ),
        ));
    } else {
        length
    };
    if let Some(depth) = motor.hole_depth
        && depth >= body_length
    {
        return Err(field(
            "body_length",
            "must be longer than the mounting holes are deep",
        ));
    }
    let d_flat = boolean(params, "d_flat", true)?;
    Ok(Request {
        motor,
        body_length,
        shaft_diameter,
        shaft_length,
        d_flat,
    })
}

impl Request {
    pub fn body_name(&self) -> String {
        format!("{} {SUFFIX}", self.motor.name)
    }

    pub fn flat_length(&self) -> f64 {
        FLAT_LENGTH.min(self.shaft_length - self.motor.pilot_height - 1.0)
    }

    /// The body's outline: a square with 45° chamfered corners, from (`x`, `y`).
    pub fn outline(&self, x: f64, y: f64) -> [[f64; 2]; 8] {
        let s = self.motor.face;
        let c = self.motor.chamfer;
        [
            [x + c, y],
            [x + s - c, y],
            [x + s, y + c],
            [x + s, y + s - c],
            [x + s - c, y + s],
            [x + c, y + s],
            [x, y + s - c],
            [x, y + c],
        ]
    }

    pub fn hole_centres(&self, cx: f64, cy: f64) -> [[f64; 2]; 4] {
        let h = self.motor.hole_spacing / 2.0;
        [
            [cx - h, cy - h],
            [cx + h, cy - h],
            [cx + h, cy + h],
            [cx - h, cy + h],
        ]
    }

    pub fn total_height(&self) -> f64 {
        round(self.body_length + self.shaft_length.max(self.motor.pilot_height))
    }

    #[cfg(test)]
    pub fn volume(&self) -> f64 {
        let m = self.motor;
        let body = (m.face * m.face - 2.0 * m.chamfer * m.chamfer) * self.body_length;
        let depth = m.hole_depth.unwrap_or(self.body_length);
        let holes = 4.0 * crate::common::circle_area(m.hole_diameter) * depth;
        let pilot = crate::common::circle_area(m.pilot_diameter) * m.pilot_height;
        let shaft =
            crate::common::circle_area(self.shaft_diameter) * (self.shaft_length - m.pilot_height);
        let flat = if self.d_flat {
            let r = self.shaft_diameter / 2.0;
            let a = r - FLAT_DEPTH;
            (r * r * (a / r).acos() - a * (r * r - a * a).sqrt()) * self.flat_length()
        } else {
            0.0
        };
        body - holes + pilot + shaft - flat
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let m = r.motor;
    let name = r.body_name();
    let half = m.face / 2.0;
    let (cx, cy) = (round(origin_x + half), round(half));
    let l = r.body_length;
    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        0.0,
        polygon(&r.outline(origin_x, 0.0)),
        l,
        &name,
    ));
    let (z0, depth) = match m.hole_depth {
        Some(d) => (l - d, d + OVERRUN),
        None => (-OVERRUN, l + 2.0 * OVERRUN),
    };
    for p in r.hole_centres(cx, cy) {
        out.push(cylinder_step(
            0,
            false,
            &name,
            [p[0], p[1], z0],
            m.hole_diameter,
            depth,
            None,
            "cut",
        ));
    }
    out.push(cylinder_step(
        0,
        false,
        &name,
        [cx, cy, l],
        m.pilot_diameter,
        m.pilot_height,
        None,
        "join",
    ));
    out.push(cylinder_step(
        0,
        false,
        &name,
        [cx, cy, l],
        r.shaft_diameter,
        r.shaft_length,
        None,
        "join",
    ));
    if r.d_flat {
        let sr = r.shaft_diameter / 2.0;
        let top = l + r.shaft_length;
        let flat = Block::new(
            [
                cx + sr - FLAT_DEPTH,
                cy - sr - OVERRUN,
                top - r.flat_length(),
            ],
            [cx + sr + OVERRUN, cy + sr + OVERRUN, top + OVERRUN],
        );
        out.push(block_step(0, false, &name, &flat, "cut"));
    }
    out
}

pub fn reply(r: &Request, body: &str, origin_x: f64) -> Value {
    let half = r.motor.face / 2.0;
    let holes: Vec<Value> = r
        .hole_centres(round(origin_x + half), round(half))
        .iter()
        .map(|p| json!([round(p[0]), round(p[1])]))
        .collect();
    json!({
        "body": body,
        "preset": r.motor.id,
        "face": r.motor.face,
        "body_length": r.body_length,
        "shaft_diameter": r.shaft_diameter,
        "shaft_length": r.shaft_length,
        "d_flat": r.d_flat,
        "total_height": r.total_height(),
        "hole_spacing": r.motor.hole_spacing,
        "mounting_holes": holes,
        "notes": ["The motor stands on its back face on Z = 0 with the shaft up; the shaft length counts from the mounting face."],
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
        for m in MOTORS {
            assert!(
                m.face > 0.0
                    && m.hole_spacing > 0.0
                    && m.hole_diameter > 0.0
                    && m.body_length > 0.0
            );
            assert!(
                m.pilot_diameter < m.hole_spacing,
                "{} pilot reaches the holes",
                m.id
            );
            assert!(m.shaft_diameter < m.pilot_diameter && m.shaft_length > m.pilot_height);
            // Holes inside the face and clear of the corner chamfer.
            let edge = (m.face - m.hole_spacing) / 2.0;
            let r = m.hole_diameter / 2.0;
            assert!(edge > r, "{} holes leave the face", m.id);
            assert!(
                (2.0 * edge - m.chamfer) / std::f64::consts::SQRT_2 > r,
                "{} chamfer cuts a hole",
                m.id
            );
            // Holes clear of the pilot boss.
            let to_hole = m.hole_spacing / 2.0 * std::f64::consts::SQRT_2;
            assert!(to_hole - r > m.pilot_diameter / 2.0);
        }
    }

    #[test]
    fn nema_17_defaults() {
        let r = request(&json!({})).unwrap();
        assert_eq!(
            (r.body_length, r.shaft_diameter, r.shaft_length, r.d_flat),
            (40.0, 5.0, 24.0, true)
        );
        assert_eq!(r.body_name(), "NEMA 17 stepper (reference, do not print)");
        assert_eq!(r.total_height(), 64.0);
        assert_eq!(r.flat_length(), 15.0);
        let s = steps(&r, 0.0);
        assert_eq!(s.len(), 4 + 4 + 2 + 1);
        assert_eq!(s[1].params["points"][0], json!([4.0, 0.0]));
        assert_eq!(s[4].params["base"], json!([5.65, 5.65, 35.5]));
        assert_eq!(s[4].params["height"], json!(5.0));
        let flat = &s[10].params;
        assert_eq!(flat["corner"], json!([23.15, 18.15, 49.0]));
    }

    #[test]
    fn nema_23_has_through_holes_and_shaft_options() {
        let r = request(
            &json!({"preset": "nema-23", "shaft": "8", "d_flat": false, "body_length": 76}),
        )
        .unwrap();
        assert_eq!((r.shaft_diameter, r.body_length), (8.0, 76.0));
        let s = steps(&r, 0.0);
        assert_eq!(s.len(), 4 + 4 + 2);
        assert_eq!(s[4].params["base"][2], json!(-0.5));
        assert_eq!(s[4].params["height"], json!(77.0));
        let short = request(&json!({"preset": "nema-14", "shaft_length": 6})).unwrap();
        assert_eq!(short.flat_length(), 3.0);
    }

    #[test]
    fn volume_takes_off_the_d_flat() {
        let with = request(&json!({})).unwrap().volume();
        let without = request(&json!({"d_flat": false})).unwrap().volume();
        assert!(without > with && without - with < crate::common::circle_area(5.0) * 15.0 / 4.0);
    }

    #[test]
    fn bad_input_is_refused() {
        assert!(request(&json!({"preset": "nema-34"})).is_err());
        assert!(request(&json!({"shaft": "10"})).is_err());
        assert!(request(&json!({"body_length": 10})).is_err());
        assert!(request(&json!({"body_length": 151})).is_err());
        assert!(request(&json!({"shaft_length": 2})).is_err());
        assert!(request(&json!({"shaft_length": 61})).is_err());
        assert!(request(&json!({"d_flat": "no"})).is_err());
    }
}
