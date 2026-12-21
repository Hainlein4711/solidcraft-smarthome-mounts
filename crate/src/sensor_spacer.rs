use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cone_step, cylinder_step,
    extruded_profile, number, polygon, round,
};

#[derive(Debug, Clone)]
pub struct SpacerRequest {
    pub length: f64,
    pub width: f64,
    pub thickness: f64,
    pub wedge_angle: f64,
    pub mounting: String,
}

pub fn request(params: &Value) -> Result<SpacerRequest, PlanError> {
    Ok(SpacerRequest {
        length: number(params, "length", 45.0, (15.0, 120.0))?,
        width: number(params, "width", 16.0, (8.0, 60.0))?,
        thickness: number(params, "thickness", 8.0, (2.0, 35.0))?,
        wedge_angle: number(params, "wedge_angle", 0.0, (0.0, 20.0))?,
        mounting: choice(params, "mounting", "adhesive", &["adhesive", "countersunk"])?,
    })
}

pub fn steps(r: &SpacerRequest, origin_x: f64) -> Vec<Step> {
    let mut out = Vec::new();
    let x0 = origin_x;
    let x1 = origin_x + r.length;
    let rise = r.length * r.wedge_angle.to_radians().tan();
    let h_high = r.thickness + rise;

    if rise < 0.05 {
        out.push(block_step(
            0,
            true,
            "Sensor Spacer",
            &Block::new([x0, 0.0, 0.0], [x1, r.width, r.thickness]),
            "new",
        ));
    } else {
        out.extend(extruded_profile(
            0,
            "XZ",
            0.0,
            polygon(&[[x0, 0.0], [x1, 0.0], [x1, -h_high], [x0, -r.thickness]]),
            r.width,
            0,
            true,
            "Sensor Spacer",
            "new",
        ));
    }

    if r.mounting == "countersunk" {
        let inset = 8.0_f64.min(r.length * 0.25);
        let cy = r.width / 2.0;
        for sx in [x0 + inset, x1 - inset] {
            let local_z = r.thickness + (sx - x0) * r.wedge_angle.to_radians().tan();
            out.push(cylinder_step(
                0,
                false,
                "",
                [sx, cy, -OVERRUN],
                3.6,
                local_z + 2.0 * OVERRUN,
                None,
                "cut",
            ));
            // Countersink cone from top down
            let cs_depth = 2.0_f64.min(r.thickness * 0.6);
            out.push(cone_step(
                0,
                [sx, cy, local_z - cs_depth],
                1.8,
                3.6,
                cs_depth + 0.3,
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &SpacerRequest, body: &str) -> Value {
    json!({
        "body": body,
        "length_mm": round(r.length),
        "width_mm": round(r.width),
        "thickness_mm": round(r.thickness),
        "wedge_angle_deg": round(r.wedge_angle)
    })
}
