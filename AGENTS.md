# Project memory

For every chat working in this repository, use the Obsidian vault configured by
`OBSIDIAN_VAULT_PATH` in the ignored `.env.local` file as durable project memory.
Read that value as configuration, without executing the file. Keep machine-specific
paths out of tracked files and pending memory updates.

- At the start of each chat, read `Project Memory.md` in that vault using the
  `obsidian` MCP. Follow links to other notes only when relevant to the task.
- Verify remembered implementation details against current source files. Current
  user instructions and code take precedence over stale notes.
- Before finishing work that produces important new information, update the
  memory with decisions and their reasons, user preferences relevant to this
  project, implementation changes, test results, unresolved issues, and next steps.
  Include dates and distinguish verified results from suggestions or assumptions.
- Update existing sections rather than appending duplicate session transcripts.
  Keep the main note concise; create linked topic notes only when needed.
- The user has authorized routine project-memory reads and writes in this vault;
  do not ask again for each update. Respect tool and filesystem permissions.
- Do not store credentials, secrets, or unrelated personal information. Preserve
  existing user notes and Obsidian settings.
- If `.env.local`, the vault, or the MCP is unavailable, continue useful project work, disclose the
  limitation, and put any pending memory update in `PROJECT_CONTEXT.md` so it can
  be reconciled later. Do not claim an update was saved when it was not.

`PROJECT_CONTEXT.md` retains background and PDF summaries but contains historical
implementation details. Use the vault memory and current source for current state.
