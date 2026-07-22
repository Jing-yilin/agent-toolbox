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
- [`remote-agent-communication`](skills/remote-agent-communication/) — communicate with remote Pi and Claude Code agents over SSH and tmux.

## Adding an item

Each item should include:

1. A clear entrypoint (`SKILL.md` for skills; README for other item types).
2. A lowercase `dependencies.md` when environment variables, external executables, services, accounts, OS permissions, or hardware are required.
3. No credentials, personal data, generated sessions, or machine-specific paths.
4. For third-party work: upstream URL, pinned version or commit, license, and local modifications.

Do not copy third-party work unless its license permits redistribution. Prefer links or Git submodules when appropriate.

## License

Original work in this repository is licensed under the [MIT License](LICENSE). Third-party items retain their upstream licenses.
