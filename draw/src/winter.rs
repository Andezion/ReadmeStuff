use crate::backdrop::{ellipse, num, smooth_closed};
use crate::rng::Lcg;
use crate::theme::Colors;
use std::f64::consts::{PI, TAU};
use std::fmt::Write;

const FLAKE_R: (f64, f64) = (3.0, 15.0);
const FLAKE_SPEED: (f64, f64) = (75.0, 24.0);
const AREA_PER_FLAKE: f64 = 19_000.0;
const FALL_PER_SWING: f64 = 58.0;
const SWING_ANGLES: [u32; 3] = [38, 46, 54];
const FLAKE_KINDS: usize = 4;

type Point = (f64, f64);

fn lerp((a, b): (f64, f64), t: f64) -> f64 {
    a + (b - a) * t
}

fn flake_speed(r: f64) -> f64 {
    lerp(FLAKE_SPEED, (r - FLAKE_R.0) / (FLAKE_R.1 - FLAKE_R.0))
}

fn polar(r: f64, a: f64) -> Point {
    (r * a.cos(), r * a.sin())
}

fn line(from: Point, to: Point) -> String {
    format!(
        "M{} {}L{} {}",
        num(from.0),
        num(from.1),
        num(to.0),
        num(to.1)
    )
}

fn flake(kind: usize) -> String {
    let branches: &[(f64, f64)] = match kind {
        0 => &[(5.5, 3.2)],
        1 => &[(3.6, 2.4), (6.4, 3.0)],
        2 => &[(4.0, 3.8), (7.4, 1.8)],
        _ => &[(3.0, 1.6), (5.2, 2.6), (7.4, 1.8)],
    };
    let mut d = String::new();
    for arm in 0..6 {
        let a = arm as f64 * PI / 3.0 + PI / 6.0;
        d.push_str(&line((0.0, 0.0), polar(10.0, a)));
        for &(at, len) in branches {
            let from = polar(at, a);
            for side in [-1.0, 1.0] {
                let tip = polar(len, a + side * PI / 3.0);
                d.push_str(&line(from, (from.0 + tip.0, from.1 + tip.1)));
            }
        }
    }
    if kind >= 2 {
        let hex: Vec<Point> = (0..6)
            .map(|i| polar(2.4, i as f64 * PI / 3.0 + PI / 6.0))
            .collect();
        for i in 0..6 {
            d.push_str(&line(hex[i], hex[(i + 1) % 6]));
        }
    }
    d
}

fn paisley_edge() -> Vec<Point> {
    const CURVES: [[Point; 4]; 6] = [
        [(0.0, 62.0), (-23.0, 62.0), (-38.0, 45.0), (-38.0, 24.0)],
        [(-38.0, 24.0), (-38.0, -8.0), (-8.0, -20.0), (4.0, -42.0)],
        [(4.0, -42.0), (9.0, -52.0), (3.0, -60.0), (-8.0, -56.0)],
        [(-8.0, -56.0), (2.0, -70.0), (26.0, -64.0), (28.0, -42.0)],
        [(28.0, -42.0), (30.0, -20.0), (38.0, 0.0), (38.0, 24.0)],
        [(38.0, 24.0), (38.0, 45.0), (23.0, 62.0), (0.0, 62.0)],
    ];
    const STEPS: usize = 9;
    let mut out = Vec::new();
    for [a, b, c, d] in CURVES {
        for i in 0..STEPS {
            let t = i as f64 / STEPS as f64;
            let u = 1.0 - t;
            let mix = |a: f64, b: f64, c: f64, d: f64| {
                u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
            };
            out.push((mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

fn petals(center: Point, n: usize, from: f64, len: f64, width: f64) -> String {
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * TAU - PI / 2.0;
            let mid = polar(from + len / 2.0, a);
            ellipse(center.0 + mid.0, center.1 + mid.1, len / 2.0, width, a)
        })
        .collect()
}

fn spiral(center: Point, r: f64, turns: f64, start: f64, dir: f64) -> String {
    let n = (turns * 10.0) as usize;
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let p = polar(r * (1.0 - 0.88 * t), start + dir * turns * TAU * t);
            let cmd = if i == 0 { 'M' } else { 'L' };
            format!("{cmd}{} {}", num(center.0 + p.0), num(center.1 + p.1))
        })
        .collect()
}

struct Shades {
    deep: String,
    mid: String,
    pale: String,
    soft: String,
}

impl Shades {
    fn new(c: &Colors, x: f64, width: u32) -> Self {
        let shade = |hue: f64, s: f64, l: f64| c.matrix_color.shade(hue, s, l, x, width);
        Shades {
            deep: shade(-4.0, 0.80, 0.30),
            mid: shade(-10.0, 0.85, 0.52),
            pale: shade(-18.0, 0.80, 0.86),
            soft: shade(-14.0, 0.62, if c.light { 0.80 } else { 0.64 }),
        }
    }
}

fn paisley(s: &Shades, flower: bool) -> String {
    let edge = paisley_edge();
    let shrink = |k: f64| -> Vec<Point> {
        edge.iter()
            .map(|&(x, y)| (x * k + 1.0 * (1.0 - k), 26.0 + (y - 26.0) * k))
            .collect()
    };
    let beads: String = shrink(0.88)
        .iter()
        .step_by(2)
        .filter(|p| p.1 > -26.0)
        .map(|p| ellipse(p.0, p.1, 1.7, 1.7, 0.0))
        .collect();
    let n = edge.len();
    let lace: String = (0..n)
        .step_by(2)
        .filter(|&i| edge[i].1 > -40.0)
        .map(|i| {
            let (a, b) = (edge[(i + n - 1) % n], edge[(i + 1) % n]);
            let angle = (b.1 - a.1).atan2(b.0 - a.0) + PI / 2.0;
            let tip = polar(5.5, angle);
            ellipse(edge[i].0 + tip.0, edge[i].1 + tip.1, 3.6, 1.9, angle)
        })
        .collect();
    let inner = if flower {
        format!(
            "<path d=\"{}\" fill=\"{mid}\"/><path d=\"{}{}\" fill=\"{deep}\"/><path d=\"{}\" fill=\"{pale}\"/>",
            petals((0.0, 27.0), 8, 5.0, 15.0, 4.4),
            petals((0.0, 27.0), 8, 8.0, 8.0, 1.4),
            petals((9.0, -14.0), 5, 1.0, 10.0, 2.4),
            ellipse(0.0, 27.0, 3.6, 3.6, 0.0),
            mid = s.mid,
            deep = s.deep,
            pale = s.pale,
        )
    } else {
        format!(
            "<path d=\"{}{}{}\" fill=\"none\" stroke=\"{deep}\" stroke-width=\"2\"/><path d=\"{}\" fill=\"{mid}\"/>",
            spiral((-9.0, 32.0), 12.0, 1.7, 0.0, 1.0),
            spiral((13.0, 24.0), 10.0, 1.6, PI, -1.0),
            spiral((6.0, -1.0), 8.0, 1.5, PI / 2.0, 1.0),
            petals((14.0, -26.0), 5, 1.0, 7.0, 1.8),
            deep = s.deep,
            mid = s.mid,
        )
    };
    format!(
        "<path d=\"{lace}\" fill=\"{pale}\"/><path d=\"{}\" fill=\"{mid}\" stroke=\"{deep}\" stroke-width=\"1.5\"/>\
         <path d=\"{beads}\" fill=\"{pale}\"/><path d=\"{}\" fill=\"{soft}\" stroke=\"{pale}\" stroke-width=\"1.5\"/>{inner}",
        smooth_closed(&edge),
        smooth_closed(&shrink(0.76)),
        soft = s.soft,
        mid = s.mid,
        deep = s.deep,
        pale = s.pale,
    )
}

fn sprig(s: &Shades) -> String {
    let stem = |t: f64| (-34.0 + 60.0 * t, 22.0 - 34.0 * (t * PI * 0.62).sin());
    let mut leaves = String::new();
    let mut veins = String::new();
    for i in 0..7 {
        let t = i as f64 / 7.0;
        let (p, q) = (stem(t), stem(t + 0.05));
        let along = (q.1 - p.1).atan2(q.0 - p.0);
        let len = 17.0 - 11.0 * t;
        for side in [-1.0, 1.0] {
            let a = along + side * 0.95;
            let mid = polar(len / 2.0 + 1.0, a);
            leaves.push_str(&ellipse(p.0 + mid.0, p.1 + mid.1, len / 2.0, len * 0.19, a));
            let tip = polar(len * 0.75, a);
            veins.push_str(&line(p, (p.0 + tip.0, p.1 + tip.1)));
        }
    }
    let points: Vec<String> = (0..=10)
        .map(|i| {
            let p = stem(i as f64 / 10.0);
            format!("{} {}", num(p.0), num(p.1))
        })
        .collect();
    format!(
        "<path d=\"{leaves}\" fill=\"{pale}\"/><path d=\"{veins}\" fill=\"none\" stroke=\"{mid}\"/>\
         <path d=\"M{}{}\" fill=\"none\" stroke=\"{mid}\" stroke-width=\"2\" stroke-linecap=\"round\"/>",
        points.join("L"),
        spiral((32.0, -5.0), 7.0, 1.4, PI, 1.0),
        pale = s.pale,
        mid = s.mid,
    )
}

fn rosette(s: &Shades) -> String {
    format!(
        "<path d=\"{}\" fill=\"{mid}\"/><path d=\"{}{}\" fill=\"{pale}\"/>",
        petals((0.0, 0.0), 6, 3.0, 13.0, 3.6),
        petals((0.0, 0.0), 6, 5.0, 8.0, 1.5),
        ellipse(0.0, 0.0, 2.4, 2.4, 0.0),
        mid = s.mid,
        pale = s.pale,
    )
}

fn curl(s: &Shades) -> String {
    format!(
        "<path d=\"{}{}\" fill=\"none\" stroke=\"{mid}\" stroke-width=\"2\" stroke-linecap=\"round\"/><path d=\"{}\" fill=\"{pale}\"/>",
        spiral((-6.0, 2.0), 9.0, 1.6, 0.0, 1.0),
        spiral((9.0, -2.0), 6.5, 1.5, PI, 1.0),
        ellipse(1.5, 11.0, 2.0, 2.0, 0.0),
        mid = s.mid,
        pale = s.pale,
    )
}

fn ornament(rng: &mut Lcg, w: f64, h: f64, prefix: &str) -> String {
    const LAYERS: [(&[usize], f64, (f64, f64), f64); 3] = [
        (&[0, 1], 60.0, (0.85, 1.35), 12.0),
        (&[2], 34.0, (0.8, 1.25), 14.0),
        (&[3, 4], 15.0, (0.7, 1.15), 22.0),
    ];
    let mut placed: Vec<(f64, f64, f64)> = Vec::new();
    let mut out = String::new();
    for (motifs, radius, scales, tries) in LAYERS {
        for _ in 0..(w * h / 10_000.0 * tries) as usize {
            let (x, y) = (rng.rangef(0.0, w), rng.rangef(0.0, h));
            let scale = rng.rangef(scales.0, scales.1);
            let r = radius * scale * 0.86;
            if placed
                .iter()
                .any(|&(px, py, pr)| (px - x).hypot(py - y) < pr + r)
            {
                continue;
            }
            placed.push((x, y, r));
            let motif = motifs[rng.range(0, motifs.len() as u64) as usize];
            let turn = rng.range(0, 360);
            let flip = if rng.range(0, 2) == 0 { "-" } else { "" };
            let _ = write!(
                out,
                "<use href=\"#{prefix}o{motif}\" transform=\"translate({x:.0},{y:.0}) rotate({turn}) scale({flip}{scale:.2},{scale:.2})\"/>",
            );
        }
    }
    out
}

pub fn generate(c: &Colors, width: u32, height: u32, seed: u64, prefix: &str) -> String {
    let mut rng = Lcg::new(seed);
    let (w, h) = (f64::from(width), f64::from(height));

    let mut defs = String::new();
    let shades = |i: usize| Shades::new(c, w * i as f64 / 5.0, width);
    let motifs = [
        paisley(&shades(0), true),
        paisley(&shades(1), false),
        sprig(&shades(2)),
        rosette(&shades(3)),
        curl(&shades(4)),
    ];
    for (i, motif) in motifs.iter().enumerate() {
        let _ = write!(defs, "<g id=\"{prefix}o{i}\">{motif}</g>");
    }
    for kind in 0..FLAKE_KINDS {
        let _ = write!(defs, "<path id=\"{prefix}f{kind}\" d=\"{}\"/>", flake(kind));
    }
    let ornament = ornament(&mut rng, w, h, prefix);

    let margin = 60.0;
    let distance = h + 2.0 * margin;
    let mut css = format!(
        "@keyframes {prefix}fall{{from{{transform:translateY(-{margin}px)}}to{{transform:translateY({}px)}}}}",
        num(h + margin)
    );
    for a in SWING_ANGLES {
        let _ = write!(
            css,
            "@keyframes {prefix}sw{a}{{from{{transform:rotate({a}deg)}}to{{transform:rotate(-{a}deg)}}}}"
        );
    }

    let mut flakes = String::new();
    let count = ((w * h / AREA_PER_FLAKE).round() as usize).max(6);
    for _ in 0..count {
        let r = lerp(FLAKE_R, rng.rangef(0.0, 1.0).powf(1.6));
        let speed = flake_speed(r);
        let fall = distance / speed;
        let swing = FALL_PER_SWING / speed;
        let x = rng.rangef(0.0, w);
        let kind = if r < 5.0 {
            0
        } else {
            rng.range(1, FLAKE_KINDS as u64)
        };
        let angle = SWING_ANGLES[rng.range(0, SWING_ANGLES.len() as u64) as usize];
        let rope = rng.rangef(42.0, 62.0);
        let lightness = if c.light {
            rng.rangef(0.42, 0.62)
        } else {
            rng.rangef(0.80, 0.97)
        };
        let color = c.matrix_color.shade(-14.0, 0.9, lightness, x, width);
        let _ = write!(
            flakes,
            "<g style=\"animation:{prefix}fall {fall:.1}s linear -{d1:.1}s infinite\"><g transform=\"translate({x:.0},-{rope:.0})\">\
             <g style=\"animation:{prefix}sw{angle} {swing:.2}s ease-in-out -{d2:.2}s infinite alternate\">\
             <use href=\"#{prefix}f{kind}\" transform=\"translate(0,{rope:.0}) scale({scale:.2})\" stroke=\"{color}\"/></g></g></g>",
            d1 = rng.rangef(0.0, fall),
            d2 = rng.rangef(0.0, swing * 2.0),
            scale = r / 10.0,
        );
    }

    let ornament_opacity = if c.light { ".45" } else { ".46" };
    format!(
        "<defs>{defs}</defs><style>{css}</style><g opacity=\"{ornament_opacity}\">{ornament}</g>\
         <g fill=\"none\" stroke-width=\"1.5\" stroke-linecap=\"round\">{flakes}</g>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ColorScheme, Theme, Tint};

    fn colors() -> Colors {
        Theme {
            scheme: ColorScheme::Winter,
            tint: Tint::Blue,
            ..Theme::DARK
        }
        .colors()
    }

    #[test]
    fn bigger_flakes_fall_slower() {
        assert!(flake_speed(3.0) > flake_speed(8.0));
        assert!(flake_speed(8.0) > flake_speed(15.0));
    }

    #[test]
    fn flakes_fall_past_the_bottom_of_the_canvas() {
        let svg = generate(&colors(), 990, 1200, 7, "w");
        assert!(svg.contains("to{transform:translateY(1260px)}"));
    }

    #[test]
    fn output_is_deterministic_and_references_resolve() {
        let svg = generate(&colors(), 990, 1200, 7, "w");
        assert_eq!(svg, generate(&colors(), 990, 1200, 7, "w"));
        assert_eq!(svg.matches("<g").count(), svg.matches("</g>").count());
        for name in svg.split("animation:").skip(1) {
            let name = name.split(' ').next().unwrap();
            assert!(svg.contains(&format!("@keyframes {name}{{")), "{name}");
        }
        for id in svg.split("href=\"#").skip(1) {
            let id = id.split('"').next().unwrap();
            assert!(svg.contains(&format!("id=\"{id}\"")), "{id}");
        }
    }
}
