# chart

**Compile grounded, publication-grade charts from locked data—and audit custom SVGs so bars, labels, axes, and disclosures match the underlying evidence.**

`chart` is a deterministic Rust CLI in the [CMD+RVL](https://github.com/cmdrvl) verification spine. It supports two complementary workflows in one binary:

1. **`chart render` (Tier 3 — for Cairn, CI, and automated memos):** Compiles a declarative `chart.spec.v0` + locked CSV/JSONL relation + optional `assess.v0` gate into byte-identical **SVG** and **PNG** (using pure-Rust `resvg` and a single bundled open-source font, zero Python/matplotlib, zero host font drift), automatically enforcing zero baselines, printing required `assess` risk footnotes, and embedding provenance in SVG `<metadata>` and PNG `iTXt`.
2. **`chart audit` (Tier 2 — for custom D3, Datawrapper, Observable, ggplot2, matplotlib, Figma, and Illustrator SVGs):** Runs post-render deterministic checks over finished artist-designed SVGs—verifying bound data values, printed `<text>` labels, actual rendered SVG bar/point affine proportionality + zero baseline, and visible required disclosures—while leaving 100% of typography, colors, and visual art untouched.
3. **`chart verify` (six months later):** Re-renders Tier 3 charts to confirm exact byte identity, re-audits Tier 2 SVGs against locked inputs, and validates embedded PNG `iTXt` provenance chunks offline.

## Status

Bootstrapped with the full engineering specification in [`docs/PLAN_CHART.md`](docs/PLAN_CHART.md). Implementation of `v0.1.0` is tracked in `.beads/`.

## Quick Start (planned v0.1.0 surface)

```bash
# Render a grounded 2-panel comparison (SVG + retina PNG with embedded iTXt provenance)
chart render grocer_margins.yaml \
  --data top4_margins_3y.csv \
  --lock derived.lock.json \
  --assess assess.report.json \
  --layout wide \
  --svg grocer_margins.svg \
  --png grocer_margins.png \
  --json

# Audit a custom D3 / Datawrapper / Illustrator SVG against locked data
chart audit custom_chart.svg \
  --data top4_margins_3y.csv \
  --lock derived.lock.json \
  --require-disclosure "% of total revenue" \
  --json

# Verify six months later (re-renders Tier 3 or re-audits Tier 2)
chart verify \
  --spec grocer_margins.yaml \
  --data top4_margins_3y.csv \
  --lock derived.lock.json \
  --svg grocer_margins.svg \
  --png grocer_margins.png \
  --json
```

## License

MIT — see [LICENSE](LICENSE).
