# Devin CLI Permissions and Safety

Official docs:

- Permissions: https://cli.devin.ai/docs/reference/permissions.md
- Essential Commands: https://cli.devin.ai/docs/essential-commands.md
- Config file: https://cli.devin.ai/docs/reference/configuration/config-file.md
- Team settings: https://cli.devin.ai/docs/enterprise/team-settings.md

## Modes

Normal is the default.

| Mode | Behavior | Use For |
|---|---|---|
| Normal | Auto-approves read-only tools in current directory; asks for writes and shell commands | Default coding, safe exploration |
| Accept Edits | Auto-approves file edits inside workspace; still asks for shell commands and outside-workspace writes | Most local coding work |
| Bypass | Auto-approves all tool calls, including writes and shell commands | Only trusted tasks with explicit user consent |
| Autonomous | Available with `--sandbox`; shell/network actions auto-approved but constrained by OS sandbox | Unattended work with isolation |
| Plan | Read-only planning profile | Architecture, task planning |
| Ask | Read-only one-shot Q&A | Codebase questions |

In-session:

```text
/normal
/accept-edits
/plan
/ask <question>
/bypass
/mode <name>
```

CLI startup:

```bash
devin --permission-mode normal -- your prompt
devin --sandbox --permission-mode autonomous -- your prompt
```

The installed CLI is the authority for accepted startup spellings. Run `devin --help` before
scripting against a new version rather than relying on aliases from an older release.

Workspace-trust behavior can vary by release. Verify the directory identity and Git state before
changing trust settings. Keep `--sandbox` enabled for unattended work; it does not replace path
verification.

## Bypass vs Autonomous

Bypass:

- No sandbox required.
- Auto-approves unrestricted shell commands and writes.
- Use only when the user explicitly accepts risk.

Autonomous:

- Requires `--sandbox`.
- Shell commands and fetches auto-approve because sandbox enforces filesystem/network access.
- Direct `edit`/`write` tools still prompt.
- Scopes granted mid-session dynamically expand the sandbox.

Enterprise org/team policies still override user modes.

## Permission Rules

Config locations:

- Project: `.devin/config.json`
- Project local override: `.devin/config.local.json`
- User: `~/.config/devin/config.json`
- Windows user config: `%APPDATA%\devin\config.json`

Rule precedence:

1. Organization/team settings
2. Session-level grants
3. Project local config
4. Project config
5. User config

Within a source: `deny` wins, then `ask`, then `allow`, then default prompt.

## Permission Syntax

Scope matchers:

```json
{
  "permissions": {
    "allow": [
      "Read(src/**)",
      "Write(tests/**)",
      "Exec(git)",
      "Fetch(domain:npmjs.org)"
    ],
    "deny": [
      "Exec(rm)",
      "Exec(sudo)",
      "Write(.env*)"
    ],
    "ask": [
      "Write(**)",
      "exec"
    ]
  }
}
```

Tool matchers:

- `read`
- `edit`
- `grep`
- `glob`
- `exec`

MCP tool patterns:

- `mcp__server__tool`
- `mcp__server__*`
- `mcp__*`

## Recommended Defaults

For most projects, suggest Accept Edits over Bypass:

```text
/accept-edits
```

For automation that should not touch the whole machine:

```bash
devin --sandbox --permission-mode autonomous -- "task"
```

For high-risk operations, recommend adding deny rules for `.env*`, lockfiles, `rm`, and `sudo`.
