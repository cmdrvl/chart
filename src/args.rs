use crate::spec::{Layout, Theme};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    version,
    about = "Grounded charts for documents and conversations",
    after_help = "Start with chart robot-docs guide. Exit 0 PASS, 1 FAIL, 2 REFUSAL."
)]
pub struct Cli {
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(long, global = true)]
    pub no_witness: bool,
    #[arg(long, global = true)]
    pub out: Option<PathBuf>,
    #[arg(long)]
    pub describe: bool,
    #[arg(long)]
    pub schema: bool,
    #[arg(long)]
    pub input_schema: bool,
    #[arg(long)]
    pub robot_triage: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}
#[derive(Subcommand)]
pub enum Command {
    /// Compile a JSON or YAML spec into SVG and/or 2× PNG.
    Render {
        spec: PathBuf,
        #[command(flatten)]
        opts: Files,
    },
    /// Audit an annotated SVG against a CSV or JSONL relation.
    Audit {
        #[arg(id = "artist_svg", value_name = "SVG")]
        svg: PathBuf,
        #[arg(long)]
        spec: Option<PathBuf>,
        #[command(flatten)]
        opts: Files,
    },
    /// Reproduce exact bytes, re-audit SVG, or inspect PNG provenance.
    Verify {
        #[arg(long)]
        spec: Option<PathBuf>,
        #[command(flatten)]
        opts: Files,
    },
    /// Machine-readable operator contract.
    Capabilities,
    /// Agent usage examples.
    RobotDocs {
        #[arg(default_value="guide",value_parser=["guide"])]
        topic: String,
    },
    /// Read-only diagnostics and next actions.
    Doctor {
        #[arg(default_value="health",value_parser=["health","triage","capabilities","robot-docs"])]
        topic: String,
    },
    /// Read the shared witness ledger.
    Witness {
        #[command(subcommand)]
        action: WitnessAction,
    },
}
#[derive(Args, Default)]
pub struct Files {
    #[arg(long)]
    pub data: Option<PathBuf>,
    #[arg(long)]
    pub svg: Option<PathBuf>,
    #[arg(long)]
    pub png: Option<PathBuf>,
    #[arg(long = "lock")]
    pub locks: Vec<PathBuf>,
    #[arg(long)]
    pub assess: Option<PathBuf>,
    #[arg(long)]
    pub layout: Option<Layout>,
    #[arg(long)]
    pub theme: Option<Theme>,
    #[arg(long)]
    pub pack_id: Option<String>,
    #[arg(long)]
    pub pack: Option<PathBuf>,
    #[arg(long)]
    pub verify_uri: Option<String>,
    #[arg(long)]
    pub allow_blocked_draft: bool,
    #[arg(long)]
    pub require_disclosure: Vec<String>,
    #[arg(long)]
    pub key: Vec<String>,
    #[arg(long, default_value_t = 1.)]
    pub pixel_tolerance: f64,
}
#[derive(Subcommand)]
pub enum WitnessAction {
    Query(WitnessQuery),
    Count(WitnessCount),
    Last(JsonFlag),
}
#[derive(Args)]
pub struct JsonFlag {
    #[arg(long, global = true)]
    pub json: bool,
}
#[derive(Args)]
pub struct WitnessFilter {
    #[arg(long)]
    pub tool: Option<String>,
    #[arg(long)]
    pub since: Option<String>,
    #[arg(long)]
    pub until: Option<String>,
    #[arg(long)]
    pub outcome: Option<String>,
    #[arg(long)]
    pub input_hash: Option<String>,
}
#[derive(Args)]
pub struct WitnessQuery {
    #[command(flatten)]
    pub filter: WitnessFilter,
    #[arg(long, default_value_t = 20)]
    pub limit: usize,
    #[arg(long, global = true)]
    pub json: bool,
}
#[derive(Args)]
pub struct WitnessCount {
    #[command(flatten)]
    pub filter: WitnessFilter,
    #[arg(long, global = true)]
    pub json: bool,
}
