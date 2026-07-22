# Dependencies

- Rust toolchain (`cargo`) to build the CLI.
- A Cloudflare account, Workers KV namespace, and deployed Worker.
- Node.js and Wrangler only when deploying the Worker.

Required environment variables:

- `HTMLSHARE_TOKEN`
- `HTMLSHARE_ACCOUNT_ID`
- `HTMLSHARE_KV_NS`
- `HTMLSHARE_BASE_URL`

Keep real values out of Git. `pbcopy` and `open` are optional macOS conveniences.
