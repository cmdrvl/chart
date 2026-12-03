spine_rules::golden_rules_suite! {
 binary: env!("CARGO_BIN_EXE_chart"),
 operator_json: include_str!("../operator.json"),
 source_files: &["src/refusal.rs"],
 fixture_refusal_args: &["render","absent-spec.yaml","--data","absent.csv","--no-witness","--json"],
 fixture_empty_query_args: &["witness","query","--since","2999-01-01T00:00:00Z","--json"],
}
