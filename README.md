# Agent Toolbox

My open-source collection of reusable AI agent skills, extensions, plugins, and curated tools.

## Contents

- `skills/` — reusable agent workflows and domain knowledge
- `extensions/` — agent runtime extensions
- `plugins/` — integrations and add-ons
- `third-party/` — curated external projects with source and license attribution

Directories are added when the first reviewed item is ready.

## Install

```bash
git clone https://github.com/Jing-yilin/agent-toolbox.git
```

## Usage

Browse the [skills index](skills/README.md), then copy or link a skill directory into the target agent runtime. Each skill is self-contained; `SKILL.md` is its entrypoint.

## Available skills

- [`checking-agent-usage`](skills/checking-agent-usage/) — inspect Claude Code and Codex limits and route work to available quota.
- [`devin`](skills/devin/) — use Devin for Terminal and route GitHub PR reviews to Devin Review.
- [`html-present`](skills/html-present/) — generate polished, self-contained HTML presentations.
- [`htmlshare`](skills/htmlshare/) — publish HTML through a Cloudflare Workers KV-backed share site.
- [`mineru`](skills/mineru/) — extract documents to Markdown with MinerU.
- [`remote-agent-communication`](skills/remote-agent-communication/) — communicate with remote Pi and Claude Code agents over SSH and tmux.

## Adding an item

Each item should include:

1. A clear entrypoint (`SKILL.md` for skills; README for other item types).
2. A brief lowercase `dependencies.md` listing required external tools, environment variables, services, accounts, permissions, or hardware. Leave routine installation details to the agent.
3. No credentials, personal data, generated sessions, or machine-specific paths.
4. For third-party work: upstream URL, pinned version or commit, license, and local modifications.

Do not copy third-party work unless its license permits redistribution. Prefer links or Git submodules when appropriate.

## License

Original work in this repository is licensed under the [MIT License](LICENSE). Third-party items retain their upstream licenses.
