# Editing agent instructions

Read this file before changing any `AGENTS.md` or any `.agents/` file at any depth (at the repository root or in a
subdirectory).

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".

## Progressive disclosure and the root budget

Codex injects only the first 32 KiB of the root `AGENTS.md` and drops the rest silently. `scripts/check-agents-md.py`
caps the root file at 28 KiB and requires it to end with `# End of AGENTS.md`.

The root file exists to hold what every agent needs in context from turn one: universal rules and safety fences,
`## Instructions by path`, and the `## Flows` index. Detailed procedures, examples, inventories, and per-flow rules
belong in detail files (under `.agents/`, `<dir>/AGENTS.md`, or `<dir>/.agents/`) that root points to with a concise
fence and a mandatory read trigger.

NOTE: Never drive-by squeeze or shorten unrelated sections of `AGENTS.md` to free bytes for a new rule. Unattended
compression silently drops nuance from rules that were written carefully for a reason. Put the detail in a detail file
with a short root fence and pointer instead. If root is genuinely running low on headroom, stop and flag the budget
pressure to the maintainer rather than compressing unrelated prose; in an unattended run, put your own new detail in a
detail file and report the low headroom as a follow-up instead of squeezing unrelated sections or blocking the task.

Avoid repeating the same paragraphs verbatim in both root `AGENTS.md` and a detail file. Where root holds a short fence
and pointer, treat the detail file as the single source of truth. Where a section still keeps sentences in both root and
a detail file, update both copies together.

## Writing `## Flows` entries

Each entry in `AGENTS.md`, "Flows", gives its trigger phrases, the file to read in full before the first action, and a
`Fence:` only for constraints that hold even if an agent never opens that file — ambient cross-flow rules (such as
regular PRs leaving user docs alone) or irreversible safety fences (such as release tag/signing bans or leaving
unrelated VMs untouched). Startup checklists, recovery procedures, and subcommand catalogs belong inside the flow's own
file, not in root.

## Editing `## Instructions by path`

`scripts/spec-for` parses `AGENTS.md`, "Instructions by path", at runtime to attach process instructions to changed
paths. Every bullet must follow ``- <path list>: `<file>` (<optional note>).``, split at the last ``: ` ``. Backticked
tokens ending in `/` match prefixes; other tokens match exact paths (so the `` `AGENTS.md`, `.agents/` `` bullet routes
only root `AGENTS.md` and `.agents/` automatically — nested `*/AGENTS.md` and `*/.agents/` files rely on the rule in
`AGENTS.md`, "Reading these instructions"). Parentheticals starting with `except` exclude paths from that bullet; other
parentheticals are ignored notes. The parser also gives meaning to two unbackticked phrases: the literal words
`any test` route test files (do not reword that phrase beside another valid token, or test routing drops silently while
`spec-for check` still passes), and prose qualifiers such as `the version in` annotate the printed reason. Run
`python3 -B scripts/spec-for check` after any edit there so an unparsed bullet does not silently drop routing.

## Citations, reachability, and forbidden files

- Cite sections in Markdown and comments as `` `path`, "Heading" `` using the exact heading text. Avoid relative
  above/below heading references (such as `"some heading" above`) when moving sections across files.
- When removing, moving, or renaming a root `AGENTS.md` heading that older text or records may still cite, record its
  new location in `.agents/old-sections.md`.
- Every `.agents/*.md` file (at root or under a subdirectory) must be reachable from root `AGENTS.md` through backticked
  paths or Markdown links in instruction files. `.agents/old-sections.md` is a lookup table, not a reading route.
- Never add `CLAUDE.md` or `CLAUDE.local.md` anywhere in the repository (Claude Code skips `AGENTS.md` when either is
  present), and never add a root `AGENTS.override.md` (Codex loads it instead of `AGENTS.md`).

## Validation

- Run `python3 scripts/check-agents-md.py` whenever an instruction file changes, a Markdown heading is renamed or
  removed, or a file is moved or renamed (and `--self-test` when the script itself changes).
- Run `python3 -B scripts/spec-for check` when adding, moving, or deleting files or changing `## Instructions by path`.
- Run `dprint check` on changed Markdown files.
