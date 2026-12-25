use crate::theme::{ColorScheme, Colors};
use crate::{bloody, matrix, winter};

pub fn generate(c: &Colors, width: u32, height: u32, seed: u64, prefix: &str) -> String {
    let scene = match c.scheme {
        ColorScheme::Matrix => {
            return matrix::generate(
                width,
                height,
                c.matrix_color,
                c.matrix_opacity,
                seed,
                prefix,
            );
        }
        ColorScheme::BloodyMary => bloody::generate(c, width, height, seed, prefix),
        ColorScheme::Winter => winter::generate(c, width, height, seed, prefix),
    };
    format!(
        "<style>text:not([fill=\"{bg}\"]){{paint-order:stroke;stroke:{bg};stroke-width:3px;stroke-linejoin:round}}</style>{scene}",
        bg = c.bg
    )
}

pub fn num(v: f64) -> String {
    let s = format!("{v:.1}");
    let s = s.strip_suffix(".0").unwrap_or(&s);
    if s == "-0" { "0".into() } else { s.into() }
}

pub fn smooth_closed(points: &[(f64, f64)]) -> String {
    let n = points.len();
    let at = |i: usize| points[i % n];
    let mut d = format!("M{} {}", num(at(0).0), num(at(0).1));
    for i in 0..n {
        let (p0, p1, p2, p3) = (at(i + n - 1), at(i), at(i + 1), at(i + 2));
        d.push_str(&format!(
            "C{} {} {} {} {} {}",
            num(p1.0 + (p2.0 - p0.0) / 6.0),
            num(p1.1 + (p2.1 - p0.1) / 6.0),
            num(p2.0 - (p3.0 - p1.0) / 6.0),
            num(p2.1 - (p3.1 - p1.1) / 6.0),
            num(p2.0),
            num(p2.1),
        ));
    }
    d.push('Z');
    d
}

pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64, angle: f64) -> String {
    let (dx, dy) = (rx * angle.cos(), rx * angle.sin());
    let deg = angle.to_degrees().round();
    let (rx, ry) = (num(rx), num(ry));
    format!(
        "M{} {}A{rx} {ry} {deg} 1 1 {} {}A{rx} {ry} {deg} 1 1 {} {}Z",
        num(cx - dx),
        num(cy - dy),
        num(cx + dx),
        num(cy + dy),
        num(cx - dx),
        num(cy - dy),
    )
}
