use serde_json::{Value, json};

use crate::common::{
    OVERRUN, PlanError, SKETCH_CREATE, Step, boolean, choice, cylinder_step, extruded_profile, number,
    polygon, round,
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

type P3 = [f64; 3];

fn add(p: P3, d: P3, t: f64) -> P3 {
    [p[0] + d[0] * t, p[1] + d[1] * t, p[2] + d[2] * t]
}

pub fn steps(r: &SensorCornerRequest, origin_x: f64) -> Vec<Step> {
    let corner = r.mount_type == "corner-90";
    let wall = 2.4;
    let play = 0.4;
    // Without a front wall a narrow frame keeps the sensor from falling out.
    let front = if r.front_wall < 0.4 { 1.6 } else { r.front_wall };
    let (pocket_w, pocket_h, pocket_d) = (r.device_width + play, r.device_height + play, r.device_depth + play);
    let half_w = pocket_w / 2.0 + wall;
    let half_h = (pocket_h + wall) / 2.0;
    let depth = front + pocket_d + 3.0;

    // The sensor's own axes: n is the way it faces, up and side span the front. Z is out of the
    // wall, or out of the room corner along the middle of its two walls; Y is up.
    let (st, ct) = r.tilt_deg.to_radians().sin_cos();
    let (sp, cp) = if corner { (0.0, 1.0) } else { r.pan_deg.to_radians().sin_cos() };
    let n = [sp * ct, -st, cp * ct];
    let up = [sp * st, ct, cp * st];
    let side = [cp, 0.0, -sp];

    // Distance of a point from the wall, along Z. In a corner the walls recede by 1 mm per mm of X.
    let off_wall = |p: P3| if corner { p[2] - p[0].abs() } else { p[2] };
    let corners = |c: P3| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| add(add(c, side, a * half_w), up, b * half_h))
    };
    // Put the back of the cradle so that its nearest edge is 4 mm off the wall.
    let nearest = corners([0.0; 3]).into_iter().map(off_wall).fold(f64::MAX, f64::min);
    let back = [0.0, 0.0, 4.0 - nearest];
    let middle = add(back, n, depth);
    // Carried on backwards, the cradle runs into the wall everywhere; the rest is cut off there.
    let farthest = off_wall(back).max(corners(back).into_iter().map(off_wall).fold(0.0, f64::max));
    let length = depth + farthest / (cp * ct) + 2.0;

    // Top edge of the body where it meets the wall, `a` along the side axis from the middle.
    let top_at_wall = |a: f64| {
        let p = add(add(back, side, a), up, half_h);
        p[1] + st * off_wall(p).max(0.0) / (cp * ct)
    };
    let flange_half = half_w.min(18.0);
    let tops = [-flange_half, 0.0, flange_half].map(top_at_wall);
    let flange_y0 = tops.into_iter().fold(f64::MAX, f64::min) - 2.0;
    let flange_top = tops.into_iter().fold(f64::MIN, f64::max);
    let flange_y1 = flange_top + 15.0;
    let flange_t = 4.0;

    // Move everything to X >= origin_x and Y >= 0.
    let ends = [corners(back), corners(middle)].concat();
    // Where the four long edges run into a flat wall; in a corner they stay between the front ones.
    let behind = corners(back).map(|p| if corner { p } else { add(p, n, -p[2] / n[2]) });
    let min_x = ends.iter().chain(&behind).map(|p| p[0]).fold(-flange_half, f64::min);
    let min_y = ends.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
    let place = |p: P3| [p[0] - min_x + origin_x, p[1] - min_y, p[2]];
    let max_y = flange_y1.max(behind.iter().map(|p| p[1]).fold(f64::MIN, f64::max));
    let max_x = ends.iter().chain(&behind).map(|p| p[0].abs()).fold(flange_half, f64::max) + 5.0;

    let mut index = 0;
    let mut out = Vec::new();
    // A prism along -n, `from` to `to` behind the front, over a rectangle in side and up.
    let mut prism = |creates: bool, s: [f64; 2], u: [f64; 2], from: f64, to: f64, op: &str| {
        let plane = json!({
            "origin": place(add(middle, n, -to)).map(round),
            "x_dir": side.map(round),
            "y_dir": up.map(round),
        });
        let mut made = extruded_profile(
            index,
            "XY",
            0.0,
            polygon(&[[s[0], u[0]], [s[1], u[0]], [s[1], u[1]], [s[0], u[1]]]),
            to - from,
            0,
            creates,
            "Angled Sensor Mount",
            op,
        );
        made[0].params = json!({ "plane": plane });
        index += 1;
        made
    };

    out.extend(prism(true, [-half_w, half_w], [-half_h, half_h], 0.0, length, "new"));
    // Pocket, open at the top for the sensor to slide in.
    let floor = -half_h + wall;
    let over = half_h + 1.0;
    out.extend(prism(false, [-pocket_w / 2.0, pocket_w / 2.0], [floor, over], front, front + pocket_d, "cut"));
    if r.front_wall < 0.4 {
        let w = pocket_w / 2.0 - 2.0;
        out.extend(prism(false, [-w, w], [floor + 2.0, over], -OVERRUN, front + OVERRUN, "cut"));
    }
    if r.cable_channel {
        // From the lower half of the pocket down and back to the wall.
        let from = front + pocket_d / 2.0;
        out.extend(prism(false, [-5.0, 5.0], [-half_h - OVERRUN, 0.0], from, length + OVERRUN, "cut"));
    }

    // Screw flange above the body, where the screwdriver has room.
    let flange_x = place([0.0; 3])[0];
    let flange_y = [flange_y0 - min_y, flange_y1 - min_y];
    let mut across = |points: &[P3], y: [f64; 2], op: &str| {
        let pts: Vec<[f64; 2]> = points.iter().map(|p| [flange_x + p[0], -p[2]]).collect();
        let made = extruded_profile(index_after(&out), "XZ", y[0], polygon(&pts), y[1] - y[0], 0, false, "", op);
        out.extend(made);
    };
    let y_all = [-min_y.abs() - 200.0, max_y - min_y + 1.0];
    let y_all = [y_all[0].max(-400.0), y_all[1]];
    if corner {
        let t = flange_t * std::f64::consts::SQRT_2;
        let f = flange_half;
        across(
            &[[0.0; 3], [f, 0.0, f], [f, 0.0, f + t], [0.0, 0.0, t], [-f, 0.0, f + t], [-f, 0.0, f]],
            flange_y,
            "join",
        );
        // Two cuts, one per wall of the room.
        for s in [-1.0, 1.0] {
            across(&[[0.0; 3], [s * max_x, 0.0, max_x], [s * max_x, 0.0, -length], [0.0, 0.0, -length]], y_all, "cut");
        }
    } else {
        let f = flange_half;
        across(&[[-f, 0.0, 0.0], [f, 0.0, 0.0], [f, 0.0, flange_t], [-f, 0.0, flange_t]], flange_y, "join");
        let far = max_x + 2.0 * length;
        across(&[[-far, 0.0, 0.0], [far, 0.0, 0.0], [far, 0.0, -length - 5.0], [-far, 0.0, -length - 5.0]], y_all, "cut");
    }

    // Two wall screws, at right angles to the wall they go into.
    let hole_y = flange_top + 9.0 - min_y;
    for s in [-1.0, 1.0] {
        let x = s * (flange_half - 7.0);
        let (foot, axis) = if corner {
            let d = std::f64::consts::FRAC_1_SQRT_2;
            ([x, 0.0, x.abs()], Some([-s * d, 0.0, d]))
        } else {
            ([x, 0.0, 0.0], None)
        };
        let base = add(foot, axis.unwrap_or([0.0, 0.0, 1.0]), -OVERRUN);
        out.push(cylinder_step(
            0,
            false,
            "",
            [flange_x + base[0], hole_y, base[2]],
            4.2,
            flange_t + 2.0 * OVERRUN,
            axis,
            "cut",
        ));
    }

    out
}

/// Sketches made so far, which is the index of the next one.
fn index_after(steps: &[Step]) -> usize {
    steps.iter().filter(|s| s.command == SKETCH_CREATE).count()
}

pub fn reply(r: &SensorCornerRequest, body: &str) -> Value {
    json!({
        "body": body,
        "mount_type": r.mount_type,
        "tilt_deg": round(r.tilt_deg),
        "pan_deg": if r.mount_type == "corner-90" { 0.0 } else { round(r.pan_deg) }
    })
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, Z, along};

    const BACK: [f64; 3] = [0.0, 0.0, -1.0];

    /// Height of the pocket's rear face, looking in from the front.
    fn rear(m: &Model, x: f64, y: f64) -> f64 {
        let from = 260.0;
        let gaps = m.gaps([x, y, from], BACK, from);
        assert!(!gaps.is_empty(), "no closed pocket at {x}, {y}");
        from - gaps[0].1
    }

    /// Middle of the pocket's rear face, from the first cut in the plan.
    fn middle(s: &[Step]) -> [f64; 2] {
        let cut = s.iter().position(|s| s.command == "solid.extrude" && s.params["operation"] == "cut").unwrap();
        let origin = &s[cut - 3].params["plane"]["origin"];
        [origin[0].as_f64().unwrap(), origin[1].as_f64().unwrap()]
    }

    /// Tilt and pan turn the sensor itself, not only the outside of the block.
    #[test]
    fn sensor_sits_at_the_requested_angles() {
        for (kind, tilt, pan) in [
            ("wall-flat", 0.0, 0.0),
            ("wall-flat", 15.0, 0.0),
            ("wall-flat", 45.0, 0.0),
            ("wall-flat", 20.0, 30.0),
            ("wall-flat", 20.0, -30.0),
            ("corner-90", 0.0, 0.0),
            ("corner-90", 15.0, 0.0),
            ("corner-90", 45.0, 0.0),
        ] {
            let p = json!({"mount_type": kind, "tilt_deg": tilt, "pan_deg": pan, "cable_channel": false});
            let r = request(&p).unwrap();
            let s = steps(&r, 0.0);
            let m = Model::new(&s, 0);
            let [x, y] = middle(&s);
            let slope_y = (rear(&m, x, y) - rear(&m, x, y - 6.0)) / 6.0;
            let slope_x = (rear(&m, x + 3.0, y - 3.0) - rear(&m, x - 3.0, y - 3.0)) / 6.0;
            // Facing direction (sin pan cos tilt, -sin tilt, cos pan cos tilt).
            let (t, q) = (f64::to_radians(tilt), f64::to_radians(pan));
            assert!((slope_y - t.tan() / q.cos()).abs() < 0.02, "{p}: slope {slope_y}");
            assert!((slope_x + q.tan()).abs() < 0.02, "{p}: pan slope {slope_x}");
        }
    }

    /// The sensor slides in from above behind the closed front wall.
    #[test]
    fn sensor_can_be_put_in() {
        for (kind, tilt, pan) in [("wall-flat", 20.0, 30.0), ("wall-flat", 0.0, 0.0), ("corner-90", 15.0, 0.0), ("corner-90", 45.0, 0.0)] {
            let p = json!({"mount_type": kind, "tilt_deg": tilt, "pan_deg": pan, "device_height": 50.0, "cable_channel": false});
            let r = request(&p).unwrap();
            let s = steps(&r, 0.0);
            let m = Model::new(&s, 0);
            let (t, q) = (f64::to_radians(tilt), f64::to_radians(pan));
            let n = [q.sin() * t.cos(), -t.sin(), q.cos() * t.cos()];
            let up = [q.sin() * t.sin(), t.cos(), q.cos() * t.sin()];
            let side = [q.cos(), 0.0, -q.sin()];
            // Walk from outside to the pocket along the facing direction to find its middle.
            let [x, y] = middle(&s);
            let out = along([x, y, rear(&m, x, y)], n, 200.0);
            let (a, b) = m.gaps(out, [-n[0], -n[1], -n[2]], 260.0)[0];
            assert!(b - a >= r.device_depth, "{p}: pocket only {} deep", b - a);
            let wall = m.runs(out, [-n[0], -n[1], -n[2]], 260.0)[0];
            assert!((wall.1 - wall.0 - r.front_wall).abs() < 0.05, "{p}: front wall {wall:?}");
            let c = along(out, n, -(a + b) / 2.0);
            // Centre the device between the side walls and on the pocket floor.
            let right = m.runs(c, side, 100.0)[0].0;
            let left = m.runs(c, [-side[0], 0.0, -side[2]], 100.0)[0].0;
            let c = along(c, side, (right - left) / 2.0);
            let down = m.runs(c, [-up[0], -up[1], -up[2]], 100.0)[0].0;
            let half = [r.device_width / 2.0, r.device_height / 2.0, r.device_depth / 2.0];
            for i in 0..8 {
                let c = along(c, up, half[1] - down + 0.05 + f64::from(i) * 9.0);
                assert!(m.clear_box(c, [side, up, n], half), "{p}: blocked {} mm up", i * 9);
            }
        }
    }

    #[test]
    fn starts_at_the_origin() {
        for (kind, tilt, pan) in [("wall-flat", 20.0, 30.0), ("wall-flat", 45.0, -45.0), ("wall-flat", 45.0, 45.0), ("corner-90", 15.0, 0.0)] {
            let r = request(&json!({"mount_type": kind, "tilt_deg": tilt, "pan_deg": pan})).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let at = |x: f64| (0..200).any(|j| (0..200).any(|k| m.solid([x, f64::from(j) * 0.8 + 0.2, f64::from(k) * 0.5 + 0.05])));
            assert!(!at(-0.05) && at(0.7), "{kind} {tilt} {pan}");
        }
    }

    /// A cable runs from the lower half of the pocket out to the wall and down.
    #[test]
    fn cable_channel_reaches_the_wall() {
        for (kind, tilt) in [("wall-flat", 0.0), ("wall-flat", 30.0), ("corner-90", 15.0)] {
            let r = request(&json!({"mount_type": kind, "tilt_deg": tilt})).unwrap();
            let s = steps(&r, 0.0);
            let m = Model::new(&s, 0);
            let [x, y] = middle(&s);
            let t = f64::to_radians(tilt);
            let back = [0.0, t.sin(), -t.cos()];
            let start = along([x, y, rear_with_channel(&s)], [0.0, t.cos(), t.sin()], -5.0);
            for dx in [-4.8, 0.0, 4.8] {
                assert!(m.clear([start[0] + dx, start[1], start[2]], back, 200.0), "{kind} {tilt}: channel blocked");
            }
        }
    }

    fn rear_with_channel(s: &[Step]) -> f64 {
        let cut = s.iter().position(|s| s.command == "solid.extrude" && s.params["operation"] == "cut").unwrap();
        s[cut - 3].params["plane"]["origin"][2].as_f64().unwrap()
    }

    /// Two screws at right angles to the wall, reachable from the room.
    #[test]
    fn wall_screws_are_reachable() {
        for (kind, tilt, pan) in [("wall-flat", 0.0, 0.0), ("wall-flat", 45.0, 45.0), ("corner-90", 15.0, 0.0), ("corner-90", 45.0, 0.0)] {
            let r = request(&json!({"mount_type": kind, "tilt_deg": tilt, "pan_deg": pan})).unwrap();
            let s = steps(&r, 0.0);
            let m = Model::new(&s, 0);
            let holes: Vec<_> = s.iter().filter(|s| s.command == "solid.cylinder").collect();
            assert_eq!(holes.len(), 2);
            for h in holes {
                let v = |k: &str| [0, 1, 2].map(|i| h.params[k][i].as_f64().unwrap());
                let d = if h.params.get("axis").is_some() { v("axis") } else { Z };
                let u = if d[0].abs() < 1e-9 { [1.0, 0.0, 0.0] } else { [d[2], 0.0, -d[0]] };
                for (a, b) in [(0.0, 0.0), (3.5, 0.0), (-3.5, 0.0), (0.0, 3.5), (0.0, -3.5)] {
                    // From the outside of the 4 mm flange into the room.
                    let start = along(along(v("base"), u, a), [0.0, 1.0, 0.0], b);
                    let head = m.runs(along(start, d, 5.1), d, 150.0);
                    assert!(head.is_empty(), "{kind} {tilt} {pan}: screwdriver blocked {head:?}");
                }
                assert!(m.solid(along(along(v("base"), u, 3.0), d, 2.0)), "{kind} {tilt}: no flange around the screw");
            }
        }
    }
}
