# AGENTS.md - chart

> Repo-specific guidelines. Inherits shared rules from [`../AGENTS.md`](../AGENTS.md).

---

## Quick Reference

```bash
# Find and claim work
br ready --limit 0 --json
br show <id> --json
br update <id> --status in_progress --json

# Verify changes
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Agent discovery surfaces (once implemented)
chart capabilities --json
chart robot-docs guide
chart doctor triage --json
```

Do not bump `Cargo.toml` for normal work once a release workflow is active. Keep `operator.json` `tool_version` equal to the Cargo version (enforce with a test).

---

## chart - What This Project Does

`chart` makes visual financial claims mechanically verifiable without forcing human designers to abandon D3, Datawrapper, ggplot2, matplotlib, or Illustrator:

- **`chart render`** compiles `(locked data + chart.spec.v0 + optional assess.v0)` deterministically into byte-identical SVG and PNG (pure Rust + bundled SIL OFL font + PNG `iTXt` provenance chunk), powering automated pipelines such as Cairn MMS/iMessage responses, CI, and x402 packs.
- **`chart audit`** runs post-render data, label, affine-geometry, zero-baseline, and visible-disclosure verification over custom artist-designed SVGs carrying lightweight `data-*` attributes.
- **`chart verify`** re-verifies published SVGs and PNGs offline months later.

### Source of Truth

- **Spec:** [`docs/PLAN_CHART.md`](./docs/PLAN_CHART.md). Do not invent undocumented behavior; file a bead for spec clarifications before diverging.
- **Schemas (to create during v0 implementation):** `docs/chart.report.v0.schema.json`, `docs/chart.spec.v0.schema.json`, `operator.json`.

### Non-Negotiable Engineering Rules

1. `#![forbid(unsafe_code)]` across the entire crate.
2. **Cross-platform byte determinism:** Embed one SIL OFL font via `include_bytes!` and never load system fonts (`load_system_fonts` must never be called). Same inputs produce byte-identical SVG, PNG, and JSON on macOS and Linux.
3. **No `HashMap` in serialized output:** Use `BTreeMap` everywhere in JSON/SVG/PNG metadata output (`spine-rules` `no-hashmap-in-output.yml`).
4. **Fail closed:** Exit `0` (`PASS`), `1` (`FAIL`), `2` (`REFUSAL`). Never silently skip null/NaN points, never silently truncate bar baselines, never silently render over `assess: BLOCK` without `--allow-blocked-draft`.
5. **Render-audit round-trip:** Every SVG emitted by `chart render` must pass `chart audit` with `outcome: PASS` and `max_geometry_residual_px <= 0.01`.
6. **Zero network, zero ambient clocks in outputs.**
7. **Single source of truth for error codes:** All `E_*` refusal and finding strings live in `src/refusal.rs`.
