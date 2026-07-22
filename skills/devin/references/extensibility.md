# Devin CLI Extensibility

Official docs:

- Extensibility overview: https://cli.devin.ai/docs/extensibility/index.md
- MCP overview: https://cli.devin.ai/docs/extensibility/mcp/overview.md
- MCP configuration: https://cli.devin.ai/docs/extensibility/mcp/configuration.md
- Rules & AGENTS.md: https://cli.devin.ai/docs/extensibility/rules.md
- Skills overview: https://cli.devin.ai/docs/extensibility/skills/overview.md
- Creating skills: https://cli.devin.ai/docs/extensibility/skills/creating-skills.md
- Configuration: https://cli.devin.ai/docs/extensibility/configuration.md
- Config reference: https://cli.devin.ai/docs/reference/configuration/config-file.md

## MCP Commands

```bash
devin mcp add <name>
devin mcp list
devin mcp get <name>
devin mcp remove <name>
devin mcp login <name>
devin mcp logout <name>
```

Generic forms:

```bash
# stdio transport
devin mcp add <name> -- <command> [arguments...]

# remote transport
devin mcp add <name> --url <https://service.example/mcp>

# project-scoped configuration
devin mcp add --scope project <name> --url <https://service.example/mcp>
```

Use the service's maintained package and credential instructions. Do not place secret values in
published examples or commit them to project configuration.

Options:

- `-t, --transport <stdio|http>`
- `-s, --scope <local|project|user>`
- `--url <URL>`
- `--command <CMD>`
- `-e, --env <KEY=VALUE>` repeatable
- `-H, --header <HEADER: VALUE>` repeatable
- `--scopes <SCOPE,SCOPE>` for OAuth scopes

Prefer Streamable HTTP or stdio. SSE behavior varies by release; verify it with `devin mcp add --help`.

## Rules

Rules provide always-on context.

```bash
devin rules list
devin rules show <name>
devin rules paths
devin rules list --provider cursor
devin rules list --provider windsurf
```

Use AGENTS.md or configured rule files for project conventions, commands, and constraints.

## Skills

Skills provide reusable prompts/workflows that can be user-triggered or model-triggered.

```bash
devin skills list
devin skills show <name>
devin skills paths
devin skills list --trigger user
devin skills list --trigger model
```

Use a skill when the workflow is repeated, domain-specific, or needs bundled references/scripts.

## Shell Integration

Feature preview:

```bash
devin shell setup
devin shell setup zsh
devin shell setup bash
devin shell setup fish
```

Shell integration wraps the shell so Devin can be invoked quickly and see recent commands.

## ACP

Run Devin as an Agent Client Protocol server for compatible editors:

```bash
devin acp
```

It reads `WINDSURF_API_KEY` if set, otherwise credentials from `devin auth login`.
