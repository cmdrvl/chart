use crate::{
    refusal::*,
    spec::{Kind, Spec},
};
use cmdrvl_core::{
    hash::{Algorithm, hash_bytes},
    lockfile::{self, LockV0, MemberVerdict},
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
pub fn hash(b: &[u8]) -> String {
    hash_bytes(Algorithm::Sha256, b)
}
pub fn read(p: &Path) -> Result<Vec<u8>> {
    std::fs::read(p).map_err(|e| err(IO, format!("{}: {e}", p.display())))
}
pub fn decimal(s: &str) -> Result<Decimal> {
    Decimal::from_str_exact(s.trim())
        .or_else(|_| Decimal::from_scientific(s.trim()))
        .map_err(|_| err(NUMBER, format!("Expected a finite decimal, got {s:?}")))
}
pub fn num(s: &str) -> Result<f64> {
    Ok(decimal(s)?.to_string().parse().expect("finite decimal"))
}
pub fn label(v: Decimal, unit: &str, places: u8) -> String {
    let n = format!(
        "{:.*}",
        places as usize,
        v.round_dp_with_strategy(
            places.into(),
            rust_decimal::RoundingStrategy::MidpointAwayFromZero
        )
    );
    if unit == "$" {
        format!("${n}")
    } else {
        format!("{n}{unit}")
    }
}
pub type Row = BTreeMap<String, String>;
pub struct Relation {
    pub rows: Vec<Row>,
    pub first: String,
}
pub fn field<'a>(row: &'a Row, col: &str) -> Result<&'a str> {
    row.get(col)
        .map(String::as_str)
        .ok_or_else(|| err(COLUMN, col))
}
pub fn key(row: &Row, cols: &[String]) -> Result<String> {
    let values: Vec<_> = cols.iter().map(|c| field(row, c)).collect::<Result<_>>()?;
    if values
        .iter()
        .any(|v| v.is_empty() || (cols.len() > 1 && v.contains('|')))
    {
        return Err(err(SPEC, "Empty or ambiguous composite key"));
    }
    Ok(values.join("|"))
}
impl Relation {
    pub fn parse(path: &Path, bytes: &[u8]) -> Result<Self> {
        let mut rows = Vec::new();
        let first;
        if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("jsonl" | "ndjson")
        ) {
            for line in std::str::from_utf8(bytes)
                .map_err(|e| err(SPEC, e))?
                .lines()
                .filter(|l| !l.trim().is_empty())
            {
                let obj: BTreeMap<String, Value> =
                    serde_json::from_str(line).map_err(|e| err(SPEC, e))?;
                let row = obj
                    .into_iter()
                    .map(|(k, v)| {
                        Ok((
                            k,
                            match v {
                                Value::String(s) => s,
                                Value::Number(n) => n.to_string(),
                                Value::Null => String::new(),
                                Value::Bool(b) => b.to_string(),
                                _ => return Err(err(SPEC, "Expected scalar JSONL columns")),
                            },
                        ))
                    })
                    .collect::<Result<Row>>()?;
                rows.push(row);
            }
            first = rows
                .first()
                .and_then(|r| r.keys().next())
                .cloned()
                .unwrap_or_default();
        } else {
            let mut csv = csv::Reader::from_reader(bytes);
            let header = csv.headers().map_err(|e| err(SPEC, e))?.clone();
            if header.iter().collect::<BTreeSet<_>>().len() != header.len() {
                return Err(err(SPEC, "Duplicate CSV header"));
            }
            first = header.get(0).unwrap_or_default().into();
            for rec in csv.records() {
                let rec = rec.map_err(|e| err(SPEC, e))?;
                rows.push(
                    header
                        .iter()
                        .zip(rec.iter())
                        .map(|(k, v)| (k.into(), v.into()))
                        .collect(),
                );
            }
        }
        if rows.is_empty() {
            return Err(err(EMPTY, path.display()));
        }
        Ok(Self { rows, first })
    }
    pub fn index(&self, cols: &[String]) -> Result<BTreeMap<String, &Row>> {
        let mut index = BTreeMap::new();
        for row in &self.rows {
            let k = key(row, cols)?;
            if index.insert(k.clone(), row).is_some() {
                return Err(err(DUP, k));
            }
        }
        Ok(index)
    }
    pub fn validate(&self, s: &Spec) -> Result<()> {
        self.index(&s.data.key)?;
        let mut seen = BTreeSet::new();
        for row in &self.rows {
            let x = field(row, &s.data.x)?;
            if x.is_empty() {
                return Err(err(SPEC, "Empty x value"));
            }
            if s.kind == Kind::Scatter {
                num(x)?;
            }
            let series = s
                .data
                .series
                .as_ref()
                .map(|c| field(row, c))
                .transpose()?
                .unwrap_or("");
            let x_identity = if s.kind == Kind::Scatter {
                decimal(x)?.normalize().to_string()
            } else {
                x.to_owned()
            };
            if !seen.insert((x_identity, series)) {
                return Err(err(DUP, format!("{x}/{series}")));
            }
            for p in &s.panels {
                let v = decimal(field(row, &p.y)?)?;
                if s.stacked && v < Decimal::ZERO {
                    return Err(err(STACK, &p.id));
                }
            }
        }
        Ok(())
    }
}
pub struct Locks {
    pub files: Vec<LockV0>,
    pub hashes: Vec<String>,
}
impl Locks {
    pub fn load(paths: &[PathBuf]) -> Result<Self> {
        let mut files = Vec::new();
        let mut hashes = Vec::new();
        for p in paths {
            let b = read(p)?;
            let text = std::str::from_utf8(&b).map_err(|e| err(DRIFT, e))?;
            let lock = lockfile::parse(text).map_err(|e| err(DRIFT, format!("{e:?}")))?;
            if lock.lock_hash.is_some()
                && !lockfile::verify_lock_hash(
                    &serde_json::from_slice(&b).map_err(|e| err(DRIFT, e))?,
                )
            {
                return Err(err(DRIFT, p.display()));
            }
            files.push(lock);
            hashes.push(hash(&b));
        }
        Ok(Self { files, hashes })
    }
    pub fn check(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        if self.files.is_empty() {
            return Ok(());
        }
        match lockfile::verify_member_in_locks(
            &self.files.iter().collect::<Vec<_>>(),
            &path.to_string_lossy(),
            bytes,
        )
        .map_err(|e| err(DRIFT, format!("{e:?}")))?
        {
            MemberVerdict::Verified { .. } => Ok(()),
            MemberVerdict::Drift { .. } => Err(err(DRIFT, path.display())),
            MemberVerdict::NotLocked => Err(err(UNLOCKED, path.display())),
        }
    }
    pub fn verified(&self) -> bool {
        !self.files.is_empty()
    }
}
#[derive(Default)]
pub struct Assessment {
    pub band: String,
    pub notes: Vec<String>,
    pub digest: Option<String>,
}
impl Assessment {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        let Some(p) = path else {
            return Ok(Self::default());
        };
        let b = read(p)?;
        let v: Value = serde_json::from_slice(&b).map_err(|e| err(SPEC, e))?;
        let band = v["decision_band"].as_str().unwrap_or("");
        if !matches!(band, "PROCEED" | "PROCEED_WITH_RISK" | "ESCALATE" | "BLOCK")
            || !v["refusal"].is_null()
        {
            return Err(err(SPEC, "Expected an assess decision"));
        }
        let mut notes = Vec::new();
        if let Some(factors) = v.get("risk_factors") {
            for f in factors
                .as_array()
                .ok_or_else(|| err(SPEC, "Invalid risk_factors"))?
            {
                let note = f
                    .as_str()
                    .or(f["detail"].as_str())
                    .or(f["code"].as_str())
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| err(SPEC, "Empty risk factor"))?;
                notes.push(note.into())
            }
        }
        Ok(Self {
            band: band.into(),
            notes,
            digest: Some(hash(&b)),
        })
    }
    pub fn report(&self, path: Option<&Path>) -> Value {
        path.map(|p| json!({"source":p,"content_hash":self.digest,"decision_band":self.band}))
            .unwrap_or(Value::Null)
    }
}
