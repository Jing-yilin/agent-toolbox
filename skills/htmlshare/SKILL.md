---
name: htmlshare
description: "Deploy an HTML file or static folder to a Cloudflare Workers KV-backed share site and return its URL. Use when the user wants to publish, host, or share an HTML report, guide, or preview. Pairs with html-present. Shares are unlisted by default, with optional expiry."
---

# htmlshare

Upload HTML to Cloudflare Workers KV and serve it from a configurable share domain.
Shares default to `noindex`; anyone with the URL can still view them.

## Architecture

- `cli/` contains the Rust uploader and share-management CLI.
- `references/worker.js` serves files from the `SHARE` KV binding.
- `references/wrangler.toml` is a generic Worker configuration template.
- KV keys use `<slug>/<relative-path>` with content type, visibility, title, and creation metadata.
- `--expire` uses KV native TTL.

Read [`dependencies.md`](dependencies.md) before setup.

## Build

From this skill directory:

```bash
cargo build --release --locked --manifest-path cli/Cargo.toml
install -m 755 cli/target/release/htmlshare ~/.local/bin/htmlshare
```

## Share

```bash
htmlshare ./report.html
htmlshare ./report.html --open
htmlshare ./site/
htmlshare ./report.html --expire 7d
htmlshare ./report.html --public
htmlshare ./report.html --slug my-name
htmlshare ./report.html --no-copy
```

`up` is implicit: `htmlshare ./x.html` is equivalent to `htmlshare up ./x.html`.
The generated slug is `YYYYMMDD-<title>-<random>` unless `--slug` is supplied.

## Manage

```bash
htmlshare list
htmlshare info <slug>
htmlshare rm <slug>
```

## Rules

- A single-file upload must be HTML. Use a directory for a site with assets.
- A directory must contain `index.html` at its root.
- Prefer one self-contained HTML file; multi-file sites are also supported.
- Existing slugs are never overwritten; choose a new slug or remove the old share first.
- Cloudflare KV limits each value to 25 MB.
- Default shares send `X-Robots-Tag: noindex, nofollow, noarchive`.
- `--public` permits indexing; it does not add authentication.
- Never upload credentials, private configuration, or confidential content.
- Treat generated URLs as unlisted, not private.

## Worker deployment

1. Replace `YOUR_KV_NAMESPACE_ID` in `references/wrangler.toml`.
2. Deploy from a temporary directory containing `worker.js` and `wrangler.toml`:

```bash
mkdir -p /tmp/htmlshare-worker
cp references/worker.js references/wrangler.toml /tmp/htmlshare-worker/
cd /tmp/htmlshare-worker
wrangler deploy
```

Configure a custom domain or use the Worker URL, then set `HTMLSHARE_BASE_URL` to it.

## Typical pairing

Generate a self-contained page with `html-present`, then publish it:

```bash
htmlshare /path/to/report.html
```
