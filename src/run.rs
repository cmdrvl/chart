use crate::{
    args::Files,
    audit::{self, Audit},
    data::*,
    refusal::*,
    spec::Spec,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
};
pub fn envelope(mode: &str) -> Value {
    json!({"tool":"chart","version":"chart.report.v0","mode":mode,"outcome":"REFUSAL","spec":null,"inputs":{},"outputs":{},"audit":null,"refusal":null,"policy_signals":{"admissibility_band":"UNVERIFIED","grounding_tier":"UNVERIFIED","data_band":"NOT_EVALUATED","geometry_band":"NOT_EVALUATED","label_band":"NOT_EVALUATED","disclosure_band":"NOT_EVALUATED","reproducibility_band":"NOT_EVALUATED"}})
}
pub struct Product {
    pub report: Value,
    pub outputs: Vec<(PathBuf, Vec<u8>)>,
}
fn artifact(p: &Path, b: &[u8]) -> Value {
    json!({"path":p,"sha256":hash(b),"bytes":b.len()})
}
fn read_checked(p: &Path, l: &Locks) -> Result<Vec<u8>> {
    let b = read(p)?;
    l.check(p, &b)?;
    Ok(b)
}
fn read_artifact(p: &Path, l: &Locks) -> Result<Vec<u8>> {
    let bytes = read(p)?;
    if l.files
        .iter()
        .any(|lock| !cmdrvl_core::lockfile::candidates(lock, &p.to_string_lossy()).is_empty())
    {
        l.check(p, &bytes)?;
    }
    Ok(bytes)
}
fn validate_paths(mode: &str, spec: Option<&Path>, f: &Files, out: Option<&Path>) -> Result<()> {
    let canonical = |p: &Path| -> Result<PathBuf> {
        if p.exists() {
            return Ok(p.canonicalize()?);
        }
        let parent = p
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Ok(parent
            .canonicalize()?
            .join(p.file_name().ok_or_else(|| err(IO, "Expected filename"))?))
    };
    let mut used = BTreeSet::new();
    for p in spec
        .into_iter()
        .chain(f.data.as_deref())
        .chain(f.assess.as_deref())
        .chain(f.locks.iter().map(PathBuf::as_path))
    {
        used.insert(canonical(p)?);
    }
    for p in f
        .svg
        .as_deref()
        .into_iter()
        .chain(f.png.as_deref())
        .chain(out)
    {
        if !used.insert(canonical(p)?) || p.is_dir() {
            return Err(err(IO, format!("Conflicting file path {}", p.display())));
        }
    }
    if mode == "render" && f.pack.is_some()
        || mode != "render" && mode != "verify" && (f.png.is_some() || f.pack.is_some())
    {
        return Err(err(SPEC, "Incompatible artifact flags for this command"));
    }
    Ok(())
}
pub fn persist(files: Vec<(PathBuf, Vec<u8>)>) -> Result<()> {
    let mut staged = Vec::new();
    for (p, bytes) in files {
        let parent = p
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
        tmp.write_all(&bytes)?;
        tmp.flush()?;
        staged.push((tmp, p));
    }
    for (tmp, p) in staged {
        tmp.persist(p).map_err(|e| err(IO, e.error))?;
    }
    Ok(())
}
pub fn execute(mode: &str, path: Option<&Path>, f: &Files, out: Option<&Path>) -> Result<Product> {
    validate_paths(mode, path, f, out)?;
    let locks = Locks::load(&f.locks)?;
    let assessment = Assessment::load(f.assess.as_deref())?;
    if assessment.band == "BLOCK" && !f.allow_blocked_draft {
        return Err(err(BLOCK, "Assess returned BLOCK"));
    }
    let mut report = envelope(mode);
    report["inputs"] = json!({"locks":f.locks,"assess":assessment.report(f.assess.as_deref())});
    let mut outputs = Vec::new();
    let mut result = Audit::default();
    let mut tier = "UNVERIFIED";
    let mut repro = "NOT_EVALUATED";
    let mut data_band = "NOT_EVALUATED";
    let mut notes = f.require_disclosure.clone();
    notes.extend(assessment.notes.clone());
    if assessment.band == "BLOCK" {
        notes.push("DRAFT — BLOCKED".into())
    }
    let spec_bytes = path.map(read).transpose()?;
    let mut spec = spec_bytes.as_deref().map(Spec::parse).transpose()?;
    if let Some(s) = &mut spec {
        if let Some(l) = f.layout {
            s.layout = l
        }
        if let Some(t) = f.theme {
            s.theme = t
        }
        notes.extend(s.disclosures.required_text.clone());
        report["spec"] = json!({"id":s.spec_id,"sha256":hash(spec_bytes.as_ref().unwrap())});
    }
    let data = f
        .data
        .as_deref()
        .map(|p| read_checked(p, &locks))
        .transpose()?;
    let rel = match (&f.data, &data) {
        (Some(p), Some(b)) => {
            let r = Relation::parse(p, b)?;
            report["inputs"]["data"] = json!({"source":p,"content_hash":hash(b),"rows":r.rows.len(),"lock_verified":locks.verified()});
            Some(r)
        }
        _ => None,
    };
    let exact = mode == "render" || mode == "verify" && spec.is_some();
    if !exact
        && (f.layout.is_some()
            || f.theme.is_some()
            || f.verify_uri.is_some()
            || f.pack_id.is_some())
    {
        return Err(err(
            SPEC,
            "Layout, theme and provenance overrides require a render spec",
        ));
    }
    if !exact && f.svg.is_none() && !notes.is_empty() {
        return Err(err(
            SPEC,
            "Visible disclosures require the SVG or the original render inputs",
        ));
    }
    if f.pack_id.as_deref().is_some_and(|v| {
        !v.strip_prefix("sha256:")
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    }) {
        return Err(err(SPEC, "Use a sha256: pack identity"));
    }
    if exact {
        let s = spec
            .as_ref()
            .ok_or_else(|| err(SPEC, "Provide a chart spec"))?;
        let r = rel.as_ref().ok_or_else(|| err(SPEC, "Provide --data"))?;
        if f.svg.is_none() && f.png.is_none() {
            return Err(err(SPEC, "Provide --svg and/or --png"));
        }
        let data_hash = hash(data.as_ref().unwrap());
        let file = f.data.as_ref().unwrap();
        let lock_hashes: Vec<_> = locks
            .files
            .iter()
            .zip(&locks.hashes)
            .filter(|(l, _)| {
                !cmdrvl_core::lockfile::candidates(l, &file.to_string_lossy()).is_empty()
            })
            .map(|(_, h)| h)
            .collect();
        let meta = json!({"schema":"cmdrvl.chart.metadata.v0","tier":"COMPILED_EXACT","tool_version":env!("CARGO_PKG_VERSION"),"spec_id":s.spec_id,"spec_hash":report["spec"]["sha256"],"data_hash":data_hash,"lock_hash":lock_hashes.first(),"assess_hash":assessment.digest,"pack_id":f.pack_id,"verify_uri":f.verify_uri.as_ref().or(s.provenance.verify_uri.as_ref()),"admissibility_band":if assessment.band=="BLOCK"{"DRAFT_ONLY"}else{"PRODUCTION"}});
        let svg = crate::render::svg(s, r, &meta, &assessment)?;
        result = audit::inspect(svg.as_bytes(), r, &f.key, Some(s), &notes, 0.01)?;
        let image = if f.png.is_some() {
            Some(crate::png::encode(&svg, meta)?)
        } else {
            None
        };
        for (name, path, bytes) in [
            ("svg", &f.svg, Some(svg.into_bytes())),
            ("png", &f.png, image),
        ] {
            if let (Some(p), Some(b)) = (path, bytes) {
                let mut info = artifact(p, &b);
                if name == "png" {
                    info["itxt_embedded"] = true.into()
                }
                if mode == "verify" {
                    let published = read_artifact(p, &locks)?;
                    info = artifact(p, &published);
                    if b != published {
                        result.fail(BYTES,json!({"artifact":name,"expected":hash(&b),"observed":hash(&published)}))
                    }
                } else {
                    outputs.push((p.clone(), b))
                }
                report["outputs"][name] = info;
            }
        }
        tier = "COMPILED_EXACT";
        data_band = "MATCH";
        if mode == "verify" {
            repro = if result.has(BYTES) {
                "MISMATCH"
            } else {
                "BYTE_IDENTICAL"
            }
        }
    } else {
        if let Some(p) = &f.svg {
            let bytes = read_artifact(p, &locks)?;
            let r = rel
                .as_ref()
                .ok_or_else(|| err(SPEC, "SVG audit requires --data"))?;
            if let Some(s) = &spec {
                r.validate(s)?
            }
            result = audit::inspect(&bytes, r, &f.key, spec.as_ref(), &notes, f.pixel_tolerance)?;
            if let Some(meta) = result.metadata.as_ref() {
                let matches = meta["data_hash"] == report["inputs"]["data"]["content_hash"]
                    && (spec.is_none() || meta["spec_hash"] == report["spec"]["sha256"])
                    && (assessment.digest.is_none()
                        || meta["assess_hash"] == json!(assessment.digest));
                if meta["admissibility_band"] == "DRAFT_ONLY" {
                    report["policy_signals"]["admissibility_band"] = "DRAFT_ONLY".into();
                }
                if !matches {
                    result.fail(META, "SVG provenance differs from supplied inputs")
                }
            }
            report["outputs"]["svg"] = artifact(p, &bytes);
            tier = "GEOMETRY_VERIFIED";
            data_band = "MATCH";
        }
        if let Some(p) = &f.png {
            let bytes = read_artifact(p, &locks)?;
            report["outputs"]["png"] = artifact(p, &bytes);
            if let Some(m) = crate::png::inspect(&bytes)? {
                if let Some(d) = &data {
                    if m["data_hash"] != hash(d) {
                        result.fail(META, "PNG data hash differs")
                    }
                    data_band = "MATCH"
                }
                if !locks.files.is_empty()
                    && data.is_none()
                    && !locks
                        .files
                        .iter()
                        .flat_map(|l| &l.members)
                        .any(|member| m["data_hash"] == member.bytes_hash)
                {
                    result.fail(META, "PNG data digest absent from locks")
                }
                if f.svg.is_some() && m["svg_hash"] != report["outputs"]["svg"]["sha256"] {
                    result.fail(META, "PNG SVG digest differs")
                }
                if let Some(pack) = &f.pack {
                    let mut manifest: Value =
                        serde_json::from_slice(&read(&pack.join("manifest.json"))?)
                            .map_err(|e| err(SPEC, e))?;
                    let id = manifest["pack_id"].clone();
                    manifest["pack_id"] = "".into();
                    if manifest["version"] != "pack.v0"
                        || id != m["pack_id"]
                        || id != hash(&cmdrvl_core::sorted_compact::to_vec(&manifest))
                    {
                        result.fail(META, "Pack identity mismatch")
                    }
                }
                if assessment.digest.is_some() && m["assess_hash"] != json!(assessment.digest) {
                    result.fail(META, "PNG assess digest differs")
                }
                if m["admissibility_band"] == "DRAFT_ONLY" {
                    report["policy_signals"]["admissibility_band"] = "DRAFT_ONLY".into()
                }
                if tier == "UNVERIFIED" {
                    tier = "DATA_BOUND";
                    if data.is_none() {
                        data_band = if locks.verified() {
                            "MATCH"
                        } else {
                            "DECLARED"
                        }
                    }
                }
                report["outputs"]["png"]["metadata"] = m;
            } else {
                result.fail(NO_META, "Missing cmdrvl.chart.v0 iTXt")
            }
        }
        if f.svg.is_none() && f.png.is_none() {
            return Err(err(SPEC, "Provide an artifact to verify"));
        }
    }
    if f.pack.is_some() && (exact || f.png.is_none()) {
        return Err(err(SPEC, "--pack applies to PNG provenance inspection"));
    }
    let fail = !result.findings.is_empty();
    if fail {
        tier = "UNVERIFIED";
        outputs.clear();
        if mode == "render" {
            report["outputs"] = json!({})
        }
    }
    let geometry = if result.has(TRUNC) {
        "TRUNCATED_BASELINE"
    } else if result.has(DISTORT) {
        "DISTORTED"
    } else if result.panels > 0 && !result.has(UNBOUND) && !result.has(KEY) {
        "PROPORTIONAL"
    } else {
        "NOT_EVALUATED"
    };
    let draft = assessment.band == "BLOCK"
        || report["policy_signals"]["admissibility_band"] == "DRAFT_ONLY";
    report["outcome"] = if fail { "FAIL" } else { "PASS" }.into();
    report["policy_signals"] = json!({"admissibility_band":if fail{"UNVERIFIED"}else if draft{"DRAFT_ONLY"}else if result.panels==0{"NOT_EVALUATED"}else{"PRODUCTION"},"grounding_tier":tier,"geometry_band":geometry,"data_band":if result.has(DATA)||result.has(META)||result.has(KEY)||result.has(UNBOUND){"MISMATCH"}else{data_band},"label_band":if result.has(LABEL){"MISMATCH"}else if result.labels==0{"NOT_EVALUATED"}else{"MATCH"},"disclosure_band":if result.has(MISSING)||result.has(HIDDEN){"MISSING"}else if result.panels==0{"NOT_EVALUATED"}else{"COMPLETE"},"reproducibility_band":repro});
    report["audit"] = result.report();
    Ok(Product { report, outputs })
}
