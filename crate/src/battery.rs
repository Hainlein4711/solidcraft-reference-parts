//! Battery cells, alone or as a pack in a row or grid: cylindrical cells with their positive
//! terminal nub, coin cells, and the 9 V block with its two snap terminals.

use serde_json::{Value, json};

use crate::common::{
    Block, PlanError, SUFFIX, Step, block_step, choice, cylinder_step, field, integer, number,
    object, round,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Diameter, overall length including the nub, nub diameter, nub height.
    Cylinder {
        d: f64,
        length: f64,
        nub_d: f64,
        nub_h: f64,
    },
    /// Diameter, height.
    Coin { d: f64, h: f64 },
    /// Width, depth, overall height including the terminals, terminal height, terminal
    /// spacing, negative and positive terminal diameters.
    Block {
        w: f64,
        depth: f64,
        height: f64,
        term_h: f64,
        spacing: f64,
        neg_d: f64,
        pos_d: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub id: &'static str,
    pub name: &'static str,
    pub shape: Shape,
}

pub const CELLS: &[Cell] = &[
    Cell {
        id: "18650",
        name: "18650 cell",
        shape: Shape::Cylinder {
            d: 18.5,
            length: 65.0,
            nub_d: 8.0,
            nub_h: 1.0,
        },
    },
    Cell {
        id: "21700",
        name: "21700 cell",
        shape: Shape::Cylinder {
            d: 21.2,
            length: 70.0,
            nub_d: 9.0,
            nub_h: 1.0,
        },
    },
    Cell {
        id: "14500",
        name: "14500 / AA cell",
        shape: Shape::Cylinder {
            d: 14.5,
            length: 50.5,
            nub_d: 5.5,
            nub_h: 1.0,
        },
    },
    Cell {
        id: "aaa",
        name: "AAA cell",
        shape: Shape::Cylinder {
            d: 10.5,
            length: 44.5,
            nub_d: 3.8,
            nub_h: 0.8,
        },
    },
    Cell {
        id: "cr2032",
        name: "CR2032 coin cell",
        shape: Shape::Coin { d: 20.0, h: 3.2 },
    },
    Cell {
        id: "cr2025",
        name: "CR2025 coin cell",
        shape: Shape::Coin { d: 20.0, h: 2.5 },
    },
    Cell {
        id: "9v",
        name: "9 V block",
        shape: Shape::Block {
            w: 26.5,
            depth: 17.5,
            height: 48.5,
            term_h: 2.5,
            spacing: 12.7,
            neg_d: 8.0,
            pos_d: 5.8,
        },
    },
];

pub const MAX_COUNT: u32 = 24;

pub fn ids() -> Vec<&'static str> {
    CELLS.iter().map(|c| c.id).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub cell: &'static Cell,
    pub lying: bool,
    pub count: u32,
    pub grid: bool,
    pub columns: u32,
    pub spacing: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    object(params)?;
    let id = choice(params, "preset", "18650", &ids())?;
    let cell = CELLS
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| field("preset", "is not a known cell"))?;
    let lying = choice(params, "orientation", "standing", &["standing", "lying"])? == "lying";
    if lying && matches!(cell.shape, Shape::Coin { .. }) {
        return Err(field(
            "orientation",
            "a coin cell always lies flat: choose standing",
        ));
    }
    let count = integer(params, "count", 1, (1, MAX_COUNT))?;
    let grid = choice(params, "layout", "row", &["row", "grid"])? == "grid";
    let wanted = integer(params, "columns", 0, (0, MAX_COUNT))?;
    let spacing = number(params, "spacing", 0.5, (0.0, 20.0))?;
    let columns = if !grid {
        count
    } else if wanted == 0 {
        // The smallest square-ish grid: as many columns as the square root, rounded up.
        (1..=count).find(|c| c * c >= count).unwrap_or(count)
    } else if wanted > count {
        return Err(field(
            "columns",
            format!("must be at most count ({count}) or 0 for automatic"),
        ));
    } else {
        wanted
    };
    Ok(Request {
        cell,
        lying,
        count,
        grid,
        columns,
        spacing,
    })
}

impl Request {
    pub fn rows(&self) -> u32 {
        self.count.div_ceil(self.columns.max(1))
    }

    /// The cell's bounding box in plan (along X, along Y) and its height.
    pub fn footprint(&self) -> [f64; 3] {
        match (self.cell.shape, self.lying) {
            (Shape::Cylinder { d, length, .. }, false) => [d, d, length],
            (Shape::Cylinder { d, length, .. }, true) => [length, d, d],
            (Shape::Coin { d, h }, _) => [d, d, h],
            (
                Shape::Block {
                    w, depth, height, ..
                },
                false,
            ) => [w, depth, height],
            (
                Shape::Block {
                    w, depth, height, ..
                },
                true,
            ) => [height, w, depth],
        }
    }

    /// The lower-left corner of cell `i` (from 0). Standing cells fill a row along X; lying
    /// cells lie side by side along Y and further rows follow along X.
    pub fn corner(&self, i: u32, origin_x: f64) -> [f64; 2] {
        let f = self.footprint();
        let col = f64::from(i % self.columns.max(1));
        let row = f64::from(i / self.columns.max(1));
        if self.lying {
            [
                origin_x + row * (f[0] + self.spacing),
                col * (f[1] + self.spacing),
            ]
        } else {
            [
                origin_x + col * (f[0] + self.spacing),
                row * (f[1] + self.spacing),
            ]
        }
    }

    pub fn pack_size(&self) -> [f64; 3] {
        let f = self.footprint();
        let (along, across) = (f64::from(self.columns), f64::from(self.rows()));
        let span = |n: f64, size: f64| round(n * size + (n - 1.0) * self.spacing);
        if self.lying {
            [span(across, f[0]), span(along, f[1]), f[2]]
        } else {
            [span(along, f[0]), span(across, f[1]), f[2]]
        }
    }

    pub fn body_name(&self, i: u32) -> String {
        if self.count == 1 {
            format!("{} {SUFFIX}", self.cell.name)
        } else {
            format!("{} {} {SUFFIX}", self.cell.name, i + 1)
        }
    }

    #[cfg(test)]
    pub fn cell_volume(&self) -> f64 {
        match self.cell.shape {
            Shape::Cylinder {
                d,
                length,
                nub_d,
                nub_h,
            } => {
                crate::common::circle_area(d) * (length - nub_h)
                    + crate::common::circle_area(nub_d) * nub_h
            }
            Shape::Coin { d, h } => crate::common::circle_area(d) * h,
            Shape::Block {
                w,
                depth,
                height,
                term_h,
                neg_d,
                pos_d,
                ..
            } => {
                w * depth * (height - term_h)
                    + (crate::common::circle_area(neg_d) + crate::common::circle_area(pos_d))
                        * term_h
            }
        }
    }

    #[cfg(test)]
    pub fn volume(&self) -> f64 {
        self.cell_volume() * f64::from(self.count)
    }
}

fn cell_steps(r: &Request, part: usize, name: &str, c: [f64; 2]) -> Vec<Step> {
    let f = r.footprint();
    match (r.cell.shape, r.lying) {
        (
            Shape::Cylinder {
                d,
                length,
                nub_d,
                nub_h,
            },
            false,
        ) => {
            let (x, y) = (c[0] + d / 2.0, c[1] + d / 2.0);
            vec![
                cylinder_step(
                    part,
                    true,
                    name,
                    [x, y, 0.0],
                    d,
                    length - nub_h,
                    None,
                    "new",
                ),
                cylinder_step(
                    part,
                    false,
                    name,
                    [x, y, length - nub_h],
                    nub_d,
                    nub_h,
                    None,
                    "join",
                ),
            ]
        }
        (
            Shape::Cylinder {
                d,
                length,
                nub_d,
                nub_h,
            },
            true,
        ) => {
            let (y, z) = (c[1] + d / 2.0, d / 2.0);
            let ax = Some([1.0, 0.0, 0.0]);
            vec![
                cylinder_step(part, true, name, [c[0], y, z], d, length - nub_h, ax, "new"),
                cylinder_step(
                    part,
                    false,
                    name,
                    [c[0] + length - nub_h, y, z],
                    nub_d,
                    nub_h,
                    ax,
                    "join",
                ),
            ]
        }
        (Shape::Coin { d, h }, _) => {
            vec![cylinder_step(
                part,
                true,
                name,
                [c[0] + d / 2.0, c[1] + d / 2.0, 0.0],
                d,
                h,
                None,
                "new",
            )]
        }
        (
            Shape::Block {
                height,
                term_h,
                spacing,
                neg_d,
                pos_d,
                ..
            },
            lying,
        ) => {
            let body_h = height - term_h;
            let mut size = f;
            let mut out = Vec::new();
            if lying {
                size[0] = body_h;
                let (y, z) = (c[1] + f[1] / 2.0, f[2] / 2.0);
                let ax = Some([1.0, 0.0, 0.0]);
                out.push(block_step(
                    part,
                    true,
                    name,
                    &Block::new([c[0], c[1], 0.0], [c[0] + size[0], c[1] + size[1], size[2]]),
                    "new",
                ));
                out.push(cylinder_step(
                    part,
                    false,
                    name,
                    [c[0] + body_h, y - spacing / 2.0, z],
                    neg_d,
                    term_h,
                    ax,
                    "join",
                ));
                out.push(cylinder_step(
                    part,
                    false,
                    name,
                    [c[0] + body_h, y + spacing / 2.0, z],
                    pos_d,
                    term_h,
                    ax,
                    "join",
                ));
            } else {
                size[2] = body_h;
                let (x, y) = (c[0] + f[0] / 2.0, c[1] + f[1] / 2.0);
                out.push(block_step(
                    part,
                    true,
                    name,
                    &Block::new([c[0], c[1], 0.0], [c[0] + size[0], c[1] + size[1], size[2]]),
                    "new",
                ));
                out.push(cylinder_step(
                    part,
                    false,
                    name,
                    [x - spacing / 2.0, y, body_h],
                    neg_d,
                    term_h,
                    None,
                    "join",
                ));
                out.push(cylinder_step(
                    part,
                    false,
                    name,
                    [x + spacing / 2.0, y, body_h],
                    pos_d,
                    term_h,
                    None,
                    "join",
                ));
            }
            out
        }
    }
}

/// The steps and, per part index, the body name each cell gets.
pub fn steps(r: &Request, origin_x: f64) -> (Vec<Step>, Vec<String>) {
    let mut out = Vec::new();
    let mut names = Vec::new();
    for i in 0..r.count {
        let part = names.len();
        let name = r.body_name(i);
        out.extend(cell_steps(r, part, &name, r.corner(i, origin_x)));
        names.push(name);
    }
    (out, names)
}

pub fn reply(r: &Request, bodies: &[String]) -> Value {
    json!({
        "bodies": bodies,
        "preset": r.cell.id,
        "count": r.count,
        "layout": if r.grid { "grid" } else { "row" },
        "columns": r.columns,
        "rows": r.rows(),
        "pack_size": r.pack_size(),
        "notes": [if r.lying {
            "The cells lie on Z = 0 with their positive terminal towards +X; each cell is its own body."
        } else {
            "The cells stand on Z = 0 with their positive terminal up; each cell is its own body."
        }],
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
        for c in CELLS {
            match c.shape {
                Shape::Cylinder {
                    d,
                    length,
                    nub_d,
                    nub_h,
                } => {
                    assert!(
                        d > 0.0 && length > nub_h && nub_h > 0.0 && nub_d > 0.0 && nub_d < d,
                        "{}",
                        c.id
                    );
                }
                Shape::Coin { d, h } => assert!(d > 0.0 && h > 0.0 && h < d),
                Shape::Block {
                    w,
                    depth,
                    height,
                    term_h,
                    spacing,
                    neg_d,
                    pos_d,
                } => {
                    assert!(w > 0.0 && depth > 0.0 && height > term_h && term_h > 0.0);
                    // Both terminals stay on the top face and apart.
                    assert!(spacing / 2.0 + neg_d.max(pos_d) / 2.0 < w / 2.0);
                    assert!(spacing > (neg_d + pos_d) / 2.0);
                    assert!(neg_d.max(pos_d) < depth);
                }
            }
        }
    }

    #[test]
    fn a_two_by_three_18650_pack() {
        let r =
            request(&json!({"count": 6, "layout": "grid", "columns": 3, "spacing": 1.0})).unwrap();
        assert_eq!((r.columns, r.rows()), (3, 2));
        assert_eq!(r.pack_size(), [57.5, 38.0, 65.0]);
        assert_eq!(r.corner(4, 0.0), [19.5, 19.5]);
        let (s, names) = steps(&r, 0.0);
        assert_eq!(s.len(), 12);
        assert_eq!(names[5], "18650 cell 6 (reference, do not print)");
        assert_eq!(s[1].params["base"], json!([9.25, 9.25, 64.0]));
        let one = request(&json!({})).unwrap();
        assert_eq!(one.body_name(0), "18650 cell (reference, do not print)");
        assert!((r.volume() - 6.0 * one.cell_volume()).abs() < 1e-9);
    }

    #[test]
    fn automatic_columns_make_a_square_ish_grid() {
        let cols = |n: u32| {
            request(&json!({"count": n, "layout": "grid"}))
                .unwrap()
                .columns
        };
        assert_eq!(
            (cols(1), cols(4), cols(5), cols(10), cols(24)),
            (1, 2, 3, 4, 5)
        );
        let row = request(&json!({"count": 4, "columns": 2})).unwrap();
        assert_eq!((row.columns, row.rows()), (4, 1));
    }

    #[test]
    fn lying_cells_point_their_terminal_along_x() {
        let r = request(&json!({"preset": "21700", "orientation": "lying", "count": 2})).unwrap();
        assert_eq!(r.footprint(), [70.0, 21.2, 21.2]);
        assert_eq!(r.pack_size(), [70.0, 42.9, 21.2]);
        let (s, _) = steps(&r, 10.0);
        assert_eq!(s[1].params["axis"], json!([1.0, 0.0, 0.0]));
        assert_eq!(s[1].params["base"], json!([79.0, 10.6, 10.6]));
        assert_eq!(s[2].params["base"], json!([10.0, 32.3, 10.6]));
    }

    #[test]
    fn nine_volt_block_and_coin_cells() {
        let r = request(&json!({"preset": "9v"})).unwrap();
        let (s, _) = steps(&r, 0.0);
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].params["height"], json!(46.0));
        assert_eq!(s[1].params["base"], json!([6.9, 8.75, 46.0]));
        let lying = request(&json!({"preset": "9v", "orientation": "lying"})).unwrap();
        assert_eq!(lying.footprint(), [48.5, 26.5, 17.5]);
        let coin = request(&json!({"preset": "cr2032", "count": 3})).unwrap();
        let (s, names) = steps(&coin, 0.0);
        assert_eq!((s.len(), names.len()), (3, 3));
        assert_eq!(coin.pack_size(), [61.0, 20.0, 3.2]);
    }

    #[test]
    fn bad_input_is_refused() {
        assert!(request(&json!({"preset": "c-cell"})).is_err());
        assert!(request(&json!({"count": 0})).is_err());
        assert!(request(&json!({"count": 25})).is_err());
        assert!(request(&json!({"count": 2.5})).is_err());
        assert!(request(&json!({"spacing": -0.1})).is_err());
        assert!(request(&json!({"count": 4, "layout": "grid", "columns": 5})).is_err());
        assert!(request(&json!({"preset": "cr2025", "orientation": "lying"})).is_err());
        assert!(request(&json!({"layout": "ring"})).is_err());
    }
}
