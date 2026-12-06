use serde_json::{Value, json};
use std::{fs, io::Cursor, path::Path, process::Command};
use tempfile::TempDir;
fn run(dir: &Path, args: &[&str], exit: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_chart"))
        .current_dir(dir)
        .env("EPISTEMIC_WITNESS", dir.join("ledger"))
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(exit),
        "{args:?}: {} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn example() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for file in ["margins.csv", "margins.yaml", "risk.json"] {
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("examples")
                .join(file),
            dir.path().join(file),
        )
        .unwrap();
    }
    dir
}
#[test]
fn mobile_render_audit_verify_and_raster_typography() {
    let dir = example();
    let p = dir.path();
    let args = [
        "render",
        "margins.yaml",
        "--layout",
        "mobile",
        "--data",
        "margins.csv",
        "--assess",
        "risk.json",
        "--svg",
        "out.svg",
        "--png",
        "out.png",
        "--out",
        "report.json",
        "--no-witness",
    ];
    let first = run(p, &args, 0);
    assert_eq!(first["audit"]["marks_checked"], 24);
    assert_eq!(first["audit"]["labels_checked"], 8);
    assert!(first["audit"]["max_geometry_residual_px"].as_f64().unwrap() < 0.01);
    assert_eq!(
        first,
        serde_json::from_slice::<Value>(&fs::read(p.join("report.json")).unwrap()).unwrap()
    );
    let svg = fs::read(p.join("out.svg")).unwrap();
    let png = fs::read(p.join("out.png")).unwrap();
    assert!(
        png.len() < 1024 * 1024,
        "The two-panel messaging card exceeded 1 MiB"
    );
    let audit = run(
        p,
        &[
            "audit",
            "out.svg",
            "--data",
            "margins.csv",
            "--assess",
            "risk.json",
            "--require-disclosure",
            "% of total revenue",
            "--no-witness",
        ],
        0,
    );
    assert_eq!(audit["audit"]["labels_checked"], 8);
    assert_eq!(first, run(p, &args, 0));
    assert_eq!(png, fs::read(p.join("out.png")).unwrap());
    assert_eq!(svg, fs::read(p.join("out.svg")).unwrap());
    let proof = run(
        p,
        &[
            "verify",
            "--spec",
            "margins.yaml",
            "--data",
            "margins.csv",
            "--layout",
            "mobile",
            "--assess",
            "risk.json",
            "--svg",
            "out.svg",
            "--png",
            "out.png",
            "--no-witness",
        ],
        0,
    );
    assert_eq!(
        proof["policy_signals"]["reproducibility_band"],
        "BYTE_IDENTICAL"
    );
    let meta = run(
        p,
        &[
            "verify",
            "--png",
            "out.png",
            "--data",
            "margins.csv",
            "--no-witness",
        ],
        0,
    );
    assert_eq!(meta["policy_signals"]["geometry_band"], "NOT_EVALUATED");
    assert_eq!(
        meta["outputs"]["png"]["metadata"]["svg_hash"],
        first["outputs"]["svg"]["sha256"]
    );
    let mut r = png::Decoder::new(Cursor::new(&png)).read_info().unwrap();
    let mut pixels = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (1440, 1080));
    // The header contains only title glyphs and the page background.
    let header = &pixels[1440 * 4 * 62..1440 * 4 * 128];
    assert!(
        header
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|c| c[0] < 100 && c[1] < 100 && c[2] < 100)
            .count()
            > 200,
        "Missing raster title"
    );
    let mut corrupt = png;
    let pos = corrupt.len() / 2;
    corrupt[pos] ^= 1;
    fs::write(p.join("out.png"), corrupt).unwrap();
    assert_eq!(
        run(p, &["verify", "--png", "out.png", "--no-witness"], 2)["refusal"]["code"],
        "E_BAD_PNG"
    );
    assert!(!p.join("ledger").exists());
    run(p, &["audit", "out.svg", "--data", "margins.csv"], 0);
    assert_eq!(
        run(p, &["witness", "count", "--tool", "chart"], 0)["count"],
        1
    );
}
const ART: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="380" height="320"><g data-panel="margin" data-axis-kind="bar" data-baseline-px="200"><g transform="translate(20,0) scale(2,1)">
<rect id="a" x="10" y="170" width="15" height="30" data-key="A" data-metric="margin"/>
<rect id="b" x="40" y="140" width="15" height="60" data-key="B" data-metric="margin"/>
<rect id="c" x="70" y="110" width="15" height="90" data-key="C" data-metric="margin"/>
</g><text data-for="c" x="175" y="104">30%</text></g><text x="10" y="240">Percent of sales</text></svg>"#;

#[test]
fn close_values_keep_the_zero_baseline_on_mobile() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    fs::write(p.join("data.csv"), "key,value\nA,10000\nB,10001\n").unwrap();
    for kind in ["bar", "hbar"] {
        fs::write(
            p.join("spec.yaml"),
            format!(
                "schema_version: 1\nspec_id: close-values\nkind: {kind}\ntitle: Close values\nsource_line: Source data\ndata: {{key: [key], x: key}}\npanels: [{{id: values, title: Values, y: value}}]\n"
            ),
        )
        .unwrap();
        let svg = format!("{kind}.svg");
        let report = run(
            p,
            &[
                "render",
                "spec.yaml",
                "--layout",
                "mobile",
                "--data",
                "data.csv",
                "--svg",
                &svg,
                "--no-witness",
            ],
            0,
        );
        assert_eq!(report["audit"]["marks_checked"], 2);
        assert_eq!(report["audit"]["truncated_baselines"], 0);
        let audited = run(
            p,
            &[
                "audit",
                &svg,
                "--data",
                "data.csv",
                "--key",
                "key",
                "--no-witness",
            ],
            0,
        );
        assert_eq!(audited["audit"]["marks_checked"], 2);
    }
}

#[test]
fn independent_artist_svg_and_planted_edits() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    fs::write(p.join("r.csv"), "key,margin\nA,10\nB,20\nC,30\n").unwrap();
    let args = [
        "audit",
        "art.svg",
        "--data",
        "r.csv",
        "--key",
        "key",
        "--require-disclosure",
        "percent of sales",
        "--no-witness",
    ];
    fs::write(p.join("art.svg"), ART).unwrap();
    let report = run(p, &args, 0);
    assert_eq!(report["audit"]["marks_checked"], 3);
    let truncated = ART
        .replace("170", "180")
        .replace("height=\"30", "height=\"20")
        .replace("140", "150")
        .replace("height=\"60", "height=\"50")
        .replace("110", "120")
        .replace("height=\"90", "height=\"80");
    for (svg, code) in [
        (
            ART.replace("height=\"90", "height=\"75"),
            "E_VISUAL_DISTORTION",
        ),
        (ART.replace(">30%", ">32%"), "E_LABEL_MISMATCH"),
        (truncated, "E_TRUNCATED_BASELINE"),
        (
            ART.replace("y=\"240\"", "y=\"1230\""),
            "E_HIDDEN_DISCLOSURE",
        ),
        (
            ART.replace("width=\"15\"", "width=\"0\""),
            "E_VISUAL_DISTORTION",
        ),
        (
            ART.replace("y=\"240\"", "y=\"240\" opacity=\"0\""),
            "E_HIDDEN_DISCLOSURE",
        ),
        (
            ART.replace("Percent of sales", "Other"),
            "E_MISSING_DISCLOSURE",
        ),
    ] {
        fs::write(p.join("art.svg"), svg).unwrap();
        let bad = run(p, &args, 1);
        assert!(
            bad["audit"]["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["code"] == code),
            "{bad}"
        );
    }
}
#[test]
fn block_draft_and_lock_drift() {
    let dir = example();
    let p = dir.path();
    fs::write(p.join("assess.json"), r#"{"decision_band":"BLOCK"}"#).unwrap();
    let args = [
        "render",
        "margins.yaml",
        "--data",
        "margins.csv",
        "--assess",
        "assess.json",
        "--svg",
        "draft.svg",
        "--no-witness",
    ];
    assert_eq!(run(p, &args, 2)["refusal"]["code"], "E_ASSESS_BLOCKED");
    assert!(!p.join("draft.svg").exists());
    let mut draft = args.to_vec();
    draft.push("--allow-blocked-draft");
    assert_eq!(
        run(p, &draft, 0)["policy_signals"]["admissibility_band"],
        "DRAFT_ONLY"
    );
    assert!(
        fs::read_to_string(p.join("draft.svg"))
            .unwrap()
            .contains(">DRAFT — BLOCKED</text>")
    );
    let bytes = fs::read(p.join("margins.csv")).unwrap();
    let reaudit = [
        "audit",
        "draft.svg",
        "--data",
        "margins.csv",
        "--no-witness",
    ];
    assert_eq!(
        run(p, &reaudit, 0)["policy_signals"]["admissibility_band"],
        "DRAFT_ONLY"
    );
    let svg = fs::read_to_string(p.join("draft.svg")).unwrap();
    fs::write(
        p.join("draft.svg"),
        svg.replace(">DRAFT — BLOCKED<", ">Reviewed<"),
    )
    .unwrap();
    assert!(
        run(p, &reaudit, 1)["audit"]["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["code"] == "E_MISSING_DISCLOSURE")
    );
    let lock = json!({"version":"lock.v0","members":[{"path":"margins.csv","bytes_hash":format!("blake3:{}",blake3::hash(&bytes))}]});
    fs::write(p.join("lock.json"), lock.to_string()).unwrap();
    let args = [
        "render",
        "margins.yaml",
        "--data",
        "margins.csv",
        "--lock",
        "lock.json",
        "--svg",
        "locked.svg",
        "--no-witness",
    ];
    assert_eq!(run(p, &args, 0)["inputs"]["data"]["lock_verified"], true);
    let proof = run(
        p,
        &[
            "verify",
            "--spec",
            "margins.yaml",
            "--data",
            "margins.csv",
            "--lock",
            "lock.json",
            "--svg",
            "locked.svg",
            "--no-witness",
        ],
        0,
    );
    assert_eq!(
        proof["policy_signals"]["reproducibility_band"],
        "BYTE_IDENTICAL"
    );
    fs::write(p.join("margins.csv"), b"drift").unwrap();
    assert_eq!(run(p, &args, 2)["refusal"]["code"], "E_INPUT_DRIFT");
}
#[test]
fn chart_kinds_jsonl_and_dark_theme() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    fs::write(p.join("points.jsonl"),"{\"key\":\"A\",\"x\":1,\"y\":-1}\n{\"key\":\"B\",\"x\":3,\"y\":2}\n{\"key\":\"C\",\"x\":8,\"y\":5}\n").unwrap();
    for kind in ["line", "hbar", "scatter", "bar"] {
        let spec = json!({"schema_version":1,"spec_id":"kind","kind":kind,"theme":"dark","title":"Observed values","data":{"key":["key"],"x":"x"},"panels":[{"id":"p","y":"y","reference_lines":[{"axis":"y","value":0,"label":"Zero"}]}]});
        let mut spec = spec;
        if kind == "line" {
            spec["panels"][0]["show_points"] = false.into();
        }
        fs::write(p.join("spec.json"), spec.to_string()).unwrap();
        let r = run(
            p,
            &[
                "render",
                "spec.json",
                "--data",
                "points.jsonl",
                "--svg",
                "plot.svg",
                "--no-witness",
            ],
            0,
        );
        assert_eq!(r["audit"]["marks_checked"], 3);
        assert!(
            fs::read_to_string(p.join("plot.svg"))
                .unwrap()
                .contains("#152626")
        );
        run(
            p,
            &[
                "audit",
                "plot.svg",
                "--data",
                "points.jsonl",
                "--spec",
                "spec.json",
                "--no-witness",
            ],
            0,
        );
        if kind == "line" {
            let svg = fs::read_to_string(p.join("plot.svg")).unwrap();
            assert!(svg.contains("data-role=\"line-vertex\""));
            fs::write(
                p.join("plot.svg"),
                svg.replacen("points=\"", "points=\"0,0 ", 1),
            )
            .unwrap();
            assert!(
                run(
                    p,
                    &[
                        "audit",
                        "plot.svg",
                        "--data",
                        "points.jsonl",
                        "--spec",
                        "spec.json",
                        "--no-witness"
                    ],
                    1
                )["audit"]["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v["code"] == "E_VISUAL_DISTORTION")
            );
        }
    }
}

#[test]
fn stacks_and_refusals() {
    let dir = example();
    let p = dir.path();
    let mut spec: Value =
        serde_yaml::from_slice(&fs::read(p.join("margins.yaml")).unwrap()).unwrap();
    spec["stacked"] = true.into();
    fs::write(p.join("spec.json"), spec.to_string()).unwrap();
    let args = [
        "render",
        "spec.json",
        "--data",
        "margins.csv",
        "--svg",
        "stack.svg",
        "--no-witness",
    ];
    assert_eq!(run(p, &args, 0)["audit"]["marks_checked"], 24);
    let data = fs::read_to_string(p.join("margins.csv")).unwrap();
    let mut records = csv::Reader::from_reader(data.as_bytes());
    let col = records
        .headers()
        .unwrap()
        .iter()
        .position(|c| c == "gross_margin_pct")
        .unwrap();
    let cell = records
        .records()
        .next()
        .unwrap()
        .unwrap()
        .get(col)
        .unwrap()
        .to_owned();
    for (value, code) in [
        ("-1", "E_NEGATIVE_STACK_VALUE"),
        ("NaN", "E_NON_FINITE_VALUE"),
    ] {
        fs::write(p.join("margins.csv"), data.replacen(&cell, value, 1)).unwrap();
        assert_eq!(run(p, &args, 2)["refusal"]["code"], code);
    }
}

#[test]
fn simultaneous_chart_runs_append_one_witness_chain() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    fs::write(p.join("r.csv"), "key,margin\nA,10\nB,20\nC,30\n").unwrap();
    fs::write(p.join("art.svg"), ART).unwrap();
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| {
                run(
                    p,
                    &["audit", "art.svg", "--data", "r.csv", "--key", "key"],
                    0,
                )
            });
        }
    });
    let ledger = fs::read_to_string(p.join("ledger")).unwrap();
    let records: Vec<Value> = ledger
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(records.len(), 6);
    assert!(records[0]["prev"].is_null());
    for pair in records.windows(2) {
        assert_eq!(pair[0]["id"], pair[1]["prev"]);
    }
}
