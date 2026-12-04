# chart

Render a chart from a table, then check the published image against its source. `chart` is an offline Rust CLI in the CMD+RVL verification spine. It produces an SVG for publication, a 2× PNG for messaging and a JSON receipt for downstream tools.

<img src="docs/images/regional-exposure.png" width="390" alt="Regional exposure. Horizontal bars show the Northeast has the largest share of an illustrative portfolio."/>

## Make a chart

Install with `brew install cmdrvl/tap/chart`, or build from this checkout with `cargo install --locked --path .`.

Run the example from the repository root. Its spec names the columns, title and units. The CSV supplies every bar and value label for the illustrative portfolio.

```sh
chart render examples/exposure.yaml --data examples/exposure.csv \
  --svg exposure.svg --png exposure.png --out exposure.report.json --json

chart verify --spec examples/exposure.yaml --data examples/exposure.csv \
  --svg exposure.svg --png exposure.png --json
```

Use the mobile PNG as a message attachment. Mobile is 1440 × 1080 pixels, tall is 1440 × 1800 and wide is 2400 × 1350. Light and dark themes use Source Sans 3, bundled with the binary. Set `--theme dark` or `--layout tall` to override the spec. Supply the same overrides on exact verification.

## Bind the evidence

```sh
chart render examples/margins.yaml --data examples/margins.csv \
  --assess examples/risk.json --svg margins.svg --png margins.png --json

chart audit margins.svg --data examples/margins.csv \
  --spec examples/margins.yaml --assess examples/risk.json --json
```

The margins example draws two panels from 12 illustrative rows, labels the latest period and prints the assessment's risk disclosure. The grammar supports bar, horizontal bar, line and scatter charts over CSV or JSONL. Use a series column for grouped bars or multiple lines, or set `stacked: true` for nonnegative stacked bars. The [worked specs](examples/) and [spec schema](docs/chart.spec.v0.schema.json) show the available fields.

Pass `--lock <lockfile>` to require a matching lock member for the source data. Published images are also checked when present in those locks. Repeat the flag for separate source and artifact locks. `--assess <report>` consumes the upstream decision. A blocked assessment refuses rendering. An explicit `--allow-blocked-draft` produces a visibly marked draft. The receipt exposes policy signals for downstream decisions. The originating data, assessment, spec and overrides are needed for reproducibility.

## Check a published image

| Available evidence | Command | Result on success |
|---|---|---|
| Spec, data, original options, published SVG or PNG | `chart verify --spec spec.yaml --data data.csv --png card.png` | Re-rendered bytes match the published artifact. |
| Annotated SVG and data | `chart audit figure.svg --data data.csv --key id` | Bound marks and labels agree with the data within the audit tolerance. Add `--spec` for panel, label-format and required-label checks. |
| Original PNG | `chart verify --png card.png` | Reads the embedded provenance and checks the decoded pixel digest. Supplying `--data` also compares the source digest. |

An artist SVG identifies each panel with `data-panel` and `data-axis-kind`. Bind each rectangle or circle to its row and column with `data-key` and `data-metric`. A label can reference a mark ID with `data-for`. For bars, declare the zero position with `data-baseline-px`. Pass `--require-disclosure 'text'` to check visible copy. The auditor reads flat SVG text, explicit rect/circle geometry, straight polylines and positive axis-aligned transforms. It measures affine proportionality and baseline placement. It cannot establish the meaning of an editorial title, detect every possible visual occlusion or authenticate an unsigned PNG. Messaging services can strip metadata or recompress attachments. Keep the original for later verification. [Artist SVG conventions](docs/PLAN_CHART.md)

## CLI contract

Exit **0** is `PASS`, **1** is `FAIL` with findings and **2** is a typed `REFUSAL`. Use `--json` for one JSON object on stdout, `--out` to save a completed report and `--no-witness` for runs that should leave the shared witness ledger untouched.

```sh
chart capabilities --json
chart robot-docs guide
chart doctor triage --json
chart --input-schema
chart --schema
chart witness last --json
```

The machine-readable interfaces are [operator.json](operator.json) and [chart.report.v0](docs/chart.report.v0.schema.json). Development and release instructions are in [AGENTS.md](AGENTS.md). The CLI uses the [MIT license](LICENSE). The fonts use the [SIL Open Font License](assets/fonts/OFL.txt).

## Part of the CMD+RVL Open-Source Suite

- **Interactive CLI demos:** Browse all 17 open-source verification demos at **[cmdrvl.com/tools/](https://cmdrvl.com/tools/)** or inspect the full suite at **[github.com/cmdrvl](https://github.com/cmdrvl)**.
- **Live verified charts:** See a browser-verified spine pack with a signed SVG chart on **[ABS-15G Issuance Filings](https://cmdrvl.com/stats/abs-15g-issuance-filings/)** and the six-month text + SVG chart grounding walkthrough in **[AI Needs More Structure](https://cmdrvl.com/blog/ai-needs-more-structure/)**.
- **Pairing with hosted data & MCPs:** `chart` renders and audits charts locally. When chart inputs come from warehouse pipelines or public filings, pair it with keyed [**Data MCP**](https://cmdrvl.com/tools/data/) and [**Evidence MCP**](https://cmdrvl.com/tools/evidence/) ([full MCP catalog](https://cmdrvl.com/mcp-servers/)) to extend provenance back to the publisher.
