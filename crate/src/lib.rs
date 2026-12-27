#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod common;
mod host;
#[cfg(test)]
mod probe;
mod din_relay_wago_tray;
mod sensor_corner_mount;
mod sensor_spacer;
mod switch_box_plate;
mod tablet_wall_frame;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{
        din_relay_wago_tray, sensor_corner_mount, sensor_spacer, switch_box_plate,
        tablet_wall_frame,
    };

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
        common::object(&params).map_err(from_plan)?;
        let preview = is_preview();
        let result = match entry {
            "tablet-wall-frame" => run_tablet(&params, preview),
            "sensor-corner-mount" => run_sensor_corner(&params),
            "switch-box-plate" => run_switch_plate(&params, preview),
            "din-relay-wago-tray" => run_din_tray(&params),
            "sensor-spacer" => run_spacer(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn is_preview() -> bool {
        commands::run("plugin.preview", "{}")
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get("preview")?.as_bool())
            .unwrap_or(false)
    }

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

    fn run_tablet(params: &Value, preview: bool) -> Result<String, PluginError> {
        let r = tablet_wall_frame::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &tablet_wall_frame::steps(&r, x, preview),
            vec!["Tablet Wall Frame".into()],
        )?;
        Ok(tablet_wall_frame::reply(&r, first(&names)).to_string())
    }

    fn run_sensor_corner(params: &Value) -> Result<String, PluginError> {
        let r = sensor_corner_mount::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &sensor_corner_mount::steps(&r, x),
            vec!["Angled Sensor Mount".into()],
        )?;
        Ok(sensor_corner_mount::reply(&r, first(&names)).to_string())
    }

    fn run_switch_plate(params: &Value, preview: bool) -> Result<String, PluginError> {
        let r = switch_box_plate::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &switch_box_plate::steps(&r, x, preview),
            vec!["Switch Box Plate".into()],
        )?;
        Ok(switch_box_plate::reply(&r, first(&names)).to_string())
    }

    fn run_din_tray(params: &Value) -> Result<String, PluginError> {
        let r = din_relay_wago_tray::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &din_relay_wago_tray::steps(&r, x),
            vec!["DIN Relay Tray".into()],
        )?;
        Ok(din_relay_wago_tray::reply(&r, first(&names)).to_string())
    }

    fn run_spacer(params: &Value) -> Result<String, PluginError> {
        let r = sensor_spacer::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&sensor_spacer::steps(&r, x), vec!["Sensor Spacer".into()])?;
        Ok(sensor_spacer::reply(&r, first(&names)).to_string())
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
mod tests {
    use serde_json::json;

    use crate::{
        din_relay_wago_tray, sensor_corner_mount, sensor_spacer, switch_box_plate,
        tablet_wall_frame,
    };

    #[test]
    fn all_entries_plan_valid_steps() {
        let t = tablet_wall_frame::request(&json!({})).unwrap();
        assert!(tablet_wall_frame::steps(&t, 0.0, false).len() >= 5);

        let sc = sensor_corner_mount::request(&json!({})).unwrap();
        assert!(sensor_corner_mount::steps(&sc, 0.0).len() >= 6);

        let sp = switch_box_plate::request(&json!({"feature": "oled-130"})).unwrap();
        assert!(switch_box_plate::steps(&sp, 0.0, false).len() >= 8);

        let dt = din_relay_wago_tray::request(&json!({"relay_slots": 2})).unwrap();
        assert!(din_relay_wago_tray::steps(&dt, 0.0).len() >= 6);

        let ss = sensor_spacer::request(&json!({"wedge_angle": 10.0, "mounting": "countersunk"})).unwrap();
        assert!(sensor_spacer::steps(&ss, 0.0).len() >= 6);
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(tablet_wall_frame::request(&json!({"preset": "custom", "device_width": 50.0})).is_err());
        assert!(switch_box_plate::request(&json!({"feature": "magnet-puck", "thickness": 3.0, "magnet_depth": 2.8})).is_err());
        assert!(din_relay_wago_tray::request(&json!({"relay_slots": 5})).is_err());
    }
}
