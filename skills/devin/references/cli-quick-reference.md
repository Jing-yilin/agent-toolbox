# Devin CLI Quick Reference

Official docs:

- Quickstart: https://cli.devin.ai/docs/index.md
- Essential Commands: https://cli.devin.ai/docs/essential-commands.md
- Commands Reference: https://cli.devin.ai/docs/reference/commands.md

## Install

Follow the current [official Quickstart](https://cli.devin.ai/docs/index.md). Download and inspect
the installer before running it, and obtain explicit approval before executing downloaded code.

Windsurf Enterprise users can use the Command Palette installer when enabled by an administrator.

## Login and Setup

```bash
devin auth login
devin auth status
devin auth logout
devin setup
```

Remote/SSH/manual token flow:

```bash
devin auth login --force-manual-token-flow
devin setup --force-manual-token-flow
```

## Start Sessions

```bash
devin                         # Interactive REPL
devin -- your prompt here     # REPL with initial prompt
devin -p "prompt"            # Print response and exit
devin -p -- prompt words      # Same with -- separator
devin --prompt-file task.md   # Load initial prompt from file
```

Important: `--prompt-file` cannot be used with an inline prompt. Put the full instruction in the prompt file.

## Review a GitHub PR

PR review uses the separate Devin Review CLI, not a Devin session:

```bash
cd path/to/local/clone
npx devin-review https://github.com/owner/repo/pull/123
```

- Run it from inside the repository being reviewed.
- Review the npm package and selected version before allowing `npx` to install it.
- Allocate a TTY: it asks before uploading repository data.
- It creates an isolated cached worktree, leaving the current checkout untouched. Run
  `git worktree list` afterward; report leftovers and do not delete them without authorization.
- Capture the `app.devin.ai/review/...jobId=...` URL, wait for `Done!`, then stop the local
  authentication server with Ctrl+C.
- Public PR reviews are free. Private PR AI review uses on-demand review credits, independently of
  daily/weekly Devin session quota.
- If private-review credits are empty, the smart diff may still open while AI Bug Catcher is paused;
  do not report that as a clean AI review.

Official docs: https://docs.devin.ai/work-with-devin/devin-review

## Models

```bash
devin --model opus -- refactor the auth module
```

In-session:

```text
/model
```

## Resume and Session History

```bash
devin -c                 # Continue most recent session in current directory
devin --continue
devin -r                 # Pick from recent sessions
devin --resume
devin -r <session_id>    # Resume specific session
devin list               # Interactive session picker
devin ls                 # Alias
devin list --format json
devin list --format csv
```

## Updates and Version

```bash
devin version
devin --version
devin update
devin update --force
```

## Interactive Slash Commands

Navigation/control:

```text
/help
/exit
/quit
/clear
/new
```

Modes:

```text
/mode
/mode normal
/normal
/accept-edits
/plan
/ask <question>
/bypass
/yolo
/dangerous
```

Session management:

```text
/resume [session-id]
/continue [session-id]
/ls
/ls --all
/fork [step]
/steps
/revert <step>
/rename-session <new title>
/rm-session <session-id>
```

Workspace:

```text
/workspace
/workspaces
/add-dir <path>
/undo-add-dir <path>
```

Automation/utilities:

```text
/loop <prompt>
/btw <prompt>
/context
/compact
/bug [description]
/update [--force]
/login
/logout
/upgrade
```

## Context Input

- Type `@` in prompt input for local file/directory autocomplete.
- Paste images with `Ctrl+V`; manage attachments with arrow keys and Backspace.

## Keyboard Shortcuts

- `Shift+Tab`: cycle modes
- `Ctrl+C`: clear input or cancel running agent
- `Esc`: cancel running agent
- `Shift+Enter`: newline
- `Ctrl+G`: open external editor
- `Ctrl+O`: thinking trace viewer
