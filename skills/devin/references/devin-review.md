# Devin Review

Official docs:

- Product, CLI, auto-review, and privacy: https://docs.devin.ai/work-with-devin/devin-review
- Self-serve review billing: https://docs.devin.ai/admin/billing/self-serve

## Product Boundary

Devin Review and Devin sessions are separate:

| Product | Command | Quota/billing |
|---|---|---|
| Devin for Terminal session | `devin`, `devin -p` | Daily/weekly included session quota, then configured on-demand usage |
| Devin Review | `npx devin-review <PR_URL>` | Public PRs are free; private PR AI review uses on-demand review credits and does not consume session quota |

If `devin -p` reports an exhausted weekly quota while reviewing a PR, reroute to Devin Review. Do not
retry session models or conclude that the separate review product is blocked.

## Manual CLI Workflow

1. Confirm the user requested a PR review and capture the exact PR URL.
2. Verify local context before upload:
   ```bash
   git status --short
   git rev-parse HEAD
   gh pr view <PR> --json url,baseRefName,headRefName,headRefOid
   gh repo view owner/repo --json visibility
   ```
3. From inside the local clone, run with a TTY:
   ```bash
   npx devin-review https://github.com/owner/repo/pull/123
   ```
4. Review the npm package and selected version before allowing installation. The CLI announces that
   PR metadata, diffs, relevant files, and repository instructions may be uploaded. It may execute a
   limited set of read-only commands in the cached worktree. Continue only with user authorization.
5. Capture the result URL immediately. A typical URL is:
   ```text
   https://app.devin.ai/review/owner/repo/pull/123?jobId=pr-review-job-...
   ```
6. Keep the process alive while it fetches into its isolated cached worktree, groups diffs, chooses
   line ranges, detects copied/moved snippets, and analyzes bugs.
7. Wait for `Done!`. A completed clean review explicitly prints:
   ```text
   Analyzed PR for bugs (none found)
   ```
8. If it reports findings, inspect the review page and validate each finding against the exact head
   before editing code or changing an LGTM label.
9. Press Ctrl+C to stop the localhost authentication server after capturing the result.
10. Recheck the original worktree and PR state; analysis should not mutate either. Run
    `git worktree list`, report any leftover cached worktree, and leave it in place unless the user
    authorizes cleanup.

## Credit and Visibility Semantics

- Public GitHub PRs can be analyzed for free and do not require a Devin account.
- Private PRs require local git access; AI-powered Bug Catcher consumes on-demand review credits.
- With no private-review credits, Devin Review falls back to the smart diff viewer; AI-powered review
  and Bug Catcher remain unavailable until credits are added.
- Weekly session quota applies to `devin` sessions, Devin for Terminal, and related agent usage—not
  to Devin Review. Treat screenshots showing separate Sessions and Reviews tabs as separate ledgers.

## Safety and Reporting

- The CLI can upload PR metadata, diffs, relevant files, and repository instructions such as
  `AGENTS.md`, `REVIEW.md`, or `CLAUDE.md`. It may run documented read-only commands in the cached
  worktree. Make that scope clear and obtain consent through the CLI prompt.
- The CLI uses a cached isolated worktree; do not manually switch the user's checkout. Verify whether
  the cache was cleaned after exit rather than assuming it was.
- Analysis alone does not authorize comments, approvals, commits, labels, merges, or fixes.
- Report the Devin Review verdict separately from your own review and include the result URL.
