use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cone_step, cylinder_step, extruded_profile,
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

    // Pocket for the tablet and the window in front of it. Both run out through the top edge, so the
    // tablet slides in from above; the lip holds it at the left, right and bottom.
    let view_w = r.device_width - 14.0;
    let window_y0 = cy - (r.device_height - 14.0) / 2.0;
    let open_y = outer_h + OVERRUN;
    out.push(block_step(
        0,
        false,
        "",
        &Block::new(
            [cx - pocket_w / 2.0, cy - pocket_h / 2.0, back_wall],
            [cx + pocket_w / 2.0, open_y, total_z - front_lip],
        ),
        "cut",
    ));
    out.push(block_step(
        0,
        false,
        "",
        &Block::new(
            [cx - view_w / 2.0, window_y0, total_z - front_lip - OVERRUN],
            [cx + view_w / 2.0, open_y, total_z + OVERRUN],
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

        // Mounting screw holes in the back wall, countersunk so the heads stay below the tablet
        let holes: Vec<[f64; 2]> = if r.mount_pattern == "eu60" {
            vec![[cx - 30.0, cy], [cx + 30.0, cy]]
        } else {
            let hx = pocket_w / 2.0 - 14.0;
            let hy = pocket_h / 2.0 - 14.0;
            vec![
                [cx - hx, cy - hy],
                [cx + hx, cy - hy],
                [cx - hx, cy + hy],
                [cx + hx, cy + hy],
            ]
        };
        let (shank, head) = (4.2, 8.6);
        for [x, y] in holes {
            out.push(cylinder_step(
                0,
                false,
                "",
                [x, y, -OVERRUN],
                shank,
                back_wall + 2.0 * OVERRUN,
                None,
                "cut",
            ));
            out.push(cone_step(
                0,
                [x, y, back_wall - (head - shank) / 2.0],
                shank / 2.0,
                head / 2.0 + OVERRUN,
                (head - shank) / 2.0 + OVERRUN,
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

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, Y, Z};

    fn cases() -> Vec<Value> {
        let mut out = Vec::new();
        for exit in ["none", "left", "right", "bottom"] {
            for pattern in ["eu60", "wall4"] {
                out.push(json!({"cable_exit": exit, "mount_pattern": pattern}));
                out.push(json!({"preset": "custom", "device_width": 100.0, "device_height": 80.0, "bezel_width": 6.0,
                    "cable_exit": exit, "mount_pattern": pattern}));
            }
        }
        out
    }

    /// The tablet slides in from above and is then held at the front, left, right and below.
    #[test]
    fn tablet_can_be_put_in_and_stays_in() {
        for p in cases() {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0, false), 0);
            let (w, h, t) = (r.device_width, r.device_height, r.device_thickness);
            let cx = w / 2.0 + r.clearance + r.bezel_width;
            let y0 = r.bezel_width + r.clearance;
            let z = 4.0 + r.clearance / 2.0;
            for i in 0..=20 {
                for j in 0..=6 {
                    let x = cx + w * (f64::from(i) / 20.0 - 0.5) * 0.9999;
                    let from = [x, y0 + 0.01, z + 0.01 + (t - 0.02) * f64::from(j) / 6.0];
                    assert!(m.clear(from, Y, 2.0 * h), "{p}: tablet blocked at {from:?}");
                }
            }
            let front = z + t + r.clearance;
            for edge in [[cx - w / 2.0 + 2.0, y0 + h / 3.0], [cx + w / 2.0 - 2.0, y0 + h / 3.0], [cx + w / 4.0, y0 + 2.0]] {
                assert!(m.solid([edge[0], edge[1], front + 0.5]), "{p}: no lip at {edge:?}");
            }
            assert!(m.solid([cx + w / 4.0, y0 - r.clearance - 2.0, z + t / 2.0]), "{p}: nothing carries the tablet");
        }
    }

    /// Screws go through the back wall and their heads stay below the tablet.
    #[test]
    fn screws_reach_the_wall() {
        for p in cases() {
            let r = request(&p).unwrap();
            let s = steps(&r, 0.0, false);
            let m = Model::new(&s, 0);
            let holes: Vec<_> =
                s.iter().filter(|s| s.command == "solid.cylinder" && s.params["diameter"] == json!(4.2)).collect();
            assert_eq!(holes.len(), if r.mount_pattern == "eu60" { 2 } else { 4 }, "{p}");
            for h in holes {
                let (x, y) = (h.params["base"][0].as_f64().unwrap(), h.params["base"][1].as_f64().unwrap());
                assert!(m.clear([x, y, 0.003], Z, 40.0), "{p}: screw at {x}, {y} is blind");
                assert!(m.solid([x + 2.6, y, 0.5]) && m.solid([x, y - 2.6, 0.5]), "{p}: no wall around {x}, {y}");
                for (dx, dy) in [(3.6, 0.0), (-3.6, 0.0), (0.0, 3.6), (0.0, -3.6)] {
                    assert!(m.clear([x + dx, y + dy, 3.6], Z, 40.0), "{p}: head at {x}, {y} stands proud");
                }
            }
        }
    }
}
