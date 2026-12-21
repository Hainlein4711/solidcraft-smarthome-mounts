use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, extruded_profile, integer, number,
    polygon,
};

#[derive(Debug, Clone)]
pub struct DinTrayRequest {
    pub relay_slots: u32,
    pub relay_width: f64,
    pub relay_height: f64,
    pub relay_depth: f64,
    pub wago_type: String,
    pub wago_count: u32,
    pub wall_thickness: f64,
}

pub fn request(params: &Value) -> Result<DinTrayRequest, PlanError> {
    Ok(DinTrayRequest {
        relay_slots: integer(params, "relay_slots", 1, (1, 2))?,
        relay_width: number(params, "relay_width", 42.0, (20.0, 80.0))?,
        relay_height: number(params, "relay_height", 37.0, (20.0, 80.0))?,
        relay_depth: number(params, "relay_depth", 17.0, (10.0, 40.0))?,
        wago_type: choice(
            params,
            "wago_type",
            "3-way",
            &["none", "2-way", "3-way", "5-way"],
        )?,
        wago_count: integer(params, "wago_count", 2, (1, 4))?,
        wall_thickness: number(params, "wall_thickness", 2.4, (1.6, 5.0))?,
    })
}

pub fn steps(r: &DinTrayRequest, origin_x: f64) -> Vec<Step> {
    let w = r.wall_thickness;
    let gap = 2.0;
    let relays_w = f64::from(r.relay_slots) * (r.relay_width + w) + w;

    let (wago_slot_w, wago_slot_h, wago_slot_d) = match r.wago_type.as_str() {
        "2-way" => (13.3, 18.6, 8.6),
        "3-way" => (18.9, 18.6, 8.6),
        "5-way" => (30.1, 18.6, 8.6),
        _ => (0.0, 0.0, 0.0),
    };
    let wagos_w = if r.wago_type == "none" {
        0.0
    } else {
        f64::from(r.wago_count) * (wago_slot_w + w) + gap
    };

    let tray_w = relays_w + wagos_w;
    let tray_h = r.relay_height.max(46.0) + 2.0 * w;
    let tray_d = r.relay_depth.max(wago_slot_d) + w;

    // EN 60715 35 mm DIN rail snap clip on the back (-Y) of the tray, printed flat on Z=0 for layer strength.
    // Profile in XY (tray_w along X? No: profile in YZ so clip is extruded along X=clip_len, OR profile in XZ!).
    // Placing tray flat on Z = 0..tray_w (width along Z), height along Y, depth along X:
    // Actually simplest: tray base on XY (0..tray_w x 0..tray_h, height tray_d), and DIN clip blocks on Z=0..-9mm?
    // Wait: printing flat on Z=0 means DIN clip profile lies in XY plane (extruded along Z = 16 mm) OR tray lies flat on Z=0.
    // Let's put the tray flat on Z = 0..tray_d, with the DIN clip extending at y = tray_h/2 - 22.5..tray_h/2 + 22.5,
    // wait: if clip profile is in XZ (extruded along Y) or XY (extruded along Z), let's extrude the DIN clip profile in XZ along Y=18mm on the back!
    // Even cleaner: tray base is Block [origin_x, 0, 8.0] to [origin_x + tray_w, tray_h, 8.0 + tray_d].
    // Below Z = 8.0 sits the 35 mm DIN rail clip (extruded along X for 24 mm, centred at origin_x + tray_w/2).
    let clip_z = 8.0;
    let cx = origin_x + tray_w / 2.0;
    let cy = tray_h / 2.0;

    let mut out = Vec::new();
    // 1. Main tray block
    out.push(block_step(
        0,
        true,
        "DIN Relay Tray",
        &Block::new(
            [origin_x, 0.0, clip_z],
            [origin_x + tray_w, tray_h, clip_z + tray_d],
        ),
        "new",
    ));

    // 2. Cut relay bays
    for i in 0..r.relay_slots {
        let rx0 = origin_x + w + f64::from(i) * (r.relay_width + w);
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [rx0, w, clip_z + w],
                [rx0 + r.relay_width, w + r.relay_height, clip_z + tray_d + OVERRUN],
            ),
            "cut",
        ));
    }

    // 3. Cut lever-connector bays
    if r.wago_type != "none" {
        let wx_start = origin_x + relays_w + gap;
        for j in 0..r.wago_count {
            let wx0 = wx_start + f64::from(j) * (wago_slot_w + w);
            out.push(block_step(
                0,
                false,
                "",
                &Block::new(
                    [wx0, cy - wago_slot_h / 2.0, clip_z + w],
                    [
                        wx0 + wago_slot_w,
                        cy + wago_slot_h / 2.0,
                        clip_z + tray_d + OVERRUN,
                    ],
                ),
                "cut",
            ));
        }
    }

    // 4. 35 mm DIN rail clip (EN 60715) on the back (Z = 0..clip_z), centred at cy, extruded along X = 26 mm
    // Profile in YZ plane: y = cy +/- 22 mm, z = 0..clip_z+0.5 (overlaps tray slightly for clean join)
    let clip_len = 26.0_f64.min(tray_w);
    let y_mid = cy;
    out.extend(extruded_profile(
        0,
        "YZ",
        cx - clip_len / 2.0,
        polygon(&[
            [y_mid - 22.0, 0.0],
            [y_mid - 22.0, clip_z + 0.5],
            [y_mid + 22.0, clip_z + 0.5],
            [y_mid + 22.0, 0.0],
            [y_mid + 14.5, 0.0],
            [y_mid + 14.5, 2.5],
            [y_mid + 17.6, 2.5],
            [y_mid + 17.6, 5.2],
            [y_mid - 17.6, 5.2],
            [y_mid - 17.6, 2.5],
            [y_mid - 14.5, 2.5],
            [y_mid - 14.5, 0.0],
        ]),
        clip_len,
        0,
        false,
        "",
        "join",
    ));

    out
}

pub fn reply(r: &DinTrayRequest, body: &str) -> Value {
    json!({
        "body": body,
        "relay_slots": r.relay_slots,
        "wago_type": r.wago_type,
        "wago_count": if r.wago_type == "none" { 0 } else { r.wago_count }
    })
}
