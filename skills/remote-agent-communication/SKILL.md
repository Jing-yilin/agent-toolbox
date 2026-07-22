---
name: remote-agent-communication
description: Connects to remote Pi and Claude Code agents across Macs or other SSH-reachable devices. Uses pi-intercom with a secure SSH bridge for Pi-to-Pi messaging and tmux for persistent Claude Code conversations and task delegation. Always launches remote Claude Code through the claudex alias in YOLO/bypass-permissions mode. Use when the user asks to message, coordinate, test, or assign work to a remote agent over LAN, Tailscale, or a configured SSH host.
---

<!-- markdownlint-disable MD013 -->

# Remote Pi and Claude Communication

Connect remote Pi sessions through pi-intercom, or operate persistent remote Claude Code sessions through SSH and tmux.

## Architecture

```text
remote Pi → remote Unix socket → Node bridge → 127.0.0.1 TCP
          → reverse SSH tunnel → local Unix broker.sock → local Pi
```

Pi-intercom is same-machine only and uses `~/.pi/agent/intercom/broker.sock`. On macOS, direct `ssh -R remote.sock:local.sock` creates a root-owned `0600` remote socket and causes `EACCES`; use loopback TCP plus `scripts/lan-bridge.js` instead.

## Remote Pi workflow

Set values from the request:

```bash
REMOTE=remote-host
PORT=47321
REMOTE_CWD="$HOME/path/to/project"
LOCAL_BROKER="$HOME/.pi/agent/intercom/broker.sock"
RUN_ID="$(date +%Y%m%d%H%M%S)-$$"
REMOTE_PI_SESSION="remote-pi-$RUN_ID"
CLAUDE_SESSION="remote-claudex-$RUN_ID"

[[ "$REMOTE" =~ ^[A-Za-z0-9._-]+$ ]] || { echo "Invalid SSH host alias" >&2; exit 1; }
[[ "$PORT" =~ ^[0-9]+$ ]] && ((PORT >= 1024 && PORT <= 65535)) || { echo "Invalid port" >&2; exit 1; }
[[ "$REMOTE_CWD" =~ ^/[A-Za-z0-9._/-]+$ ]] || { echo "Use an absolute remote path without spaces" >&2; exit 1; }
```

Validation is mandatory because these values enter shell commands. Use another free loopback port when connecting multiple remote devices.

### 1. Preflight and install

```bash
test -S "$LOCAL_BROKER"
test -f "$SKILL_DIR/scripts/lan-bridge.js"
ssh "$REMOTE" 'command -v pi && command -v tmux && command -v node'
ssh "$REMOTE" 'pi install npm:pi-intercom@0.6.0'
```

Keep one local Pi session open so its broker remains available.

### 2. Start the reverse SSH tunnel

Use a private local tmux socket and bind only remote loopback:

```bash
LOCAL_TMUX_DIR="${PI_TMUX_SOCKET_DIR:-${TMPDIR:-/tmp}/pi-tmux-sockets}"
LOCAL_TMUX="$LOCAL_TMUX_DIR/pi.sock"
TUNNEL_SESSION="${REMOTE}-pi-intercom-tunnel"
TUNNEL_CREATED=0
mkdir -p "$LOCAL_TMUX_DIR"
if ! tmux -S "$LOCAL_TMUX" has-session -t "$TUNNEL_SESSION" 2>/dev/null; then
  tmux -S "$LOCAL_TMUX" new -d -s "$TUNNEL_SESSION" \
    "ssh -o ExitOnForwardFailure=yes -o ServerAliveInterval=30 -o ServerAliveCountMax=3 -NT -R 127.0.0.1:$PORT:$LOCAL_BROKER $REMOTE"
  TUNNEL_CREATED=1
fi
```

### 3. Start the remote Unix-socket bridge

Resolve this skill's directory, then copy its bridge:

```bash
ssh "$REMOTE" 'mkdir -p ~/.pi/agent/intercom /tmp/pi-tmux-sockets'
scp "$SKILL_DIR/scripts/lan-bridge.js" "$REMOTE:~/.pi/agent/intercom/lan-bridge.js"
ssh "$REMOTE" "if ! tmux -S /tmp/pi-tmux-sockets/pi.sock has-session -t pi-intercom-bridge 2>/dev/null; then \
  tmux -S /tmp/pi-tmux-sockets/pi.sock new -d -s pi-intercom-bridge \
  'PI_INTERCOM_PORT=$PORT node ~/.pi/agent/intercom/lan-bridge.js'; fi"
```

Verify before starting Pi:

```bash
ssh "$REMOTE" 'test -S ~/.pi/agent/intercom/broker.sock && node -e '\''const net=require("net");const s=net.connect(process.env.HOME+"/.pi/agent/intercom/broker.sock",()=>{console.log("bridge-ok");s.end()});s.on("error",e=>{console.error(e.message);process.exit(1)})'\'''
```

### 4. Start the remote Pi session

Use remote defaults unless the user requests a provider/model:

```bash
ssh "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock new -d -s '$REMOTE_PI_SESSION' -c '$REMOTE_CWD' pi"
```

If requested, append `--provider openai-codex --model gpt-5.6-sol`. Wait for the prompt, then send `/name <device>-remote-pi` through tmux.

Always give the monitor command:

```bash
ssh -t "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock attach -t '$REMOTE_PI_SESSION'"
```

### 5. Verify end to end

1. Run `intercom({ action: "list" })` locally.
2. Identify the newly connected remote session.
3. Run `intercom({ action: "ask", to: "<remote>", message: "Reply exactly REMOTE_PI_OK" })`.
4. Success requires the exact reply `REMOTE_PI_OK`.

## Remote Claude Code workflow

Use tmux as the persistent conversation channel; pi-intercom cannot connect directly to Claude Code.

### 1. Preflight

```bash
ssh "$REMOTE" 'zsh -lic "type claudex" && command -v tmux'
```

`claudex` must resolve to `claude --dangerously-skip-permissions`.

### 2. Start a persistent YOLO session

Always launch remote Claude Code through the user's `claudex` alias. Do not start plain `claude` unless the user explicitly requests normal mode:

```bash
ssh "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock new -d -s '$CLAUDE_SESSION' -c '$REMOTE_CWD' \
  \"zsh -lic 'claudex'\""
```

Capture the pane and verify `bypass permissions on` before claiming YOLO mode is active.

### 3. Send and receive messages

Discover the pane target; never assume pane indexes:

```bash
TARGET=$(ssh "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock list-panes -t '$CLAUDE_SESSION' -F '#S:#I.#P' | head -n1")
ssh "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock send-keys -t '$TARGET' -l -- 'Hi!'; tmux -S /tmp/pi-tmux-sockets/pi.sock send-keys -t '$TARGET' Enter"
ssh "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock capture-pane -p -J -t '$TARGET' -S -80"
```

Communicate with Claude Code in English. For delegated work, include objective, working directory, relevant files, constraints, required checks, and the expected completion report. Send text with `send-keys -l`, then send `Enter` separately. Poll `capture-pane` until completion or a clarification request; do not infer completion from elapsed time.

Always provide the monitor command:

```bash
ssh -t "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock attach -t '$CLAUDE_SESSION'"
```

YOLO mode removes tool approval prompts, not safety boundaries. Do not send ambiguous destructive, credential, publishing, purchasing, or deployment instructions without explicit user authorization.

## Model availability

If remote Pi reports no models, use `/login` remotely. Only with explicit user approval, securely transfer the required provider entry from local `~/.pi/agent/auth.json` through SSH stdin, never stdout or argv; merge rather than overwrite, then `chmod 600 ~/.pi/agent/auth.json`. Set `defaultProvider` and `defaultModel` in remote `settings.json`, restart Pi, and verify its footer.

## Troubleshooting

- `EACCES broker.sock`: a direct reverse Unix forward was used. Remove it and use the bridge workflow.
- Remote broker process appears: stop the affected Pi session, confirm the broker belongs to this failed workflow, then stop it and recreate the bridge. Never kill unrelated sessions.
- Session absent from `intercom list`: confirm tunnel and bridge tmux sessions are alive, then restart remote Pi after the bridge is ready.
- Never expose the TCP port beyond `127.0.0.1`; SSH provides transport security.

## Cleanup

Only stop run-specific sessions created above. Leave the shared bridge running for other clients:

```bash
ssh "$REMOTE" "tmux -S /tmp/pi-tmux-sockets/pi.sock kill-session -t '$REMOTE_PI_SESSION' 2>/dev/null || true; \
  tmux -S /tmp/pi-tmux-sockets/pi.sock kill-session -t '$CLAUDE_SESSION' 2>/dev/null || true"
if ((TUNNEL_CREATED)); then
  tmux -S "$LOCAL_TMUX" kill-session -t "$TUNNEL_SESSION"
fi
```
