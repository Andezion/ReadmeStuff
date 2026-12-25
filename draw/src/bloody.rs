use crate::backdrop::{ellipse, num, smooth_closed};
use crate::rng::Lcg;
use crate::theme::Colors;
use std::f64::consts::TAU;
use std::fmt::Write;

const SPLAT_R: (f64, f64) = (20.0, 74.0);
const DRIP_R: (f64, f64) = (2.2, 7.0);
const DRIP_LEN: (f64, f64) = (55.0, 250.0);
const DRIP_SPEED: (f64, f64) = (50.0, 20.0);
const MIN_DRIPS: f64 = 3.0;
const MAX_DRIPS: f64 = 6.0;

const AREA_PER_SPLAT: f64 = 62_000.0;
const IMPACT: f64 = 0.45;

fn lerp((a, b): (f64, f64), t: f64) -> f64 {
    a + (b - a) * t
}

fn drip_count(size: f64) -> usize {
    lerp((MIN_DRIPS, MAX_DRIPS), size).round() as usize
}

fn drip_run(r: f64) -> (f64, f64) {
    let t = (r - DRIP_R.0) / (DRIP_R.1 - DRIP_R.0);
    let len = lerp(DRIP_LEN, t);
    (len, len / lerp(DRIP_SPEED, t))
}

fn blob(rng: &mut Lcg, cx: f64, cy: f64, r: f64) -> String {
    let n = 11;
    let points: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = (i as f64 + rng.rangef(-0.25, 0.25)) / n as f64 * TAU;
            let k = r * rng.rangef(0.8, 1.05);
            (cx + a.cos() * k, cy + a.sin() * k)
        })
        .collect();
    smooth_closed(&points)
}

fn blot(rng: &mut Lcg, r: f64) -> String {
    let mut d = blob(rng, 0.0, 0.0, r * 0.62);
    for i in 0..13 {
        let a = (i as f64 + rng.rangef(-0.4, 0.4)) / 13.0 * TAU;
        let dist = r * rng.rangef(0.5, 0.68);
        let size = r * rng.rangef(0.08, 0.2);
        d.push_str(&ellipse(
            a.cos() * dist,
            a.sin() * dist,
            size * rng.rangef(1.0, 1.5),
            size,
            a,
        ));
    }
    let jets = 7 + (r / 12.0) as usize;
    for i in 0..jets {
        let a = (i as f64 + rng.rangef(-0.45, 0.45)) / jets as f64 * TAU;
        let len = r * rng.rangef(0.78, 1.25);
        let bead = r * rng.rangef(0.025, 0.07);
        let at = |along: f64, side: f64| {
            format!(
                "{} {}",
                num(a.cos() * along - a.sin() * side),
                num(a.sin() * along + a.cos() * side)
            )
        };
        let (root, neck) = (r * 0.16, bead * 0.45);
        d.push_str(&format!(
            "M{}Q{} {}L{}Q{} {}Z",
            at(r * 0.45, -root),
            at(r * 0.66, -neck),
            at(len, -neck),
            at(len, neck),
            at(r * 0.66, neck),
            at(r * 0.45, root),
        ));
        d.push_str(&ellipse(a.cos() * len, a.sin() * len, bead * 1.5, bead, a));
    }
    d
}

fn spatter(rng: &mut Lcg, r: f64) -> String {
    let mut d = String::new();
    let count = 22 + (r * 0.8) as usize;
    let heading = rng.rangef(0.0, TAU);
    for i in 0..count {
        let a = if i % 3 == 0 {
            rng.rangef(0.0, TAU)
        } else {
            heading + rng.rangef(-0.9, 0.9)
        };
        let far = rng.rangef(0.0, 1.0);
        let heavy = rng.rangef(0.0, 1.0).powi(3);
        let dist = r * (0.95 + 1.35 * far);
        let size = (r * 0.11 * (1.0 - 0.6 * far) * (0.12 + 0.88 * heavy)).max(0.7);
        let stretch = rng.rangef(1.0, 2.2);
        d.push_str(&ellipse(
            a.cos() * dist,
            a.sin() * dist,
            size * stretch,
            size,
            a,
        ));
    }
    d
}

struct Drip {
    x: f64,
    r: f64,
    len: f64,
    start: f64,
    end: f64,
}

pub fn generate(c: &Colors, width: u32, height: u32, seed: u64, prefix: &str) -> String {
    let mut rng = Lcg::new(seed);
    let (w, h) = (f64::from(width), f64::from(height));
    let count = ((w * h / AREA_PER_SPLAT).round() as usize).max(2);
    let base_l = if c.light { 0.31 } else { 0.33 };

    let mut css = String::new();
    let mut body = String::new();

    for i in 0..count {
        let size = rng.rangef(0.0, 1.0).powi(2);
        let r = lerp(SPLAT_R, size).min(h * 0.4);
        let x = rng.rangef(0.0, w);
        let y = (i as f64 + rng.rangef(0.0, 1.0)) / count as f64 * h;
        let shade = |s: f64, l: f64| c.matrix_color.shade(0.0, s, l, x, width);
        let main = shade(0.88, base_l);
        let dark = shade(0.92, base_l * 0.55);
        let shine = shade(0.75, base_l + 0.24);

        let n = drip_count(size);
        let drips: Vec<Drip> = (0..n)
            .map(|k| {
                let r_max = lerp((4.2, DRIP_R.1), size);
                let dr = rng.rangef(DRIP_R.0, r_max);
                let (len, time) = drip_run(dr);
                let slot = (k as f64 + rng.rangef(0.2, 0.8)) / n as f64;
                let start = IMPACT + rng.rangef(0.15, 1.4);
                Drip {
                    x: (slot - 0.5) * r * 1.15,
                    r: dr,
                    len,
                    start,
                    end: start + time,
                }
            })
            .collect();

        let last = drips.iter().map(|d| d.end).fold(0.0, f64::max);
        let mark_fade = last + rng.rangef(0.0, 1.5);
        let mark_gone = mark_fade + 3.0;
        let cycle = mark_gone + rng.rangef(0.5, 3.5);
        let delay = -rng.rangef(0.0, cycle);
        let pct = |t: f64| format!("{:.2}%", t / cycle * 100.0);
        let id = format!("{prefix}{i}");

        let _ = write!(
            css,
            "@keyframes {id}b{{0%{{opacity:.2;transform:scale(2.4)}}{hit}{{opacity:1;transform:scale(1)}}{after},to{{opacity:0;transform:scale(1)}}}}\
             @keyframes {id}m{{0%,{hit}{{opacity:0;transform:scale(.15)}}{after}{{opacity:1;transform:scale(.2)}}{over}{{transform:scale(1.12)}}{rest}{{transform:scale(1)}}{fade}{{opacity:1;transform:scale(1)}}{gone},to{{opacity:0;transform:scale(1)}}}}",
            hit = pct(IMPACT),
            after = pct(IMPACT + 0.02),
            over = pct(IMPACT + 0.14),
            rest = pct(IMPACT + 0.3),
            fade = pct(mark_fade),
            gone = pct(mark_gone),
        );

        let _ = write!(
            body,
            "<g transform=\"translate({},{})\" fill=\"{main}\">",
            num(x),
            num(y)
        );

        for (k, d) in drips.iter().enumerate() {
            let run = d.end - d.start;
            let _ = write!(
                css,
                "@keyframes {id}o{k}{{0%,{s}{{opacity:0}}{s2},{f}{{opacity:1}}{g},to{{opacity:0}}}}\
                 @keyframes {id}t{k}{{0%,{s}{{transform:scaleY(0)}}{e},to{{transform:scaleY(1)}}}}\
                 @keyframes {id}h{k}{{0%,{s}{{transform:translateY(0)}}{e},to{{transform:translateY({len}px)}}}}",
                s = pct(d.start),
                s2 = pct(d.start + 0.05),
                f = pct(d.start + run * 0.6),
                e = pct(d.end),
                g = pct(d.end + 1.0),
                len = num(d.len),
            );
            let anim = |name: &str, ease: &str| {
                format!("animation:{id}{name}{k} {cycle:.2}s {ease} {delay:.2}s infinite")
            };
            let flow = "cubic-bezier(.3,.3,.6,1)";
            let (r, len) = (d.r, d.len);
            let _ = write!(
                body,
                "<g transform=\"translate({x},{y})\"><g style=\"{fade}\">\
                 <path d=\"M{a} 0L{b} {l}H{nb}L{na} 0Z\" style=\"{tail}\"/>\
                 <g style=\"{head}\"><path d=\"M0 {top}C{q} {mid} {r} {mid2} {r} 0A{r} {r} 0 0 1 {nr} 0C{nr} {mid2} {nq} {mid} 0 {top}Z\"/>\
                 <ellipse cx=\"{hx}\" rx=\"{hr}\" ry=\"{hr2}\" fill=\"{shine}\" opacity=\".7\"/></g></g></g>",
                x = num(d.x),
                y = num(r_offset(size, lerp(SPLAT_R, size))),
                fade = anim("o", "linear"),
                tail = anim("t", flow),
                head = anim("h", flow),
                a = num(r * 0.8),
                na = num(-r * 0.8),
                b = num(r * 0.42),
                nb = num(-r * 0.42),
                l = num(len),
                top = num(-r * 2.6),
                q = num(r * 0.4),
                nq = num(-r * 0.4),
                mid = num(-r * 1.5),
                mid2 = num(-r * 0.8),
                r = num(r),
                nr = num(-r),
                hx = num(-r * 0.35),
                hr = num(r * 0.18),
                hr2 = num(r * 0.35),
            );
        }

        let mut texture = String::new();
        for _ in 0..3 + (size * 4.0) as usize {
            let a = rng.rangef(0.0, TAU);
            let dist = r * rng.rangef(0.0, 0.42);
            let br = r * rng.rangef(0.1, 0.32);
            texture.push_str(&blob(&mut rng, a.cos() * dist, a.sin() * dist, br));
        }
        let _ = write!(
            body,
            "<g style=\"animation:{id}m {cycle:.2}s linear {delay:.2}s infinite\">\
             <path d=\"{blot}{spatter}\"/><path d=\"{texture}\" fill=\"{dark}\" opacity=\".55\"/>\
             <path d=\"{gloss}\" fill=\"{shine}\" opacity=\".5\"/></g>\
             <circle r=\"{ball}\" style=\"animation:{id}b {cycle:.2}s ease-in {delay:.2}s infinite\"/></g>",
            blot = blot(&mut rng, r),
            spatter = spatter(&mut rng, r),
            gloss = ellipse(-r * 0.28, -r * 0.34, r * 0.16, r * 0.045, -0.6),
            ball = num(r * 0.3),
        );
    }

    format!("<g opacity=\".8\"><style>{css}</style>{body}</g>")
}

fn r_offset(size: f64, r: f64) -> f64 {
    r * (0.3 + 0.08 * size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ColorScheme, Theme, Tint};

    fn colors() -> Colors {
        Theme {
            scheme: ColorScheme::BloodyMary,
            tint: Tint::Red,
            ..Theme::DARK
        }
        .colors()
    }

    #[test]
    fn bigger_splats_drip_more_within_three_to_six() {
        let counts: Vec<usize> = (0..=10).map(|i| drip_count(i as f64 / 10.0)).collect();
        assert!(counts.is_sorted());
        assert_eq!((counts[0], counts[10]), (3, 6));
    }

    #[test]
    fn bigger_drips_run_further_and_slower() {
        let runs: Vec<(f64, f64)> = [2.2, 3.5, 5.0, 7.0].map(drip_run).to_vec();
        for pair in runs.windows(2) {
            let ((l0, t0), (l1, t1)) = (pair[0], pair[1]);
            assert!(l1 > l0);
            assert!(l1 / t1 < l0 / t0);
        }
    }

    #[test]
    fn output_is_deterministic_and_every_animation_is_defined() {
        let svg = generate(&colors(), 990, 1200, 7, "b");
        assert_eq!(svg, generate(&colors(), 990, 1200, 7, "b"));
        assert_eq!(svg.matches("<g").count(), svg.matches("</g>").count());
        for name in svg.split("animation:").skip(1) {
            let name = name.split(' ').next().unwrap();
            assert!(svg.contains(&format!("@keyframes {name}{{")), "{name}");
        }
    }
}
