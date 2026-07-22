---
name: checking-agent-usage
description: Checks remaining Claude Code and OpenAI Codex subscription usage, session and weekly limits, reset times, and redeemable Codex usage resets on local and remote machines. Produces a workload-routing recommendation to use available token quotas efficiently without accidentally redeeming resets. Use when the user asks about usage, quota, limits, tokens, reset opportunities, remaining capacity, or workload allocation across configured agents.
---

<!-- markdownlint-disable MD013 -->

# Checking Agent Usage

Inspect real account limits from the interactive CLIs, then recommend where to send work before quotas reset.

## Defaults

- Check the current machine and any remote hosts named by the user. Ask for a host alias when none is provided.
- Record `date '+%Y-%m-%d %H:%M:%S %Z (%z)'` on every checked device.
- Use private tmux sockets under `${PI_TMUX_SOCKET_DIR:-${TMPDIR:-/tmp}/pi-tmux-sockets}`.
- Reuse an existing agent session when safe; otherwise create a temporary usage session and remove it afterward.
- This workflow launches remote Claude Code through a user-configured `claudex` alias (YOLO mode).
- Never redeem, purchase, or enable extra usage while checking.

## Claude Code

### Commands

1. Start or reuse a `claudex` tmux session.
2. Send `/usage`, wait for the Usage screen, and capture the pane.
3. Send `PageDown` if needed to expose every reset line.
4. Record:
   - Current session percentage and reset time
   - Current week (all models) percentage and reset time
   - Current week model-specific limits such as Fable
   - Promotions or temporary quota changes
5. Exit the Usage screen with `Escape`, run `/status`, and record the account email and organization.

Claude displays **percentage used**. Report remaining capacity as:

```text
remaining = 100% - used
```

Do not combine limits from different Claude accounts. If two devices use the same account, treat their quotas as shared even when local contribution estimates differ.

## OpenAI Codex

### Commands

1. Start or reuse an interactive `codex` tmux session.
2. Send `/usage`; Codex may require a second `Enter` to open the menu.
3. Keep the default **Show usage** option and press `Enter`.
4. Record token activity and the displayed number of redeemable usage resets.
5. Run `/status` to obtain actual remaining weekly limits, reset times, account email, model, and plan.

Critical distinction:

- `/usage` shows activity and offers reset redemption.
- `/status` shows remaining weekly quota.
- Never choose **Redeem usage limit reset** without explicit confirmation from the user in the current conversation.

If local and remote Codex sessions show the same account, quota and reset opportunities are shared. Never report three resets on two devices as six.

## Tmux interaction rules

- Discover targets with `tmux list-panes -F '#S:#I.#P'`; never assume `0.0`.
- Send command text with `send-keys -l`, then send `Enter` separately.
- Codex slash commands may need another `Enter` after rendering in the input box.
- Capture with `capture-pane -p -J -S -140` and verify visible values; elapsed time is not evidence.
- When starting a session, immediately provide the user its attach command.
- Close overlays with `Escape`; kill temporary usage sessions when finished. Preserve pre-existing worker sessions.

## Report format

```markdown
Checked: YYYY-MM-DD HH:MM TZ

### Claude Code
| Device | Account | Limit | Used | Remaining | Resets |
|---|---|---|---:|---:|---|

### Codex
| Account/devices | Limit | Remaining | Resets |
|---|---|---:|---|

Redeemable Codex resets: N shared resets (none redeemed).

### Recommended allocation
1. [Workload → account/device, with reason]
2. [What to use before the nearest reset]
3. [What quota/reset to preserve]
```

Always state whether accounts are shared or different and whether any reset was consumed.

## Allocation strategy

1. Prefer capacity that resets soonest, provided useful queued work exists.
2. Route large tasks to the account with the most remaining weekly capacity.
3. Use model-specific quota only for tasks that benefit from that model; do not burn tokens merely to reach zero.
4. Preserve redeemable Codex resets until the normal weekly limit is exhausted and meaningful work is blocked.
5. Before redeeming a reset, show current quota, next scheduled reset, pending work, and ask for confirmation.
6. If all accounts are healthy, optimize for task fit and context locality rather than quota consumption.

## Safety and accuracy

- Treat reset times exactly as displayed, including timezone.
- Label CLI estimates as estimates when the UI says they exclude other devices or web usage.
- Do not expose OAuth tokens, API keys, or full auth files.
- Do not infer account identity from device name; verify with `/status`.
- Do not claim a reset opportunity is device-specific unless accounts differ.
