#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod battery;
mod board;
mod common;
mod display;
mod fan;
mod host;
mod stepper;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{battery, board, display, fan, stepper};

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        let result = match entry {
            "board" => run_board(&params),
            "fan" => run_fan(&params),
            "battery" => run_battery(&params),
            "display" => run_display(&params),
            "stepper" => run_stepper(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    /// Runs the steps in order. `names` holds each part's expected body name; a step that
    /// creates a part replaces it with the name the app gave, later steps target that name.
    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_board(params: &Value) -> Result<String, PluginError> {
        let r = board::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&board::steps(&r, x), vec![r.body_name()])?;
        Ok(board::reply(&r, first(&names), x).to_string())
    }

    fn run_fan(params: &Value) -> Result<String, PluginError> {
        let r = fan::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&fan::steps(&r, x), vec![r.body_name()])?;
        Ok(fan::reply(&r, first(&names)).to_string())
    }

    fn run_battery(params: &Value) -> Result<String, PluginError> {
        let r = battery::request(params).map_err(from_plan)?;
        let x = origin()?;
        let (steps, expected) = battery::steps(&r, x);
        let names = run_steps(&steps, expected)?;
        Ok(battery::reply(&r, &names).to_string())
    }

    fn run_display(params: &Value) -> Result<String, PluginError> {
        let d = display::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&display::steps(d, x), vec![display::body_name(d)])?;
        Ok(display::reply(d, first(&names), x).to_string())
    }

    fn run_stepper(params: &Value) -> Result<String, PluginError> {
        let r = stepper::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&stepper::steps(&r, x), vec![r.body_name()])?;
        Ok(stepper::reply(&r, first(&names), x).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}

#[cfg(test)]
mod host_cases {
    //! The volumes the package's test cases (`reference-parts/tests`) expect, worked out from the
    //! preset tables: the cases check the host builds what the tables say.
    use serde_json::{Value, json};

    use crate::{battery, board, display, fan, stepper};

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-3, "{a} != {b}");
    }

    #[test]
    fn expected_case_volumes() {
        let b = |p: Value| board::request(&p).unwrap().volume();
        close(b(json!({})), 23555.889);
        close(b(json!({"preset": "arduino-uno-r3"})), 11162.032);
        close(
            b(json!({"preset": "esp32-devkitc", "components": false})),
            48.2 * 27.9 * 1.6,
        );
        let f = fan::request(&json!({"size": "80", "thickness": "15", "hub": false})).unwrap();
        close(f.frame_volume(), 25279.294);
        let c =
            battery::request(&json!({"count": 6, "layout": "grid", "columns": 3, "spacing": 1.0}));
        close(c.unwrap().volume(), 103521.761);
        close(
            battery::request(&json!({"preset": "9v"})).unwrap().volume(),
            21524.216,
        );
        close(display::request(&json!({})).unwrap().volume(), 20628.664);
        close(stepper::request(&json!({})).unwrap().volume(), 71341.272);
    }
}
