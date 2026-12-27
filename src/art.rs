use crate::ui::*;
use macroquad::prelude::*;

fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, col: Color) {
    draw_triangle(a, b, c, col);
    draw_triangle(a, c, d, col);
}
fn diamond(p: Vec2, w: f32, h: f32, col: Color) {
    quad(p - v(w, 0.), p - v(0., h), p + v(w, 0.), p + v(0., h), col);
}

fn tile(p: Vec2, r: f32, h: f32, colors: [Color; 3]) {
    let x = r * 0.866;
    let y = r * 0.76;
    let pts = [
        v(-x, -y / 2.),
        v(0., -y),
        v(x, -y / 2.),
        v(x, y / 2.),
        v(0., y),
        v(-x, y / 2.),
    ]
    .map(|q| q + p);
    for i in [3, 4] {
        let d = v(0., h);
        quad(
            pts[i],
            pts[i + 1],
            pts[i + 1] + d,
            pts[i] + d,
            colors[i - 2],
        );
        line(pts[i] + d, pts[i + 1] + d, 1.8, INK);
    }
    for i in [3, 4, 5] {
        line(pts[i], pts[i] + v(0., h), 1.7, INK);
    }
    for i in 0..6 {
        draw_triangle(p, pts[i], pts[(i + 1) % 6], colors[0]);
    }
    for i in 0..6 {
        line(pts[i], pts[(i + 1) % 6], 1.7, INK);
        disk(pts[i], 0.85, INK);
    }
}

fn flag(p: Vec2, side: usize, time: f32) {
    let c = TEAMS[side];
    let shadow = DARK[side];
    let top = p - v(0., 104.);
    diamond(p + v(11., -2.), 21., 6., shadow);
    draw_ellipse(p.x, p.y, 13., 7., 0., INK);
    draw_ellipse(p.x, p.y - 2., 10., 5., 0., PAPER);
    line(p, top, 5., INK);
    disk(top, 5., INK);
    let at = |t: f32| {
        top + v(
            1. + 70. * t,
            6. + 4.5 * (t * std::f32::consts::TAU - time * 1.6 + side as f32).sin() + 4. * t,
        )
    };
    for j in 0..36 {
        let t = j as f32 / 36.;
        let u = (j + 1) as f32 / 36.;
        let a = at(t);
        let b = at(u);
        let d = v(0., 39.);
        quad(
            a,
            b,
            b + d,
            a + d,
            if (0.25..0.5).contains(&t) { shadow } else { c },
        );
        for dy in [Vec2::ZERO, d] {
            line(a + dy, b + dy, 2.4, INK);
        }
        if j == 35 {
            line(b, b + d, 2.4, INK);
        }
    }
    hex(at(0.52) + v(0., 19.5), 10., PAPER);
}

pub fn island(time: f32) {
    let mid = v(888., 411.);
    for i in -12..=12 {
        for j in -11..=11 {
            let p = mid + v(i as f32, j as f32) * 28.;
            if i * i + j * j <= 155 {
                disk(p, 1.15, rgb(0xd8dacf));
            }
        }
    }
    let map = [
        ".bb.", "..bb.", "a..bb.", "aaa.bbb", ".aa...", "..aa.", "..a.",
    ];
    let r = 51.;
    let pos = |i: usize, j: usize| {
        mid + v(
            (j as f32 - (map[i].len() - 1) as f32 / 2.) * SQ,
            (i as f32 - 3.) * 1.14,
        ) * r
    };
    for (i, row) in map.iter().enumerate() {
        for j in 0..row.len() {
            let p = pos(i, j) + v(8., 28.);
            let c = rgb(0xd6d6c7);
            let d = v(45., 19.7);
            draw_rectangle(p.x - d.x, p.y - d.y, 90., 39.4, c);
            for s in [-1., 1.] {
                let b = p + v(0., s * d.y);
                draw_triangle(b - v(d.x, 0.), b + v(d.x, 0.), b + v(0., s * d.y), c);
            }
        }
    }
    for (i, row) in map.iter().enumerate() {
        for (j, id) in row.chars().enumerate() {
            let (h, colors) = match id {
                'a' => (36., [TEAMS[0], rgb(0xb94729), rgb(0xe45932)]),
                'b' => (36., [TEAMS[1], rgb(0x116663), rgb(0x148580)]),
                _ => (20., [rgb(0xfffcf0), rgb(0xbbbcae), rgb(0xdcdccb)]),
            };
            let p = pos(i, j) + v(0., 18. - h);
            tile(p, 49.5, h, colors);
            match (i, j) {
                (3, 1) => flag(p, 0, time),
                (1, 3) => flag(p, 1, time),
                _ => {
                    let col = match id {
                        'a' => rgb(0xcd4b2b),
                        'b' => rgb(0x137c7b),
                        _ => rgb(0xc8cbba),
                    };
                    let k = (i * 17 + j * 31) as f32;
                    let a = p + v(16. * k.sin(), 10. * k.cos());
                    diamond(a, 4., 2., col);
                    diamond(a + v(9., -3.), 2.5, 1.4, col);
                }
            }
        }
    }
}
