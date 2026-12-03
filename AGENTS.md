# AGENTS.md — chart

Inherits the [shared CMD+RVL rules](../AGENTS.md). Work on the remote default branch. Track implementation and deferred scope with `br`. Reserve the exact paths you edit, run UBS on changed files, flush Beads, and push the verified change.

## Quick reference

```sh
br ready
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo run --locked -- capabilities --json
cargo run --locked -- doctor triage --json
```

## What chart owns

`render` binds spec columns to locked or caller-supplied bytes, lays out the figure and emits SVG and PNG. `audit` reads finished SVG geometry and text independently of the layout code. `verify` compares reproduced bytes or checks the strongest evidence supplied. Assessment policy, upstream financial calculations and message delivery belong to their callers.

The [design](docs/PLAN_CHART.md), [user guide](README.md), [spec schema](docs/chart.spec.v0.schema.json), [report schema](docs/chart.report.v0.schema.json) and [operator contract](operator.json) describe the public interfaces. Record unsupported design scope in Beads. Update examples and schemas in the same change as their interfaces.

## Engineering rules

- Use Rust 2024, Cargo and `#![forbid(unsafe_code)]`. Keep exact decimals for labels. Bundle fonts and render without host fonts, network, clocks or locale in the report or image.
- Use `cmdrvl-core` for shared digest and lock semantics. Keep serialized collections ordered. Put refusal and finding codes in `src/refusal.rs`.
- Exit 0 for PASS, 1 for FAIL and 2 for REFUSAL. JSON mode emits one report. Preserve the upstream assessment and draft watermark. Never drop a bad row silently.
- Test real CLI operations, including a deliberate distortion or change to the source bytes. Re-run artist audits independently of the renderer. Keep the rendered example readable at phone width. CI compares SVG, PNG and receipt bytes from Linux, macOS and Windows.
- Keep `operator.json` and Cargo versions in sync. Cut releases only on operator request. A version bump on main or an explicit release workflow dispatch builds five targets, signs the checksum manifest and updates the CMD+RVL Homebrew tap. The initial manifest addition does not cut a release.
