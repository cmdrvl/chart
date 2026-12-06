use crate::{data::*, refusal::*, spec::Spec};
use roxmltree::{Document, Node};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use svgtypes::{TransformListParser, TransformListToken};
type N<'a> = Node<'a, 'a>;
fn name(n: N<'_>) -> &str {
    n.tag_name().name()
}
fn nval(n: N, k: &str, default: Option<f64>) -> Result<f64> {
    let v = match n.attribute(k) {
        Some(v) => v.trim_end_matches("px").parse().ok(),
        None => default,
    };
    v.filter(|f: &f64| f.is_finite())
        .ok_or_else(|| err(SVG, format!("Invalid {k} on {}", name(n))))
}
#[derive(Clone, Copy)]
struct Frame {
    x: f64,
    y: f64,
    sx: f64,
    sy: f64,
}
fn frame(n: N) -> Result<Frame> {
    let mut f = Frame {
        x: 0.,
        y: 0.,
        sx: 1.,
        sy: 1.,
    };
    let ancestors: Vec<_> = n.ancestors().filter(|a| a.is_element()).collect();
    for node in ancestors.into_iter().rev() {
        if let Some(t) = node.attribute("transform") {
            for token in TransformListParser::from(t) {
                let (sx, sy, x, y) = match token.map_err(|e| err(TRANSFORM, e))? {
                    TransformListToken::Translate { tx, ty } => (1., 1., tx, ty),
                    TransformListToken::Scale { sx, sy } => (sx, sy, 0., 0.),
                    TransformListToken::Matrix { a, b, c, d, e, f } if b == 0. && c == 0. => {
                        (a, d, e, f)
                    }
                    _ => return Err(err(TRANSFORM, t)),
                };
                f.x += x * f.sx;
                f.y += y * f.sy;
                f.sx *= sx;
                f.sy *= sy;
            }
        }
    }
    if ![f.sx, f.sy, f.x, f.y].iter().all(|v| v.is_finite()) || f.sx <= 0. || f.sy <= 0. {
        return Err(err(TRANSFORM, "Expected positive finite axis scales"));
    }
    Ok(f)
}
fn prop<'a>(n: N<'a>, key: &str) -> Option<&'a str> {
    n.attribute("style")
        .and_then(|s| {
            s.split(';')
                .filter_map(|s| s.split_once(':'))
                .filter(|(k, _)| k.trim() == key)
                .map(|(_, v)| v.trim())
                .next_back()
        })
        .or_else(|| n.attribute(key))
}
fn visible(n: N, text: bool) -> Result<bool> {
    let mut opacity = 1.;
    let mut size = None;
    let mut fill = None;
    for a in n.ancestors().filter(|a| a.is_element()) {
        if matches!(
            name(a),
            "defs" | "metadata" | "symbol" | "clipPath" | "mask"
        ) || prop(a, "display") == Some("none")
            || matches!(prop(a, "visibility"), Some("hidden" | "collapse"))
        {
            return Ok(false);
        }
        for k in [
            "opacity",
            if name(n) == "polyline" {
                "stroke-opacity"
            } else {
                "fill-opacity"
            },
        ] {
            if let Some(o) = prop(a, k) {
                opacity *= o
                    .parse::<f64>()
                    .map_err(|_| err(SVG, "Unsupported opacity"))?
            }
        }
        if size.is_none() {
            size = prop(a, "font-size")
        }
        if fill.is_none() {
            fill = prop(
                a,
                if name(n) == "polyline" {
                    "stroke"
                } else {
                    "fill"
                },
            )
        }
    }
    let size = size
        .unwrap_or("16")
        .trim_end_matches("px")
        .parse::<f64>()
        .map_err(|_| err(SVG, "Use numeric or px font sizes"))?;
    Ok(opacity > 0.05
        && !matches!(fill, Some("none" | "transparent"))
        && (!text || size * frame(n)?.sy >= 6.))
}
fn string(n: N) -> String {
    n.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect()
}
fn norm(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
fn binding<'a>(n: N<'a>, key: &str) -> Option<&'a str> {
    n.ancestors().find_map(|a| a.attribute(key))
}
#[derive(Default)]
pub struct Audit {
    pub findings: Vec<Value>,
    pub panels: usize,
    pub marks: usize,
    pub labels: usize,
    pub disclosures: usize,
    pub max: f64,
    pub metadata: Option<Value>,
}
impl Audit {
    pub fn fail(&mut self, code: &str, detail: impl Into<Value>) {
        self.findings
            .push(json!({"code":code,"detail":detail.into()}))
    }
    pub fn has(&self, code: &str) -> bool {
        self.findings.iter().any(|v| v["code"] == code)
    }
    pub fn report(&self) -> Value {
        json!({"panels_checked":self.panels,"marks_checked":self.marks,"labels_checked":self.labels,"disclosures_checked":self.disclosures,"max_geometry_residual_px":self.max,"truncated_baselines":self.findings.iter().filter(|v|v["code"]==TRUNC).count(),"findings":self.findings})
    }
    fn fit(&mut self, points: &[(String, f64, f64)], zero: bool, tol: f64) {
        if points.is_empty() {
            return;
        }
        if zero && let Some(scale) = proportional_scale(points, tol) {
            self.check_residuals(points, scale, 0., tol);
            return;
        }
        let count = points.len() as f64;
        let mx = points.iter().map(|p| p.1).sum::<f64>() / count;
        let my = points.iter().map(|p| p.2).sum::<f64>() / count;
        let var = points.iter().map(|p| (p.1 - mx).powi(2)).sum::<f64>();
        let a = if var == 0. {
            0.
        } else {
            points.iter().map(|p| (p.1 - mx) * (p.2 - my)).sum::<f64>() / var
        };
        let b = my - a * mx;
        if !a.is_finite() || !b.is_finite() || var > 0. && a <= 0. {
            self.fail(DISTORT, "Non-positive or invalid scale");
            return;
        }
        if zero && ((var > 0. && b.abs() > tol) || (var == 0. && mx == 0. && my.abs() > tol)) {
            self.fail(TRUNC, json!({"intercept_px":b}))
        }
        self.check_residuals(points, a, b, tol);
    }
    fn check_residuals(&mut self, points: &[(String, f64, f64)], a: f64, b: f64, tol: f64) {
        for (k, v, p) in points {
            let expected = a * v + b;
            let residual = (p - expected).abs();
            self.max = self.max.max(residual);
            if residual > tol {
                self.fail(
                    DISTORT,
                    json!({"key":k,"expected_px":expected,"observed_px":p,"residual_px":residual}),
                )
            }
        }
    }
}

fn proportional_scale(points: &[(String, f64, f64)], tol: f64) -> Option<f64> {
    // Rectangle lengths are emitted to one decimal place. With nearly equal
    // values, even that rounding can make a free-intercept fit unstable.
    // Check whether one positive zero-origin slope explains every bar within
    // serialization error, without increasing the caller's pixel tolerance.
    let mut min = 0.0_f64;
    let mut max = f64::INFINITY;
    let mut cross = 0.;
    let mut squares = 0.;
    for &(_, value, length) in points {
        let error = tol.min(0.05 + length.abs() * f64::from(f32::EPSILON));
        if value == 0. {
            if length.abs() > error {
                return None;
            }
            continue;
        }
        let a = (length - error) / value;
        let b = (length + error) / value;
        min = min.max(a.min(b));
        max = max.min(a.max(b));
        cross += value * length;
        squares += value * value;
    }
    if min > max || max <= 0. {
        return None;
    }
    if squares == 0. {
        return Some(1.);
    }
    let scale = (cross / squares).clamp(min, max);
    (scale.is_finite() && scale > 0.).then_some(scale)
}

pub fn inspect(
    bytes: &[u8],
    rel: &Relation,
    keys: &[String],
    spec: Option<&Spec>,
    required: &[String],
    tol: f64,
) -> Result<Audit> {
    if !tol.is_finite() || tol < 0. {
        return Err(err(SPEC, "pixel-tolerance must be finite and non-negative"));
    }
    let doc = Document::parse(std::str::from_utf8(bytes).map_err(|e| err(SVG, e))?)
        .map_err(|e| err(SVG, e))?;
    let root = doc.root_element();
    if name(root) != "svg"
        || root
            .tag_name()
            .namespace()
            .is_some_and(|ns| ns != "http://www.w3.org/2000/svg")
    {
        return Err(err(SVG, "Expected an SVG root"));
    }
    let viewport = if let Some(v) = root.attribute("viewBox") {
        let v: svgtypes::ViewBox = v.parse().map_err(|e| err(SVG, e))?;
        (v.x, v.y, v.x + v.w, v.y + v.h)
    } else {
        (
            0.,
            0.,
            nval(root, "width", None)?,
            nval(root, "height", None)?,
        )
    };
    let on_page =
        |x: f64, y: f64| x >= viewport.0 && x <= viewport.2 && y >= viewport.1 && y <= viewport.3;
    for n in root.descendants().filter(|n| n.is_element()) {
        if matches!(
            name(n),
            "script"
                | "use"
                | "image"
                | "foreignObject"
                | "animate"
                | "set"
                | "animateTransform"
                | "animateMotion"
                | "switch"
                | "tspan"
                | "textPath"
        ) || name(n) == "style" && n.text().unwrap_or("") != crate::render::font_style()
            || ["clip-path", "mask", "filter", "transform-origin"]
                .iter()
                .any(|k| prop(n, k).is_some())
            || n != root && name(n) == "svg"
            || n.attributes().any(|a| a.name().starts_with("on"))
            || n.attribute("style").is_some_and(|s| {
                s.split(';').filter(|v| !v.trim().is_empty()).any(|v| {
                    !v.split_once(':').is_some_and(|(k, value)| {
                        matches!(
                            k.trim(),
                            "opacity"
                                | "fill"
                                | "fill-opacity"
                                | "stroke"
                                | "stroke-width"
                                | "stroke-opacity"
                                | "display"
                                | "visibility"
                                | "font-size"
                                | "font-family"
                                | "font-weight"
                                | "text-anchor"
                        ) && !value.contains("url(")
                    })
                })
            })
        {
            return Err(err(
                SVG,
                "Use inline static geometry, presentation attributes and flat text for audit",
            ));
        }
    }
    let embedded: Vec<String> = root
        .attribute("data-key-cols")
        .map(serde_json::from_str)
        .transpose()
        .map_err(|e| err(SVG, e))?
        .unwrap_or_default();
    let cols = if !keys.is_empty() {
        keys
    } else if let Some(s) = spec {
        &s.data.key
    } else if !embedded.is_empty() {
        &embedded
    } else {
        std::slice::from_ref(&rel.first)
    };
    let rows = rel.index(cols)?;
    let mut out = Audit::default();
    let mut notes = required.to_vec();
    for node in root
        .descendants()
        .filter(|n| n.attribute("id") == Some("cmdrvl-chart-metadata"))
    {
        let meta: Value =
            serde_json::from_str(node.text().unwrap_or("")).map_err(|e| err(SVG, e))?;
        if name(node) != "metadata"
            || out.metadata.is_some()
            || meta["schema"] != "cmdrvl.chart.metadata.v0"
            || !matches!(
                meta["admissibility_band"].as_str(),
                Some("PRODUCTION" | "DRAFT_ONLY")
            )
        {
            return Err(err(SVG, "Invalid chart metadata"));
        }
        if meta["admissibility_band"] == "DRAFT_ONLY" {
            notes.push("DRAFT — BLOCKED".into())
        }
        out.metadata = Some(meta);
    }
    let mut panels = BTreeSet::new();
    let mut bound_ids = BTreeMap::new();
    let mut seen_labels = BTreeSet::new();
    let mut expected_labels = BTreeSet::new();
    let mut bound = BTreeSet::new();
    for panel in root
        .descendants()
        .filter(|n| n.has_attribute("data-panel") && n.has_attribute("data-axis-kind"))
    {
        let id = panel.attribute("data-panel").unwrap();
        if !panels.insert(id) {
            return Err(err(SVG, "Duplicate panel"));
        }
        let kind = panel.attribute("data-axis-kind").unwrap();
        if !matches!(kind, "bar" | "hbar" | "scatter" | "line")
            || panel
                .attribute("data-axis-scale")
                .is_some_and(|v| v != "linear")
        {
            return Err(err(SCALE, kind));
        }
        let bar = matches!(kind, "bar" | "hbar");
        let horizontal = kind == "hbar";
        let zero = panel.attribute("data-y-zero") != Some("false");
        let declared = spec.and_then(|s| s.panels.iter().find(|p| p.id == id));
        if let Some(s) = spec
            && (declared.is_none() || serde_json::to_value(s.kind).unwrap() != kind)
        {
            out.fail(DATA, format!("Unexpected panel {id}/{kind}"))
        }
        if bar && !zero {
            let note = panel.attribute("data-axis-break").unwrap_or("");
            if note.trim().is_empty()
                || declared.is_some_and(|p| {
                    p.y_zero || !p.allow_truncated_baseline || p.axis_break_disclosure != note
                })
            {
                out.fail(TRUNC, id)
            } else {
                notes.push(note.into())
            }
        }
        let stacked = panel.attribute("data-stacked") == Some("true");
        if let Some(s) = spec
            && stacked != s.stacked
        {
            out.fail(DATA, "Unexpected stacking")
        }
        let pf = frame(panel)?;
        let base = if bar {
            let b = nval(panel, "data-baseline-px", None)?;
            if horizontal {
                pf.x + b * pf.sx
            } else {
                pf.y + b * pf.sy
            }
        } else {
            0.
        };
        let mut segments: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
        let mut points = Vec::new();
        let mut xs = Vec::new();
        let mut seen = BTreeSet::new();
        let mut metric_seen = None;
        let mut vertices: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
        for n in panel
            .descendants()
            .filter(|n| matches!(name(*n), "circle" | "rect"))
        {
            let Some(k) = binding(n, "data-key") else {
                out.fail(UNBOUND, id);
                continue;
            };
            let metric =
                binding(n, "data-metric").ok_or_else(|| err(SVG, "Missing data-metric"))?;
            if !visible(n, false)? {
                out.fail(DISTORT, format!("Hidden mark {k}"))
            }
            if !seen.insert(k) {
                out.fail(UNBOUND, format!("Duplicate {k}"))
            }
            if metric_seen.replace(metric).is_some_and(|m| m != metric)
                || declared.is_some_and(|p| p.y != metric)
            {
                out.fail(DATA, format!("Unexpected metric {metric}"))
            }
            let Some(row) = rows.get(k) else {
                out.fail(KEY, k);
                continue;
            };
            let raw = field(row, metric)?;
            let v = num(raw)?;
            bound.insert((id, k, metric));
            if let Some(s) = n.attribute("data-value")
                && decimal(s)? != decimal(raw)?
            {
                out.fail(DATA, k)
            }
            if let Some(mark) = n.attribute("id")
                && bound_ids.insert(mark, (k, metric, id)).is_some()
            {
                return Err(err(SVG, "Duplicate mark id"));
            }
            if let (Some(s), Some(p)) = (spec, declared) {
                let group = s
                    .data
                    .series
                    .as_ref()
                    .map(|col| field(row, col))
                    .transpose()?
                    .unwrap_or("");
                if p.label_series
                    .as_ref()
                    .is_some_and(|g| g.iter().any(|v| v == group))
                {
                    expected_labels.insert((id, k, metric));
                }
            }
            let f = frame(n)?;
            let pos = if bar {
                if name(n) != "rect" {
                    return Err(err(SVG, "Bar mark must be a rect"));
                }
                let (start, len) = if horizontal {
                    (
                        f.x + nval(n, "x", Some(0.))? * f.sx,
                        nval(n, "width", None)? * f.sx,
                    )
                } else {
                    (
                        -(f.y + nval(n, "y", Some(0.))? * f.sy + nval(n, "height", None)? * f.sy),
                        nval(n, "height", None)? * f.sy,
                    )
                };
                let x = f.x + nval(n, "x", Some(0.))? * f.sx;
                let y = f.y + nval(n, "y", Some(0.))? * f.sy;
                let w = nval(n, "width", None)? * f.sx;
                let h = nval(n, "height", None)? * f.sy;
                if !on_page(x, y)
                    || !on_page(x + w, y + h)
                    || (if horizontal { h } else { w }) <= 0.
                    || zero && v != 0. && len == 0.
                {
                    out.fail(DISTORT, format!("Invisible or clipped bar {k}"));
                }
                if len < 0. {
                    return Err(err(SVG, "Negative rect size"));
                }
                let origin = if horizontal { base } else { -base };
                if stacked {
                    let group = panel
                        .attribute("data-x-metric")
                        .ok_or_else(|| err(SVG, "Stacked bars require data-x-metric"))?;
                    segments
                        .entry(field(row, group)?.into())
                        .or_default()
                        .push((start, start + len));
                } else if (if v >= 0. { start } else { start + len } - origin).abs() > tol {
                    out.fail(DISTORT, format!("{k} misses baseline"))
                }
                if v < 0. { -len } else { len }
            } else {
                if name(n) != "circle" {
                    return Err(err(SVG, "Point mark must be a circle"));
                }
                let cx = f.x + nval(n, "cx", None)? * f.sx;
                let cy = f.y + nval(n, "cy", None)? * f.sy;
                let vertex_only = kind == "line"
                    && n.attribute("data-role") == Some("line-vertex")
                    && declared.is_none_or(|p| !p.show_points);
                let radius = nval(n, "r", None)?;
                if !on_page(cx, cy) || radius < 0. || radius == 0. && !vertex_only {
                    out.fail(DISTORT, format!("Invisible point {k}"));
                }
                if kind == "line" {
                    vertices
                        .entry(binding(n, "data-series").unwrap_or(""))
                        .or_default()
                        .push((cx, cy));
                }
                if kind == "scatter" {
                    let col = panel
                        .attribute("data-x-metric")
                        .or(spec.map(|s| s.data.x.as_str()))
                        .ok_or_else(|| err(SVG, "Scatter needs an x metric"))?;
                    xs.push((
                        k.into(),
                        num(field(row, col)?)?,
                        f.x + nval(n, "cx", None)? * f.sx,
                    ));
                }
                -(f.y + nval(n, "cy", None)? * f.sy)
            };
            points.push((k.into(), v, pos));
            out.marks += 1;
        }
        if kind == "line" {
            for line in panel.descendants().filter(|n| name(*n) == "polyline") {
                let group = binding(line, "data-series").unwrap_or("");
                let Some(mut expected) = vertices.remove(group) else {
                    out.fail(UNBOUND, "Unbound line");
                    continue;
                };
                expected.sort_by(|a, b| a.0.total_cmp(&b.0));
                let f = frame(line)?;
                let points: Vec<_> =
                    svgtypes::PointsParser::from(line.attribute("points").unwrap_or(""))
                        .map(|(x, y)| (f.x + x * f.sx, f.y + y * f.sy))
                        .collect();
                if !visible(line, false)?
                    || nval(line, "stroke-width", Some(1.))? <= 0.
                    || line.ancestors().find_map(|a| prop(a, "stroke")).is_none()
                    || points.len() != expected.len()
                    || points
                        .iter()
                        .zip(expected)
                        .any(|((x, y), (cx, cy))| (x - cx).abs() > tol || (y - cy).abs() > tol)
                {
                    out.fail(
                        DISTORT,
                        format!("Line differs from bound vertices in {id}/{group}"),
                    )
                }
            }
            if !vertices.is_empty() {
                out.fail(UNBOUND, "Missing line for bound points")
            }
        }
        for (group, mut spans) in segments {
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut edge = if horizontal { base } else { -base };
            for (start, end) in spans {
                if (start - edge).abs() > tol {
                    out.fail(DISTORT, format!("Gap or overlap in stack {group}"))
                }
                edge = end;
            }
        }
        if seen.len() != rows.len() {
            out.fail(
                UNBOUND,
                format!("Panel {id} binds {} of {} rows", seen.len(), rows.len()),
            )
        }
        out.fit(&points, bar && zero, tol);
        out.fit(&xs, false, tol);
        out.panels += 1;
    }
    if panels.is_empty()
        || spec.is_some_and(|s| s.panels.iter().any(|p| !panels.contains(p.id.as_str())))
    {
        out.fail(UNBOUND, "Missing panel")
    }
    let mut visible_text = Vec::new();
    let mut hidden_text = Vec::new();
    for n in root.descendants().filter(|n| name(*n) == "text") {
        let text = string(n);
        let f = frame(n)?;
        let shown = visible(n, true)?
            && on_page(
                f.x + f.sx * nval(n, "x", Some(0.))?,
                f.y + f.sy * nval(n, "y", Some(0.))?,
            );
        if shown {
            visible_text.push(norm(&text))
        } else {
            hidden_text.push(norm(&text))
        }
        let target = if let Some(id) = n.attribute("data-for") {
            Some(
                *bound_ids
                    .get(id)
                    .ok_or_else(|| err(SVG, "Unresolved label target"))?,
            )
        } else if n.attribute("data-role") == Some("value-label")
            || binding(n, "data-key").is_some()
        {
            Some((
                binding(n, "data-key").ok_or_else(|| err(SVG, "Label requires a bound key"))?,
                binding(n, "data-metric").ok_or_else(|| err(SVG, "Label needs a metric"))?,
                binding(n, "data-panel").unwrap_or(""),
            ))
        } else {
            None
        };
        if let Some((k, m, p)) = target {
            let Some(row) = rows.get(k) else {
                out.fail(KEY, k);
                continue;
            };
            let value = decimal(field(row, m)?)?;
            let shown_text = text.trim();
            let numeric = match n.attribute("data-unit") {
                Some("$") => shown_text.strip_prefix('$').unwrap_or(""),
                Some(unit) => shown_text.strip_suffix(unit).unwrap_or(""),
                None => shown_text
                    .trim_start_matches('$')
                    .trim_end_matches("bps")
                    .trim_end_matches(['%', 'M', 'B']),
            };
            let cleaned = numeric.trim().replace(',', "");
            let parsed = Decimal::from_str_exact(&cleaned);
            if !shown
                || !bound.contains(&(p, k, m))
                || spec
                    .and_then(|s| s.panels.iter().find(|panel| panel.id == p))
                    .is_some_and(|panel| {
                        text.trim() != label(value, &panel.y_format.unit, panel.y_format.decimals)
                    })
                || !parsed.is_ok_and(|n| {
                    value.round_dp_with_strategy(
                        n.scale(),
                        rust_decimal::RoundingStrategy::MidpointAwayFromZero,
                    ) == n
                })
            {
                out.fail(LABEL, json!({"key":k,"label":text,"metric":m}))
            }
            seen_labels.insert((p, k, m));
            out.labels += 1;
        }
    }
    for (p, k, _) in expected_labels.difference(&seen_labels) {
        out.fail(LABEL, format!("Missing label {p}/{k}"))
    }
    let shown = visible_text.join(" ");
    let hidden = hidden_text.join(" ");
    notes.sort();
    notes.dedup();
    for note in notes {
        let target = norm(&note);
        if target.is_empty() {
            return Err(err(SPEC, "Empty required disclosure"));
        }
        if !shown.contains(&target) {
            out.fail(
                if hidden.contains(&target) {
                    HIDDEN
                } else {
                    MISSING
                },
                note,
            )
        }
        out.disclosures += 1;
    }
    Ok(out)
}
