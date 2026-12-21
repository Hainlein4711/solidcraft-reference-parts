//! Axial fans: a square frame with the standard mounting-hole pattern and the blade circle cut
//! through, optionally with a solid hub held by two struts.

use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, SUFFIX, Step, block_step, boolean, choice, cylinder_step, field,
    object, round,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FanSize {
    pub size: f64,
    /// Centre-to-centre distance of the mounting holes.
    pub hole_spacing: f64,
    pub hole_diameter: f64,
    /// Diameter of the blade circle, cut through the frame.
    pub bore: f64,
    /// Frame thicknesses this size is sold in.
    pub thicknesses: &'static [f64],
}

pub const FANS: &[FanSize] = &[
    FanSize {
        size: 40.0,
        hole_spacing: 32.0,
        hole_diameter: 3.4,
        bore: 38.0,
        thicknesses: &[10.0, 15.0, 20.0],
    },
    FanSize {
        size: 50.0,
        hole_spacing: 40.0,
        hole_diameter: 4.3,
        bore: 48.0,
        thicknesses: &[10.0, 15.0, 20.0],
    },
    FanSize {
        size: 60.0,
        hole_spacing: 50.0,
        hole_diameter: 4.3,
        bore: 57.0,
        thicknesses: &[10.0, 15.0, 20.0, 25.0, 38.0],
    },
    FanSize {
        size: 70.0,
        hole_spacing: 60.0,
        hole_diameter: 4.3,
        bore: 67.0,
        thicknesses: &[15.0, 25.0],
    },
    FanSize {
        size: 80.0,
        hole_spacing: 71.5,
        hole_diameter: 4.3,
        bore: 77.0,
        thicknesses: &[15.0, 20.0, 25.0, 38.0],
    },
    FanSize {
        size: 92.0,
        hole_spacing: 82.5,
        hole_diameter: 4.3,
        bore: 89.0,
        thicknesses: &[15.0, 25.0, 38.0],
    },
    FanSize {
        size: 120.0,
        hole_spacing: 105.0,
        hole_diameter: 4.3,
        bore: 116.0,
        thicknesses: &[15.0, 25.0, 38.0],
    },
    FanSize {
        size: 140.0,
        hole_spacing: 124.5,
        hole_diameter: 4.3,
        bore: 136.0,
        thicknesses: &[25.0, 38.0],
    },
];

pub const SIZE_IDS: &[&str] = &["40", "50", "60", "70", "80", "92", "120", "140"];
pub const THICKNESS_IDS: &[&str] = &["10", "15", "20", "25", "38"];

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub fan: &'static FanSize,
    pub thickness: f64,
    pub hub: bool,
}

pub fn find(size: f64) -> Option<&'static FanSize> {
    FANS.iter().find(|f| (f.size - size).abs() < 1e-9)
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    object(params)?;
    let size = choice(params, "size", "120", SIZE_IDS)?;
    let thickness = choice(params, "thickness", "25", THICKNESS_IDS)?;
    let size: f64 = size.parse().map_err(|_| field("size", "is not a number"))?;
    let thickness: f64 = thickness
        .parse()
        .map_err(|_| field("thickness", "is not a number"))?;
    let fan = find(size).ok_or_else(|| field("size", "is not a fan size"))?;
    if !fan.thicknesses.contains(&thickness) {
        let list: Vec<String> = fan.thicknesses.iter().map(|t| format!("{t}")).collect();
        return Err(field(
            "thickness",
            format!("a {size} mm fan comes {} mm thick", list.join(", ")),
        ));
    }
    let hub = boolean(params, "hub", true)?;
    Ok(Request {
        fan,
        thickness,
        hub,
    })
}

impl Request {
    pub fn body_name(&self) -> String {
        format!("{} x {} mm fan {SUFFIX}", self.fan.size, self.thickness)
    }

    pub fn hub_diameter(&self) -> f64 {
        round((self.fan.size * 0.36).round())
    }

    pub fn strut(&self) -> (f64, f64) {
        // width, height
        (
            round((self.fan.size * 0.04).max(2.0)),
            round((self.thickness * 0.2).max(2.0)),
        )
    }

    /// The two struts from frame to frame across the blade circle, centred on (`cx`, `cy`).
    pub fn struts(&self, cx: f64, cy: f64) -> [Block; 2] {
        let (w, t) = self.strut();
        let reach = self.fan.bore + 1.0;
        [
            Block::centred(cx, cy, reach, w, 0.0, t),
            Block::centred(cx, cy, w, reach, 0.0, t),
        ]
    }

    pub fn hole_centres(&self, cx: f64, cy: f64) -> [[f64; 2]; 4] {
        let s = self.fan.hole_spacing / 2.0;
        [
            [cx - s, cy - s],
            [cx + s, cy - s],
            [cx + s, cy + s],
            [cx - s, cy + s],
        ]
    }

    #[cfg(test)]
    /// Exact volume without the hub (frame, bore and holes).
    pub fn frame_volume(&self) -> f64 {
        let f = self.fan;
        (f.size * f.size
            - crate::common::circle_area(f.bore)
            - 4.0 * crate::common::circle_area(f.hole_diameter))
            * self.thickness
    }
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let f = r.fan;
    let name = r.body_name();
    let c = [round(origin_x + f.size / 2.0), round(f.size / 2.0)];
    let t = r.thickness;
    let mut out = vec![
        block_step(
            0,
            true,
            &name,
            &Block::new([origin_x, 0.0, 0.0], [origin_x + f.size, f.size, t]),
            "new",
        ),
        cylinder_step(
            0,
            false,
            &name,
            [c[0], c[1], -OVERRUN],
            f.bore,
            t + 2.0 * OVERRUN,
            None,
            "cut",
        ),
    ];
    for p in r.hole_centres(c[0], c[1]) {
        out.push(cylinder_step(
            0,
            false,
            &name,
            [p[0], p[1], -OVERRUN],
            f.hole_diameter,
            t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }
    if r.hub {
        for s in r.struts(c[0], c[1]) {
            out.push(block_step(0, false, &name, &s, "join"));
        }
        out.push(cylinder_step(
            0,
            false,
            &name,
            [c[0], c[1], 0.0],
            r.hub_diameter(),
            t,
            None,
            "join",
        ));
    }
    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "size": r.fan.size,
        "thickness": r.thickness,
        "hole_spacing": r.fan.hole_spacing,
        "hole_diameter": r.fan.hole_diameter,
        "blade_circle": r.fan.bore,
        "hub": r.hub,
        "notes": ["The frame lies flat on Z = 0; the blade circle is cut through, the frame's real corner flanges are drawn solid."],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_consistent() {
        for (i, f) in FANS.iter().enumerate() {
            assert_eq!(SIZE_IDS[i].parse::<f64>().unwrap(), f.size);
            assert!(
                FANS[i + 1..].iter().all(|g| g.size != f.size),
                "duplicate {}",
                f.size
            );
            assert!(f.hole_spacing > 0.0 && f.hole_diameter > 0.0 && f.bore > 0.0);
            assert!(!f.thicknesses.is_empty());
            for t in f.thicknesses {
                assert!(THICKNESS_IDS.contains(&format!("{t}").as_str()), "{t}");
            }
            // The bore stays inside the frame, the holes inside the frame and clear of the bore.
            assert!(f.bore < f.size);
            let half = f.hole_spacing / 2.0;
            assert!(
                half + f.hole_diameter / 2.0 < f.size / 2.0,
                "{} holes leave the frame",
                f.size
            );
            let hole_r = half * std::f64::consts::SQRT_2;
            assert!(
                hole_r - f.hole_diameter / 2.0 > f.bore / 2.0,
                "{} holes cut the bore",
                f.size
            );
        }
    }

    #[test]
    fn default_is_a_120_by_25_fan_with_hub() {
        let r = request(&json!({})).unwrap();
        assert_eq!((r.fan.size, r.thickness, r.hub), (120.0, 25.0, true));
        assert_eq!(r.body_name(), "120 x 25 mm fan (reference, do not print)");
        let s = steps(&r, 0.0);
        assert_eq!(s.len(), 2 + 4 + 3);
        assert_eq!(s[2].params["base"], json!([7.5, 7.5, -0.5]));
        assert_eq!(r.hub_diameter(), 43.0);
        assert!(r.frame_volume() > 0.0);
    }

    #[test]
    fn hub_is_held_by_struts_reaching_the_frame() {
        let r = request(&json!({"size": "40", "thickness": "10"})).unwrap();
        let [a, b] = r.struts(20.0, 20.0);
        assert!(a.size()[0] > r.fan.bore && b.size()[1] > r.fan.bore);
        assert!(r.hub_diameter() > r.strut().0);
        let s = steps(
            &request(&json!({"size": "40", "thickness": "10", "hub": false})).unwrap(),
            0.0,
        );
        assert_eq!(s.len(), 6);
    }

    #[test]
    fn thickness_must_exist_for_the_size() {
        assert!(request(&json!({"size": "140", "thickness": "10"})).is_err());
        assert!(request(&json!({"size": "70", "thickness": "20"})).is_err());
        assert!(request(&json!({"size": "100"})).is_err());
        assert!(request(&json!({"size": 120})).is_err());
        assert!(request(&json!({"hub": 1})).is_err());
    }
}
