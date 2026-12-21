use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, extruded_profile,
    number, rectangle, round,
};

#[derive(Debug, Clone)]
pub struct TabletFrameRequest {
    pub device_width: f64,
    pub device_height: f64,
    pub device_thickness: f64,
    pub clearance: f64,
    pub bezel_width: f64,
    pub cable_exit: String,
    pub cable_slot_width: f64,
    pub poe_pocket: bool,
    pub mount_pattern: String,
}

pub fn request(params: &Value) -> Result<TabletFrameRequest, PlanError> {
    let preset = choice(params, "preset", "10in", &["8in", "10in", "11in", "custom"])?;
    let (dw, dh, dt) = match preset.as_str() {
        "8in" => (202.0, 124.0, 9.0),
        "10in" => (247.0, 166.0, 8.5),
        "11in" => (254.0, 169.0, 7.0),
        _ => (
            number(params, "device_width", 247.0, (100.0, 400.0))?,
            number(params, "device_height", 166.0, (80.0, 300.0))?,
            number(params, "device_thickness", 8.5, (4.0, 25.0))?,
        ),
    };
    let clearance = number(params, "clearance", 0.4, (0.1, 2.0))?;
    let bezel_width = number(params, "bezel_width", 12.0, (6.0, 35.0))?;
    let cable_exit = choice(
        params,
        "cable_exit",
        "right",
        &["none", "left", "right", "bottom"],
    )?;
    let cable_slot_width = number(params, "cable_slot_width", 14.0, (6.0, 30.0))?;
    let poe_pocket = boolean(params, "poe_pocket", true)?;
    let mount_pattern = choice(params, "mount_pattern", "eu60", &["eu60", "wall4"])?;
    Ok(TabletFrameRequest {
        device_width: dw,
        device_height: dh,
        device_thickness: dt,
        clearance,
        bezel_width,
        cable_exit,
        cable_slot_width,
        poe_pocket,
        mount_pattern,
    })
}

pub fn steps(r: &TabletFrameRequest, origin_x: f64, preview: bool) -> Vec<Step> {
    let pocket_w = r.device_width + 2.0 * r.clearance;
    let pocket_h = r.device_height + 2.0 * r.clearance;
    let outer_w = pocket_w + 2.0 * r.bezel_width;
    let outer_h = pocket_h + 2.0 * r.bezel_width;
    let back_wall = 4.0;
    let front_lip = 2.0;
    let total_z = back_wall + r.device_thickness + r.clearance + front_lip;

    let cx = origin_x + outer_w / 2.0;
    let cy = outer_h / 2.0;
    let corner_r = 6.0;

    let mut out = Vec::new();
    // Outer rounded frame body
    out.extend(extruded_profile(
        0,
        "XY",
        0.0,
        rectangle(
            [cx - outer_w / 2.0, cy - outer_h / 2.0],
            [cx + outer_w / 2.0, cy + outer_h / 2.0],
            corner_r,
        ),
        total_z,
        0,
        true,
        "Tablet Wall Frame",
        "new",
    ));

    // Inner tablet pocket (from back_wall up to total_z - front_lip, or open front window)
    let view_w = r.device_width - 14.0;
    let view_h = r.device_height - 14.0;
    // Pocket for device body (back_wall .. total_z - front_lip)
    out.push(block_step(
        0,
        false,
        "",
        &Block::centred(
            cx,
            cy,
            pocket_w,
            pocket_h,
            back_wall,
            total_z - front_lip,
        ),
        "cut",
    ));
    // Front screen cutout (total_z - front_lip - OVERRUN .. total_z + OVERRUN)
    out.push(block_step(
        0,
        false,
        "",
        &Block::centred(
            cx,
            cy,
            view_w,
            view_h,
            total_z - front_lip - OVERRUN,
            total_z + OVERRUN,
        ),
        "cut",
    ));

    // Charging cable exit slot
    let slot_z0 = back_wall;
    let slot_z1 = total_z - front_lip;
    match r.cable_exit.as_str() {
        "right" => out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [
                    cx + pocket_w / 2.0 - OVERRUN,
                    cy - r.cable_slot_width / 2.0,
                    slot_z0,
                ],
                [
                    cx + outer_w / 2.0 + OVERRUN,
                    cy + r.cable_slot_width / 2.0,
                    slot_z1,
                ],
            ),
            "cut",
        )),
        "left" => out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [
                    cx - outer_w / 2.0 - OVERRUN,
                    cy - r.cable_slot_width / 2.0,
                    slot_z0,
                ],
                [
                    cx - pocket_w / 2.0 + OVERRUN,
                    cy + r.cable_slot_width / 2.0,
                    slot_z1,
                ],
            ),
            "cut",
        )),
        "bottom" => out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [
                    cx - r.cable_slot_width / 2.0,
                    cy - outer_h / 2.0 - OVERRUN,
                    slot_z0,
                ],
                [
                    cx + r.cable_slot_width / 2.0,
                    cy - pocket_h / 2.0 + OVERRUN,
                    slot_z1,
                ],
            ),
            "cut",
        )),
        _ => {}
    }

    if !preview {
        // Rear PoE / junction recess
        if r.poe_pocket {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx, cy, 48.0, 48.0, -OVERRUN, back_wall + OVERRUN),
                "cut",
            ));
        }

        // Mounting screw holes
        let holes: Vec<[f64; 2]> = if r.mount_pattern == "eu60" {
            vec![[cx - 30.0, cy], [cx + 30.0, cy]]
        } else {
            let hx = outer_w / 2.0 - r.bezel_width / 2.0;
            let hy = outer_h / 2.0 - r.bezel_width / 2.0;
            vec![
                [cx - hx, cy - hy],
                [cx + hx, cy - hy],
                [cx - hx, cy + hy],
                [cx + hx, cy + hy],
            ]
        };
        for [x, y] in holes {
            out.push(cylinder_step(
                0,
                false,
                "",
                [x, y, -OVERRUN],
                4.2,
                back_wall + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &TabletFrameRequest, body: &str) -> Value {
    json!({
        "body": body,
        "device_mm": [round(r.device_width), round(r.device_height), round(r.device_thickness)],
        "cable_exit": r.cable_exit,
        "mount_pattern": r.mount_pattern
    })
}
