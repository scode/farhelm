# Recall each message with its own attachments

## Settled request

- **Recall each message with its own attachments.** Keep uploads and voice recordings for returned and sent prompts,
  including file-only entries. Up must restore the right files, preserve draft attachments separately and name any
  unavailable file. Resolve returned-prompt-loses-its-files.md and up-swaps-prompt-attachments.md together. From plan
  `returned-prompt-missing-file-row`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/` extend the existing `drafts.rs` prompt history and `direct_agent/view.rs` walk with
complete `PromptDraft` choices. Keep text, slash meaning, ordered chip names and raw paths, recording indices, lengths
and valid ranges together. Reuse `Message::handed`, path basename fallback, slash escaping and instruction range
adjustment. Keep control IDs local. Extend `direct_agent/transcript.rs` prompt merging by ID, preserving order, trim and
clear. Carry the payload through `direct_agent/outbox.rs`, handback, multiple returns and the next send retiring notes.
Include held, pending, sent and uncertain entries without duplicate replay or automatic resend.

Up swaps the whole shown choice. Down, disappearing history and remount recover the untouched draft. Editing a choice or
sending it keeps the displaced draft whole in history. Route outstanding uploads and dictation to the correct draft,
even across closure. Carry the slot through `terminal/attachments.rs::deliver` to `drafts.rs::append_attachment` when no
view is open. Reserve slots on the receiving draft and preserve both choices on refusal. Keep text-only clearing,
built-in chip retention, permission guards and command meaning. Use the available references and existing failure
signals. Name every known unavailable file using escaped display text. A legacy count without names can only be counted.
Never fabricate paths or infer recordings from prose. No extra archive, filesystem poll, download or wire extension.

Update `crates/farhelm-supervisor/src/direct_agent/prompts.rs` warning advice for newly produced rows. Keep stored
warnings and reboot recovery intact. Remove both named queue files together. Exercise real Up, Down and explicit send
with identical text and different files, file-only messages, recordings, multiple returns beside a draft, late uploads,
edits, a permission, remount, missing files, count-only fallback, overlapping IDs, eviction and clear. Assert emitted
paths, order and recording ranges, no unintended send and draft restoration. Update contradictory tests including
`crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs` and their enforcement references. Test save before loss
without echo, final chip removal with a pending permission (end the walk and re-arm its guard), and an upload-only draft
displaced before completion with its view gone. Take back a saved queue entry whose local name differs from its host
basename. Preserve the host's existing omissions and limits, including ID-less replay. Retaining metadata cannot keep a
settlement pending or a view parked.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/recall-prompt-attachments` with
`cargo xtask records path plan/recall-prompt-attachments`. Invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs,
and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-recall-prompt-attachments-watchdog.json` in the executing checkout's parent directory, outside the record.
Reconcile old handles and prove alert, death and stale detection on disposable five-second runs each session. Arm
observer before sampler using the harness mechanism, or log the prescribed background fallback. Sample every 60 seconds
at default thresholds across checkout, home, system temporary directory, status directory, session workspace and any
additional build or worktree filesystems. Log handles, paths and delivery method and carry them through handoffs. Check
before each launch and at boundaries. Pause launches on shortages or failed monitoring until restored and checked,
reclaim only owned resources, log unresolved blockers and stop owned monitors at close.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider same-model, same-effort help when
useful, isolating concurrent writers in separate workspaces. Own integration and all PRs. Use native agents or
`scode-harness-shellout` when needed. The specified PR gate and `plans/AGENTS.md`, “Sub-agents this file requires”
(resume check, blocked-question and report cold reads, spec compliance and applicable final wording review) retain their
prescribed assignments.

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/recall-prompt-attachments/<nn>-<short-name>`. Restructure the
owning PR for corrections, including earlier runs. Verify the claim with `queue status` and push records before every
bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs and
screenshot specs alone. In the last code PR remove the covered `TODO.md` entry. Remove any open `review_feedback_queue/`
item explicitly fixed in the PR fixing it, following its instructions.

Apply `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Run the focused regressions
and applicable structural checks. Before finishing each PR commission one fresh-context **Opus high** review with no
author conversation. Supply the actual root, bookmark or range, request, acceptance criteria, named findings file and,
for tests, `.agents/test-authoring.md` verbatim. Require a read-only review for correctness, omissions, broken
invariants, design fit, simpler alternatives and idiomatic code. Write only findings, most severe first with file,
quoted code, problem and smallest fix. Touch no VCS state. Resolve findings before proceeding.

Before a substantial departure or another round of repeated repairs, get a fresh review at your own model and effort.
Supply the request, decisions, outline, diff, proposed departure, need and rejected simpler option. Use this charter,
also bounding any delegates to the agreed outline.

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

Log consequential decisions and alternatives as DECISION. Drop unnecessary machinery. Never ask questions or offer
extras in conversation. Decide routine forks within scope. For a new mechanism outside scope, weakened guarantee,
omitted requirement or missing authorization, leave dependent work undone, report the dependency and checks at handoff,
finish independent work and block per step 10 unless a settled fallback covers it. Put caveats and possible follow-ups
in the report. Done means all required PRs are open drafts, gated, jointly satisfy the goal and meet the latest
Decisions. Delivery and close follow under steps 11 and 12.

## Spec compliance

### Must honor

- R-QEZRK — settle by ID and give each explicit submission a new ID.
- R-6A50T — distinguish omissions from empty text and respect catch-up and ID-less replay.
- R-48NJ4 — retain duplicate-list and catch-up protocol faults.
- R-Q6JN1 — carry only recorded, valid metadata with the right attachments.
- R-MQ6EB — keep raw absolute host path bounds.
- R-7KWMV — enforce encoded limits without altering list accounting.
- R-PRYFD — reserve per-prompt slots and reject excess batches whole.
- R-EDBS2 — keep failures visible.
- R-DYVZK — preserve upload continuation and interruption reporting.
- R-80P3Q — no permanent file archive.
- R-27FD6 — guard voice delivery and automatic send.
- R-3J7J9 — keep undelivered recordings until actual delivery or discard.
- R-MC1DX — preserve recording upload failure and retry semantics.
- R-37E83 — retain recording holder ownership.
- R-KD04V — reset loses local edits.
- R-PFA82 — reject stale callbacks after reset.
- R-J76YW — keep draft state outside the helm store.
- R-6HJWY — leave upload handles with their owners.
- R-TS3PM — settle independent uploads independently.
- R-3K9DF — preserve raw operations and slash exceptions.
- R-67S0N — use escaped host sentences and draft copy.
- R-TVR0D — escape host and agent text.
- R-07RYQ — escape hidden characters in names too.
- R-7KPFS — keep display names as HostText.
- R-BHA03 — draw host text through the shared element.
- R-N9C6S — use HostSentence for mixed messages.
- R-R6TZG — expose warnings to assistive technology.
- R-SAMRN — key controls by identity.
- R-QHC43 — keep command identity and clear behavior.
- R-51AQN — preserve picks and literal messages.
- R-P8XKC — Enter sends chips alone and respects forms.
- R-N40W8 — keep answer priority and rearm when empty.
- R-K1HWE — preserve fresh-key and presentation guards.
- R-YC4WY — keep drafts through forms.
- R-DBDAA — keep take-back and Ctrl+C priority.
- R-0HQSX — preserve closed draft and Restart.
- R-CZFGC — protect unsettled work and returned notes.
- R-9AFFA — retain transcript bounds.
- R-W4Y0S — prompts sharing a recording path share its fold.
- R-P2FZ3 — keep editing local and the prompt area usable.
- R-SMCM7, R-F64VS, R-4DGJ9 keep the superseded decisions and reconcile all affected rules.
- R-0GZCQ, R-BN9KY, R-B37QE, R-TVR0D surface failures and confine raw paths and escaped labels to their session.
- R-N40W8, R-YC4WY, R-WSGMQ preserve input priorities and guards.
- R-A24HN, R-80P3Q retain temporary file lifetime.
- R-Q6JN1, R-77XBE, R-QEZRK, R-6A50T, R-7KWMV, R-MQ6EB preserve trusted metadata sources, IDs, replay order, omission
  and bounds.
- R-AE47K, R-PS4ZX, R-650Q4, R-BWGME, R-ZE9PQ preserve checkpoint format, settlement and conversation replacement.
- R-TK73X, R-8D35C, R-0776A, R-JS9B1 preserve reboot, Restart and mixed-version behavior.
- R-C8037 — Use the whole session reference.
- R-SXBM3 — Retain recent direct-agent surfaces under the existing policy.
- R-RBT5F — Preserve ongoing edits on refresh.
- R-7Q1B1 — Keep keyboard access to chips and permission controls.
- R-9K1CK — Held or composing Enter cannot answer a new request.
- R-7H6BW — Read held arrows through the existing binding mechanism.
- R-T2TN6 — Exercise the GUI without a human.
- R-4K6V3 — Detach no feature tasks.
- R-N05K3 — Use seeded completion ordering.
- R-T7BJX — Flush effects and render before querying.
- R-HSMRA — Keep deterministic tests on in-process channels and executor timers.
- R-VVYHG — preserve host transcript bounds.
- R-6VHWT — respect dictation-consumed keys.
- R-2P4J5 — preserve interrupted audio.
- R-V21EK — isolate each file name.
- R-119V8 — preserve fieldless clear.
- R-039HR — never act on lossy paths.

- R-6YTCT — Keep ordinary uploads with the UI session by full key and tab. Preserve reset interruption reporting.
- R-1ZM6T — Preserve cancellation of uploads on reset.
- R-STXSN — Keep the module rules consistent with the product promise.
- R-KT45S — Keep host effects on that host.
- R-K9N6P — Use supported metadata sources.
- R-48XTJ — Keep dispatch generic.
- R-569FE — Guard against accidental sends.
- R-CD77R — Keep every reference bound to its entry.
- R-VQKYV — Preserve the full public ID.
- R-RZCKS — Use full IDs for file routes.
- R-CDXWB — Keep bare supervisor IDs.
- R-TM18F — Preserve supervisor wire identity.
- R-HCKBW — Respect refusal identity and queue take-back.
- R-FTVTY — Keep the frozen record unchanged.
- R-QNCX4 — Preserve existing checkpoint timing.
- R-05KGH — Use coherent viewer state.
- R-5CS5T — Keep local and remote behavior alike.
- R-E29QB — Keep the editor off raw terminals.
- R-P62NG — Never replay the launch copy automatically.

### Must change

Make these edits with the code in the same PR. They follow directly from the settled request, which expressly replaces
the earlier text-only and file-only exclusions. Preserve older history entries and record supersession under R-SMCM7 and
R-4DGJ9.

Pin R-B37QE and R-PGWZB in `implements_rules` in `crates/gui/farhelm-gui/src/store/CONTRACT.md`. The store owns drafts
by full session key even when hosts report identical bare IDs. Append the decision and affected IDs to
`spec-lore/HISTORY.md` and the corresponding GUI direct-agent and supervisor module histories. A visible chip makes
file-only recall distinguishable from an empty editor. Keep earlier decisions on closed counts, genuine loss and reboot
recovery.

In `CONTRACT/attachments.md` make both summaries and details explicit about the receiving draft.

- R-PGWZB replaces “attached to the next prompt as a removable chip” with “attached as a removable chip to its own
  draft, kept separate from other messages during prompt recall”. Replace “the uploaded file's host path becomes a chip
  above the prompt editor” with “the uploaded file's host path becomes a chip shown when its draft is in the editor
  (R-1S9PD)”.
- R-FSQB0 replaces “becomes a chip on the next prompt, even while the chat isn't shown” with “becomes a chip on the
  receiving draft, even if set aside during recall or while the chat isn't shown”. Replace “and the chip appears when it
  completes” with “and completion adds the chip to its receiving draft (R-1S9PD), visible when that draft is shown”.

In `CONTRACT/direct-agents.md` apply the following edits.

- R-MQKCY detail “A prompt recalled from the prompt history has text alone (R-A70GF), so it shows in full.” → “A
  recalled prompt keeps the recordings and intact instruction ranges available for that message (R-A70GF). Without the
  ranges its text shows in full.”
- R-ATSYP summary “its text, if any, into the prompt history” → “the prompt with its available attachments into the
  prompt history”. Add “While a sent or returned message remains in history, Up restores its available files and
  recordings, even files alone. It sets the draft and its files aside and sends nothing. Name each known missing file
  and count the rest.”
- R-ATSYP detail “Each warning says which and how many files to add again.” → “Each warning identifies the message and
  counts its files. Only files missing on recall need adding again.” “A message with only files counts in the warnings
  but has no text to recall.” → “A message with only files counts in the warnings and is recallable while its paths
  survive. A count alone gives no entry.” “and the prompt is named beside it and its text, if it has any, kept in the
  prompt history (Up), with a note saying how many attached files to add again.” → “and the prompt is named beside it
  and kept with its files and recordings in the prompt history (Up). Name any missing file where known and count the
  rest.”

In `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`:

- R-A70GF summary “No note says a prompt with only files is in history or Up recalls it.” → “Up can recall files alone
  while their paths survive. Keep available labels and recordings with the matching prompt even after settlement. Name
  known missing files and count the rest (closed case above).” “or when an edit or paste ends a walk without chips (keep
  the count of the others). Refused setting changes and ones leaving chips keep it.” → “or when leaving a walk displaces
  that draft into history (keep the count of the others). Refused setting changes and ones leaving that draft’s chips
  keep it.”
- R-A70GF detail “prompt history as text alone (R-F8PMQ)” → “prompt history with its own available chips and recordings
  (R-F8PMQ)”. “A message with only files still counts, along with its files, but has no text for Up to recall.” → “A
  message with only files counts and Up can recall its chips.” “Whenever files are missing, give the reminder to attach
  them again its own unclamped row” → “For files that cannot be restored, name each known file and count any unnamed
  ones in a separate unclamped reminder row”. Replace “during a history walk the text that counts is the draft the walk
  set aside, so removing the last chip then retires the note only when that draft is empty, R-F8PMQ” with “during a
  history walk count the text and chips of the draft set aside, R-F8PMQ”. Replace “when an edit of the recalled entry,
  whether or not it changes the text, ends the history walk with no attachment chips” with “when leaving a history walk
  saves the put-back draft to history, including on Ctrl+C, a chip edit, an unchanged paste or a dispatched setting”.
  Replace “A take-back from a queue listing has only the host file names.” with “For a take-back from a queue listing,
  use the retained chip names for the matching prompt ID and ordered paths. Where a name is unavailable use the last
  component of that host path.” Keep closed counts, form layout and uncertain delivery. Add above the settlement table
  “Keep each prompt’s available files and recordings in history. Dropping a settled copy below ends tracking for
  delivery. Carry its chip names and recordings alongside the matching ID and ordered paths while the queue, transcript
  or undelivered list still holds that prompt, including across a move between them. Use instruction ranges only with
  the text they describe. A local fallback for an omitted list field expires with that list entry.”
- R-F20D9 summary “counts files to add again” and detail “counts any files to add again” → “counts the prompt’s files”.
  Leave the reboot Copy card alone.
- In `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-ACCKR replace summary “Warn for each and give the counts
  together (bounds and accepted gaps in detail).” with “Warn for each prompt, distinguishing possible from certain loss
  and quoting its escaped start when available. Count its files and advise adding only those missing on recall. Give
  totals for several prompts together (bounds and accepted gaps in detail).” Replace detail “saying how many files to
  add again” → “counting its files and advising the user to add only those missing on recall”. Change
  `prompts.rs::Undelivered::warning` accordingly. Existing warnings can outlive the change. No rewriting stored notices.

In GUI direct_agent/INTERNALS.md:

- R-1S9PD summary “Drafts share 32 attachment slots” → “Each draft has 32 attachment slots shared”. Add “A history walk
  keeps each upload and its slot with its receiving draft, even if that draft moves into history.” In the no-view detail
  replace “to the kept draft (R-F8PMQ)” with “to the draft that owns its slot (R-F8PMQ), even if that draft is now in
  history”. For the closed chat replace “those of uploads admitted before it closed that finish after” with “those of
  uploads for that draft admitted before it closed that finish after”. In detail retain “leaving outstanding uploads for
  the next draft” and add “Completing an ordinary upload while browsing history appends its chip once to the draft that
  reserved it. If the draft moves to history first, keep its place even for an upload alone until it finishes.
  Submitting that draft itself leaves its pending uploads for its successor. During a walk check dictation's slot on the
  set-aside draft (R-04EA0, R-27FD6).” In the same detail replace “otherwise none come back, its text goes to the prompt
  history, and a reminder beside the note says how many files to attach again” → “otherwise keep them with the prompt in
  history and give a reminder only for files that cannot be restored”.
- R-F8PMQ summary “A history walk leaves out entries without text (blank text counts as none) and keeps the draft it set
  aside, never the entry it shows,” → “A history walk skips entries with neither nonblank text nor restorable chips.
  Each choice carries its own chips and recordings. Editing the shown choice, including adding or removing a chip, ends
  the walk. The kept draft is the whole draft set aside, never the entry shown,”. Detail replace “and leaves out an
  entry with no text or only blank text, such as a prompt that had only files, since it would look like an empty editor”
  with “and skips only entries without either nonblank text or restorable chips”. “with its meaning and recordings” →
  “with its meaning, chips and recordings”. “Keep its meaning, leaving chips and recordings out.” → “Keep its meaning,
  chips and recordings, even for chips alone. An ordinary file accepted on the shown choice or a chip removed from it
  edits that choice. Completion of an upload for the set-aside draft leaves the walk alone.” “same text and meaning” →
  “same text, meaning, ordered attachments and recordings”. “Where only the list has the ID, use its text or the
  outbox's if the host left it out.” → “Where only the list has the ID, use its text and paths, supplementing omissions
  from the matching outbox entry while listed. Never treat absent text as known empty text.”
- R-04EA0 summary “of the draft it went into, never of an entry a history walk shows” → “of the draft or recalled entry
  it belongs to”. Detail replace paragraph starting “Chips stay in place” with “The shown entry and the set-aside draft
  each keep their own chips, recordings and ranges (R-F8PMQ). An instruction inserted during a walk and its recording go
  together into the set-aside draft.”

### Concern checks

R-3BX7G and R-6D400 are negative. Neither supervisor nor host wire changes. R-ZM4W8 and R-QMPWJ are negative. No stored
format, field meaning, default, snapshot, restart guarantee or live session upgrade requirement changes. R-RDJKN and
R-C5698 are negative. Release site, web, installer, updater and Mac bundle stay untouched. No CLI or agent terminal
changes. `CONTRACT/direct-agents.md`, `CONTRACT/attachments.md` and `CONTRACT/voice-dictation.md` govern existing prompt
references and local recovery. No new outbound connection, credential, trust decision, destructive action, per-provider
or harness branch.

At step 11 of `plans/.agents/executing.md`, “Executing one plan”, run one spec-compliance review of the whole stack from
the step 6 base to tip. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Block on any unlisted rule
change needing the maintainer without a covering decision. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

## Release note

No release note now; ask during the release.
