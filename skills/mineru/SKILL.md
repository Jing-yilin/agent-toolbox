---
name: mineru
description: "Parse PDF, document, presentation, and image files into Markdown with the MinerU API. Use when the user wants to extract text, tables, or formulas; convert a PDF to Markdown; or process multiple documents."
---

# MinerU Document Extraction

Use the bundled Rust CLI to call [MinerU](https://mineru.net/).

- **Precision API v4**: token required; supports larger files, batches, multiple models, and ZIP output.
- **Agent API v1**: no token; IP-rate-limited; smaller files and Markdown output.

Read [`dependencies.md`](dependencies.md) before setup. Load [`references/api-docs.md`](references/api-docs.md) when endpoint or error-code detail is needed.

## Build

From this skill directory:

```bash
cargo build --release --locked --manifest-path cli/Cargo.toml
install -m 755 cli/target/release/mineru ~/.local/bin/mineru
```

Output defaults to TOON. Add `--json` for JSON; signed upload and download URLs are redacted.

## Precision API

```bash
mineru extract <url> \
  [--model pipeline|vlm|MinerU-HTML] \
  [--ocr] [--no-table] [--no-formula] \
  [--language ch|en|japan|korean] \
  [--pages "1-10,15"] \
  [--formats docx,html,latex] \
  [--wait] [--download <dir>]

mineru upload <file1> [file2...] \
  [--model vlm] [--wait] [--download <dir>]

mineru batch <url1> [url2...] \
  [--model vlm] [--wait] [--download <dir>]
```

The Precision API requires `MINERU_API_TOKEN`.

## Agent API

```bash
mineru agent url <url> \
  [--language ch] [--pages "1-10"] \
  [--table] [--ocr] [--formula] \
  [--wait] [--download <file.md>]

mineru agent file <path> \
  [--language ch] [--pages "1-10"] \
  [--wait] [--download <file.md>]
```

## Status and download

```bash
mineru status <task-id>
mineru status <batch-id> --batch
mineru status <task-id> --agent

mineru download <task-id> --dir ./out
mineru download <task-id> --agent --out result.md
```

Downloads refuse to overwrite existing files.

## Common workflows

Quick URL-to-Markdown without a token:

```bash
mineru agent url "https://example.com/paper.pdf" --wait --download paper.md
```

Higher-quality extraction:

```bash
export MINERU_API_TOKEN='replace-me'
mineru extract "https://example.com/report.pdf" --model vlm --wait --download ./output
```

Batch local documents:

```bash
mineru upload doc1.pdf doc2.pdf --model vlm --wait --download ./results
```

OCR selected pages:

```bash
mineru extract "https://example.com/scan.pdf" --ocr --pages "1-10" --wait
```

## Limits

Current documented limits may change; verify them in MinerU's official API documentation before large jobs.

| API | Typical limits |
|---|---|
| Precision v4 | 200 MB and 200 pages per file; up to 50 files per batch |
| Agent v1 | 10 MB and 20 pages per file; one file per request |

Never send confidential documents without confirming that the user accepts MinerU's data handling and upload terms.
