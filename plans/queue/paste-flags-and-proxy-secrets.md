# Pastes, Claude settings and proxy passwords

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/paste-flags-and-proxy-secrets` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/paste-flags-and-proxy-secrets/` pull requests. If it does not
exist, this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-paste-flags-and-proxy-secrets-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

Three small protections. Text you paste into a terminal can hide a control character that makes the shell drop out of
the paste and run the rest by itself; Farhelm will drop such characters. A `--settings` flag of your own on a Claude
session clashes with the one Farhelm passes, so one of the two may be lost without a word; Farhelm will refuse it and
say what to do instead. And when building a container fails, the error can show a proxy password that contains
characters such as `#`; Farhelm will hide it.

Findings, by their `TRIAGE_OUTCOMES.md` headings: `paste-keeps-hidden-interrupt-character.md`,
`claude-custom-settings-flag-overridden.md` and `proxy-password-special-character-unmasked.md`.

## Acceptance criteria

- Pasting text that contains Ctrl+C, or any other ASCII control character except tab and line breaks, into a terminal
  sends the text without those characters. Tabs, line breaks and all visible text arrive as before, whether or not the
  program asked for bracketed paste. (`paste-keeps-hidden-interrupt-character`)
- Typing Ctrl+C still interrupts, and **Paste via file upload** still uploads the exact text. (same finding)
- Starting a Claude session with `--settings` in Custom permission flags, as `--settings value` or `--settings=value`,
  is refused before anything starts. The message says Farhelm uses that flag itself and points to Claude's own settings
  files. (`claude-custom-settings-flag-overridden`)
- `--setting-sources`, the same word after a bare `--`, a wrapper that contains `--settings`, and other agents'
  `--settings` are accepted as before. Restart, plain Replace, `farhelm agent clone` and `farhelm spawn --inherit-agent`
  of an existing session with that flag work as before. Clone, Replace with… and Restart with… compose a new launch and
  are refused until the flag is removed. (same finding)
- Where a container error repeats a proxy's login or password as configured, it is hidden, also when the password
  contains `#`, `?`, `/` or `@`, within the limits R-Q0BDK states. The proxy host stays readable, except for a proxy URL
  with an `@` in its path. (`proxy-password-special-character-unmasked`)

## Settled decisions

### Decided by the maintainer

- 2026-12-24, on the question "Should Farhelm close the rare gaps that leave a secret or permission in place, or destroy
  files and work?": "Close them all". The option said: "Each gets its smallest fix."
- The ledger's outcomes:
  - `paste-keeps-hidden-interrupt-character` (fix spec+code, R-DMFXM): "Drop hidden control characters from pastes".
  - `claude-custom-settings-flag-overridden` (fix spec+code, R-QTED7): "Refuse that flag with an explanation".
  - `proxy-password-special-character-unmasked` (fix code): "Hide everything before the @".

### Repository constraints

- R-QTED7 defines a reserved flag as "one Farhelm passes that harness itself", and only words before a bare `--` count.
- Restart and an exact copy of a stored session run the launch as stored; checks apply to newly composed launches
  (R-75ND8, R-P3M2C, R-89YGK).
- Command launches and wrappers are the user's own command line and are not read (R-Z3TQ4).
- R-Q0BDK already promises that a failed container command hides proxy user names and passwords. Passwords under four
  characters are hidden only together with the user name.
- Per-agent rules are written as an arm of an exhaustive match (`AGENTS.md`, "Code rules").

### Planner's choices

- **Drop the characters rather than replace them with a space.** That is what the paste path already does with ESC.
- **The dropped set is every byte below 0x20 except tab, carriage return and line feed, and DEL (0x7f).** These bytes
  never occur inside a multi-byte UTF-8 character. The two-byte C1 controls stay as they are: a terminal's line
  discipline does not act on them, and nobody asked for more.
- **The refusal does not depend on which `--settings` Claude honors.** Farhelm passes the flag, so by R-QTED7 it is
  reserved.
- **For proxies, hide by the last `@` in the whole value, and also by the last `@` in the host part.** The first catches
  a password that contains `/`, `?` or `#`. The second keeps today's masking exact for ordinary URLs. A proxy URL
  without a login but with an `@` later in its path can have its host hidden too, which is accepted.
- The PRs are independent. They follow the ledger's order.

## Implementation outline

**Pastes.** `PasteText` in `crates/farhelm-supervisor/src/grid_input.rs` already removes ESC and bracketed-paste end
markers, and `emit` converts line endings. Every byte of a paste passes through `emit`, bracketed or not, so drop the
characters there. A dropped byte must leave `after_cr` as it was, so CR, a dropped byte, LF still counts as one line
break. Update the type's doc comment: it says what a paste may contain. Nothing changes for typed keys, for **Paste via
file upload**, or for the prompt editor of a directly integrated agent.

**Claude's `--settings`.** `validate_custom_options` in `crates/farhelm-helm/src/launches.rs` refuses reserved options
for Codex and Grok; Claude has no check. Add an arm for Claude that looks at words before a bare `--` and refuses one
whose part before `=` is exactly `--settings`. Suggested message: "Remove the --settings option from Custom permission
flags. Farhelm uses --settings itself to follow the conversation. Put your settings in Claude's own settings files
instead." `validate_selection` calls this for every launch the helm composes, so new sessions, Replace with…, Restart
with…, templates, recent setups and Clone, edited or not, are covered. Copies of a stored command keep running as
stored. `yolo_guard` also runs this check on stored launches, but Custom flags already count as YOLO there, so its
answers do not change.

NOTE: which `--settings` Claude honors is not confirmed. The repository says only the last one (R-KRQ5X, and comments in
`crates/farhelm-supervisor/src/agent_kind/claude.rs`), while the help of Claude Code 2.1.358 says the flag loads "more
settings from" a file or JSON. Write no message or comment that claims either; the suggested message does not. Leave the
older code and R-KRQ5X alone, and say in the report that this was not checked.

**Proxy passwords.** `mask_proxy_credentials` in `crates/farhelm-helm/src/environment/podman.rs` cuts the URL at the
first `/`, `?` or `#` and only then looks for `@`, so a password with one of those is not found. Collect the user name
and password both ways, as chosen above. Longest-first replacement, the four-character minimum and the `no_proxy`
exception stay. Update its doc comment.

No new persistent state, protocol change or subsystem.

Out of scope: warning about pasted line breaks; pastes into Farhelm's own text fields; hiding percent-decoded passwords
(accepted in R-Q0BDK); refusing `--settings` in command launches, wrappers or custom agents; changing how existing
sessions with that flag behave.

## Pull requests

1. **`plan/paste-flags-and-proxy-secrets/01-drop-control-characters-from-pastes`** —
   `fix: drop hidden control characters from pasted text`. Finding: `paste-keeps-hidden-interrupt-character.md`. Rules:
   R-DMFXM. In `crates/farhelm-supervisor/src/grid/CONTRACT.md`, set `implements_rules = ["R-C7QWK","R-DMFXM"]` and add
   `crates/terminal-host` to `depends` (`grid_input.rs` already uses its `MAX_INPUT`). Tests in `grid_input/tests.rs`,
   beside `pasted_text_cannot_close_the_bracketed_paste`: Ctrl+C, NUL, backspace and DEL are dropped in a bracketed and
   an unbracketed paste; tab, all three line endings, U+009B and other non-ASCII text stay; an end marker split by a
   control character still cannot close the paste; a dropped character at the boundary between two parts of a paste
   changes nothing else; a typed Ctrl+C is still sent.
2. **`plan/paste-flags-and-proxy-secrets/02-refuse-claude-settings-flag`** —
   `fix: refuse --settings in Claude's custom permission flags`. Finding: `claude-custom-settings-flag-overridden.md`.
   Rules: R-QTED7. Test in `launches.rs`, modeled on `codex_custom_flags_refuse_a_profile_option_before_the_delimiter`:
   both spellings are refused; `--setting-sources`, words after `--`, a wrapper and another agent are accepted.
3. **`plan/paste-flags-and-proxy-secrets/03-mask-special-proxy-passwords`** —
   `fix: hide proxy passwords with special characters in container errors`. Finding:
   `proxy-password-special-character-unmasked.md`. Rules: R-Q0BDK. Tests in `environment/podman/tests.rs`: passwords
   with `#`, `?`, `/` and `@` are hidden with the proxy host still readable; `no_proxy` and proxies without a login or
   an `@` stay readable.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-E2PP7 (`CONTRACT/attachments.md`): Paste via file upload keeps the exact UTF-8 bytes.
- R-BDRZG (`CONTRACT/terminal-links.md`): a paste the user starts delivers its content and allows no clipboard reads.
- R-DHX8N (`crates/farhelm-helm/src/launches/CONTRACT.md`): Farhelm's own arguments stand before the user's bare `--`.
- R-KRQ5X (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): legacy sessions with their own `--settings` keep
  running without Farhelm's.
- R-QSBGB: Antigravity's own `--settings` handling does not change.
- R-Z3TQ4 and R-V7NRR: command launches are believed as written and not read.
- R-75ND8, R-P3M2C (`CONTRACT/agent-cli-launch.md`), R-89YGK (`CONTRACT/agent-cli-core.md`): stored launches restart and
  copy as they are.
- R-JW1F1, R-YXP5M, R-MHZA5, R-P2C21, R-RRFDG, R-MDN9D: what copies a stored command and what composes a new launch, and
  that templates keep their words and are checked when used.
- R-6HYAQ, R-8TVE4, R-NZB2S: which agent launches pass the YOLO rule does not change.
- R-NQHRB, R-72T7N, R-416A7, R-BK5AV, R-48XTJ: wrappers, the bare `--`, trust options and per-agent matches.
- R-PGWZB, R-FV73M, R-GMX29, R-VE2JB, R-CAP7W: a paste is otherwise collected, bounded and written as now, and typed
  keys do not change.
- R-6W088: nothing a running session holds is retired.
- R-BN9KY and R-4Z3DG: host errors are bounded and escaped, and nothing logs credentials.

### Must change

**R-DMFXM**, `CONTRACT/attachments.md`, PR 1. Confirmed by the maintainer: ledger entry
`paste-keeps-hidden-interrupt-character.md` ("Drop hidden control characters from pastes").

- Current summary: "Pasted plain text passes through as ordinary terminal input, or into a directly integrated agent's
  prompt editor (Paste via file upload intercepts it: R-E2PP7)."
- New summary: "Pasted plain text passes through as ordinary terminal input without ASCII control characters (tabs and
  line breaks stay), or into a directly integrated agent's prompt editor (Paste via file upload intercepts it:
  R-E2PP7)."
- New detail (there is none today): "A paste into a terminal loses every ASCII control character (below U+0020, and
  U+007F) except tab, carriage return and line feed, whether or not the program asked for bracketed paste. Text copied
  from elsewhere can hide one, such as Ctrl+C, that makes a shell end the paste early and run what follows by itself.
  The two-byte C1 controls (U+0080 to U+009F) stay. Keys the user types are not affected."
- `enforced_by` gains the new test.

**R-QTED7**, `CONTRACT/launch-agent-options.md`, PR 2. Confirmed by the maintainer: ledger entry
`claude-custom-settings-flag-overridden.md` ("Refuse that flag with an explanation").

- Current summary: "(`--leader`/`--no-leader` on Grok, `-p`/`--profile` in any spelling on Codex)".
- New summary: "(`--leader`/`--no-leader` on Grok, `-p`/`--profile` in any spelling on Codex, `--settings` on Claude)".
- Current detail: "Grok's `--leader` and `--no-leader` in any spelling, and Codex's `-p` and `--profile` with the value
  separate or joined (`-pVALUE`, `--profile=VALUE`). Only option words before a bare `--` count; the message says
  Farhelm supplies the flag."
- New detail: "Grok's `--leader` and `--no-leader` in any spelling, Codex's `-p` and `--profile` with the value separate
  or joined (`-pVALUE`, `--profile=VALUE`), and Claude's `--settings` with the value separate or joined
  (`--settings=VALUE`). Only option words before a bare `--` count; the message says Farhelm supplies the flag. A
  session stored with such a flag before it was reserved keeps it on plain Restart, plain Replace, `farhelm agent clone`
  and `farhelm spawn --inherit-agent`, which reuse the stored command (R-JW1F1, R-89YGK). Clone, Replace with, Restart
  with, templates and recent setups compose a new launch and are refused until the flag is removed."
- `enforced_by` gains the new test.

**R-Q0BDK**, `crates/farhelm-helm/src/environment/INTERNALS.md`, PR 3. Follows from the settled decision ("Hide
everything before the @").

- Current summary ends: "See detail for short passwords and transformed credentials."
- New summary ends: "See detail for short passwords, transformed credentials and an `@` in a proxy URL's path."
- Added to the detail, before "Accepted gap: exact-string masking": "The login is found by the last `@` of the whole
  value as well as by the last `@` of its host part, so a password containing `/`, `?` or `#` is masked too. Accepted
  gap: a proxy URL with an `@` later in its path can have its host hidden along with it, even without a login."
- `enforced_by` gains the new test.

### Concern answers

- R-3BX7G (supervisor wire): no. A paste is the same message; the supervisor writes fewer of its bytes to the terminal.
- R-6D400 (terminal and agent host wire): no. The host receives ordinary input bytes.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Templates and sessions with the flag stay stored; a template with it is refused when
  used.
- R-QMPWJ (running sessions): yes, checked and safe. A session an older version started with `--settings` restarts from
  its stored launch, which is not composed again. Contract: `SHARED/running-sessions.md`.
- R-C5698 (installer and updater layout): no.
- What another component or version sees: no.
- What survives a restart: no.
- Installer, updater, Mac bundle or release site: no.
- CLI surface or what an agent sees: yes. A program sees pastes without control characters, and an agent that starts a
  Claude session with this flag gets the refusal. Contracts: `CONTRACT/attachments.md`,
  `CONTRACT/launch-agent-options.md`.
- Outbound connection, credential flow, trust decision or destructive action: no new one. PR 3 hides more of a
  credential in errors.
- Per-harness or per-provider branch: yes, in the existing place: an arm in the exhaustive match of
  `validate_custom_options`, beside Codex and Grok.

### Routing

- `scripts/spec-for crates/farhelm-supervisor/src/grid_input.rs crates/farhelm-helm/src/launches.rs crates/farhelm-helm/src/environment/podman.rs`
  (one command; two shards)
- `scripts/spec-for --part attachments`
- `scripts/spec-for --part launch-agent-options`

## Release note

No release note needed.
