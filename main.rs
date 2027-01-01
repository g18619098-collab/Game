use macroquad::prelude::*;
use std::f32::consts::TAU;

const N: usize = 400;
const HALF: f32 = 6.0;

fn track(i: usize) -> Vec3 {
    let a = (i % N) as f32 / N as f32 * TAU;
    let r = 260.0 + 45.0 * (3.0 * a).sin() + 20.0 * (7.0 * a).cos();
    vec3(a.cos() * r, 0.0, a.sin() * r)
}
fn side(i: usize) -> Vec3 {
    let d = (track(i + 1) - track(i + N - 1)).normalize();
    vec3(-d.z, 0.0, d.x)
}
fn nearest(p: Vec3) -> (usize, f32) {
    (0..N).map(|i| (i, vec2(p.x - track(i).x, p.z - track(i).z).length()))
        .min_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
}
fn rnd(n: u32) -> f32 {
    let mut x = n.wrapping_mul(2654435761);
    x ^= x >> 15;
    x = x.wrapping_mul(2246822519);
    (x >> 8) as f32 / 16_777_216.0
}
fn tri(m: &mut Mesh, p: [Vec3; 3], c: Color) {
    for v in p {
        m.vertices.push(Vertex::new(v.x, v.y, v.z, 0.0, 0.0, c));
        m.indices.push(m.indices.len() as u16);
    }
}
fn quad(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Color) {
    tri(m, [a, b, c], col);
    tri(m, [a, c, d], col);
}
fn empty() -> Mesh { Mesh { vertices: vec![], indices: vec![], texture: None } }

fn world() -> Vec<(Vec3, Mesh)> {
    let mut out = vec![];
    let up = vec3(0.0, 1.0, 0.0);
    for chunk in 0..40 {
        let mut m = empty();
        for i in chunk * 10..(chunk + 1) * 10 {
            let (a, b, s, t) = (track(i), track(i + 1), side(i), side(i + 1));
            let y = up * 0.02;
            quad(&mut m, a - s * HALF + y, a + s * HALF + y, b + t * HALF + y, b - t * HALF + y,
                 Color::new(0.16, 0.16, 0.18, 1.0));
            if i % 3 == 0 {
                let y = up * 0.05;
                quad(&mut m, a - s * 0.15 + y, a + s * 0.15 + y, b + t * 0.15 + y, b - t * 0.15 + y, YELLOW);
            }
            if (190..215).contains(&i) {
                for k in [-1.0, 1.0] {
                    let (p, q) = (a + s * HALF * k, b + t * HALF * k);
                    quad(&mut m, p, q, q + up, p + up, RED);
                }
            }
        }
        out.push((track(chunk * 10 + 5), m));
    }
    for chunk in 0..80 {
        let mut m = empty();
        let base = chunk * 5 + 2;
        for k in 0..24u32 {
            let seed = chunk as u32 * 100 + k;
            let i = chunk * 5 + (rnd(seed) * 5.0) as usize;
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let p = track(i) + side(i) * dir * (10.0 + rnd(seed + 7) * 45.0);
            if nearest(p).1 < 9.0 { continue; }
            let h = 5.0 + rnd(seed + 13) * 8.0;
            let g = Color::new(0.05, 0.25 + rnd(seed + 3) * 0.25, 0.1, 1.0);
            let top = p + up * h;
            for j in 0..5 {
                let (u, v) = (j as f32 / 5.0 * TAU, (j + 1) as f32 / 5.0 * TAU);
                let r = h * 0.3;
                let shade = Color::new(g.r, g.g * (0.7 + 0.08 * j as f32), g.b, 1.0);
                tri(&mut m, [p + vec3(u.cos() * r, 1.5, u.sin() * r), p + vec3(v.cos() * r, 1.5, v.sin() * r), top], shade);
            }
            quad(&mut m, p - vec3(0.25, 0.0, 0.0), p + vec3(0.25, 0.0, 0.0), p + vec3(0.25, 1.6, 0.0), p + vec3(-0.25, 1.6, 0.0), BROWN);
        }
        out.push((track(base), m));
    }
    out
}

fn conf() -> Conf {
    Conf {
        window_title: "Apex Canopy".into(),
        fullscreen: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    simulate_mouse_with_touch(false);
    gl_set_drawcall_buffer_capacity(20000, 20000);
    let map = world();
    let start = || {
        let d = track(1) - track(0);
        (track(0), d.z.atan2(d.x))
    };
    let (mut pos, mut yaw) = start();
    let mut vel = Vec3::ZERO;
    let mut boost = 1.0f32;
    let mut hood = false;
    loop {
        let dt = get_frame_time().min(0.033);
        let (w, h) = (screen_width(), screen_height());
        let s = h * 0.18;
        let buttons = [
            ("<", Rect::new(s * 0.3, h - s * 1.3, s, s)),
            (">", Rect::new(s * 1.5, h - s * 1.3, s, s)),
            ("GAS", Rect::new(w - s * 1.3, h - s * 1.3, s, s)),
            ("BRK", Rect::new(w - s * 2.5, h - s * 1.3, s, s)),
            ("DRIFT", Rect::new(w - s * 1.3, h - s * 2.5, s, s)),
            ("NOS", Rect::new(w - s * 2.5, h - s * 2.5, s, s)),
        ];
        let held: Vec<bool> = buttons.iter().map(|(_, r)| {
            touches().iter().any(|t| r.contains(t.position))
                || (is_mouse_button_down(MouseButton::Left) && r.contains(mouse_position().into()))
        }).collect();
        let key = |a, b| is_key_down(a) || is_key_down(b);
        let left = held[0] || key(KeyCode::Left, KeyCode::A);
        let right = held[1] || key(KeyCode::Right, KeyCode::D);
        let gas = held[2] || key(KeyCode::Up, KeyCode::W);
        let brake = held[3] || key(KeyCode::Down, KeyCode::S);
        let drift = held[4] || is_key_down(KeyCode::Space);
        let nos = (held[5] || is_key_down(KeyCode::LeftShift)) && boost > 0.0;

        let fwd = vec3(yaw.cos(), 0.0, yaw.sin());
        let lat = vec3(-fwd.z, 0.0, fwd.x);
        let mut v = vel.dot(fwd);
        let mut slide = vel.dot(lat);
        let off = nearest(pos).1 > HALF;
        if gas { v += 22.0 * dt; }
        if nos { v += 25.0 * dt; boost -= 0.3 * dt; } else { boost = (boost + 0.08 * dt).min(1.0); }
        if brake { v -= if v > 0.0 { 45.0 } else { 10.0 } * dt; }
        v -= v * if off { 0.9 } else { 0.22 } * dt;
        v = v.clamp(-12.0, 84.0);
        slide *= (-(if drift { 1.2 } else { 9.0 }) * dt).exp();
        let steer = (right as i32 - left as i32) as f32;
        yaw += steer * (v / 12.0).clamp(-1.0, 1.0) * if drift { 2.3 } else { 1.5 } * dt;
        vel = fwd * v + lat * slide;
        pos += vel * dt;
        if is_key_pressed(KeyCode::R) {
            let i = nearest(pos).0;
            let d = track(i + 1) - track(i);
            pos = track(i);
            yaw = d.z.atan2(d.x);
            vel = Vec3::ZERO;
        }
        if is_key_pressed(KeyCode::C) || touches().iter().any(|t| t.phase == TouchPhase::Started && t.position.y < s && t.position.x > w - s * 2.0) {
            hood = !hood;
        }

        let f = vec3(yaw.cos(), 0.0, yaw.sin());
        let (eye, look) = if hood {
            (pos + vec3(0.0, 1.5, 0.0) + f * 0.5, pos + f * 20.0 + vec3(0.0, 1.0, 0.0))
        } else {
            (pos - f * 9.0 + vec3(0.0, 3.8, 0.0), pos + f * 5.0 + vec3(0.0, 1.0, 0.0))
        };
        clear_background(Color::new(0.55, 0.72, 0.8, 1.0));
        set_camera(&Camera3D { position: eye, target: look, up: vec3(0.0, 1.0, 0.0), fovy: 1.05, ..Default::default() });
        draw_plane(vec3(pos.x, -0.05, pos.z), vec2(600.0, 600.0), None, Color::new(0.1, 0.3, 0.12, 1.0));
        for (c, m) in &map {
            if c.distance(pos) < 230.0 { draw_mesh(m); }
        }
        if !hood {
            let model = Mat4::from_translation(pos) * Mat4::from_rotation_y(-yaw);
            unsafe { get_internal_gl().quad_gl.push_model_matrix(model); }
            let paint = Color::new(0.94, 0.35, 0.12, 1.0);
            draw_cube(vec3(0.0, 0.65, 0.0), vec3(4.4, 0.6, 2.0), None, paint);
            draw_cube(vec3(-0.4, 1.15, 0.0), vec3(2.0, 0.5, 1.7), None, DARKGRAY);
            draw_cube(vec3(-2.1, 1.2, 0.0), vec3(0.4, 0.1, 2.1), None, BLACK);
            for (x, z) in [(1.4, 1.05), (1.4, -1.05), (-1.4, 1.05), (-1.4, -1.05)] {
                draw_cube(vec3(x, 0.4, z), vec3(0.85, 0.8, 0.35), None, BLACK);
            }
            unsafe { get_internal_gl().quad_gl.pop_model_matrix(); }
        }

        set_default_camera();
        for ((name, r), on) in buttons.iter().zip(&held) {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, if *on { 0.7 } else { 0.35 }));
            draw_text(name, r.x + r.w * 0.2, r.y + r.h * 0.58, s * 0.3, WHITE);
        }
        draw_text(&format!("{:.0} km/h", v.abs() * 3.6), 20.0, s * 0.5, s * 0.5, WHITE);
        draw_rectangle(20.0, s * 0.65, s * 2.0 * boost.max(0.0), s * 0.08, SKYBLUE);
        draw_text("CAM", w - s, s * 0.5, s * 0.35, WHITE);
        next_frame().await
    }
}
