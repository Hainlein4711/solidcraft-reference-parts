use serde_json::{Value, json};

/// The suffix every created body carries, so nobody prints a placeholder by mistake.
pub const SUFFIX: &str = "(reference, do not print)";

/// How far a cutting tool reaches past the faces it cuts through.
pub const OVERRUN: f64 = 0.5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Field { field: &'static str, reason: String },
}

pub fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: reason.into(),
    }
}

pub fn round(v: f64) -> f64 {
    let r = (v * 1e9).round() / 1e9;
    if r == 0.0 { 0.0 } else { r }
}

pub fn object(params: &Value) -> Result<(), PlanError> {
    if params.is_object() {
        Ok(())
    } else {
        Err(field("params", "must be an object"))
    }
}

pub fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    range: (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field(key, "must be a number"))?;
            if n.is_finite() && n >= range.0 && n <= range.1 {
                Ok(n)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

/// A whole number in `range`; `3.0` counts as 3, `2.5` does not.
pub fn integer(
    params: &Value,
    key: &'static str,
    default: u32,
    range: (u32, u32),
) -> Result<u32, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v
                .as_f64()
                .filter(|n| n.is_finite() && n.fract() == 0.0)
                .ok_or_else(|| field(key, "must be a whole number"))?;
            if n >= f64::from(range.0) && n <= f64::from(range.1) {
                // In range, so the conversion is exact.
                Ok(n as u32)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn boolean(params: &Value, key: &'static str, default: bool) -> Result<bool, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field(key, "must be true or false")),
    }
}

pub fn choice(
    params: &Value,
    key: &'static str,
    default: &str,
    allowed: &[&str],
) -> Result<String, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| field(key, "must be a string"))?;
            if allowed.contains(&s) {
                Ok(s.to_string())
            } else {
                Err(field(
                    key,
                    format!("must be one of: {}", allowed.join(", ")),
                ))
            }
        }
    }
}

pub fn max_x(measure: &Value) -> Option<f64> {
    measure
        .get("bodies")?
        .as_array()?
        .iter()
        .filter_map(|b| b.get("bbox")?.get("max")?.get(0)?.as_f64())
        .reduce(f64::max)
}

/// Where a new part starts on X: 10 mm past everything already in the design.
pub fn origin_x(measure: &Value) -> f64 {
    round(max_x(measure).map(|x| x + 10.0).unwrap_or(0.0))
}

/// An axis-aligned block between two corners, in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Block {
    pub fn new(min: [f64; 3], max: [f64; 3]) -> Self {
        Block { min, max }
    }

    /// A block centred on (`cx`, `cy`) in plan, `sx` by `sy`, from `z0` to `z1`.
    pub fn centred(cx: f64, cy: f64, sx: f64, sy: f64, z0: f64, z1: f64) -> Self {
        Block::new(
            [cx - sx / 2.0, cy - sy / 2.0, z0],
            [cx + sx / 2.0, cy + sy / 2.0, z1],
        )
    }

    pub fn size(&self) -> [f64; 3] {
        [
            self.max[0] - self.min[0],
            self.max[1] - self.min[1],
            self.max[2] - self.min[2],
        ]
    }

    #[cfg(test)]
    pub fn volume(&self) -> f64 {
        let s = self.size();
        s[0] * s[1] * s[2]
    }

    pub fn moved(&self, dx: f64, dy: f64) -> Self {
        Block::new(
            [self.min[0] + dx, self.min[1] + dy, self.min[2]],
            [self.max[0] + dx, self.max[1] + dy, self.max[2]],
        )
    }

    #[cfg(test)]
    /// True when the two blocks share volume (touching faces do not count).
    pub fn overlaps(&self, other: &Block) -> bool {
        (0..3).all(|i| self.min[i] < other.max[i] - 1e-9 && other.min[i] < self.max[i] - 1e-9)
    }

    /// True when a circle of diameter `d` at (`x`, `y`) meets the block's plan footprint.
    pub fn covers_circle(&self, x: f64, y: f64, d: f64) -> bool {
        let r = d / 2.0;
        let nx = x.clamp(self.min[0], self.max[0]);
        let ny = y.clamp(self.min[1], self.max[1]);
        (x - nx).powi(2) + (y - ny).powi(2) < r * r - 1e-9
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub command: &'static str,
    pub params: Value,
    pub part: usize,
    pub creates: bool,
}

/// `part` of a step that acts on no body (a sketch command): the runner adds no `targets`.
pub const NO_BODY: usize = usize::MAX;

/// The command whose reply gives the id later steps refer to with [`sketch_ref`].
pub const SKETCH_CREATE: &str = "sketch.create";

const SKETCH_REF: &str = "$sketch";

fn with_body(mut params: Value, creates: bool, name: &str, op: &str) -> Value {
    if creates {
        params["body_name"] = json!(name);
    } else {
        params["operation"] = json!(op);
    }
    params
}

/// A box from a [`Block`]: a new body named `name` when `creates`, else `op` on part `part`.
pub fn block_step(part: usize, creates: bool, name: &str, b: &Block, op: &str) -> Step {
    let s = b.size();
    let params = json!({
        "length": round(s[0]),
        "width": round(s[1]),
        "height": round(s[2]),
        "corner": b.min.map(round),
    });
    Step {
        command: "solid.box",
        params: with_body(params, creates, name, op),
        part,
        creates,
    }
}

/// A cylinder standing on `base` along `axis` (Z when `None`).
#[allow(clippy::too_many_arguments)]
pub fn cylinder_step(
    part: usize,
    creates: bool,
    name: &str,
    base: [f64; 3],
    diameter: f64,
    height: f64,
    axis: Option<[f64; 3]>,
    op: &str,
) -> Step {
    let mut params = json!({
        "base": base.map(round),
        "diameter": round(diameter),
        "height": round(height),
    });
    if let Some(ax) = axis {
        params["axis"] = json!(ax.map(round));
    }
    Step {
        command: "solid.cylinder",
        params: with_body(params, creates, name, op),
        part,
        creates,
    }
}

fn sketch_step(command: &'static str, params: Value) -> Step {
    Step {
        command,
        params,
        part: NO_BODY,
        creates: false,
    }
}

/// Sketch `index` on the XY plane holding one drawing, then a new body extruded `height` up
/// from Z = `z` and named `name`.
pub fn extruded_profile(index: usize, z: f64, drawing: Step, height: f64, name: &str) -> [Step; 4] {
    [
        sketch_step(SKETCH_CREATE, json!({"plane": "XY", "offset": round(z)})),
        drawing,
        sketch_step("sketch.finish", json!({})),
        Step {
            command: "solid.extrude",
            params: json!({
                "sketch": sketch_ref(index),
                "distance": round(height),
                "operation": "new",
                "body_name": name,
            }),
            part: 0,
            creates: true,
        },
    ]
}

/// A rectangle from `p0` to `p1` with corner radius `radius` (sharp when 0).
pub fn rectangle(p0: [f64; 2], p1: [f64; 2], radius: f64) -> Step {
    if radius > 0.0 {
        sketch_step(
            "sketch.rectangle.rounded",
            json!({"p0": p0.map(round), "p1": p1.map(round), "radius": round(radius)}),
        )
    } else {
        sketch_step(
            "sketch.rectangle.two_point",
            json!({"p0": p0.map(round), "p1": p1.map(round)}),
        )
    }
}

/// A closed polygon through `points`.
pub fn polygon(points: &[[f64; 2]]) -> Step {
    let pts: Vec<[f64; 2]> = points.iter().map(|p| p.map(round)).collect();
    sketch_step("sketch.line", json!({"points": pts, "closed": true}))
}

/// A placeholder for the id of the `index`-th sketch this entry creates (counted from 0).
pub fn sketch_ref(index: usize) -> Value {
    json!({ SKETCH_REF: index })
}

/// The sketch id in a `sketch.create` reply.
pub fn sketch_id(reply: &Value) -> Option<Value> {
    match reply.get("sketch")? {
        id @ (Value::Number(_) | Value::String(_)) => Some(id.clone()),
        _ => None,
    }
}

/// Replaces every [`sketch_ref`] placeholder in `params` with the id of that sketch.
pub fn resolve_sketch_refs(params: &mut Value, sketches: &[Value]) -> Result<(), PlanError> {
    let wanted = params
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get(SKETCH_REF))
        .map(|v| v.as_u64().and_then(|i| usize::try_from(i).ok()));
    match wanted {
        Some(index) => {
            let id = index
                .and_then(|i| sketches.get(i))
                .ok_or_else(|| field("sketch", "refers to a sketch this entry has not made"))?;
            *params = id.clone();
            Ok(())
        }
        None => match params {
            Value::Array(items) => items
                .iter_mut()
                .try_for_each(|v| resolve_sketch_refs(v, sketches)),
            Value::Object(map) => map
                .values_mut()
                .try_for_each(|v| resolve_sketch_refs(v, sketches)),
            _ => Ok(()),
        },
    }
}

#[cfg(test)]
/// Area of a `w` by `h` rectangle whose corners are rounded with radius `r`.
pub fn rounded_rect_area(w: f64, h: f64, r: f64) -> f64 {
    w * h - (4.0 - std::f64::consts::PI) * r * r
}

#[cfg(test)]
pub fn circle_area(d: f64) -> f64 {
    std::f64::consts::PI * d * d / 4.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sketch_refs_are_replaced_with_created_ids() {
        let mut params = json!({"sketch": sketch_ref(1), "distance": 5.0});
        resolve_sketch_refs(&mut params, &[json!(4), json!(7)]).unwrap();
        assert_eq!(params, json!({"sketch": 7, "distance": 5.0}));
        let mut bad = json!({"sketch": sketch_ref(2)});
        assert!(resolve_sketch_refs(&mut bad, &[json!(1)]).is_err());
    }

    #[test]
    fn sketch_id_is_read_from_the_reply() {
        assert_eq!(sketch_id(&json!({"sketch": 3})), Some(json!(3)));
        assert_eq!(sketch_id(&json!({"name": "Sketch2"})), None);
    }

    #[test]
    fn integer_accepts_whole_numbers_only() {
        let p = json!({"n": 3.0, "f": 2.5, "s": "3", "big": 99, "neg": -1});
        assert_eq!(integer(&p, "n", 1, (1, 24)), Ok(3));
        assert_eq!(integer(&p, "missing", 5, (1, 24)), Ok(5));
        assert!(integer(&p, "f", 1, (1, 24)).is_err());
        assert!(integer(&p, "s", 1, (1, 24)).is_err());
        assert!(integer(&p, "big", 1, (1, 24)).is_err());
        assert!(integer(&p, "neg", 1, (1, 24)).is_err());
    }

    #[test]
    fn number_rejects_out_of_range_and_wrong_types() {
        let p = json!({"a": 1.5, "b": "x", "c": 9.0});
        assert_eq!(number(&p, "a", 0.0, (0.0, 5.0)), Ok(1.5));
        assert!(number(&p, "b", 0.0, (0.0, 5.0)).is_err());
        assert!(number(&p, "c", 0.0, (0.0, 5.0)).is_err());
        assert!(boolean(&json!({"x": 1}), "x", true).is_err());
        assert!(choice(&json!({"x": "nope"}), "x", "a", &["a"]).is_err());
        assert!(object(&json!([1])).is_err());
    }

    #[test]
    fn origin_is_ten_mm_past_existing_bodies() {
        let m = json!({"bodies": [{"bbox": {"max": [12.0, 0.0, 0.0]}}, {"bbox": {"max": [30.5, 1.0, 1.0]}}]});
        assert_eq!(origin_x(&m), 40.5);
        assert_eq!(origin_x(&json!({"bodies": []})), 0.0);
    }

    #[test]
    fn block_geometry() {
        let a = Block::centred(10.0, 10.0, 4.0, 2.0, 0.0, 3.0);
        assert_eq!(a.size(), [4.0, 2.0, 3.0]);
        assert!((a.volume() - 24.0).abs() < 1e-9);
        let touching = Block::new([12.0, 9.0, 0.0], [14.0, 11.0, 3.0]);
        assert!(!a.overlaps(&touching));
        assert!(a.overlaps(&touching.moved(-0.5, 0.0)));
        assert!(a.covers_circle(13.0, 10.0, 2.5));
        assert!(!a.covers_circle(14.0, 10.0, 3.0));
    }

    #[test]
    fn areas() {
        assert!((rounded_rect_area(10.0, 10.0, 0.0) - 100.0).abs() < 1e-9);
        assert!(rounded_rect_area(10.0, 10.0, 5.0) - circle_area(10.0) < 1e-9);
    }
}
