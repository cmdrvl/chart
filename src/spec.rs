use crate::refusal::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize, JsonSchema, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Bar,
    Hbar,
    Line,
    Scatter,
}
impl Kind {
    pub fn bar(self) -> bool {
        matches!(self, Self::Bar | Self::Hbar)
    }
}
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Deserialize, Serialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Mobile,
    Tall,
    Wide,
}
impl Layout {
    pub fn size(self) -> (u32, u32) {
        match self {
            Self::Mobile => (720, 540),
            Self::Tall => (720, 900),
            Self::Wide => (1200, 675),
        }
    }
}
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Deserialize, Serialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Light,
    Dark,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    pub schema_version: u8,
    pub spec_id: String,
    pub kind: Kind,
    pub title: String,
    pub data: Binding,
    pub panels: Vec<Panel>,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub source_line: String,
    #[serde(default)]
    pub footnotes: Vec<String>,
    #[serde(default)]
    pub disclosures: Disclosures,
    #[serde(default)]
    pub provenance: Provenance,
    #[serde(default)]
    pub stacked: bool,
}
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Disclosures {
    pub required_text: Vec<String>,
    pub require_from_assess: bool,
}
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Provenance {
    pub show_footer_stamp: bool,
    pub verify_uri: Option<String>,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub key: Vec<String>,
    pub x: String,
    pub series: Option<String>,
    #[serde(default)]
    pub series_labels: BTreeMap<String, String>,
    #[serde(default)]
    pub x_order: Vec<String>,
    #[serde(default)]
    pub x_labels: BTreeMap<String, String>,
}
fn yes() -> bool {
    true
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    #[serde(default = "yes")]
    pub show_points: bool,
    pub id: String,
    #[serde(default)]
    pub title: String,
    pub y: String,
    #[serde(default)]
    pub y_format: Format,
    #[serde(default = "yes")]
    pub y_zero: bool,
    #[serde(default)]
    pub allow_truncated_baseline: bool,
    #[serde(default)]
    pub axis_break_disclosure: String,
    pub label_series: Option<Vec<String>>,
    #[serde(default)]
    pub reference_lines: Vec<Reference>,
    pub axis_scale: Option<String>,
}
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct Format {
    pub unit: String,
    pub decimals: u8,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub axis: Axis,
    pub value: f64,
    pub label: String,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
}
impl Spec {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let s: Self = serde_yaml::from_slice(bytes).map_err(|e| err(SPEC, e))?;
        if s.schema_version != 1
            || s.title.trim().is_empty()
            || s.spec_id.trim().is_empty()
            || s.data.key.is_empty()
            || !(1..=4).contains(&s.panels.len())
            || s.stacked && !s.kind.bar()
        {
            return Err(err(
                SPEC,
                "Expected a title, spec_id, key columns, one to four panels, and schema_version 1. Stacking requires bars.",
            ));
        }
        let mut ids = BTreeSet::new();
        for p in &s.panels {
            if p.id.is_empty()
                || !p.show_points && s.kind != Kind::Line
                || !ids.insert(&p.id)
                || p.y_format.decimals > 12
                || p.reference_lines.iter().any(|r| !r.value.is_finite())
            {
                return Err(err(
                    SPEC,
                    "Invalid panel identifier, precision or reference value",
                ));
            }
            if p.axis_scale.as_deref().is_some_and(|v| v != "linear") {
                return Err(err(SCALE, &p.id));
            }
            if s.kind.bar()
                && !p.y_zero
                && (!p.allow_truncated_baseline
                    || p.axis_break_disclosure.trim().is_empty()
                    || s.stacked)
            {
                return Err(err(BASE, &p.id));
            }
        }
        Ok(s)
    }
}
