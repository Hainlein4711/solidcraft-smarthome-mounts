use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, extruded_profile,
    number, polygon, round,
};

#[derive(Debug, Clone)]
pub struct SensorCornerRequest {
    pub mount_type: String,
    pub tilt_deg: f64,
    pub pan_deg: f64,
    pub device_width: f64,
    pub device_height: f64,
    pub device_depth: f64,
    pub front_wall: f64,
    pub cable_channel: bool,
}

pub fn request(params: &Value) -> Result<SensorCornerRequest, PlanError> {
    Ok(SensorCornerRequest {
        mount_type: choice(params, "mount_type", "corner-90", &["corner-90", "wall-flat"])?,
        tilt_deg: number(params, "tilt_deg", 15.0, (0.0, 45.0))?,
        pan_deg: number(params, "pan_deg", 0.0, (-45.0, 45.0))?,
        device_width: number(params, "device_width", 42.0, (15.0, 120.0))?,
        device_height: number(params, "device_height", 42.0, (15.0, 120.0))?,
        device_depth: number(params, "device_depth", 18.0, (8.0, 60.0))?,
        front_wall: number(params, "front_wall", 1.2, (0.0, 4.0))?,
        cable_channel: boolean(params, "cable_channel", true)?,
    })
}

pub fn steps(r: &SensorCornerRequest, origin_x: f64) -> Vec<Step> {
    let wall = 2.4;
    let outer_w = r.device_width + 2.0 * wall;
    let outer_h = r.device_height + 2.0 * wall;
    let cradle_depth = r.device_depth + r.front_wall;
    let tilt_rad = r.tilt_deg.to_radians();
    let pan_rad = if r.mount_type == "corner-90" {
        45.0_f64.to_radians()
    } else {
        r.pan_deg.to_radians()
    };

    // Wedge base depth increases with tilt and pan so the sensor cradle is solidly backed.
    let base_depth = 8.0 + outer_h * tilt_rad.sin() + outer_w * pan_rad.abs().sin() * 0.5;
    let cx = origin_x + outer_w / 2.0;
    let cy = outer_h / 2.0;

    let mut out = Vec::new();
    // Main sloped wedge body extruded on XZ (profile in X, -Z; extruded along +Y = height)
    let x0 = origin_x;
    let x1 = origin_x + outer_w;
    let z_front_base = base_depth;
    let z_top_offset = outer_w * pan_rad.tan() * 0.35;
    let z_left = (z_front_base - z_top_offset).max(4.0);
    let z_right = (z_front_base + z_top_offset).max(4.0);

    out.extend(extruded_profile(
        0,
        "XZ",
        0.0,
        polygon(&[
            [x0, 0.0],
            [x1, 0.0],
            [x1, -(z_right + cradle_depth)],
            [x0, -(z_left + cradle_depth)],
        ]),
        outer_h,
        0,
        true,
        "Angled Sensor Mount",
        "new",
    ));

    // Cut sensor pocket from the front (+Z) face
    let pocket_z0 = z_left.max(z_right) + r.front_wall;
    let pocket_z1 = z_left.max(z_right) + cradle_depth + OVERRUN;
    out.push(block_step(
        0,
        false,
        "",
        &Block::centred(
            cx,
            cy,
            r.device_width + 0.4,
            r.device_height + 0.4,
            pocket_z0,
            pocket_z1,
        ),
        "cut",
    ));

    if r.cable_channel {
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, cy - outer_h / 4.0, 10.0, outer_h / 2.0 + OVERRUN, -OVERRUN, pocket_z0 + OVERRUN),
            "cut",
        ));
    }

    // Two wall mounting screw holes through the back
    for dy in [-outer_h * 0.3, outer_h * 0.3] {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, cy + dy, -OVERRUN],
            3.8,
            base_depth + 2.0,
            None,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &SensorCornerRequest, body: &str) -> Value {
    json!({
        "body": body,
        "mount_type": r.mount_type,
        "tilt_deg": round(r.tilt_deg),
        "pan_deg": round(r.pan_deg)
    })
}
