use crate::{data::*, refusal::*, spec::*};
use base64::{Engine, engine::general_purpose::STANDARD};
use charts_rs::{Circle, Color, Polyline, Rect};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};
pub const REGULAR: &[u8] = include_bytes!("../assets/fonts/Regular.otf");
pub const BOLD: &[u8] = include_bytes!("../assets/fonts/Bold.otf");
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn font_style() -> &'static str {
    static STYLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    STYLE.get_or_init(|| {
        let regular = include_bytes!("../assets/fonts/Regular.woff2").as_slice();
        let bold = include_bytes!("../assets/fonts/Bold.woff2").as_slice();
        [(400,regular),(700,bold)].into_iter().map(|(weight,bytes)|format!(
            "@font-face{{font-family:'Source Sans 3';font-weight:{weight};src:url(data:font/woff2;base64,{}) format('woff2')}}",STANDARD.encode(bytes)
        )).collect()
    })
}
struct Ink {
    bg: &'static str,
    text: &'static str,
    muted: &'static str,
    grid: &'static str,
    series: [&'static str; 6],
}
impl Ink {
    fn new(t: Theme) -> Self {
        match t {
            Theme::Light => Self {
                bg: "#FAFAF7",
                text: "#172C2B",
                muted: "#4D6260",
                grid: "#CFD9D6",
                series: [
                    "#127572", "#AD642B", "#6679A8", "#9B526B", "#627B42", "#705C94",
                ],
            },
            Theme::Dark => Self {
                bg: "#152626",
                text: "#F3F5EE",
                muted: "#B1C4C0",
                grid: "#3A5150",
                series: [
                    "#65CDBF", "#F0AE73", "#A3B5EE", "#E5A4B9", "#B7CF86", "#C6B4E3",
                ],
            },
        }
    }
}
fn measure(text: &str, size: f64, bold: bool) -> f64 {
    static REG: std::sync::LazyLock<ttf_parser::Face> = std::sync::LazyLock::new(|| {
        ttf_parser::Face::parse(REGULAR, 0).expect("bundled regular font")
    });
    static HEAVY: std::sync::LazyLock<ttf_parser::Face> =
        std::sync::LazyLock::new(|| ttf_parser::Face::parse(BOLD, 0).expect("bundled bold font"));
    let font = if bold { &*HEAVY } else { &*REG };
    text.chars()
        .map(|c| {
            font.glyph_index(c)
                .and_then(|g| font.glyph_hor_advance(g))
                .unwrap_or(font.units_per_em()) as f64
        })
        .sum::<f64>()
        * size
        / f64::from(font.units_per_em())
}
fn wrap(text: &str, width: f64, size: f64, bold: bool) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if measure(word, size, bold) > width {
            return Err(err(
                SPEC,
                "A label exceeds the available width; shorten it or choose wide layout",
            ));
        }
        let next = if line.is_empty() {
            word.into()
        } else {
            format!("{line} {word}")
        };
        if measure(&next, size, bold) > width {
            lines.push(line);
            line = word.into()
        } else {
            line = next
        }
    }
    if !line.is_empty() {
        lines.push(line)
    }
    Ok(lines)
}
struct Canvas {
    svg: String,
    ink: Ink,
}
impl Canvas {
    fn text(
        &mut self,
        (x, y): (f64, f64),
        s: &str,
        size: u8,
        bold: bool,
        anchor: &str,
        attrs: &str,
    ) {
        let color = if bold { self.ink.text } else { self.ink.muted };
        let weight = if bold { 700 } else { 400 };
        let _ = writeln!(
            self.svg,
            r#"<text x="{x:.3}" y="{y:.3}" fill="{color}" font-size="{size}" font-weight="{weight}" text-anchor="{anchor}" {attrs}>{}</text>"#,
            escape(s)
        );
    }
    fn rule(&mut self, x: f64, y: f64, x2: f64, y2: f64) {
        let _ = writeln!(
            self.svg,
            r#"<line x1="{x:.3}" y1="{y:.3}" x2="{x2:.3}" y2="{y2:.3}" stroke="{}"/>"#,
            self.ink.grid
        );
    }
}
fn ordered(rel: &Relation, c: &str) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for r in &rel.rows {
        let v = field(r, c)?;
        if seen.insert(v) {
            result.push(v.into())
        }
    }
    Ok(result)
}
pub fn svg(s: &Spec, rel: &Relation, meta: &Value, assess: &Assessment) -> Result<String> {
    rel.validate(s)?;
    let (w, h) = s.layout.size();
    let (width, height) = (w as f64, h as f64);
    let left = 32.;
    let usable = width - 2. * left;
    let mut c = Canvas {
        svg: String::new(),
        ink: Ink::new(s.theme),
    };
    writeln!(c.svg,r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="'Source Sans 3'" data-key-cols="{}"><title>{}</title><metadata id="cmdrvl-chart-metadata">{}</metadata><defs><style>{}</style></defs><rect width="{w}" height="{h}" fill="{}"/>"#,escape(&serde_json::to_string(&s.data.key).unwrap()),escape(&s.title),escape(&meta.to_string()),font_style(),c.ink.bg).unwrap();
    let mut y = 24.;
    if assess.band == "BLOCK" {
        y += 22.;
        c.text((left, y), "DRAFT — BLOCKED", 20, true, "start", "");
        y += 8.;
    }
    for line in wrap(&s.title, usable, 36., true)? {
        y += 40.;
        c.text((left, y), &line, 36, true, "start", "");
    }
    for line in wrap(&s.subtitle, usable, 21., false)? {
        y += 26.;
        c.text((left, y), &line, 21, false, "start", "");
    }
    let mut cats = ordered(rel, &s.data.x)?;
    if !s.data.x_order.is_empty() {
        let a: BTreeSet<_> = cats.iter().collect();
        let b: BTreeSet<_> = s.data.x_order.iter().collect();
        if a != b || b.len() != s.data.x_order.len() {
            return Err(err(SPEC, "x_order must name each category exactly once"));
        }
        cats = s.data.x_order.clone();
    }
    let series = if let Some(col) = &s.data.series {
        ordered(rel, col)?
    } else {
        vec![String::new()]
    };
    if series.len() > c.ink.series.len() {
        return Err(err(SPEC, "Split more than six series into separate charts"));
    }
    if s.data.series.is_some() {
        y += 30.;
        let mut x = left;
        for (i, v) in series.iter().enumerate() {
            let name = s.data.series_labels.get(v).unwrap_or(v);
            let wid = measure(name, 18., false) + 40.;
            if x + wid > width - left {
                x = left;
                y += 24.;
            }
            writeln!(
                c.svg,
                r#"<circle cx="{x}" cy="{}" r="5" fill="{}"/>"#,
                y - 5.,
                c.ink.series[i]
            )
            .unwrap();
            c.text((x + 12., y), name, 18, false, "start", "");
            x += wid;
        }
    }
    let mut footer = Vec::new();
    let mut seen = BTreeSet::new();
    for note in s
        .footnotes
        .iter()
        .chain(assess.notes.iter())
        .chain(
            s.panels
                .iter()
                .filter(|p| !p.y_zero && s.kind.bar())
                .map(|p| &p.axis_break_disclosure),
        )
        .chain(std::iter::once(&s.source_line))
    {
        if seen.insert(note) {
            footer.extend(wrap(note, usable, 17., false)?);
        }
    }
    if s.provenance.show_footer_stamp {
        footer.push(format!(
            "Spec {} · Data {}",
            s.spec_id,
            meta["data_hash"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(19)
                .collect::<String>()
        ));
    }
    let foot_y = height - 22. - footer.len() as f64 * 21.;
    if !footer.is_empty() {
        c.rule(left, foot_y, width - left, foot_y);
        for (i, line) in footer.iter().enumerate() {
            c.text(
                (left, foot_y + 21. * (i + 1) as f64),
                line,
                17,
                false,
                "start",
                "",
            )
        }
    }
    let columns = if s.layout == Layout::Wide && s.panels.len() > 1 {
        2
    } else {
        1
    };
    let rows = s.panels.len().div_ceil(columns);
    let top = y + 20.;
    let panel_height = (foot_y - top - 8.) / rows as f64;
    let panel_width = (usable + 22.) / columns as f64 - 22.;
    for (i, p) in s.panels.iter().enumerate() {
        let area = Area {
            x: left + (i % columns) as f64 * (panel_width + 22.),
            y: top + (i / columns) as f64 * panel_height,
            w: panel_width,
            h: panel_height,
        };
        PanelPlot {
            s,
            p,
            rel,
            cats: &cats,
            series: &series,
        }
        .draw(&mut c, area)?;
    }
    c.svg.push_str("</svg>\n");
    Ok(c.svg)
}
#[derive(Clone, Copy)]
struct Area {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
struct PanelPlot<'a> {
    s: &'a Spec,
    p: &'a Panel,
    rel: &'a Relation,
    cats: &'a [String],
    series: &'a [String],
}
fn scaled(v: f64) -> f32 {
    (v * 100.) as f32
}
impl PanelPlot<'_> {
    fn draw(&self, c: &mut Canvas, a: Area) -> Result<()> {
        let Self {
            s,
            p,
            rel,
            cats,
            series,
        } = *self;
        let horizontal = s.kind == Kind::Hbar;
        let caption = |k: &str| {
            s.data
                .x_labels
                .get(k)
                .map_or_else(|| k.to_owned(), Clone::clone)
        };
        let left = a.x
            + if horizontal {
                cats.iter()
                    .map(|k| measure(&caption(k), 17., false))
                    .fold(0., f64::max)
                    + 12.
            } else {
                58.
            };
        let right = a.x + a.w - 36.;
        let top = a.y + 46.;
        let bottom = a.y + a.h - 42.;
        if right - left < 70. || bottom - top < 48. {
            return Err(err(
                SPEC,
                "Chart content does not fit. Use tall or wide layout, or split the panels.",
            ));
        }
        let mut cats = cats.to_vec();
        let mut totals = BTreeMap::<String, f64>::new();
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        let mut xmin = f64::INFINITY;
        let mut xmax = f64::NEG_INFINITY;
        for r in &rel.rows {
            let v = num(field(r, &p.y)?)?;
            let x = field(r, &s.data.x)?;
            lo = lo.min(v);
            hi = hi.max(v);
            *totals.entry(x.to_owned()).or_default() += v;
            if s.kind == Kind::Scatter {
                let x = num(x)?;
                xmin = xmin.min(x);
                xmax = xmax.max(x)
            }
        }
        if horizontal && s.data.x_order.is_empty() {
            cats.sort_by(|a, b| totals[b].total_cmp(&totals[a]));
        }
        if s.stacked {
            hi = totals.values().copied().fold(hi, f64::max)
        }
        for r in &p.reference_lines {
            match r.axis {
                Axis::Y => {
                    lo = lo.min(r.value);
                    hi = hi.max(r.value)
                }
                Axis::X if s.kind == Kind::Scatter => {
                    xmin = xmin.min(r.value);
                    xmax = xmax.max(r.value)
                }
                Axis::X => {}
            }
        }
        if p.y_zero {
            lo = lo.min(0.);
            hi = hi.max(0.)
        } else {
            let pad = ((hi - lo) * 0.08).max(lo.abs() * 0.005).max(1e-12);
            lo -= pad;
            hi += pad;
        }
        if hi == lo {
            hi = lo + 1.;
        }
        // Whole, evenly spaced ticks leave room above the largest value label.
        let intervals = if horizontal || bottom - top > 150. {
            4.
        } else {
            2.
        };
        let rough = (hi - lo) / intervals;
        let decade = 10f64.powi(rough.log10().floor() as i32);
        let multiple = [1., 2., 2.5, 5., 10.]
            .into_iter()
            .find(|m| m * decade >= rough)
            .unwrap_or(10.);
        let step = multiple * decade;
        if !step.is_finite() || step <= 0. {
            return Err(err(
                NUMBER,
                "Values cannot be represented on a finite linear axis",
            ));
        }
        lo = (lo / step).floor() * step;
        hi = (hi / step).ceil() * step;
        let tick_count = ((hi - lo) / step).round() as usize;
        if tick_count == 0 || tick_count > 12 {
            return Err(err(
                NUMBER,
                "Values cannot be separated at plotting precision",
            ));
        }
        if xmin == xmax {
            let pad = (xmin.abs() * 0.01).max(0.5);
            xmin -= pad;
            xmax += pad;
        }
        let axis = |v: f64| {
            let t = (v - lo) / (hi - lo);
            if horizontal {
                left + t * (right - left)
            } else {
                bottom - t * (bottom - top)
            }
        };
        let base_val = 0f64.clamp(lo, hi);
        let base = axis(base_val);
        let band = if horizontal {
            (bottom - top) / cats.len() as f64
        } else {
            (right - left) / cats.len() as f64
        };
        let cat_pos = |i: usize| {
            if horizontal {
                top + band * (i as f64 + 0.5)
            } else {
                left + band * (i as f64 + 0.5)
            }
        };
        let xpos = |v: f64| left + (v - xmin) / (xmax - xmin) * (right - left);
        writeln!(c.svg,r#"<g data-panel="{}" data-axis-kind="{}" data-baseline-px="{base:.6}" data-y-zero="{}" data-stacked="{}" data-x-metric="{}" data-axis-break="{}">"#,escape(&p.id),serde_json::to_value(s.kind).unwrap().as_str().unwrap(),p.y_zero,s.stacked,escape(&s.data.x),escape(&p.axis_break_disclosure)).unwrap();
        c.text((a.x, a.y + 22.), &p.title, 22, true, "start", "");
        for i in 0..=tick_count {
            let value = lo + step * i as f64;
            let v = axis(value);
            let places = usize::from(p.y_format.decimals).max(
                ((-decade.log10()).round() as i32 + i32::from(multiple == 2.5)).max(0) as usize,
            );
            let number = if places > 12 {
                format!("{value:.2e}")
            } else {
                format!("{value:.places$}")
            };
            let tick = if p.y_format.unit == "$" {
                format!("${number}")
            } else {
                format!("{number}{}", p.y_format.unit)
            };
            if horizontal {
                c.rule(v, top, v, bottom);
                c.text((v, bottom + 22.), &tick, 16, false, "middle", "")
            } else {
                c.rule(left, v, right, v);
                c.text((left - 8., v + 5.), &tick, 16, false, "end", "")
            }
        }
        if s.kind != Kind::Scatter {
            for (i, k) in cats.iter().enumerate() {
                let v = cat_pos(i);
                let t = caption(k);
                if horizontal {
                    if band < 20. {
                        return Err(err(SPEC, "Too many categories for this layout"));
                    }
                    c.text((left - 9., v + 5.), &t, 17, false, "end", "");
                } else {
                    let lines = wrap(&t, band - 3., 16., false)?;
                    if lines.len() > 2 {
                        return Err(err(SPEC, "Category labels exceed two lines"));
                    }
                    for (j, line) in lines.iter().enumerate() {
                        c.text(
                            (v, bottom + 20. + 17. * j as f64),
                            line,
                            16,
                            false,
                            "middle",
                            "",
                        )
                    }
                }
            }
        } else {
            for v in [xmin, xmax] {
                c.text(
                    (xpos(v), bottom + 22.),
                    &format!("{v}"),
                    16,
                    false,
                    "middle",
                    "",
                )
            }
        }
        for r in &p.reference_lines {
            let (x1, y1, x2, y2) = match r.axis {
                Axis::Y if horizontal => (axis(r.value), top, axis(r.value), bottom),
                Axis::Y => (left, axis(r.value), right, axis(r.value)),
                Axis::X if s.kind == Kind::Scatter => (xpos(r.value), top, xpos(r.value), bottom),
                Axis::X => {
                    if r.value.fract() != 0. || r.value < 0. || r.value >= cats.len() as f64 {
                        return Err(err(
                            SPEC,
                            "Categorical reference position is a zero-based category index",
                        ));
                    }
                    let pos = cat_pos(r.value as usize);
                    if horizontal {
                        (left, pos, right, pos)
                    } else {
                        (pos, top, pos, bottom)
                    }
                }
            };
            writeln!(c.svg,r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{}" stroke-dasharray="4 4"/>"#,c.ink.muted).unwrap();
            c.text((x1 + 3., y1 - 4.), &r.label, 15, false, "start", "");
        }
        let mut stack = BTreeMap::<String, f64>::new();
        let mut marks = String::new();
        let mut labels = Vec::new();
        for (si, group) in series.iter().enumerate() {
            let color = Color::from(c.ink.series[si]);
            let mut points = Vec::new();
            for row in &rel.rows {
                if let Some(col) = &s.data.series
                    && field(row, col)? != group
                {
                    continue;
                }
                let raw = field(row, &p.y)?;
                let v = num(raw)?;
                let k = key(row, &s.data.key)?;
                let x = field(row, &s.data.x)?;
                let ci = cats
                    .iter()
                    .position(|k| k == x)
                    .expect("validated category");
                let pos = cat_pos(ci);
                let mut ds = vec![
                    ("key".into(), k.clone()),
                    ("metric".into(), p.y.clone()),
                    ("value".into(), raw.into()),
                    ("series".into(), group.clone()),
                ];
                let (lx, ly) = if s.kind.bar() {
                    let count = if s.stacked { 1 } else { series.len() };
                    let slot = band * 0.75 / count as f64;
                    let wide = slot.min(64.) * 0.9;
                    let along =
                        pos - band * 0.375 + slot * (if s.stacked { 0.5 } else { si as f64 + 0.5 });
                    let start = if s.stacked {
                        *stack.entry(x.into()).or_default()
                    } else {
                        base_val
                    };
                    let end = if s.stacked {
                        stack.insert(x.into(), start + v);
                        start + v
                    } else {
                        v
                    };
                    let (a, b) = (axis(start), axis(end));
                    let (px, py, w, h) = if horizontal {
                        (a.min(b), along - wide / 2., (b - a).abs(), wide)
                    } else {
                        (along - wide / 2., a.min(b), wide, (b - a).abs())
                    };
                    marks.push_str(
                        &Rect {
                            left: scaled(px),
                            top: scaled(py),
                            width: scaled(w),
                            height: scaled(h),
                            fill: Some(color.into()),
                            dataset: ds,
                            ..Default::default()
                        }
                        .svg(),
                    );
                    if horizontal {
                        (b + if v >= 0. { 6. } else { -6. }, along + 5.)
                    } else {
                        (along, b + if v >= 0. { -7. } else { 17. })
                    }
                } else {
                    let px = if s.kind == Kind::Scatter {
                        xpos(num(x)?)
                    } else {
                        pos
                    };
                    let py = axis(v);
                    points.push((ci, (scaled(px), scaled(py)).into()));
                    if !p.show_points {
                        ds.push(("role".into(), "line-vertex".into()));
                    }
                    marks.push_str(
                        &Circle {
                            cx: scaled(px),
                            cy: scaled(py),
                            r: if p.show_points { scaled(4.8) } else { 0. },
                            fill: Some(color),
                            dataset: ds,
                            ..Default::default()
                        }
                        .svg(),
                    );
                    (px, py - 9.)
                };
                if p.label_series
                    .as_ref()
                    .is_some_and(|list| list.contains(group))
                {
                    labels.push((
                        lx,
                        ly,
                        k,
                        label(decimal(raw)?, &p.y_format.unit, p.y_format.decimals),
                        v,
                    ));
                }
            }
            if s.kind == Kind::Line {
                if !p.show_points && points.len() < 2 {
                    return Err(err(
                        SPEC,
                        "A line without markers needs at least two points per series",
                    ));
                }
                points.sort_by_key(|(i, _)| *i);
                writeln!(
                    c.svg,
                    r#"<g data-series="{}" transform="scale(0.01)">"#,
                    escape(group)
                )
                .unwrap();
                c.svg.push_str(
                    &Polyline {
                        points: points.into_iter().map(|(_, p)| p).collect(),
                        color: Some(color),
                        stroke_width: 300.,
                    }
                    .svg(),
                );
                c.svg.push_str("</g>");
            }
        }
        writeln!(c.svg, r#"<g transform="scale(0.01)">{marks}</g>"#).unwrap();
        for (x, y, k, label, v) in labels {
            let attrs = format!(
                r#"data-key="{}" data-metric="{}" data-unit="{}" data-role="value-label""#,
                escape(&k),
                escape(&p.y),
                escape(&p.y_format.unit)
            );
            let anchor = if !horizontal {
                "middle"
            } else if v >= 0. {
                "start"
            } else {
                "end"
            };
            c.text((x, y), &label, 17, true, anchor, &attrs);
        }
        c.svg.push_str("</g>");
        Ok(())
    }
}
