# chart — Grounded Chart Compilation, SVG Geometric Auditing & Reproducible Verification

## One-line promise

**Deterministic, publication-grade chart compilation (`chart render`) from locked relations and policy disclosures, post-render geometric and label auditing of custom artist-designed SVGs (`chart audit`), and offline reproducible verification (`chart verify`) — emitting versioned `chart.report.v0` receipts and `policy_signals` straight into `assess` and `pack`.**

---

## Problem

Every upstream tool in the CMD+RVL spine verifies data, structure, coverage, boundaries, or prose:

- `lock`: pins raw input bytes by SHA-256.
- `shape` & `rvl`: check schema compatibility and attribute material changes.
- `verify`: validates row/aggregate constraints and grounds text/numeric claims (`verify ground`) against locked UTF-8 documents.
- `coverage`: evaluates population completeness (`k / N`, `$obs / $declared`), effective sample size (`n_eff`, `n_indep`), and stratum balance.
- `assess`: routes upstream `policy_signals` to `PROCEED`, `PROCEED_WITH_RISK`, `ESCALATE`, or `BLOCK`.
- `portal` & `airlock`: enforce crossing authority, whole-run obligations, and model egress proofs.
- `pack`: seals all receipts into one offline-verifiable content-addressed bundle.

Yet the moment an analysis becomes a **chart** — texted by Cairn over MMS/iMessage, embedded in a Substack essay, or pasted into a credit committee deck — the verification chain breaks.

Charts lie in three independent ways:

1. **Source-to-data lie:** The plotted values (`24.9%`, `27.2%`) do not match the locked, verified relation or audited filing.
2. **Data-to-visual lie:** A designer or script leaves a printed `<text>27.2%</text>` label intact while shrinking a bar's height in Figma, truncating a bar chart's Y-axis baseline at `20%`, or silently omitting a `PROCEED_WITH_RISK` disclosure (such as *"Margin as % of total revenue"* or *"Kroger FY25 includes $2.7B impairment charges"*).
3. **Chart-to-reader lie (six months later):** Someone exports a flat raster PNG with no linked evidence pack, or edits a digit after publication. Six months later, pixels cannot be checked without brittle OCR or vision models.

Meanwhile, real adoption imposes a non-negotiable human constraint: **people like the art in a chart.** Automated agents (like Cairn sending a chart over text, CI pipelines, or x402 API packs) need a fast, zero-Python, deterministic renderer that produces clean charts directly from locked data. Human designers and publications will never give up D3, Observable, Datawrapper, ggplot2, matplotlib, Figma, or Illustrator for a rigid renderer.

`chart` solves **both** workflows cleanly in one small, deterministic Rust binary:

- **Tier 3 (`chart render`):** Compiles `(locked data + chart.spec.v0 + optional assess.v0)` deterministically into byte-identical SVG and PNG (ready for Cairn MMS, Substack, or CI), automatically enforcing zero baselines and rendering required `assess` risk footnotes, with provenance embedded in SVG `<metadata>` and PNG `iTXt`.
- **Tier 2 (`chart audit`):** Audits **any** custom artist-designed SVG (from D3, Datawrapper, ggplot2, matplotlib, Illustrator, or Figma) post-render — verifying bound data values, printed labels, actual rendered SVG mark geometry (affine proportionality + zero baseline), and visible required disclosures — while leaving 100% of typography, colors, and visual art free.
- **Tier 1 / Six-Month Check (`chart verify`):** Re-renders Tier 3 charts to prove exact byte identity against published SVGs/PNGs, re-audits Tier 2 SVGs against locked data, and validates embedded PNG `iTXt` provenance chunks.

### Core principle

**A chart is an epistemic claim, not just pixels. Whether compiled automatically by an agent or hand-crafted by a designer, every mark, label, axis baseline, and caveat must be mechanically verifiable against locked data.**

---

## Non-negotiables (engineering contract)

These are not aspirations. They are the contract. If any are violated, `chart` is not `chart` yet.

1. **Cross-platform byte determinism** — Same bound inputs + same spec + same version = byte-for-byte identical SVG, PNG, and `chart.report.v0` across macOS arm64, Linux x86_64, and CI.
2. **Zero system font dependency** — Embed one SIL OFL font family (Regular + Bold, e.g. IBM Plex Sans or Inter) via `include_bytes!`. Never call `load_system_fonts()` or read host font directories.
3. **No `HashMap` in serialized output** — All serialized JSON/SVG attributes and maps use `BTreeMap` or explicit deterministic ordering (`spine-rules` golden rule `no-hashmap-in-output.yml`).
4. **No ambient network, clocks, or randomness** — Zero outbound HTTP calls, zero timestamps inside rendered SVG/PNG or report decision fields, zero non-deterministic float map ordering.
5. **Input locks honored (`lock.v0`)** — Repeatable `--lock <LOCKFILE>` verifies every bound data file and SVG/PNG input before running and refuses fail-closed with `E_INPUT_DRIFT` or `E_INPUT_NOT_LOCKED` on mismatch.
6. **Honest baselines & caveats** — Bar charts (`bar`, `hbar`) enforce zero baseline by default; truncated bar baselines refuse unless explicitly declared *and* visibly disclosed. `assess` `BLOCK` outcomes refuse rendering unless explicitly run with `--allow-blocked-draft` (stamping a visible draft watermark and marking `admissibility_band: DRAFT_ONLY`).
7. **Render-audit round-trip invariant** — Every SVG produced by `chart render` MUST pass `chart audit` against the same locked data and disclosures with `outcome: PASS` and all bands clean.
8. **`#![forbid(unsafe_code)]`** — No unsafe blocks anywhere in the crate.

---

## Where `chart` fits in the CMD+RVL spine

```text
lock (pin raw inputs) -> verify / coverage / rvl -> assess (policy gate)
                                                          |
                          +-------------------------------+-------------------------------+
                          | (Tier 3: Cairn / CI / x402)                                   | (Tier 2: D3 / Figma / ggplot2)
                          v                                                               v
         chart render (data + spec + assess)                             artist creates custom SVG
         -> deterministic SVG + PNG (iTXt)                               -> chart audit (SVG + data + assess)
         -> chart.report.v0 (COMPILED_EXACT)                             -> chart.report.v0 (GEOMETRY_VERIFIED)
                          |                                                               |
                          +-------------------------------+-------------------------------+
                                                          v
                                            pack seal (pack.v0) -> pack verify
                                                          |
                                                 (6 months later)
                                                          v
                              chart verify (re-render / re-audit) + verify ground (prose)
```

### How Cairn uses `chart`

1. A user texts Cairn: *"Compare Walmart, Kroger, Costco, and Albertsons margins over the past three years."*
2. Cairn queries audited SEC data, runs `verify` + `coverage` + `assess`, and produces a 20-line declarative `chart.spec.v0` JSON referencing the verified CSV (never writing Python/matplotlib code or transcribing raw numbers into drawing instructions).
3. Cairn invokes `chart render spec.yaml --data top4_margins_3y.csv --lock derived.lock.json --assess assess.report.json --layout mobile --svg out.svg --png out.png --json`.
4. In ~15 ms, `chart` produces a retina mobile PNG with crisp typography, auto-rendered `assess` risk footnotes, and an embedded `iTXt` chunk carrying `{ pack_id, spec_hash, data_hash, svg_hash, verify_uri }`. Cairn sends `out.png` over MMS/iMessage and seals `out.svg`, `out.png`, `spec.yaml`, and `chart.report.v0` into the `pack`.

### How a Substack / research publication uses `chart`

1. A writer or designer builds a custom chart in Datawrapper, Observable, D3, ggplot2, matplotlib, or Illustrator using the locked CSV, tagging plotted marks with `data-key` / `data-metric` and embedding `pack_id` in `<metadata>`.
2. On upload (or in CI before publishing), `chart audit figure.svg --data top4_margins_3y.csv --lock derived.lock.json --assess assess.report.json --json` checks data accuracy, label text, actual SVG bar/point geometry (affine linearity + baseline zero), and required disclosure presence in milliseconds without touching any styling.
3. The verified SVG (and optional PNG with embedded `iTXt` metadata) is sealed into the `pack`.

---

## Scope boundary

### In scope (v0)

- **Three core subcommands:** `chart render`, `chart audit`, `chart verify`
- **Four institutional chart types in `chart render`:**
  1. `bar` — vertical single-series, grouped, or stacked bar chart; supports `panels` (up to 4 small multiples side-by-side or stacked, directly reproducing 2-panel margin comparisons)
  2. `hbar` — horizontal ranked bar chart (exposure rankings, concentration, `rvl` change attribution)
  3. `line` — single or multi-series time-series / ordered line chart with optional point markers and horizontal/vertical reference lines
  4. `scatter` — X/Y dot plot with optional point labels and reference lines
- **Three built-in layout presets:**
  - `mobile` (`720x540` logical px, rendered at `2x` = `1440x1080` PNG for crisp MMS/iMessage readability)
  - `tall` (`720x900` logical px, `2x` = `1440x1800` PNG for mobile stacked 2-panel comparisons)
  - `wide` (`1200x675` logical px, `2x` = `2400x1350` PNG for Substack, decks, and memos)
- **Two crisp editorial themes:** `light` (default) and `dark`, with colorblind-safe categorical palette and single bundled SIL OFL font
- **Deterministic PNG rasterization + `iTXt` provenance chunk:** Pure-Rust `resvg` + `tiny-skia` + PNG `iTXt` writer/reader (`keyword: "cmdrvl.chart.v0"`, UTF-8 JSON payload, valid CRC32)
- **Post-render SVG auditor (`chart audit`):**
  - XML/SVG parser (`roxmltree`, pure Rust, no unsafe)
  - Bound mark extraction (`data-key`, `data-metric`, optional `data-panel`, `data-series`, `data-value`)
  - Label extraction (`data-for`, matching `data-key` + `data-metric`, or enclosing `<g data-key="...">`)
  - Exact affine geometry verification over rendered coordinates (`rect` `height`/`width`/`x`/`y`, `circle` `cx`/`cy`, cumulative `transform="translate(...) scale(...)"`)
  - Zero-baseline check on bar marks
  - Visible disclosure verification (rejecting `display:none`, `visibility:hidden`, `opacity:0`, or sub-readable font size `< 6px`)
  - `<metadata>` `cmdrvl.chart.v0` JSON inspection
- **Offline verification (`chart verify`):**
  - Tier 3 exact byte re-render comparison (SVG and/or PNG)
  - Tier 2 re-audit check
  - Tier 1 PNG `iTXt` metadata extraction & cross-check against `--svg` / `--pack` / `--lock`
- **Tabular input support:** CSV and JSONL (and Parquet if feature-enabled via shared `cmdrvl-tabular` conventions; CSV + JSONL mandatory in v0 core)
- **Full spine operator surface:** `--json`, `--out`, `--no-witness`, `--describe` (`operator.json`), `--schema`, `--input-schema`, `capabilities`, `robot-docs`, `doctor`, `witness`

### Excluded (not `chart`'s job)

- Full Vega-Lite / D3 / Plotly general-purpose grammar of graphics (3D charts, choropleth maps, Sankey, treemaps, animations, interactive tooltips)
- OCR, computer vision, or LLM-based chart reading of uninstrumented raster screenshots (flat PNGs without metadata are reported honestly as `UNVERIFIED`, never guessed)
- Fetching data over HTTP, executing SQL, or transforming raw SEC filings (that belongs upstream in locked relations / `verify` / `canon`)
- Policy decisions (`PROCEED` / `ESCALATE` / `BLOCK`) — `chart` emits `policy_signals` into `assess`

### Deferred (v1+)

- C2PA JUMBF Content Credentials signing wrapper alongside PNG `iTXt`
- Optional Parquet input via `cmdrvl-tabular` if not already included in v0
- Dual-axis / log-scale affine transform verification in `chart audit` (v0 supports linear axes and refuses log/dual axes explicitly with `E_UNSUPPORTED_AXIS_SCALE`)
- Additional chart kinds (`waterfall`, `box`, `heatmap`)
- Browser WASM interactive inspection overlay

---

## Part I — Declarative Chart Specification (`chart.spec.v0`)

Specs are authored in YAML or JSON (`schema_version: 1`, `spec_id` required). Unknown keys are rejected fail-closed (`E_BAD_SPEC`).

```yaml
schema_version: 1
spec_id: sec.grocers.top4_margins_3y.v1
kind: bar                      # bar | hbar | line | scatter
layout: wide                   # mobile | tall | wide
theme: light                   # light | dark
title: "Albertsons: widest gross margin, thinnest operating margin"
subtitle: "Margin as % of total revenue, latest three fiscal years per company (latest year labeled)"
source_line: "Source: Audited SEC Form 10-K filings (FY24-FY26)"
footnotes:
  - "Kroger's latest year includes $2,684M of restructuring and asset impairment charges."
data:
  key: [entity_year]           # unique row key in bound relation
  x: ticker                    # categorical x (bar/line) or numeric x (scatter)
  series: period_index         # optional grouping/series column (Y1, Y2, Y3)
  series_labels:
    Y1: "Oldest year"
    Y2: "Middle year"
    Y3: "Latest year"
  x_order: [WMT, KR, COST, ACI]
  x_labels:
    WMT: "Walmart"
    KR: "Kroger"
    COST: "Costco"
    ACI: "Albertsons"
panels:
  - id: gross_margin
    title: "Gross margin"
    y: gross_margin_pct
    y_format:
      unit: "%"
      decimals: 1
    y_zero: true               # required true for bar/hbar unless allow_truncated_baseline + disclosure
    label_series: [Y3]         # label latest year bars directly
  - id: operating_margin
    title: "Operating margin"
    y: operating_margin_pct
    y_format:
      unit: "%"
      decimals: 1
    y_zero: true
    label_series: [Y3]
disclosures:
  require_from_assess: true    # auto-append risk_factors / required footnotes when --assess is passed
  required_text:
    - "% of total revenue"
    - "$2,684M"
provenance:
  show_footer_stamp: true      # render compact `spec:... · data:...` or `pack:...` stamp in footer
  verify_uri: null             # optional public verification URI (e.g. x402 endpoint) embedded in iTXt/metadata
```

### Spec validation rules (fail-closed, exit 2)

- Unknown top-level or nested keys -> `E_BAD_SPEC`.
- Duplicate `(panel, x, series)` observations in bound data -> `E_DUPLICATE_POINT`.
- Missing referenced columns (`key`, `x`, `y`, `series`) -> `E_MISSING_COLUMN`.
- Null or non-finite (`NaN`, `Inf`) plotted numeric values -> `E_NON_FINITE_VALUE` (never silently dropped or coerced to 0!).
- `kind: bar` or `hbar` with `y_zero: false` and without `allow_truncated_baseline: true` + non-empty `axis_break_disclosure` -> `E_TRUNCATED_BASELINE_DISALLOWED`.
- Negative values with `stacked: true` -> `E_NEGATIVE_STACK_VALUE`.
- Empty data relation (0 rows) -> `E_EMPTY_DATA`.

---

## Part II — SVG Contract & Geometric Audit (`chart audit`)

### Semantic SVG contract (emitted by `chart render`, accepted by `chart audit`)

Any SVG — whether generated by `chart render` or exported from D3, Observable, Datawrapper, ggplot2, matplotlib, Illustrator, or Figma — participates in Tier 2 `GEOMETRY_VERIFIED` auditing by carrying lightweight, non-visual attributes:

1. **Embedded provenance (`<metadata id="cmdrvl-chart-metadata">`):**
   JSON payload conforming to `cmdrvl.chart.metadata.v0`:
   ```json
   {
     "schema": "cmdrvl.chart.metadata.v0",
     "tier": "COMPILED_EXACT",
     "tool_version": "0.1.0",
     "spec_id": "sec.grocers.top4_margins_3y.v1",
     "spec_hash": "sha256:...",
     "data_hash": "sha256:...",
     "lock_hash": "sha256:...",
     "assess_hash": "sha256:...",
     "pack_id": null,
     "verify_uri": null
   }
   ```
2. **Panel / axis container (`<g data-panel="<id>" data-axis-kind="bar|hbar|line|scatter" data-baseline-px="<num>" data-y-zero="true|false">`):**
   Groups marks sharing one linear scale.
3. **Plotted marks (`<rect>`, `<circle>`):**
   - `data-key="<row_key>"` (matches `--key` column in bound relation; composite keys joined with `|` or explicit `data-key-cols`)
   - `data-metric="<column_name>"`
   - `data-value="<exact_decimal>"` (optional in hand-authored SVGs; checked against relation when present)
   - `id="<mark_id>"` (optional, used by `<text data-for="<mark_id>">`)
4. **Value labels (`<text>`):**
   - Linked either via `data-for="<mark_id>"` or matching `data-key` + `data-metric` + `data-role="value-label"`.

### Exact geometric checks in `chart audit`

For each `data-panel` group with $m \ge 2$ bound marks:

1. **Transform resolution:** Accumulate ancestor SVG `transform` attributes (`translate(tx, ty)`, `scale(sx, sy)`, `matrix(a,b,c,d,e,f)`) to obtain exact rendered canvas coordinates for each mark. Unsupported non-affine or skew/rotate transforms on numeric bar marks refuse explicitly (`E_UNSUPPORTED_TRANSFORM`).
2. **Metric coordinate extraction:**
   - `bar`: bar signed height $p_i = \text{sign}(v_i) \cdot h_i$ (and check top/bottom edge against `baseline_px` for positive/negative bars).
   - `hbar`: bar signed width $p_i = \text{sign}(v_i) \cdot w_i$.
   - `line` / `scatter`: point vertical coordinate $p_i = -c_{y,i}$ (since SVG Y increases downward; plus horizontal $c_{x,i}$ for `scatter` X-axis).
3. **Affine fit & residual bound:**
   Fit exact ordinary least squares $p_i = a \cdot v_i + b$ using `f64` only after confirming exact decimal inputs are finite (with exact zero-variance guard if all $v_i$ are identical: verify all $p_i$ are within `pixel_tolerance`, default `1.0 px`).
   - Require $a > 0$ (monotonic orientation; inverted bar scale fails `E_VISUAL_DISTORTION`).
   - Compute $\max_i |p_i - (a \cdot v_i + b)|$. If $> \tau_{\text{px}}$ (default `1.0 px`), fail with `E_VISUAL_DISTORTION`, reporting the exact `mark_id` / `key`, `expected_px`, `observed_px`, and `residual_px`.
4. **Zero-baseline check (`bar` / `hbar`):**
   - For a declared zero baseline, first check whether one positive scale through the origin explains every signed bar length within SVG serialization precision and the existing pixel tolerance. This avoids extrapolating an intercept from nearly equal values when the observed lengths already support a zero baseline.
   - When `v_i` values are non-negative, the fitted intercept $|b|$ represents baseline offset from zero. If $|b| > \tau_{\text{px}}$ (meaning bars do not start at zero!) and no explicit `axis_break_disclosure` is present and visibly rendered, fail with `E_TRUNCATED_BASELINE`.
5. **Data & label checks:**
   - Every bound mark's `data-key` must exist in the locked data relation, and its `data-value` (if declared) must match the relation's decimal value within `value_tolerance` (default `0`, exact match).
   - Every linked value label `<text>` is parsed (stripping `$`, `,`, `%`, `bps`, `M`, `B` according to scale/unit) and checked against the underlying relation's value rounded to the label's displayed decimal places (half-away-from-zero or half-even within `0.5 * 10^(-d)`). Mismatch -> `E_LABEL_MISMATCH`.
6. **Visible disclosure check:**
   - Every required disclosure text (from `--require-disclosure`, spec `disclosures.required_text`, or `--assess` `risk_factors`) must match (case-insensitive whitespace-normalized substring) inside visible `<text>` nodes (`display != none`, `visibility != hidden`, `opacity > 0.05`, `font-size >= 6`). Missing or hidden -> `E_MISSING_DISCLOSURE` / `E_HIDDEN_DISCLOSURE`.

---

## Part III — PNG Provenance Chunk (`iTXt`) & `chart verify`

### Embedded PNG `iTXt` chunk

When `chart render --png out.png` rasterizes `out.svg` via `resvg` + `tiny-skia`, it appends one uncompressed UTF-8 PNG `iTXt` ancillary chunk immediately before `IEND`:

- **Keyword:** `cmdrvl.chart.v0`
- **Compression flag:** `0` (uncompressed, trivially inspectable by any tool without zlib quirks)
- **Text payload:** Canonical single-line JSON (`BTreeMap` key order):
  ```json
  {"data_hash":"sha256:...","pack_id":null,"schema":"cmdrvl.chart.png_meta.v0","spec_hash":"sha256:...","spec_id":"sec.grocers.top4_margins_3y.v1","svg_hash":"sha256:...","tier":"COMPILED_EXACT","tool_version":"0.1.0","verify_uri":null}
  ```

### `chart verify` modes

1. **Reproducible build verification (Tier 3):**
   ```sh
   chart verify --spec grocer_margins.yaml --data top4_margins_3y.csv --lock derived.lock.json \
     --svg grocer_margins.svg --png grocer_margins.png --json
   ```
   Re-renders SVG (and PNG if `--png` given) in memory, checks exact SHA-256 match against the published files, verifies PNG `iTXt` metadata matches `svg_hash` and `data_hash`, and emits `grounding_tier: "COMPILED_EXACT"`, `reproducibility_band: "BYTE_IDENTICAL"` (exit 0) or `MISMATCH` (exit 1).
2. **Artist SVG verification (Tier 2):**
   ```sh
   chart verify --svg custom_d3_chart.svg --data top4_margins_3y.csv --lock derived.lock.json \
     --require-disclosure "% of total revenue" --json
   ```
   Runs `chart audit` + lockfile verification and emits `grounding_tier: "GEOMETRY_VERIFIED"` (exit 0 on PASS, exit 1 on FAIL).
3. **PNG provenance inspection (Tier 1):**
   ```sh
   chart verify --png published_chart.png --lock derived.lock.json --json
   ```
   Reads the `cmdrvl.chart.v0` `iTXt` chunk, verifies CRC and `data_hash` against the lockfile (and `pack_id` if `--pack` is supplied), and honestly emits `grounding_tier: "DATA_BOUND"`, `geometry_band: "NOT_EVALUATED"`, `reproducibility_band: "NOT_EVALUATED"`. If a PNG carries no `cmdrvl.chart.v0` chunk, emits `outcome: "FAIL"`, `grounding_tier: "UNVERIFIED"` (exit 1).

---

## Part IV — Output Contract (`chart.report.v0`), CLI & Refusals

### Report schema (`chart.report.v0`)

```json
{
  "tool": "chart",
  "version": "chart.report.v0",
  "mode": "render",
  "outcome": "PASS",
  "spec": {
    "id": "sec.grocers.top4_margins_3y.v1",
    "sha256": "sha256:..."
  },
  "inputs": {
    "data": {
      "source": "work/top4_margins_3y.csv",
      "content_hash": "sha256:...",
      "rows": 12,
      "lock_verified": true
    },
    "assess": {
      "source": "work/regime_a.assess.report.json",
      "content_hash": "sha256:...",
      "decision_band": "PROCEED_WITH_RISK"
    },
    "locks": ["work/derived.lock.json"]
  },
  "outputs": {
    "svg": { "path": "work/grocer_margins.svg", "sha256": "sha256:...", "bytes": 6842 },
    "png": { "path": "work/grocer_margins.png", "sha256": "sha256:...", "bytes": 94120, "itxt_embedded": true }
  },
  "audit": {
    "panels_checked": 2,
    "marks_checked": 24,
    "labels_checked": 8,
    "max_geometry_residual_px": 0.0,
    "truncated_baselines": 0,
    "disclosures_checked": 2,
    "disclosures_missing": [],
    "findings": []
  },
  "policy_signals": {
    "admissibility_band": "PRODUCTION",
    "data_band": "MATCH",
    "disclosure_band": "COMPLETE",
    "geometry_band": "PROPORTIONAL",
    "grounding_tier": "COMPILED_EXACT",
    "label_band": "MATCH",
    "reproducibility_band": "BYTE_IDENTICAL"
  },
  "refusal": null
}
```

### Exit codes

| Exit | Outcome | Meaning |
|---|---|---|
| `0` | `PASS` | Clean render, passing audit, or passing verification |
| `1` | `FAIL` | Data mismatch, label mismatch, visual distortion, truncated baseline, missing disclosure, byte drift on verify, or unverified PNG |
| `2` | `REFUSAL` | Invalid spec/SVG, lock mismatch (`E_INPUT_DRIFT`), `assess` `BLOCK` refusal (`E_ASSESS_BLOCKED`), missing column, non-finite value, duplicate key, or I/O/usage error |

### Typed refusal & finding codes (all defined in `src/refusal.rs`)

- **Refusals (exit 2):** `E_BAD_SPEC`, `E_BAD_SVG`, `E_BAD_PNG`, `E_INPUT_DRIFT`, `E_INPUT_NOT_LOCKED`, `E_MISSING_COLUMN`, `E_EMPTY_DATA`, `E_DUPLICATE_POINT`, `E_NON_FINITE_VALUE`, `E_TRUNCATED_BASELINE_DISALLOWED`, `E_NEGATIVE_STACK_VALUE`, `E_ASSESS_BLOCKED`, `E_UNSUPPORTED_AXIS_SCALE`, `E_UNSUPPORTED_TRANSFORM`, `E_IO`
- **Audit/verify findings (exit 1):** `E_DATA_MISMATCH`, `E_MISSING_KEY`, `E_UNBOUND_MARK`, `E_LABEL_MISMATCH`, `E_VISUAL_DISTORTION`, `E_TRUNCATED_BASELINE`, `E_MISSING_DISCLOSURE`, `E_HIDDEN_DISCLOSURE`, `E_BYTE_MISMATCH`, `E_PNG_METADATA_MISSING`, `E_PNG_METADATA_MISMATCH`

### CLI surface

```text
chart render <SPEC> --data <PATH> [--svg <PATH>] [--png <PATH>] [--layout mobile|tall|wide]
             [--theme light|dark] [--lock <LOCKFILE>]... [--assess <ASSESS_JSON>]
             [--pack-id <SHA256>] [--verify-uri <URI>] [--allow-blocked-draft]
             [--json] [--out <REPORT_PATH>] [--no-witness]

chart audit  <SVG> --data <PATH> [--key <COL>...] [--spec <SPEC>] [--lock <LOCKFILE>]...
             [--assess <ASSESS_JSON>] [--require-disclosure <TEXT>]...
             [--pixel-tolerance <PX>] [--json] [--out <REPORT_PATH>] [--no-witness]

chart verify [--spec <SPEC>] [--data <PATH>] [--svg <PATH>] [--png <PATH>]
             [--lock <LOCKFILE>]... [--assess <ASSESS_JSON>] [--pack <PACK_DIR>]
             [--require-disclosure <TEXT>]... [--json] [--out <REPORT_PATH>] [--no-witness]

chart capabilities --json
chart robot-docs guide
chart doctor [health|capabilities|triage|robot-docs] [--json]
chart witness <query|last|count> [OPTIONS]
chart --describe | --schema | --input-schema | --version
```

---

## Part V — Worked Examples (Mandatory Acceptance Tests)

1. **Worked Example 1 — Two-panel 4-grocer SEC margin comparison (Tier 3 render + round-trip audit + verify):**
   - Bind `top4_margins_3y.csv` (12 rows: WMT, KR, COST, ACI × Y1–Y3) + `grocer_margins.yaml` + `assess.report.json` (`PROCEED_WITH_RISK`).
   - `chart render` emits `grocer_margins.svg` and `grocer_margins.png` in `< 50 ms`, embeds `cmdrvl.chart.v0` `iTXt` in PNG, renders both panels (`Gross margin` and `Operating margin`), labels Y3 (`24.9%`, `23.3%`, `12.8%`, `27.2%` and `4.2%`, `1.3%`, `3.9%`, `0.9%`), and prints the Kroger `$2,684M` footnote.
   - `chart audit grocer_margins.svg --data top4_margins_3y.csv` passes `24/24` marks, `8/8` labels, `max_geometry_residual_px == 0.0`, `outcome: PASS`.
   - `chart verify --spec grocer_margins.yaml --data top4_margins_3y.csv --svg grocer_margins.svg --png grocer_margins.png` returns `BYTE_IDENTICAL`, `COMPILED_EXACT`, exit 0.
   - Re-running `chart render` twice produces **byte-identical** SVG and PNG hashes.

2. **Worked Example 2 — Custom D3/Illustrator SVG visual-tamper detection (Tier 2 audit):**
   - Start with a clean custom-styled SVG (`custom_d3.svg`) matching `top4_margins_3y.csv` -> `chart audit` returns `PASS`, `GEOMETRY_VERIFIED`, `geometry_band: PROPORTIONAL`.
   - Mutation A: Shrink Albertsons' `<rect>` height by `15 px` while leaving `<text>27.2%</text>` intact -> `chart audit` exits 1 with `E_VISUAL_DISTORTION`, `geometry_band: DISTORTED`.
   - Mutation B: Change `<text>27.2%</text>` to `<text>28.2%</text>` while leaving `<rect>` intact -> `chart audit` exits 1 with `E_LABEL_MISMATCH`, `label_band: MISMATCH`.
   - Mutation C: Shift all bar heights by subtracting `10%` baseline without axis-break disclosure -> `chart audit` exits 1 with `E_TRUNCATED_BASELINE`, `geometry_band: TRUNCATED_BASELINE`.
   - Mutation D: Hide the `"% of total revenue"` text with `opacity="0"` or delete it -> `chart audit` exits 1 with `E_HIDDEN_DISCLOSURE` / `E_MISSING_DISCLOSURE`, `disclosure_band: MISSING`.

3. **Worked Example 3 — Cairn mobile MMS card & blocked `assess` gate:**
   - `chart render --layout mobile --assess blocked_assess.json` (where `decision_band: BLOCK`) refuses with exit 2 and `E_ASSESS_BLOCKED`, writing **no** output files.
   - Re-running with `--allow-blocked-draft` writes the PNG with a visible `DRAFT — BLOCKED` banner and sets `policy_signals.admissibility_band: "DRAFT_ONLY"`.
   - With `assess` `PROCEED_WITH_RISK`, `chart render --layout mobile --png mms.png` emits a `1440x1080` PNG carrying a valid `cmdrvl.chart.v0` `iTXt` chunk; `chart verify --png mms.png` confirms `DATA_BOUND` (exit 0), and flipping 1 byte of the PNG fails verification.

---

## Part VI — Architecture & Recommended Rust Dependencies

- **Language:** Rust (edition 2024 or 2021 matching sibling spine crates), `#![forbid(unsafe_code)]`.
- **Core crates (pure Rust, zero C/system-font runtime dependencies):**
  - `clap` (derive) — CLI parsing
  - `serde`, `serde_json`, `serde_yaml` — spec & report serialization (`BTreeMap` everywhere)
  - `csv`, `rust_decimal` — deterministic tabular reading & exact decimal math
  - `sha2` — SHA-256 content hashing and `lock.v0` verification
  - `roxmltree` — pure-Rust zero-copy XML/SVG parsing for `chart audit`
  - `resvg` (+ `usvg` / `tiny-skia`) — pure-Rust deterministic SVG-to-PNG rasterization using **only** the embedded `include_bytes!` SIL OFL font
  - `png` (or minimal deterministic PNG `iTXt` chunk injector with `crc32fast`) — reading/writing `cmdrvl.chart.v0` `iTXt` chunks cleanly
- **Module layout:**
  - `src/lib.rs`, `src/main.rs`
  - `src/spec.rs` — `chart.spec.v0` parsing & validation
  - `src/data.rs` — CSV/JSONL reader, `lock.v0` verification, exact decimal extraction
  - `src/render/` — layout geometry (`bar`, `hbar`, `line`, `scatter`, `panels`), editorial theme, SVG emitter (with semantic `data-*` attributes & `<metadata>`), bundled font, `resvg` PNG rasterizer + `iTXt` embedder
  - `src/audit/` — SVG parser (`roxmltree`), transform resolver, affine geometry fitter, zero-baseline detector, label parser, visible disclosure checker
  - `src/verify.rs` — Tier 1/2/3 verification coordinator
  - `src/report.rs` — `chart.report.v0`, `policy_signals`, human summary formatter
  - `src/refusal.rs` — single source of truth for all `E_*` codes
  - `src/cli/` — dispatch, witness ledger, `doctor`, `capabilities`, `robot-docs`
  - `assets/fonts/` — bundled SIL OFL Regular + Bold TTF + font `OFL.txt` license
  - `docs/chart.report.v0.schema.json`, `docs/chart.spec.v0.schema.json`, `operator.json`
  - `tests/cli.rs`, `tests/roundtrip.rs`, `tests/audit_mutations.rs`, `tests/golden_rules.rs`
