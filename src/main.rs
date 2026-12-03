#![forbid(unsafe_code)]
mod args;
mod audit;
mod data;
mod png;
mod refusal;
mod render;
mod run;
mod spec;
mod witness;
use args::{Cli, Command};
use clap::{CommandFactory, Parser};
use serde_json::{Value, json};
use std::{path::Path, process::ExitCode};
const GUIDE: &str = include_str!("../README.md");
fn contract() -> Value {
    serde_json::from_str(include_str!("../operator.json")).expect("embedded operator contract")
}
fn doctor(topic: &str) -> u8 {
    if topic == "robot-docs" {
        println!("{GUIDE}");
        return 0;
    }
    let valid = contract()["tool_version"] == env!("CARGO_PKG_VERSION")
        && ttf_parser::Face::parse(render::REGULAR, 0).is_ok()
        && ttf_parser::Face::parse(render::BOLD, 0).is_ok();
    let mut report = json!({"schema_version":"cmdrvl.doctor.v1","mode":topic,"tool":"chart","tool_version":env!("CARGO_PKG_VERSION"),"healthy":valid,"findings":if valid{json!([])}else{json!(["Embedded contract or font mismatch"])}});
    if topic == "capabilities" {
        report["contract"] = contract()
    }
    if topic == "triage" {
        report["next_actions"] = json!(["chart robot-docs guide", "chart capabilities --json"])
    }
    println!("{report}");
    u8::from(!valid)
}
fn refuse(mode: &str, e: refusal::Error, json_mode: bool) -> u8 {
    let mut report = run::envelope(mode);
    report["refusal"] = json!(e);
    if json_mode {
        println!("{report}")
    } else {
        eprintln!("chart: {}: {}. {}", e.code, e.message, e.next_step)
    }
    2
}
fn main() -> ExitCode {
    ExitCode::from(dispatch())
}
fn dispatch() -> u8 {
    let cli = match Cli::try_parse() {
        Ok(c) => c,
        Err(e) => {
            if e.exit_code() == 0 {
                print!("{e}");
                return 0;
            }
            return refuse(
                "usage",
                refusal::err(refusal::SPEC, e),
                std::env::args_os().any(|v| v == "--json"),
            );
        }
    };
    if cli.describe {
        println!("{}", contract());
        return 0;
    }
    if cli.schema {
        print!("{}", include_str!("../docs/chart.report.v0.schema.json"));
        return 0;
    }
    if cli.input_schema {
        println!(
            "{}",
            serde_json::to_string_pretty(&schemars::schema_for!(spec::Spec)).unwrap()
        );
        return 0;
    }
    if cli.robot_triage {
        return doctor("triage");
    }
    let (mode, spec, files) = match cli.command {
        Some(Command::Capabilities) => {
            println!("{}", contract());
            return 0;
        }
        Some(Command::RobotDocs { .. }) => {
            print!("{GUIDE}");
            return 0;
        }
        Some(Command::Doctor { topic }) => return doctor(&topic),
        Some(Command::Witness { action }) => {
            return witness::run(&action).unwrap_or_else(|e| refuse("witness", e.into(), cli.json));
        }
        Some(Command::Render { spec, opts }) => ("render", Some(spec), opts),
        Some(Command::Audit {
            svg,
            spec,
            mut opts,
        }) => {
            if opts.svg.is_some() {
                return refuse(
                    "audit",
                    refusal::err(refusal::SPEC, "Specify the SVG once"),
                    cli.json,
                );
            }
            opts.svg = Some(svg);
            ("audit", spec, opts)
        }
        Some(Command::Verify { spec, opts }) => ("verify", spec, opts),
        None => {
            let _ = Cli::command().print_help();
            return 0;
        }
    };
    let result = run::execute(mode, spec.as_deref(), &files, cli.out.as_deref());
    let mut outputs = Vec::new();
    let (report, exit) = match result {
        Ok(product) => {
            let exit = u8::from(product.report["outcome"] == "FAIL");
            outputs = product.outputs;
            (product.report, exit)
        }
        Err(e) => {
            let mut r = run::envelope(mode);
            r["refusal"] = json!(e);
            (r, 2)
        }
    };
    let line = format!("{report}\n");
    if exit != 2
        && let Some(p) = cli.out
    {
        outputs.push((p, line.as_bytes().to_vec()));
    }
    if let Err(e) = run::persist(outputs) {
        return refuse(mode, e, cli.json);
    }
    if !cli.no_witness {
        let inputs = files
            .data
            .as_deref()
            .into_iter()
            .chain(spec.as_deref())
            .map(|p: &Path| witness::WitnessInput {
                path: p.display().to_string(),
                hash: if Some(p) == files.data.as_deref() {
                    report.pointer("/inputs/data/content_hash")
                } else {
                    report.pointer("/spec/sha256")
                }
                .and_then(Value::as_str)
                .map(str::to_owned),
                bytes: None,
            })
            .collect();
        if let Err(e) = witness::record_run(witness::RunFacts {
            inputs,
            params: json!({"mode":mode}),
            outcome: ["PASS", "FAIL", "REFUSAL"][exit as usize],
            exit_code: exit,
            output: line.as_bytes().to_vec(),
        }) {
            eprintln!("chart: witness append failed: {e}")
        }
    }
    if cli.json {
        print!("{line}")
    } else if exit == 2 {
        eprintln!(
            "chart: {}: {}. {}",
            report["refusal"]["code"], report["refusal"]["message"], report["refusal"]["next_step"]
        )
    } else {
        println!(
            "{} · {} · {} marks",
            report["outcome"].as_str().unwrap(),
            report["policy_signals"]["grounding_tier"].as_str().unwrap(),
            report["audit"]["marks_checked"]
        );
        if exit == 1 {
            println!("{}", report["audit"]["findings"])
        }
    }
    exit
}
