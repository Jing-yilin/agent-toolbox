# Dependencies

## Required executables

- `claude` — Claude Code CLI with an authenticated subscription account.
- `codex` — OpenAI Codex CLI with an authenticated subscription account.
- `tmux` — persistent interactive usage-check sessions.
- `ssh` — checks configured remote machines.
- `zsh` — loads the `claudex` alias.
- `date` — records the observation time and timezone.

Configure the Claude Code YOLO alias intentionally:

```zsh
alias claudex='claude --dangerously-skip-permissions'
```

The skill only uses read-only account screens, but YOLO mode still removes tool approval prompts from the Claude Code session.

## Optional environment variables

| Variable | Purpose | Default |
|---|---|---|
| `PI_TMUX_SOCKET_DIR` | Directory for private tmux sockets | `${TMPDIR:-/tmp}/pi-tmux-sockets` |
| `TMPDIR` | Platform temporary directory | `/tmp` |

## Accounts and configuration

- Claude Code login on every checked machine.
- Codex login on every checked machine.
- SSH host aliases and non-interactive authentication for remote checks.
- Subscription usage endpoints must be reachable from each machine.

No API key is required by the skill itself. Never print or copy CLI auth files.

## Smoke tests

```bash
command -v claude codex tmux ssh zsh date
zsh -lic 'type claudex'
claude --version
codex --version
ssh remote-host 'claude --version && codex --version'
```

Do not select **Redeem usage limit reset** during a smoke test. A reset may be redeemed only after explicit user confirmation in the current conversation.
