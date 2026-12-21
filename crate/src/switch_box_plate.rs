use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, extruded_profile, field,
    number, rectangle, round,
};

#[derive(Debug, Clone)]
pub struct SwitchPlateRequest {
    pub box_standard: String,
    pub thickness: f64,
    pub feature: String,
    pub magnet_diameter: f64,
    pub magnet_depth: f64,
}

pub fn request(params: &Value) -> Result<SwitchPlateRequest, PlanError> {
    let box_standard = choice(
        params,
        "box_standard",
        "eu60",
        &["eu60", "eu55-insert", "us-single"],
    )?;
    let thickness = number(params, "thickness", 4.0, (2.0, 12.0))?;
    let feature = choice(
        params,
        "feature",
        "oled-096",
        &["blank", "oled-096", "oled-130", "vent-slots", "magnet-puck"],
    )?;
    let magnet_diameter = number(params, "magnet_diameter", 12.0, (5.0, 30.0))?;
    let magnet_depth = number(params, "magnet_depth", 3.0, (1.0, 8.0))?;

    if feature == "magnet-puck" && magnet_depth >= thickness - 0.6 {
        return Err(field(
            "magnet_depth",
            "must leave at least 0.6 mm front wall (reduce magnet_depth or increase thickness)",
        ));
    }
    Ok(SwitchPlateRequest {
        box_standard,
        thickness,
        feature,
        magnet_diameter,
        magnet_depth,
    })
}

pub fn steps(r: &SwitchPlateRequest, origin_x: f64, preview: bool) -> Vec<Step> {
    let (w, h, screw_pitch, vertical_screws) = match r.box_standard.as_str() {
        "eu55-insert" => (55.0, 55.0, 60.0, false),
        "us-single" => (70.0, 115.0, 83.3, true),
        _ => (80.0, 80.0, 60.0, false),
    };

    let cx = origin_x + w / 2.0;
    let cy = h / 2.0;
    let mut out = Vec::new();

    out.extend(extruded_profile(
        0,
        "XY",
        0.0,
        rectangle([cx - w / 2.0, cy - h / 2.0], [cx + w / 2.0, cy + h / 2.0], 3.0),
        r.thickness,
        0,
        true,
        "Switch Box Plate",
        "new",
    ));

    // Mounting screw holes for EU60 and US single-gang
    if r.box_standard != "eu55-insert" {
        let pts = if vertical_screws {
            vec![[cx, cy - screw_pitch / 2.0], [cx, cy + screw_pitch / 2.0]]
        } else {
            vec![[cx - screw_pitch / 2.0, cy], [cx + screw_pitch / 2.0, cy]]
        };
        for [x, y] in pts {
            out.push(cylinder_step(
                0,
                false,
                "",
                [x, y, -OVERRUN],
                3.6,
                r.thickness + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    match r.feature.as_str() {
        "oled-096" => {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx, cy, 24.0, 13.0, -OVERRUN, r.thickness + OVERRUN),
                "cut",
            ));
            for dx in [-11.5, 11.5] {
                for dy in [-11.5, 11.5] {
                    out.push(cylinder_step(
                        0,
                        false,
                        "",
                        [cx + dx, cy + dy, -OVERRUN],
                        2.2,
                        r.thickness - 0.8 + OVERRUN,
                        None,
                        "cut",
                    ));
                }
            }
        }
        "oled-130" => {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx, cy, 31.0, 16.0, -OVERRUN, r.thickness + OVERRUN),
                "cut",
            ));
            for dx in [-15.2, 15.2] {
                for dy in [-14.0, 14.0] {
                    out.push(cylinder_step(
                        0,
                        false,
                        "",
                        [cx + dx, cy + dy, -OVERRUN],
                        2.2,
                        r.thickness - 0.8 + OVERRUN,
                        None,
                        "cut",
                    ));
                }
            }
        }
        "vent-slots" if !preview => {
            for i in -2..=2 {
                let sy = cy + f64::from(i) * 5.5;
                out.push(block_step(
                    0,
                    false,
                    "",
                    &Block::centred(cx, sy, 28.0, 2.5, -OVERRUN, r.thickness + OVERRUN),
                    "cut",
                ));
            }
        }
        "magnet-puck" => {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx, cy, -OVERRUN],
                r.magnet_diameter + 0.3,
                r.magnet_depth + OVERRUN,
                None,
                "cut",
            ));
        }
        _ => {}
    }

    out
}

pub fn reply(r: &SwitchPlateRequest, body: &str) -> Value {
    json!({
        "body": body,
        "box_standard": r.box_standard,
        "feature": r.feature,
        "thickness_mm": round(r.thickness)
    })
}
