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
  Keep `Project Memory.md` as a concise index with the current stage, next step,
  and links. Store details in small, logically scoped topic notes connected by
  Obsidian wikilinks; split growing topics rather than expanding the main note.
  Every new note must be linked from the index or a relevant topic and link back
  to its parent or related topics. Update the relevant topic's current state
  instead of adding per-session logs or duplicate test histories to the index.
  This structure is an explicit, ongoing user preference (2026-11-07).
- Store every newly generated assignment in the vault's `Assignments/` section,
  grouped in topic folders and linked from `Assignments/Assignments.md` and its
  related topic note. Keep one note per assignment with its goal, instructions,
  completion criteria, dates, status, and feedback. After reviewing work, report
  the result in chat and update feedback in that same assignment note; update
  its existing assessment on re-review rather than creating session transcripts.
  Keep only a short status/link in the learning-progress note. Obsidian is the
  primary home for new assignments and feedback; create repository copies only
  when needed or requested. Preserve existing local task/feedback files and do
  not invent missing historical assignments. This is an ongoing user preference
  (2026-11-07).
- Create all new project explanations, learning guides, conceptual breakdowns,
  and other informational documents directly in the vault's `Materials/` section,
  grouped by topic and linked from `Materials/Materials.md`, the relevant topic,
  and assignments that use them. Do not create repository copies unless the user
  explicitly requests one. Update references when restoring or relocating a
  document. Keep source code, tests, configuration, and tool-required instructions
  in the repository. This is an ongoing user preference (2026-11-09).
- The user has authorized routine project-memory reads and writes in this vault;
  do not ask again for each update. Respect tool and filesystem permissions.
- Do not store credentials, secrets, or unrelated personal information. Preserve
  existing user notes and Obsidian settings.
- If `.env.local`, the vault, or the MCP is unavailable, continue useful project work, disclose the
  limitation, and put any pending memory update in `PROJECT_CONTEXT.md` so it can
  be reconciled later. Do not claim an update was saved when it was not.

`PROJECT_CONTEXT.md` retains background and PDF summaries but contains historical
implementation details. Use the vault memory and current source for current state.
