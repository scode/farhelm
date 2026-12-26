# Keep edits and Undo intact when showing invisible characters in the launcher and template editor

## Request and settled scope

From `TODO.md`, “Plan follow-ups”.

> - **Keep edits and Undo intact when showing invisible characters in the launcher and template editor.** Distinguish
>   text the user edited from a loaded value even when the two spellings happen to match (R-YQCPT, R-C4JRZ).
>   - Keep a wrapper prefix editable as the user types or pastes, showing hidden characters as codes. Keep an untouched
>     prefix with hidden characters from a template, remembered setup or previous session locked until cleared.
>   - Make the paste and its visible spelling one undoable edit in every editable field that does this. Undo must
>     restore the replaced text and leave earlier edits undoable.
>   - Clear must forget the previous hand edit to an initial prompt or wrapper prefix. Loading the same text from a
>     template afterwards must restore the usual protection for untouched values.
>
>   From plan `direct-composer-keys`.

The maintainer adopted Q1 and Q7 of `product-council/decisions/2026-12-26-direct-composer-keys-review.md`. This covers
every field with editable spelling. The decision permits the existing Undo limitation for delayed external Wayland
pastes and rare non-paste edits exposing a hidden character. Leave chat history, clipboard ownership and general Wayland
delivery alone.

## Implementation and acceptance

1. In `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs`, replace the remembered prompt text comparison and
   unconditional prefix lock with field-local knowledge of whether this value was edited. Track actual edits and
   replacements, including identical bytes. Handle Clear, templates, recent and remembered setups, agent switches, Reset
   choices, Clone, Replace with and Restart with. An omitted field keeps its edited or untouched state unless another
   applied choice replaces its value. In particular, a template switching agents loads the new agent’s remembered prefix
   as untouched even when the words match. Reselecting the same agent leaves it alone. Permission-banner Undo restores
   the prompt’s and prefix’s edited or untouched state along with the previous draft. Keep this state separate from the
   explicit-choice marks used by Save as template. Synchronizing or redrawing unchanged input must preserve it. Keep
   stored command locks distinct. In `templates/editor.rs` and `templates/editor/rows.rs`, treat a picked model
   suggestion as a replacement even when it repeats the edited bytes. A redraw alone preserves editability.
2. In components/text_input.rs and components/spelling.rs use the existing paste path and decoder. For fields opting
   into editable spelling, convert before committing the replacement as one normal undoable edit. Account for
   neighboring characters when spelling a combined value. Avoid a later whole-field reset. Cover ordinary pastes even
   when the line-ending interceptors decline. Keep Kit’s line-per-cursor distribution for equal line and cursor counts.
   Preserve raw edit effects even if the displayed spelling stays identical. Keep selection, cursor, redo, multiline
   conversion and existing validation. Ensure an unedited literal code stays text and a complete code after editing
   decodes once. Keep raw wrapper words through parse, save and launch. Don't reinterpret unrelated fields or direct
   chat.
3. Cover every eligible launcher field (including command, resume, Custom flags, folder, name, conversation, prompt and
   prefix) and template editor field under R-FFS9P. Test pasted invisible characters over selected text with a prior
   edit. Assert immediate visible spelling, raw submitted value or correct refusal, one Undo restoring replaced text,
   earlier Undo and Redo. Include literal codes, real emoji selectors and adjacent controls, multiline line endings,
   locked loaded values, typing and paste after Clear, identical reload with and without Clear, omitted template fields
   and editor reopen. Exercise permission Undo both ways in escalation_tests.rs and the equal multi-cursor case in
   shared inputs. Replace a literal code with its actual character and verify the raw value through Undo and Redo.
   Update the obsolete wrapper-lock comments in view.rs and shown_text.rs and limit text_input.rs reset comments to
   remaining cases. Include an unselected literal code on first paste, an identical picked model and a same-text prompt
   replacement versus omission. In `launcher/view_tests.rs` keep the initial loaded lock in the Restart with case and
   replace its obsolete re-lock expectation after Clear with continued typing and raw-value assertions. Run focused
   component, launcher and template tests.

## Execution

First verify that the nearest Git worktree (including a .git file) or jj workspace containing the session directory has
a remote for `scode/farhelm`. On mismatch stop, write nothing, including the log, and report that execution needs a
Farhelm checkout. Never try an enclosing checkout. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the record
`plan/invisible-chars-and-undo` with `cargo xtask records path plan/invisible-chars-and-undo` and immediately invoke
`agent-resumeable` with the resolved absolute path to its `log.md`. Start fresh only if absent. Otherwise read it all,
reconcile with GitHub, local state and current Decisions and resume per steps 5–7. Follow
`plans/.agents/outside-files.md`, “Files outside the repository”, “The maintainer's settings” and “When records are
pushed”.

### Resource watchdog

Right after the resume protocol, before delegating anything, resolve the installed `scode-build-goal` skill's
`scripts/watchdog` with `realpath`. Start your own Deno watchdog each session. Keep
`farhelm-plan-invisible-chars-and-undo-watchdog.json` in the executing checkout's parent directory, outside the record.
Reconcile a fresh earlier heartbeat first. Stop the previous owned monitors by recorded handles or their sampler by the
recorded pid before replacing it. Log handles, directories, delivery method, status and watched paths, and include
running state in handoffs. Ignore callbacks you didn't arm. Stop owned monitors at close.

Use `observe --status <file>` first, then `sample --status <file>` every 60 seconds with a separate `--path` for
checkout, home, system temporary directory, status directory and session scratch. Restart with any new worktree or build
on another filesystem included. Keep default alerts (disk below 5 GiB or a quarter on volumes smaller than 20 GiB, or
below both 10% and 20 GiB, memory including cgroup below both 10% and 4 GiB). Expect repeats after another quarter lost
and a recovery notice.

In Claude Code use paired 30-minute Monitors. Treat every line as a notification, rearm both on expiry or restart,
observer first, then check. An unexpected exit is a failure. In connected interactive Codex use separate
`skillette-codex-wake-on-exit` runs via `skillette`, observer with `--exit-on-event`. Acknowledge exit 10 at turn end,
rearm the observer and check. On STALE stop the hung sampler through its handle, inspect its stdout log for missed
alerts and replace it. Sampler exit is a failure. Stop via TaskStop or wake-on-exit stop as appropriate.

Prove delivery each session before real monitoring on separate scratch statuses with `--interval 5`. Verify ALERT from
`--synthetic-alert`, exit from killing the throwaway sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the probes. For noninteractive Codex, unavailable
callbacks or failed verification log why and sample in the background. Never poll on a timer or rely on exits for live
alerts.

Run `check --status <file>` after arming, on events, before every workload launch including the first on resume and at
returns, PR boundaries and handoffs. Pause launches on shortage, stale or unreadable monitoring, errors, death or
missing Deno. Free only owned gated worktrees and caches, wait for or stop the responsible owned worker, restore
monitoring and require a passing check even after recovery. Log an unrelieved shortage or repeated pre-sample death or
read failure as a blocker. Retry the latter only at a natural boundary.

### Scope and review

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your work to weaker models or lower effort. Consider same-model, same-effort help
for speed without sacrificing quality, isolating concurrent writers in separate worktrees or jj workspaces. Own
integration and all PRs. Use native agents or `scode-harness-shellout` when the required model isn't native. Exempt the
demanded PR reviewer and all checks in `plans/AGENTS.md`, “Sub-agents this file requires”, including resume check,
Blocked and report cold reads, spec review and user-facing text review.

Before a substantial departure or another round of repeated repairs to one component, reassess with a fresh reviewer at
your model and effort. Reuse an adequate checkpoint. Give the request, decisions, outline, constraints, diff, proposed
departure, need, rejected simpler option and a private output path. Use this charter.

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

Keep delegates within the outline. At handoff have them identify unapproved dependencies, checks and unfinished work,
leaving those mechanisms unbuilt. Under `plans/AGENTS.md`, “Unattended means no questions”, ask nothing in conversation,
even optional questions or offers. Decide routine forks, remove needless machinery and log consequential choices and
alternatives immediately as DECISION. Reviews and logs grant no authority. For uncovered scope expansion, weakened
guarantees or omissions continue independent work then block under step 10. Apply later scope reductions to code and
gates. Put observations and possible follow-ups in the report.

### Delivery

Use `jjstack` for small linear draft PRs on step 6's `main@origin` base or this plan's own resumed stack only. Use
`plan/invisible-chars-and-undo/<nn>-<short-name>`. Keep that base through delivery. Restructure corrections into their
owning PRs, including earlier runs. Check claim and push records per step 9 before every bookmark push. Never mark ready
or merge. Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Leave `plans/`
to the queue script. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. Remove the quoted TODO in the last
code PR. Remove or narrow covered feedback in the fixing PR per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** agent with no author conversation. Give the execution
root, range or bookmark, acceptance criteria, private findings file and applicable test checklist verbatim. Review
correctness, bugs, missed cases, invariants, design fit, simpler alternatives and language idioms. Write findings by
descending severity with file, quoted code, problem and smallest fix. Change nothing else or any VCS state. Resolve
findings before moving on.

Done means every draft PR exists, passes its gate and together they meet acceptance and the latest `## Decisions`, which
override this text. Report delivery and close follow separately under steps 11–12.

## Spec compliance

Run the whole-stack review under `plans/.agents/executing.md`, “Executing one plan”, step 11, then its applicable
wording review. Follow `.agents/spec-compliance-review.md`, “Repeating a review”. Block at step 10 on any unlisted
change needing maintainer approval. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected runtime checks.

### Must honor

- R-3K9DF — Keep display spelling separate from raw operations and direct-agent editing.
- R-07RYQ, R-99X1Y, R-QBDF0 — Use contextual escaping and retain the narrower refusal predicate.
- R-4YZ96 — Preserve clipboard ordering, responsiveness and line-ending behavior.
- R-D4YBF, R-3ZXYP, R-RBT5F — Preserve focused edit reveal, caret and refresh behavior.
- R-ERPMS, R-EK891, R-2EJVX, R-QTED7 — Preserve raw wrapper words and existing wrapper and custom-flag validation.
- R-VZFNF, R-6928T, R-9C8NF — Keep malformed input repairable and block submission of invalid values.
- R-7EHPA, R-K8DSQ, R-ZHZ9W — Preserve folded inputs and escaped summaries.
- R-56NCB, R-KQFHG, R-QGM1Z, R-Q6GC6 — Distinguish actual agent switches, same-agent selection, recent setups and Reset
  choices.
- R-XTM9M, R-1V5XT, R-5KF5P — Leave per-agent prefix memory and its writes unchanged.
- R-2KSKJ, R-WZ9QD, R-04NHW, R-VKBN0 — Preserve prompt eligibility, omission, clearing and raw submission.
- R-2456G, R-4XYRN — Restore the previous draft and its edited state with permission Undo.
- R-RXD4A, R-YXP5M, R-VXX1F, R-KAVJ2, R-JCMPE — Preserve launcher-mode prefills, held fields and submission semantics.
- R-GJ2XP — Keep the shared conversation-selector check.
- R-GGHZ4, R-ATHWC, R-SAH4H — Preserve application order, stacking, ordinary launch effects and prefix absence versus
  explicit clearing.
- R-94924, R-4VP47, R-P14BV, R-TZDNA, R-XWHTV — Apply accepted batches atomically and preserve waiting-template and
  held-field rules.
- R-01R5P — Do not make remembered defaults, recents or checkout previews depend on template provenance.
- R-VB8K5, R-GESSP, R-PQZPJ, R-0ZDVS — Keep explicit choices and raw snapshot values independent of field editability.
- R-1V9GY, R-QXHSW, R-1RSBF, R-TQZ9Q — Preserve editor presence, save baseline and absent/null distinctions.
- R-MHSFN, R-GAE06, R-V8RAK, R-G1759, R-HBESS, R-1EEKC, R-V4HG8, R-6BFEX, R-MDN9D — Keep existing template validation
  and legacy behavior.
- R-ESBSE, R-VYHXV — Preserve focus when template application leaves the control in place.
- R-DAS1X, R-3MP7K, R-KBF6F, R-JH3ZF — Preserve name numbering, held checkout paths and directory validation.
- R-1ZYR9 — Preserve the same draft on launch failure or follow-up questions.
- R-1CA9Z, R-F8C4B, R-SEXFD — Keep shared input behavior and Kit integration in their existing owners.
- R-T2TN6, R-T7BJX, R-RQX27, R-VE9DD — Verify production behavior through the GUI harness and use real text layout where
  required.
- R-GG4C8 preserves stored checkout settings.
- R-C4JRZ — Judge each loaded prompt afresh. Keep plain tabs and line breaks editable.
- R-VR614 — Retain the prompt across recent picks and tab changes. Clear it on Clone and Replace with prefill.
- R-VBMRS — Restore raw editor ownership with that draft.
- R-NQHRB — Keep new-prefix limits separate from stored-launch compatibility.
- R-Q5V18 — Validate the decoded selector.
- R-EGXWB — Refuse control characters in supplied titles.
- R-9811D — Preserve accepted Bash text apart from placeholders.
- R-RCSSY — Keep each tab's draft.
- R-EY9J7 — Keep initial prompts out of stored launches and recent history.
- R-2YBBH, R-THAT6 — Preserve Restart with's held controls and refusal of incompatible recent picks.
- R-QR5S8, R-XENXN, R-Y0FQK — A genuine edit still retires applicable warnings and answers even when the displayed
  spelling matches.
- R-CM2KA, R-P2NN2, R-RH01T, R-AZKKN — Preserve quick launch's shared application and submission paths and when
  remembered prefixes are read.
- R-ZN25R — Preserve checkout-preview invalidation on actual title changes.
- R-63DTB, R-BN6N3 — Preserve the shared flags splitter and Kit confinement.
- R-KJ5VF, R-0GZCQ, R-569FE, R-BN9KY — Preserve consistent controls, actionable refusals and untrusted-text protections.
- R-1R3C6, R-68T8R, R-34SJ0, R-4Z1DT, R-14MQV, R-2XND9, R-C1SZ9, R-C35HY — Preserve launch kinds, bounds and command
  validation.
- R-P62NG, R-ZHT0B, R-EY9J7 — Preserve transient prompt and selector semantics.
- R-Q8HQG, R-EZ7S8, R-6F1W6, R-XENXN, R-QR5S8 — Preserve refusal presentation and edit-sensitive lifetimes.
- R-Y0FQK, R-2ZPSB, R-CYFE7, R-QHP63, R-P8CTX — A changed raw draft invalidates prior launch authority and applicable
  waits.
- R-53JY9, R-AZKKN, R-8RFZD, R-P2C21 — Preserve agent and template reconciliation.
- R-63DTB, R-2NW45, R-XTVNJ, R-A2R2Q, R-E3M68 — Preserve shared Custom parsing, pairing and save checks.
- R-W310D, R-XHRZ4, R-TZWDV, R-Z9S77 — Compare raw drafts for unsaved changes and retain name and save boundaries.
- R-7Y3X4, R-ZN25R — Preserve source markers and invalidate affected previews.
- R-WNTDZ, R-JEQ5E, R-8E0C9, R-KR9GC, R-RW94D — Preserve focus and refresh behavior.
- R-3FK26, R-SPM3V, R-KB6F9, R-BN6N3, R-67S0N — Preserve clipboard failure handling, Kit integration and direct-agent
  editing.
- R-3BX7G — No wire, negotiation, stored-launch or snapshot change.
- R-6D400 — No terminal or agent-host protocol, adoption or replay change.
- R-RDJKN — No release-site or feedback change.
- R-ZM4W8 — No persisted format, meaning, default or restart-survival change. Edit status belongs to the open draft.
- R-QMPWJ — No old-session dependency or compatibility change. Existing stored prefixes remain accepted.
- R-C5698 — No installation, update, uninstall or Mac bundle change.
- R-STXSN, R-SMCM7, R-F64VS and R-4DGJ9 keep product rules authoritative and confirmed decisions consistent.
- R-TGTSF, R-A2100, R-5RZZ4 and R-TN5FC preserve prompt, memory and permission rules.
- R-TPMHP, R-BKGDB, R-2AMC4 and R-72V1B keep field presence, catalog eligibility and compatibility checks.
- R-2S4A6, R-G5A4N and R-A6DQV preserve held fields and template prefix authority.
- R-D11RG, R-4WMR6 and R-Q9RWS retain shared parsing, reconciliation and atomic application.
- R-0BF8P, R-DHX8N and R-REJAN preserve storage, composition and approval boundaries.
- R-6G6MQ, R-AR07K, R-FKKYZ and R-VE4WN keep raw Bash text and admission checks.

### Must change

In the PR changing each behavior, edit the following clauses in summary and detail together, retaining unrelated
qualifications. Check history, record lasting decisions in the owning HISTORY, update enforcement references and run
`python3 -B scripts/spec-for check`. These edits follow directly from the adopted behavior. The wording is proposed.

- R-YQCPT currently says “On a user edit, in the launcher's editable command fields, its Custom permission flags, its
  folder, its session name, its conversation selector and an initial prompt the user has edited, and in a template
  editor text field the user has edited (R-FFS9P; not a custom agent's effort), a spelled-out invisible character such
  as `<U+200B>` stands for that character. An untouched value keeps literal codes as text.” Replace that clause with “An
  edit reads each complete spelling of an invisible character such as `<U+200B>` as that character in the launcher's
  editable command fields, Custom permission flags, folder, session name, conversation selector, initial prompt and
  wrapper prefix, and in the template editor's text fields except a custom agent's effort (R-FFS9P). Untouched values
  keep literal codes as text. A loaded wrapper prefix with characters R-07RYQ spells out is escaped and read-only until
  cleared. Typing or pasting into an editable prefix keeps it editable. Clear forgets a prompt or prefix edit. A newly
  loaded value counts as untouched even when identical. In each editable field listed here, a paste and its visible
  spelling are one edit. Undo restores the field’s entire pre-paste raw value and its edited or untouched state, even
  when the displayed spelling never changed, and keeps earlier edits undoable. Undoing the first edit restores the
  loaded value as untouched. Redo reapplies the edit. Delayed external Wayland pastes and rare non-paste edits that
  expose hidden characters can still reset Undo.” Retain the detail and append “A prefix from a template, a remembered
  or recent setup or a previous session is a loaded value. For both prefix and initial prompt (R-C4JRZ), replacing the
  value starts fresh even without Clear. Redrawing the same value leaves its edit status alone. A paste that spells out
  hidden characters takes one Undo even when the surrounding text affects the spelling. The exceptions are a delayed
  paste from another program on Wayland and rare edits such as entering a hidden character through an input method or
  deleting part of an emoji. Undoing the first edit restores any literal codes that stood in the loaded value, including
  those outside the replaced selection.”
- R-VBXRE currently says “Applying a template is the same as making its edits by hand, except for how YOLO answers
  combine (R-GGHZ4). It sets only its own fields, the result stays editable, and templates can be applied in sequence.”
  Replace that clause with “Applying a template has the effects of the corresponding hand edits except that YOLO answers
  combine under R-GGHZ4 and supplied text counts as loaded under R-YQCPT and R-C4JRZ. It sets only its own fields, the
  result stays editable subject to the loaded-value protections, and templates can be applied in sequence.”
- R-DSP39 currently says “Applying a template sets the launch kind first, the agent type second, then every other field.
  Each edit works as it would by hand, except that YOLO answers combine per R-GGHZ4.” Replace that clause with “Applying
  a template sets the launch kind first, the agent type second, then every other field. Each edit has the effects of a
  hand edit except for YOLO answers (R-GGHZ4) and loaded text (R-YQCPT, R-C4JRZ).” Append to detail “A supplied prompt
  or wrapper prefix is a newly loaded value even when it matches the draft.”
- R-FFS9P currently says “invisible formatting in editor text fields renders escaped” Replace that clause with
  “invisible formatting in editor text fields other than a custom agent’s effort renders escaped”
- R-5W6NH currently says “A form's growing text box takes pasted Windows line endings as plain line breaks, except in a
  form that an agent asks the user to fill in (detail).” Replace that clause with “A one-line field drops a copied
  value’s trailing line ending, except that an external Wayland paste leaves a space. Fields whose validation needs the
  line break keep it (detail). A form’s growing text box takes pasted Windows line endings and lone carriage returns as
  plain line breaks, except in agent-requested forms and for external Wayland pastes into a box already containing a
  carriage return.”

### Concern checks

No new network, credentials, trust or destructive action. Opened `CONTRACT/session-creation.md`,
`CONTRACT/templates.md`, `CONTRACT/launch-agent-options.md` and the components CONTRACT for raw values reaching
commands. The existing field rules route the change. No saved schema, agent argument grammar or defaults change. Qualify
the hand-edit sentence in R-VBXRE detail with both exceptions in the new summary. Preserve the YOLO decision. Record the
adopted distinction in spec-lore/HISTORY.md with R-VBXRE, R-DSP39, R-YQCPT, R-C4JRZ and R-FFS9P. R-FFS9P and R-5W6NH are
summary corrections only. Keep the detailed exceptions, clipboard ordering and existing history.

R-3BX7G and R-6D400 no. No supervisor wire, terminal or agent host protocol, stored launch, snapshot or negotiation
changes. R-RDJKN no. Release and feedback endpoints stay unchanged. R-ZM4W8 and R-QMPWJ no. No changed persisted format,
default, restart survival or old session dependency. R-C5698 no. Installer, updater, uninstall and Mac layout stay
unchanged. No taught CLI or agent terminal change. No new per-harness or provider branch in shared code.

Check ownership and implementation edges for each changed file, including narrow rule pins, dependencies, participants
and website mappings. Trace affected consumers against the changed clauses. Keep other public contracts stable. Cite
external guarantees by ID in comments and explain local reasoning. Inspect touched warnings and open questions and add
truthful missing routing in the owning PR.

## Release note

No release note now; ask during the release.
