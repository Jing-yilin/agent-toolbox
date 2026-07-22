# Dependencies

## Required executables

Install these on the controlling machine and every remote machine used by the skill:

- `bash` — runs the validated workflow snippets.
- `ssh` and `scp` — OpenSSH client tools; the remote machine must run an SSH server.
- `tmux` — persistent remote sessions.
- `node` 18 or newer — runs `scripts/lan-bridge.js` on the remote machine.
- `npm` — installs the pinned pi-intercom extension.
- `date` — generates collision-resistant run-specific tmux session names.
- `pi` — required for Pi-to-Pi communication.
- `claude` — required for Claude Code conversations.
- `zsh` — loads the `claudex` alias shown below.

Install `pi-intercom` on each Pi machine:

```bash
pi install npm:pi-intercom@0.6.0
```

Configure the Claude Code YOLO alias intentionally:

```zsh
alias claudex='claude --dangerously-skip-permissions'
```

YOLO mode bypasses tool approval prompts. Use it only on machines and repositories you trust.

## Workflow variables

Set `SKILL_DIR` to the absolute directory containing this skill before copying the bridge script. Set `REMOTE`, `PORT`, and `REMOTE_CWD` as shown in `SKILL.md`; its validation rules are mandatory.

## Optional environment variables

| Variable | Purpose | Default |
|---|---|---|
| `PI_TMUX_SOCKET_DIR` | Directory for private tmux sockets | `${TMPDIR:-/tmp}/pi-tmux-sockets` |
| `TMPDIR` | Platform temporary directory | `/tmp` |
| `PI_INTERCOM_PORT` | Remote loopback port used by the bridge | `47321` |
| `PI_INTERCOM_SOCKET` | Unix socket path used by the bridge | `~/.pi/agent/intercom/broker.sock` |

No secret value belongs in these variables.

## Accounts and configuration

- Passwordless SSH keys or another non-interactive SSH authentication method.
- A configured host alias in `~/.ssh/config`, or a directly reachable SSH destination.
- An authenticated Pi model provider for remote Pi replies.
- An authenticated Claude Code account for remote Claude replies.
- Network reachability through LAN, VPN, or Tailscale.

Never copy complete auth files into logs or command arguments. If credential transfer is explicitly authorized, send only the required provider entry over encrypted SSH stdin and preserve file mode `0600`.

## Smoke tests

These checks do not mutate accounts or redeem quota:

```bash
command -v bash ssh scp tmux node npm date pi claude zsh
ssh remote-host 'command -v tmux node npm date pi claude zsh'
node scripts/test-lan-bridge.js
```

After starting the bridge, verify only that the socket accepts a connection; do not print credentials or auth files.
