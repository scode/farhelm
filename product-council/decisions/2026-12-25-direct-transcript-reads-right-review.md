# Follow-ups after fixing how chat transcripts read

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-transcript-reads-right
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm's chat view now handles double-backtick code, one-line and nested backtick code fences, indented tables, link
clicks, uninterrupted replies when a temporary refusal notice appears after you try to send input the agent cannot
accept, thinking blocks keeping their open or closed state reliably, hiding `Turn complete` when a newer prompt
overtakes a turn, and file edits showing only changed lines. Six follow-up questions came out of reviewing those
changes:

1. **Long first changed lines disappearing behind a "too long" notice:** When an agent edits a file, Farhelm trims edits
   that exceed its per-edit size limit. If an edit's first changed line is longer than that limit in both the old and
   new versions of the file and both versions match up to the cut point, Farhelm either shows no changed lines at all
   (when both lines are the same length, leaving only the notice that the edit is too long to show in full) or shows two
   identical line beginnings followed by markers saying how many bytes were cut (when the two lines differ in length),
   with none of the actual change visible. For a single edit that takes a line over about 16 KB for each version, but
   because edits in one tool call divide the call's room equally up front, the cutoff drops to about 800 bytes per line
   with 20 edits and about 256 bytes with 64 edits, which ordinary code, JSON, or prose lines reach. Should Farhelm
   leave this as is, fix overlong-line cutting by itself, or fix it together with sharing unused room across edits in
   the same call (item 5) so longer edits borrow room from shorter ones and any overlong changed line shows a trimmed
   excerpt around its first difference?
2. **Header `+/−` counts on shortened edits before expanding:** Each edit tool call's header row shows the combined
   `+/−` line counts across the call's edits. When an edit is too long to show in full, Farhelm puts a single note at
   the very end of the tool call saying the edit was shortened and that any `+/−` counts above include only the lines
   shown. Long edits start folded—and open first to a 12-line preview showing `+N −M` at the top and `… N more lines` at
   the bottom—so nothing visible before fully expanding tells you that the counts omit cut lines. In a multi-file call,
   that single trailing note also appears under the last file even when an earlier file was the one shortened. Should
   Farhelm leave the note at the end of the edit, or surface truthful counts and a visible shortened cue without needing
   to expand?
3. **Code blocks fenced with tildes (`~~~`):** Backtick code fences now render and copy accurately in chat replies, but
   Markdown also allows code blocks fenced with three or more tildes (`~~~`), which agents and writers routinely use
   when quoting Markdown that contains backtick blocks. Today Farhelm reads tilde-fenced blocks as ordinary formatted
   text, stripping heading hashes, formatting punctuation, and inner fences from both the screen and copied text. Should
   Farhelm leave tilde fences unsupported, recognize tilde fences alongside backtick fences using the same opening,
   closing, and single-line rules, or also run a broader check of other standard Markdown code-block forms such as
   4-space indented code?
4. **Overtaken prompts showing a finished `Worked for ...` heading:** When you send a follow-up prompt while the agent
   is still working on an earlier prompt, Farhelm hides `Turn complete`, but if the earlier turn already ran tools, its
   work summary row still switches to a finished-looking heading such as `Worked for 12s` (often beside `1 unfinished`)
   even though no answer arrived, the elapsed time is only the time until you sent the second prompt, and tools started
   in the earlier turn may still be running. Should Farhelm leave `Worked for ...` as is, change only the heading in the
   app, or plan a follow-up that carries the overtaken state from the supervisor so both the work summary and
   still-running tools stay truthful?
5. **Reporting parts dropped past 64 and sharing unused room across edits:** A single tool call can hold many pieces
   (such as multiple file edits, text notes, or outputs). Farhelm keeps at most 64 parts per call and silently drops
   everything past 64 with no notice. It also divides the call's size limit evenly across all parts up front—and splits
   each edit's share evenly between the old and new versions—so one medium edit is cut short even when dozens of tiny
   edits barely used their share, and new files, pure insertions, or pure deletions only get half of their own share
   because the empty other version reserves the rest. Should Farhelm leave both limits as is, report parts omitted past
   64 only, or fix both—visibly reporting omitted parts and distributing room dynamically across parts and across old
   and new versions?
6. **Anything else needed beyond items 1–5:** Looking at everything in these recent chat transcript fixes, does anything
   else need a separate fix or follow-up?

## As the user

1. I watch the agent update one setting inside a long line of JSON or prose as part of a multi-file edit. I open that
   edit to check what changed and see only a file name, `+0 −0`, and a notice that the edit is too long to show in full
   (or two identical line beginnings with markers saying how many bytes were cut). The one thing I opened the edit to
   check is missing, and calling a few-hundred-byte line "too long" makes no sense when the other edits in the same step
   are tiny one-liners.
2. The agent writes a new 900-line file, and the edit row in my chat view says `+410 −0`. Even when I click to open the
   12-line preview, I see `+410 −0` and `… 398 more lines`, with nothing telling me hundreds of lines were dropped
   altogether. I rely on those numbers to judge how big a change is before deciding whether to inspect it closely—a bare
   "partial" label still wouldn't tell me whether the file is 420 lines or 4,000. And in a multi-file step where the
   second of five files was cut short, a single note at the end sits under the fifth file instead.
3. I ask the agent to draft a README section or prompt example that contains backtick code blocks, so it wraps the draft
   in `~~~` fences. In Farhelm, the `~~~` lines appear as plain text, `#` comments turn into headings without their `#`,
   asterisks and underscores vanish, and the inner backtick fences disappear. When I paste the copied example into my
   project, it is quietly broken.
4. I ask the agent to run the test suite, and twelve seconds later—while the tests are still running—I send "include the
   integration tests too". The work above my second message immediately switches to `Worked for 12s · 1 unfinished`. I
   cannot tell whether my second prompt stopped the tests, finished them, or left them running, and I do not know
   whether to wait or re-send the request.
5. The agent renames something across 75 files in one step. I read all 64 edits shown in the chat view and assume I
   checked every file it touched, never realizing 11 more were silently dropped. Or the agent makes one real edit
   alongside 19 tiny one-line edits in the same step, and the one edit I actually care about gets chopped off after a
   few hundred bytes even though the step had plenty of room to spare.
6. With those transcript fixes working—and items 1–5 queued to finish the remaining rough edges on shortened edits,
   tilde fences, and overtaken prompts—nothing else introduced by this work gets in my way in ordinary use. Two
   pre-existing annoyances remain outside this work: if I change an agent setting mid-reply and the agent refuses, that
   refusal is recorded in the conversation history and splits the in-progress reply (breaking a code block across the
   warning, and staying split when I reopen the session—unlike the temporary input-refusal notices that were just
   fixed); and two small edits far apart in one file still appear as a rewrite of everything between them. Two minor
   edge cases also remain: after `/clear` and a reconnect, an early thinking block arriving before the cleared
   conversation's first prompt turn can inherit an earlier open or closed state, and one or two backticks can flash
   briefly as a code fence arrives.

## Decision

1. **Showing a changed excerpt for overlong modified lines — confident:** Fix this together with multi-edit room sharing
   (item 5) so longer edits borrow unused room from shorter edits in the same call, and whenever an overlong changed
   line still exceeds its room, Farhelm shows aligned before-and-after excerpts around the first difference (clearly
   marking omitted beginnings and endings) rather than only matching prefixes. Fixing only room sharing or only showing
   excerpts of overlong lines was turned down because room sharing alone still hides edits inside genuinely huge lines,
   while excerpt cutting alone still starves ordinary lines sitting beside tiny edits.
   - _Limits:_ If one very long line is edited in several distant places, only the region around the first difference is
     shown, with markers showing omitted text (avoidable by computing multiple separate excerpts per line or raising the
     per-edit size limit; small, because such lines are uncommon and the cut marker makes the omission clear). Edits
     already saved before this change keep their cut text (necessary, because the discarded text was not stored).
2. **Real pre-cut `+/−` totals and visible shortened cues on shortened edits — confident:** Show the real pre-cut `+/−`
   totals on the tool call's header row (counting all changed lines across the call before cutting, including edits
   omitted past 64) alongside a visible shortened cue everywhere the counts appear—the folded row, the 12-line preview,
   copied summaries, and screen readers. In a narrow pane where the shortened cue will not fit beside the counts, hide
   the counts rather than showing them without the cue that lines were cut. When expanded, place the truncation note
   directly under each file that was shortened instead of once at the end of the whole call. For edits already saved
   without full totals (which still carry the existing truncation note), or calls where full totals are unavailable,
   mark the shown counts as partial so no shortened count appears unqualified. Bundle this with items 1 and 5. Showing
   only partial counts everywhere without real totals was turned down because the supervisor already has the full edit
   before cutting, and judging the real size of a change is why users look at those numbers.
   - _Limits:_ Edits already saved by current releases keep their shown counts marked as partial rather than full
     totals, and edits saved by releases before the truncation note existed carry no cue (both necessary, because the
     cut lines and truncation fact were never stored). In a very narrow pane where the shortened or partial cue does not
     fit beside the counts, the counts are hidden rather than shown unqualified (necessary to avoid showing numbers that
     look complete when the displayed edit is cut or partial).
3. **Recognizing tilde code fences (`~~~`) in chat replies — confident:** Fix this in a small follow-up so code blocks
   fenced with three or more tildes render and copy verbatim like backtick fences, requiring the matching fence
   character (and at least as many characters) to close and keeping the single-line rule so a line like
   `~~~cargo test~~~` stays visible as literal text instead of vanishing or opening an unclosed block. Do not add
   4-space indented code blocks or run a wider Markdown code-block audit: the only other standard Markdown code-block
   form is 4-space indentation, which conflicts with nested list items, continuation paragraphs, and the indented tables
   Farhelm intentionally formats, and supporting it would require teaching Farhelm to understand nested Markdown lists.
   - _Limits:_ Code blocks marked only by four spaces of indentation without fences are still read as ordinary text, so
     punctuation inside them can be formatted away (avoidable only by teaching Farhelm to understand nested lists while
     preserving indented tables; small, because agents nearly always use explicit fences). While a tilde fence arrives,
     its first one or two `~` characters can flash briefly before the third arrives, matching backtick fences today
     (avoidable by holding back partial fences; small, because holding them back would delay literal text and the flash
     lasts only a moment).
4. **Showing overtaken turns and their still-running tools truthfully — confident:** Plan a focused follow-up so the
   supervisor preserves and reports when a newer prompt overtook an open turn instead of reporting an ordinary finish.
   An overtaken turn keeps a neutral work summary (such as `3 reads · 1 command`) with no `Worked for ...` completion
   time, keeps tools still running from that earlier turn shown as active rather than labeling them `unfinished`, and
   updates those tool rows in place as results arrive, including across reconnects. Changing only the heading in the app
   by guessing from a following prompt was turned down because it wrongly removes `Worked for ...` from a genuinely
   finished tool-only turn once you send your next prompt, misses overtaken turns that had already written brief
   progress text, and leaves actively running tools from the earlier turn labeled `unfinished`.
   - _Limits:_ Overtaken turns saved in conversations before this change were recorded as normal finishes and cannot be
     distinguished retroactively (necessary, because that distinction was never stored). Farhelm cannot know whether the
     agent abandoned the earlier prompt or folded it into the newer one—only that a newer prompt overtook the turn and
     which tools are still running—and any reply to the first request may appear under the second or never arrive
     separately (necessary, because the agent does not say which prompt a reply answers). Lost output (or a tool the
     agent never reports back on) can still leave a tool's outcome unknown (necessary).
5. **Reporting parts omitted past 64 and sharing unused room across edits — confident:** Plan a follow-up—bundled with
   items 1 and 2 into one follow-up covering shortened edits—that visibly reports how many parts of a tool call were
   omitted past 64 (visible even before expanding, saying "parts" unless Farhelm knows how many distinct files were
   omitted) and distributes the call's size limit dynamically so longer parts borrow unused room from shorter parts in
   the same call regardless of order, and pure insertions, pure deletions, or new files use the room left unused by the
   empty other version of the edit. Tool approval prompts shown before the agent makes changes stay separate and
   continue to show every edit in full. Fixing only the silent 64-part drop was turned down because even-share room
   division is what cuts ordinary multi-edit lines down to ~256–800 bytes and halves the room shown for long new files.
   - _Limits:_ Inline display in chat remains capped at 64 parts and the call's overall size limit, so very large
     multi-file calls still require checking the files or version control outside chat once the notice reports what was
     omitted (avoidable by raising or removing per-call display limits, which risks bloated saved history; small,
     because 64+ parts in one tool call is uncommon, every omission is now stated clearly, and tool approval prompts
     remain complete). Saved conversations that silently dropped parts past 64 before this update cannot recover how
     many were dropped (necessary, because that count was never stored).
6. **No separate follow-up beyond items 1–5 — confident:** Nothing else needs a separate follow-up from this review;
   bundle items 1, 2, and 5 into one shortened-edits follow-up, fix tilde fences (item 3), and plan the overtaken-turn
   fix (item 4). The two pre-existing issues—a warning recorded in conversation history (such as a refused setting
   change) splitting a reply, and distant edits in one file shown as a rewrite of everything in between—are already
   tracked separately and should stay there rather than being duplicated here (though deciding the distant-edits change
   before planning items 1, 2, and 5 avoids revisiting the same line-counting and trimming behavior twice).
   - _Limits:_ Those two pre-existing issues remain until handled on their own track (avoidable by folding them into
     this follow-up, though keeping them separate keeps this review focused on the recent fixes; both are worth fixing
     when handled). After `/clear`, a thinking block arriving before the cleared conversation's first prompt turn can
     inherit an earlier open or closed state on reconnect (avoidable by remembering each thinking block's open or closed
     state per conversation; small, because the sequence is rare and one click fixes it). One or two backticks at the
     start of an arriving code fence can still flash briefly before the third arrives, as noted for tildes in item 3
     (small). Older saved edits keep whatever text was previously cut (necessary).

## Why

1. Showing what the agent changed is the purpose of an edit view. In
   `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, `cut_body_text` divides the per-event budget evenly
   across parts before checking sizes, and `cut_diff` cuts overlong lines from their start. Even when old and new lines
   have different lengths (so the empty-diff case does not trigger because their `[N bytes cut]` suffixes differ), the
   user still sees two identical prefixes with different byte-cut notes and never sees the actual change. Finding the
   first differing position before trimming and keeping aligned windows around it, together with Q5's room sharing,
   solves both in the same ~100 lines of `transcript.rs` with no protocol change.
2. One side of a diff hits its ~16 KB budget at roughly 400 lines of ordinary code, so shortened edits are common.
   Showing `+410 −0` on a 900-line file gives a false impression of scope to anyone skimming counts, against the
   maintainer's 2026-12-24 ruling that messages tell the truth (`2026-12-24-messages-tell-the-truth.md`). Marking counts
   as partial prevents disbelief but still leaves the user guessing whether 420 or 4,000 lines changed. Because the
   supervisor already has the full changed-line slices in `cut_diff` before cutting (and sees every part before
   `fit_body` drops past 64), recording optional pre-cut totals and per-file shortened state on `ToolBody::Diff`
   (preserving them if cut a second time) is small, avoids fragile GUI matching against `CUT_DIFF_TEXT`, lets the GUI
   attach the truncation note to each shortened file rather than once after the last file in a multi-file call, and
   keeps `CUT_DIFF_TEXT` detection as a fallback for checkpoints saved by current builds. Protocol 117 has shipped in
   `v0.48.0-rc.13`/`rc.14`, and Q4 already warrants bumping to 118, so the protocol addition is routine and pairs
   cleanly with Q1 and Q5 in `transcript.rs`.
3. Silently dropping `#` headings, formatting punctuation, and inner fences from a tilde-fenced reply violates the
   2026-12-24 ruling that reply text must be shown and copied verbatim (`2026-12-24-no-silent-failures.md`).
   `ReplyBlocks::read` in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` is shared by reply rendering, copying,
   and `table::find`; tracking the opening fence character alongside its length, requiring the same character to close,
   and preserving the single-line guard (so `~~~cargo test~~~` does not vanish) takes roughly 20 lines. A wider audit of
   Markdown code blocks would only rediscover what is already settled: the only other CommonMark code-block form is
   4-space indentation, which conflicts with 4-space-indented nested list items, continuation paragraphs, and the
   indented tables Farhelm intentionally formats because it has no block-level list parser.
4. Sending a follow-up prompt records when the user intervened, not when the agent finished. `acp.rs::send_prompt`
   already knows a turn ended as `TurnEnd::Superseded` and deliberately keeps running tools alive, yet emits
   `StopReason::EndTurn` with a finish timestamp. Guessing in
   `crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs` from "a prompt follows work with no reply" wrongly
   strips `Worked for ...` from a genuinely finished tool-only turn once a later prompt is sent, misses overtaken turns
   that already streamed brief progress text, and still labels actively running carried-over tools as `unfinished`.
   Sending a superseded stop reason over the stream (bumping protocol 117 to 118) fixes the heading, the `unfinished`
   count, and reconnect replay at the source, with settled behavior ready to plan directly without an open-ended UI
   redesign.
5. Silently discarding edits past 64 violates `2026-12-24-no-silent-failures.md` and `R-PS4ZX`. In
   `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, `cut_tool_event` already has `cut_marker` for omitted
   parts, whereas `fit_body` calls `.take(MAX_KEPT_LIST)` without counting what it discards; carrying that count forward
   (combined with any later omissions, without counting Farhelm's own notices) is small. Dynamic water-filling in
   `cut_body_text`—reducing each diff to its changed lines first, letting small parts keep what they need,
   redistributing unused bytes to larger parts, and letting pure insertions and new files use the empty side's unused
   half—is ~15–20 lines, roughly doubles how much of a long new file fits, and keeps approval requests separate and
   complete.
6. All thirteen decided findings in `direct-transcript-reads-right` landed across PRs #6246–#6279 and passed code,
   spec-compliance, wording, unit, GUI smoke/lifecycle, end-to-end, golden, and spec checks; `NoticeKind::InputRefused`
   landed before protocol 117 shipped (`v0.48.0-rc.12` was 115; `rc.13`/`rc.14` shipped 117), and the systemd probe race
   seen during landing is pre-existing and already tracked in `FLAKES.md` and `TODO.md`. The substantive pre-existing
   issues raised in debate (`review_feedback_queue/recorded-notice-splits-streaming-reply.md` and
   `review_feedback_queue/distant-edits-drawn-as-rewrite.md`, plus `terminal-second-click-refused-file-silent.md`)
   predate this plan and are already accurately tracked for ordinary triage; noting that
   `distant-edits-drawn-as-rewrite.md` changes which lines count as changed—and therefore Q1/Q2/Q5 totals and
   cutting—gives triage useful ordering context without creating duplicate follow-ups here. The two remaining
   landing-report leftovers (the rare post-`/clear` turnless-thought fold edge case on reconnect, and the momentary 1–2
   backtick streaming flash) do not justify extra complexity.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option C from round 1 (all three also noted
  independently that even when old and new line lengths differ, cutting from the start still shows identical prefixes
  with different byte-cut notes rather than the actual change).
- **Q2:** All three members picked Option B in round 1—so the script's letter comparison showed agreement—but there was
  a design split inside B: A recommended having the supervisor send real pre-cut `+/−` totals alongside a shortened cue
  and placing the truncation note under each affected file, while B and C initially preferred marking the shown counts
  as partial without changing the wire or checkpoint format (with B adding that the cue must stay attached in copies,
  screen readers, and narrow panes—hiding counts before stripping the cue—and C noting fallback detection on checkpoints
  saved by current builds). In round 2, B and C both adopted A's real pre-cut totals and per-file truncation note while
  A adopted B's narrow-pane/copy/screen-reader rules and C's fallback marking for already-saved checkpoints, converging
  unanimously and confidently. The strongest argument against real totals is adding a wire and checkpoint field, which
  all three concluded is small and routine alongside Q4's protocol bump.
- **Q3:** In round 1, A and C chose Option B (confident), while B chose Option C (confident) to run a focused check on
  other Markdown code-block forms such as 4-space indentation alongside indented tables. In round 2, B moved from C to B
  (confident), agreeing that the conflict between 4-space indentation, nested lists, and indented tables is already
  established by Farhelm's lack of a list parser and needs no separate audit before fixing tilde fences. The strongest
  argument against stopping at fences is that 4-space-indented code examples can still lose Markdown punctuation.
- **Q4:** In round 1, A picked Option B (confident) while B and C picked Option C (confident), though all three
  independently described the same supervisor-and-app fix (reporting the overtaken stop reason from the supervisor so
  the app drops `Worked for ...` and stops marking carried-over running tools as `unfinished`), so the script's letter
  comparison overstated the split. In round 2, A moved from B to C (confident) to match the full supervisor-and-app
  scope and withdrew its fallback of guessing in the app after C showed that guessing would wrongly strip
  `Worked for ...` from genuinely finished tool-only turns. The strongest argument against changing the stream is
  avoiding a protocol bump, which all three rejected because app-side guessing is unreliable.
- **Q5:** All three members agreed unanimously and confidently on Option C from round 1 (with A and C also noting that
  pure insertions and new files currently waste the unused half of their budget, and B adding that the omitted-parts
  notice should be visible before expanding and say "parts" unless distinct file counts are known).
- **Q6:** In round 1, A and C chose Option A (confident), while B chose Option B (confident) to follow up on two
  pre-existing queued findings (`recorded-notice-splits-streaming-reply.md` and `distant-edits-drawn-as-rewrite.md`). In
  round 2, B moved from B to A (confident), agreeing that both findings predate this plan and belong in ordinary triage
  rather than being duplicated here, while A noted that triaging `distant-edits-drawn-as-rewrite.md` before planning the
  Q1/Q2/Q5 follow-up would avoid reworking the same diff code twice. The strongest argument for Option B was that both
  queued issues affect users in closely related areas and the review queue is long.

## Members' answers

### Q1: A, first answer

#### As the user

The agent changes one value in a long line, such as one-line JSON, a paragraph of prose or a data table. I open the edit
and see a file name, `+0 −0` and a note that it's too long to show. That looks as if nothing changed. If it was one
small edit among twenty, "too long" also seems wrong. I'd want to see the part that changed.

#### Decision

An edit that changed something always shows a change. When a line is too long to show whole, Farhelm shows the stretch
around the first difference, before and after. Do this together with Q5.

#### Why

Showing what the agent did is the purpose of this view. I confirmed the cause: long lines are cut from their start, so a
later difference is lost.

The brief leaves out one condition. The two lines must also be equally long, because otherwise their "bytes cut" markers
differ and both are drawn. That makes the empty case rarer. But the drawn lines then look identical except for that
number, which helps me no more. So the real fix is where the line is cut, not just avoiding the empty case.

Q5's sharing removes most cases at 256–800 bytes. Cutting around the difference handles the rest, in the same small
piece of code.

#### What the user would still run into

- In an enormous line with several changes, only the area around the first is shown, and the note says something is
  missing. This is avoidable with more room per edit. It's small, because such lines are mostly generated files.
- Edits already saved stay as they were cut. This is necessary, because the missing text wasn't kept.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I ask the agent to update a setting across a project. Most changes are short, but one is buried in a long line of JSON.
I open that edit to check which value changed and find a file name and a warning. The one thing I came to see is
missing.

#### Decision

Fix this together with sharing unused room between edits. When a changed line still won't fit, show a marked excerpt of
the old and new line around their first difference.

#### Why

The warning tells me to look elsewhere, but Farhelm had the information I needed. Even a small excerpt could tell me
whether the agent changed the right setting.

Sharing room will handle many cases, but it won't help when all the changes are long. The current shortening also has a
subtler problem. Lines of different lengths can show identical beginnings followed by different amounts of omitted text.
That produces a visible diff without showing what actually changed.

Find the difference before shortening either line. Keep the excerpts aligned and clearly mark omitted beginnings and
endings. This belongs alongside Q5 because both decisions affect how much of each edit survives.

#### What the user would still run into

A line with several distant changes might show only the first. Showing every difference would require more detailed
comparisons and potentially much more retained text. That's a small limitation for an explicitly shortened preview.
Previously discarded text cannot be recovered from saved conversations.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I watch an agent run a multi-file refactor in a single edit call and open one of the edits to check what changed. One
modified line is a few hundred characters long—an ordinary JSON entry, SQL string, or paragraph—and the change sits
toward the end. Instead of seeing what changed, I get no diff lines at all, only a message saying the edit is too long
to show in full. I would notice immediately and wonder why a normal-sized line vanished. I want to see the changed part
of the line, and I don't expect dozens of tiny edits in the same call to starve one ordinary edit.

#### Decision

Fix this together with multi-edit room sharing (Q5): let longer edits borrow unused room from shorter edits in the same
call, and when a first changed line still exceeds its room, show a trimmed window around where the old and new lines
actually differ rather than only their matching prefixes.

#### Why

Even-share splitting in `cut_body_text` is why the cutoff drops from ~16 KB down to ~256–800 bytes in multi-edit calls.
Fixing only room sharing leaves genuinely long lines broken; fixing only single-line cutting still starves normal lines
whenever short edits sit beside them. Both live in the same ~100 lines of
`crates/farhelm-supervisor/src/direct_agent/transcript.rs` (`cut_body_text` and `cut_diff`). Notice that today's prefix
cut fails users even when line lengths differ: they see two identical prefixes with different `[N bytes cut]` counts and
still never see the actual edit. Trimming the common prefix of an overlong changed line to show the differing region
works with every existing desktop build and needs no protocol change.

#### What the user would still run into

- Edits saved before this fix keep their recorded cut text (necessary: the original bytes were not saved).
- If one very long line is edited in two places far apart, a single trimmed window around the first difference still
  cuts off the second change, with a cut marker showing bytes were omitted (avoidable by computing multiple intra-line
  hunks, but small given rarity and clear marking).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

The agent writes a new file of 900 lines. The row says `+410 −0`, and nothing there tells me it's partial. I use those
numbers to judge how big a change was and whether to look closer. I'd believe them, and I wouldn't expand a long edit
just to check for a footnote.

#### Decision

The row shows the real size of the whole edit, and says that the edit is shortened without my opening anything. The
longer note moves next to the file it's about.

#### Why

This isn't rare. One side of an edit gets about 16 KB, which is only some 400 lines of ordinary code, and agents write
files that long regularly.

The report says that nothing shown is false. I disagree: `+410` on a 900-line file is a wrong number until I find the
caveat. The maintainer already chose to correct messages that say something untrue.

There is a second problem. The note comes once, after the last file in the call. If the second of five files was cut,
the note appears under the fifth.

The host has the whole edit before it cuts, so it can count it then and pass the totals along with a "shortened" mark.
The app needs some such mark anyway, since recognizing the note by its wording would be fragile. That's a small addition
to what the host sends and saves. If the totals prove awkward, marking the counts as partial is the minimum.

#### What the user would still run into

- Edits already saved keep their partial counts. This is necessary, because the cut lines weren't kept.

#### Doubts

The planner chose a plain note to avoid adding a field. I think correct numbers are worth one.

Option: B Confidence: confident Limits: necessary

### Q2: A, final answer

#### As the user

The agent writes a 900-line file and the row says `+410 −0`. I use that number to decide whether to look closer.
`+410 · partial` stops me believing it, but it could still mean 420 lines or 4,000. The size is what I wanted to know.

#### Decision

The row shows the real size of the whole edit and says it is shortened, without my opening anything. For edits already
saved with the "too long" note, where the real size is gone, the counts are marked as partial. The longer note sits with
the file it's about.

#### Why

Numbers beside an edit are read as its size, so the best fix is to make them its size. Farhelm has the whole edit before
it cuts and can count it then. The totals should also include edits left out past 64.

The main objection is that this changes what the host sends and saves. The project's own rule says a needed protocol
change is routine and never a reason to design around it. Q4 needs such a change anyway.

This matters in ordinary use, since about 16 KB per side is only some 400 lines of code.

#### What the user would still run into

- Edits already saved with the note say "partial" without a total. This is necessary, because the cut lines weren't
  kept.
- Edits saved before the note existed carry no mark. This is necessary, because nothing recorded the cut.

#### Doubts

If the totals turn out to be awkward, partial counts everywhere are an honest minimum.

#### What changed

I took C's point that edits saved by current builds can be marked, by recognizing the note they already carry. I also
took B's point that the mark must survive narrow panes, copying and screen readers. I kept real totals, because the
others' argument against them is cost, and that cost is small.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I skim the agent's work before deciding which edits deserve a closer look. An edit showing `+18 −12` looks manageable.
If I open it and see `… 19 more lines`, I assume expanding it will show the rest. I have no reason to suspect that
hundreds of changed lines might be missing altogether.

#### Decision

Mark the counts as partial wherever they appear, including on the closed tool row. Keep the explanation in the expanded
edit.

#### Why

The counts are useful precisely because I can read them without expanding everything. A qualification that requires
expanding the edit defeats that purpose.

There are two different reasons I might see only some lines. Farhelm can have more lines ready to show, or it can have
discarded part of the edit. The existing expansion control describes only the first.

The counts cover the whole call, including all its retained edits. One clear qualification beside them is enough. Keep
it attached to the counts when space is tight, in copied summaries and for screen readers. If the qualification won't
fit, hide the counts before showing them unqualified.

#### What the user would still run into

I still wouldn't know the full size of a shortened edit. Farhelm could calculate and retain original counts before
shortening, but that would require carrying additional information through updates and saved history. I'd accept that
small limitation once the numbers clearly describe the available excerpt.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I skim the agent's edits to decide which ones deserve a closer look. A new file with 900 lines deserves more attention
than one with 40. If both say `+40 −0 · partial`, I know I'm missing something, but I still don't know how much.

#### Decision

Show the full counts before shortening, alongside a visible indication that the displayed edit is shortened. Identify
the affected files when I expand the call. For saved edits where only partial counts are available, label them as
partial.

#### Why

The main reason I look at the counts is to judge the size of the change. Full counts answer that question even when the
preview has to be short.

The supervisor has both sides before cutting them. Count them using the same comparison that determines what the app
draws, including edits omitted altogether. Carry those totals and the shortening information through updates and saved
history. Keep the totals and their qualification together in narrow views, copied summaries and screen-reader output.

That costs more than recognizing the existing warning sentence. It also avoids making the meaning of the counts depend
on recognizing a particular piece of English text. The Q1 and Q5 changes already require revisiting how the supervisor
shortens edits.

#### What the user would still run into

Previously discarded lines cannot be counted retrospectively. Saved edits with a shortening notice can still be marked
partial. Older ones without any evidence of shortening may remain misleading. Both limitations come from missing
information.

#### Doubts

None.

#### What changed

A persuaded me that knowing the actual size is a substantial part of the value of this summary. C's compatibility
argument is a good reason to support the existing notice as a fallback.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I scroll through an agent's work in the chat view and glance at an edit row showing `+18 −2`. Even if I click to open
it, I see `+18 −2`, 12 lines of diff, and `… 10 more lines`. That looks like a small change, so I move on without
expanding it further. Only if I click `… 10 more lines` do I discover a warning at the very bottom saying the edit was
too long to show in full and that `+18 −2` left out cut lines. That actively misleads me—I skipped expanding precisely
because the counts looked small. I want the counts themselves to show right away that they are partial.

#### Decision

Mark the `+/−` counts on a shortened edit's header as partial (visible both when folded and in the 12-line collapsed
preview), and keep a visible cue on the collapsed preview rather than hiding the caveat below the fold.

#### Why

The maintainer already ruled that every label and message must tell the truth (`2026-12-24-messages-tell-the-truth.md`).
Putting the disclaimer at the bottom of the body leaves an unqualified `+N −M` on both the folded row (the default for
completed edits) and the 12-line preview. Marking the stat on the header row itself (e.g., `+18 −2 · partial`) fixes
both views at once. The GUI can detect shortened edits by sharing the truncation text constant in `farhelm-proto` (and
checking parts-omitted markers from Q5), which requires no protocol bump and works immediately even for checkpoints
saved by the current build.

#### What the user would still run into

- Edits saved by builds before `direct-transcript-reads-right` carry no truncation marker, so Farhelm cannot mark them
  as partial (necessary: that fact was never recorded).
- A shortened edit still shows the count of shown lines marked partial rather than the exact pre-cut total (avoidable by
  sending full pre-cut counts over the wire, which needs a protocol change; small because knowing the count is partial
  prevents being misled, and huge edits are better inspected in the file or git diff).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

An agent writes a 900-line file, and the edit row in my chat view says `+410 −0`. Even when I click to open the 12-line
preview, I see `+410 −0` and `… 398 more lines`—nothing tells me hundreds of lines were discarded altogether. And in a
multi-file edit, a single truncation note at the very bottom of the whole call sits under the last file even if an
earlier file was the one cut short. I rely on those numbers to judge how big a change was without expanding every edit.

#### Decision

Show the real pre-cut `+/−` totals on the edit row along with a visible shortened cue everywhere the counts appear
(folded row, 12-line preview, copies, and screen readers), and place the truncation note directly under each file that
was shortened. For edits already saved without full totals, or calls that dropped edits past 64, mark the shown counts
as partial so no count ever appears unqualified.

#### Why

One side of a diff hits its 16 KB limit at roughly 400 lines, so shortened edits happen regularly. Telling me
`+900 −0 · shortened` is both truthful and genuinely useful for judging scope, whereas `+410 −0 · partial` still leaves
me guessing whether 420 or 4,000 lines changed. The host already computes the full changed-line slices in `cut_diff`
before cutting, so recording the pre-cut counts as an optional field on `ToolBody::Diff` (preserving them if cut a
second time) is tiny, avoids fragile GUI string matching against `CUT_DIFF_TEXT`, and lets the GUI attach the note to
the specific file that was cut. Protocol 117 has shipped, and Q4 already warrants a bump to 118; keeping the
`CUT_DIFF_TEXT` fallback handles checkpoints already saved by this build. Following Member B, if a narrow pane cannot
fit the shortened/partial cue, hide the counts rather than showing them unqualified.

#### What the user would still run into

- Edits saved before this update keep their partial counts (or no cue at all from pre-plan builds), which is necessary
  because the cut lines were not stored.
- In a very narrow pane where the shortened cue won't fit beside the counts, the counts are hidden rather than shown
  unqualified (necessary to avoid misleading numbers).

#### Doubts

None.

#### What changed

Changed my design within Option B to adopt Member A's pre-cut totals and per-file truncation note, paired with Member
B's strict display rules (copies, screen readers, and hiding counts before stripping the cue in narrow panes) and my
fallback for already-saved checkpoints. Member A rightly showed that accepting partial counts was an avoidable limit
when the host already has the full changed lines in hand, and caught that a single trailing call-level note lands under
the wrong file in multi-file edits. This also lowers `Limits` from `small` to `necessary`.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I ask the agent to draft a README section or a prompt containing code blocks. It wraps the draft in tildes so the inner
blocks survive. In Farhelm, `# install` becomes a heading without its hash, stars and backticks vanish, and the inner
fences disappear. I copy the draft into a file and it's wrong, with nothing to warn me.

#### Decision

Code blocks fenced with three or more tildes are shown and copied exactly as written, like those fenced with backticks.

#### Why

Text goes missing from the answer and from what I copy. The maintainer has already decided that a line left out of a
reply must be shown and copied, and this is the same loss through a different fence.

The fix is small. One piece of code decides what a fence is, for both replies and tables. It has to remember which
character opened the block and close only on the same one. It should also keep today's protection that a line with more
fence characters later on isn't an opening fence. Otherwise `~~~cargo test~~~` on one line would vanish, which is the
bug this plan just fixed for backticks.

I don't think a wider investigation needs to come first.

#### What the user would still run into

- Code marked only by four spaces of indentation is still read as ordinary text, so stars and backticks in it can
  disappear. This is avoidable, but Farhelm would have to understand lists, because indented text is often just a nested
  list item. It's small, because agents nearly always use fences.

#### Doubts

Nobody has measured how often Antigravity uses tildes. The fix is cheap enough that this doesn't change my answer.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I ask for a README section and the agent wraps it in tildes, because it contains backtick blocks. Headings lose their
hashes, the inner fences vanish, and what I paste into my project is broken.

#### Decision

Code blocks fenced with three or more tildes are shown and copied exactly as written, like those fenced with backticks.
Nothing wider is needed.

#### Why

Text goes missing from the answer and from copies with no warning, which the maintainer has already decided to fix for
backtick fences. The change is small and in one place, which replies and tables share. It should keep the guard against
one-line fences, so that `~~~cargo test~~~` doesn't vanish.

A further check would tell us little we don't already know. Standard Markdown has only one other kind of code block, the
one marked by four spaces of indentation. Farhelm reads that as ordinary text, and it does lose stars and backticks. But
the same indentation also marks text inside a list item and the indented tables that the maintainer just approved.
Telling them apart means teaching Farhelm about lists, which is a much larger change for something agents rarely write.

#### What the user would still run into

- Code marked only by indentation can still lose punctuation. This is avoidable by adding list support. It's small,
  because agents nearly always use fences.

#### Doubts

Nobody has measured how often Antigravity uses either form.

#### What changed

Nothing. B is right that indented code loses text too. But B's focused check would end at the conflict already described
here, so I'd rather state the limit than schedule work to rediscover it.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I ask the agent for a README section I can paste into my project. It wraps the example in tildes because the example
contains its own backtick code blocks. When I copy it, the heading markers and inner fences are gone. I have to
reconstruct the example or ask again.

#### Decision

Support tilde fences and check the other standard ways of writing code blocks for the same loss of text. Keep the check
focused on what appears on screen and what reaches the clipboard.

#### Why

A code example can look plausible after losing punctuation and still do something different. That makes this worth
fixing even without knowing how often the current agent uses tildes.

The reply renderer and table recognizer already share the decision about whether a line belongs to a code block. Both
can recognize the opening character and require the same character, at least as many times, to close it.

There's a concrete reason to look beyond fences. Four-space indentation can introduce code, and Farhelm still interprets
formatting inside such lines. But the maintainer also explicitly wants consistently indented tables rendered as tables.
The follow-up should check these cases together before changing how indentation works.

#### What the user would still run into

An indented example that looks exactly like a table can be ambiguous. The text alone cannot establish the writer's
intent. Preserve the agreed table behavior and let explicit code fences settle the ambiguity.

#### Doubts

None about the focused follow-up. I wouldn't commit to implementing every Markdown feature.

Option: C Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I ask for a Markdown example containing its own code blocks. The agent wraps it in tildes. When I paste the example into
my README, the inner fences and some punctuation are missing. I want the example intact.

#### Decision

Support tilde fences alongside backtick fences, preserving their contents on screen and when copied. Keep this follow-up
focused on fences.

#### Why

Tildes give Farhelm an explicit signal that the contents are literal. The same reader already recognizes backtick fences
for both reply rendering and table detection. Require the matching character and sufficient length to close the block,
and protect single-line examples such as `~~~cargo test~~~` from disappearing.

Indentation is a different problem. Four spaces can introduce code, but they can also belong to a list or to a table the
maintainer explicitly wants rendered. We've already established that Farhelm can consume punctuation in indented text.
Another investigation to establish that fact adds little. Deciding how to interpret indentation would need separate
consideration of those competing uses.

#### What the user would still run into

Code indicated solely by indentation can still lose punctuation. Addressing that would require understanding surrounding
paragraphs and lists while preserving the agreed table behavior. I'd classify it as small because it affects examples
relying exclusively on indentation for their code formatting, and explicit fences already provide an unambiguous
alternative.

#### Doubts

I don't know how frequently the shipped agent produces indentation-only examples.

#### What changed

A and C convinced me that my proposed focused check has largely happened during this review. The remaining question
about indentation is a separate product decision and needn't accompany the fence fix.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I ask an agent to draft a `README.md`, skill doc, or Markdown example that contains backtick code blocks. As Markdown
writers and agents routinely do, it wraps the snippet in `~~~markdown ... ~~~` so the inner backticks don't break the
fence. In Farhelm's chat view, the `~~~` lines appear as raw text and everything inside is parsed as Markdown: `#`
comments turn into headings without their `#`, `*` and `_` disappear, inner backtick fences vanish, and copying the
block gives me broken text. I would definitely notice, lose time fixing mangled text, and expect `~~~` fences to work
like backtick fences.

#### Decision

Recognize tilde code fences (`~~~` or longer) alongside backtick fences in chat replies, using the same opening and
closing fence rules so their contents render and copy verbatim.

#### Why

Silently stripping characters from an agent's reply violates the maintainer's ruling
(`2026-12-24-no-silent-failures.md`: "A line that was left out of a reply is shown and copied"). Adding tilde fences to
`ReplyBlocks::read` in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` is about 20 lines (store the opening
fence character alongside its length, require the same character to close, and keep the single-line guard so a line like
`~~~text~~~` doesn't open an unclosed block). Because `table::find` shares `ReplyBlocks`, rendering, copying, and table
scanning stay in sync automatically. Option C's broader audit of "other standard Markdown code-block forms" isn't
needed: the only other CommonMark code-block form is 4-space indented code, which Farhelm deliberately does not support
because it has no list parser and must format 4-space indented list items and tables (as PR 3 just established).

#### What the user would still run into

- Four-space indented code blocks without fences are still read as ordinary text (avoidable only by adding a full
  Markdown list parser so nested list items aren't broken; small because agents almost always use fenced blocks).
- While a tilde fence streams in, its first one or two `~` characters can briefly appear before the third arrives,
  matching backticks today (small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I ask an agent to write a `README.md` section or skill example that contains backtick code blocks, so it wraps the
snippet in `~~~markdown ... ~~~`. Farhelm treats the contents as normal prose: `#` comments turn into headings without
their `#`, `*` and `_` disappear, and inner backtick fences vanish from both the screen and my clipboard. I want
tilde-fenced code blocks to render and copy verbatim just like backtick fences.

#### Decision

Recognize tilde code fences (`~~~` or longer) alongside backtick fences in chat replies, using the same opening,
closing, and single-line rules.

#### Why

Silently dropping characters from a reply violates the maintainer's ruling (`2026-12-24-no-silent-failures.md`), and
supporting tilde fences in `ReplyBlocks::read` is a self-contained ~20-line fix that keeps replies, copies, and
`table::find` in sync.

Member B's argument for Option C—checking 4-space indented code blocks alongside indented tables—doesn't warrant
widening scope. Indented code doesn't merely conflict with indented tables; it conflicts with every 4-space-indented
nested list item and continuation paragraph (which routinely contain bold, inline code, and clickable links), because
Farhelm intentionally has no block-level Markdown list parser. A focused check would only rediscover that supporting
4-space indented code requires building a full list parser, whereas tilde fences are unambiguous and shouldn't wait for
that.

#### What the user would still run into

- Four-space indented code blocks without fences are still read as prose (avoidable only by adding a full Markdown list
  parser so nested list items don't break; small because agents overwhelmingly use fences).
- One or two `~` characters can flash briefly while a fence streams in, matching backticks today (small).

#### Doubts

None.

#### What changed

Held Option B. Member B's point about 4-space indented code is real in abstract Markdown, but the codebase already
settled that Farhelm does not parse lists, so indented code cannot be added without breaking nested list items—making a
wider audit unnecessary before fixing tilde fences.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I ask for something, and twelve seconds later I add "also update the tests". The work above my second message now says
`Worked for 12s`, exactly like a finished job, perhaps with `1 unfinished`. Did it drop my first request? Do I need to
send it again? This is an ordinary way to work with an agent.

#### Decision

Work that a newer prompt overtook never reads as finished. Its row keeps saying what was done, such as
`3 reads · 1 command`, without a finishing time and without calling a step unfinished while it may still be running.

#### Why

The heading claims something Farhelm doesn't know, and the maintainer has already chosen to correct such claims. Plain
counts are true whatever the agent does next, and they're the wording the row uses while work is under way.

The host knows for certain that a newer prompt overtook the turn, but it reports an ordinary finish. It should say what
happened. The app could guess from "a prompt follows work with no reply", but that fails when the agent wrote a line
such as "Let me look at the tests" along the way, which is common.

I don't see a need for a wider review. Each step inside the group already shows whether it's running.

#### What the user would still run into

- The answer to my first request may appear below my second. This is necessary, because the agent doesn't say which
  message it's answering.
- Conversations already saved keep the old heading where nothing recorded the difference. This is necessary.

#### Doubts

For `Turn complete`, the maintainer chose not to change what the host sends. If that still holds here, the app's guess
is an acceptable smaller fix, though it misses turns with progress text.

Option: B Confidence: confident Limits: necessary

### Q4: A, final answer

#### As the user

I ask the agent to run the tests, then add "include the integration tests too" while they're running. The first
request's work now says `Worked for 12s · 1 unfinished`. The tests are in fact still running, and 12 seconds is only
when I pressed Enter.

#### Decision

When a newer prompt overtakes a request, its work row keeps a plain summary such as `3 reads · 1 command`. It shows no
`Worked for` time, and doesn't call a step unfinished while it may still be running. Each step keeps updating where it
started, also after a reconnect.

#### Why

I agree with B and C on this behavior and its scope. The host knows that a newer prompt took over but reports an
ordinary finish. It should report what happened, and the app should use that for both the heading and the steps still
running.

This belongs under C. It covers the heading, the running steps and what the host reports, so it's more than a change of
heading. The behavior is settled enough to plan directly, without another review first.

#### What the user would still run into

- The answer to the first request may appear under the second, or never come separately. This is necessary, because the
  agent doesn't say which request it's answering.
- Conversations already saved keep the old heading. This is necessary, because the difference wasn't recorded.
- After lost output, the result of a step can stay unknown. This is necessary.

#### Doubts

None.

#### What changed

I moved from B to C because C's scope matches what I had described. I also withdraw my fallback of letting the app guess
from the next prompt. C pointed out that it would take `Worked for` away from work that really finished without a
written answer. I confirmed that the current protocol version has already shipped in release candidates, so this needs a
new one, which is routine.

Option: C Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I ask the agent to run tests, then add “include the integration tests too” while the first command is running. The
earlier request immediately gets a `Worked for 12s` heading. I wonder whether the agent stopped the first command,
finished it, or is still running both. Opening the row to find an unfinished command makes the heading more confusing.

#### Decision

Keep a neutral summary of the work so far when a newer prompt takes over. Show which commands are still outstanding and
update their original rows as results arrive, including after reconnecting.

#### Why

The most useful distinction is whether the work I started is still outstanding. Removing the past tense helps, but the
heading and the individual commands need to agree.

The supervisor knows when a new prompt overtakes an open turn. It deliberately leaves running commands alone, but
reports an ordinary turn end to the app. The app already updates those commands where they started.

I'd preserve the reason for that transition through to the conversation. Inferring it solely from a following prompt
would also affect genuinely finished work, and an agent can have written part of an answer before being steered. The
earlier decision to tolerate ambiguity for an empty turn costs less because there's no work there to account for.

#### What the user would still run into

Farhelm can say a newer instruction arrived and report command outcomes. It cannot know whether the agent still intends
to answer the earlier request separately. Lost output can also leave command outcomes unknown. Say so in either case.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I ask the agent to run tests and add another instruction while the command is running. The earlier row immediately says
`Worked for 12s · 1 unfinished`. I wonder whether sending my second message interrupted the tests or whether I should
wait for their result.

#### Decision

Keep the earlier row's neutral work counts, without a finishing time. Show carried-over commands as running while that's
known, and update them in their original rows when results arrive. Don't call them unfinished just because I sent
another prompt.

#### Why

Sending another instruction establishes when I intervened. It doesn't establish when the agent finished its work.

The supervisor already distinguishes an overtaken turn from an ordinary finish and deliberately leaves its commands
running. Preserve that distinction in the information sent to the app and saved for reconnects. Apply it to both the
heading and the unfinished count, including when the agent already wrote some progress text.

This also preserves the normal heading for genuinely finished work followed by another prompt. Guessing from adjacent
messages cannot reliably do that.

#### What the user would still run into

The agent may answer both requests together without identifying which parts belong to each. Farhelm cannot infer whether
it abandoned the earlier goal. Older conversations also lack the information needed to distinguish an overtaken turn
from an ordinary finish reliably.

#### Doubts

None.

#### What changed

We agree on the behavior and scope. I choose C because the correction includes the treatment of outstanding commands as
well as the heading. A is right that the existing individual command rows already do much of the work. No broader
redesign is needed.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I send a prompt, and the agent reads a few files and starts running a command. Twelve seconds in, while that command is
still running, I send a follow-up prompt to redirect it. Looking above my second prompt, the first turn's work row now
says `Worked for 12s · 1 unfinished`—even though the agent never finished answering, the command is still actively
running right now on the activity line below, and 12 seconds was just when I typed my second message. I can't tell at a
glance what actually finished, what was interrupted, and what is still in flight.

#### Decision

Plan a follow-up so overtaken turns are clearly distinguished from finished turns in both the work summary heading and
still-running tool display, showing what was done without claiming `Worked for ...` or labeling still-running
carried-over tools as `unfinished`.

#### Why

The root cause is that `acp.rs::send_prompt` already knows a turn ended as `TurnEnd::Superseded` (and deliberately keeps
its running tools alive), but discards that fact by emitting `StopReason::EndTurn` with a finish timestamp. A GUI-only
heading tweak (Option B) has to guess from "a prompt follows a turn with no reply," which has three flaws: it wrongly
strips `Worked for ...` from a legitimately finished tool-only turn once you send your next prompt; it misses overtaken
turns that had already streamed partial reply text (`Turn 12s`); and it doesn't fix carried-over running tools being
counted as `unfinished` while actively running. Reporting an overtaken stop reason on the stream (protocol 117 has
shipped in `v0.48.0-rc.13`/`rc.14`, so this bumps to 118) fixes all three at the source and establishes the right model
before Codex adds mid-turn steering.

#### What the user would still run into

- Overtaken turns saved in sessions before this change were recorded as normal finishes and cannot be distinguished
  retroactively (necessary: that distinction was never stored).
- The agent protocol does not say whether the agent abandoned the first prompt's goal or folded it into the second, so
  Farhelm can only show that a new prompt overtook the turn and which tools are still running (necessary).

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: C, final answer

#### As the user

I ask the agent to run tests, and twelve seconds later—while the command is still running—I send a follow-up prompt. The
work above my second prompt immediately switches to `Worked for 12s · 1 unfinished`, even though the agent never
finished answering and that command is still actively running on the status line below. I want to tell at a glance what
work ran before my follow-up and which commands are still in flight, without seeing a false completion time or a false
`unfinished` label.

#### Decision

Plan a focused follow-up so an overtaken turn keeps a neutral summary of its work (such as `3 reads · 1 command`) with
no `Worked for ...` completion time, stops marking carried-over tools as `unfinished` while they are still running, and
updates those tool rows as they finish (including across reconnects).

#### Why

All three members converged on the same exact mechanism and user-facing behavior: `acp.rs::send_prompt` already knows
`TurnEnd::Superseded` and should send that stop reason over the stream (bumping protocol 117 to 118) rather than faking
`StopReason::EndTurn`. That avoids guessing from "a prompt follows work with no reply" (which fails both when the agent
wrote brief progress text before being steered and when a genuinely finished tool-only turn is followed later by a new
prompt). In `work.rs`, superseded turns keep their counts instead of a finished span, and carried-over tools aren't
marked `unfinished` until a subsequent turn actually ends without them finishing. This fits Option C better than Option
B because it covers both the heading and carried-over running tools and requires a protocol and spec update—though it
needs no open-ended redesign beyond this settled behavior.

#### What the user would still run into

- Overtaken turns recorded before this change were saved as normal finishes and cannot be distinguished retroactively
  (necessary).
- The agent protocol does not say whether the agent abandoned the first prompt or folded it into the second, so Farhelm
  can only report that a new prompt took over and which tools are still running (necessary).

#### Doubts

None.

#### What changed

Held Option C, confirming full agreement with Members A and B on the concrete behavior and wire fix (and noting that no
open-ended UI review beyond this converged design is needed). Member A's Option B describes the same fix, but Option C
matches the actual scope—covering both the heading and carried-over in-flight tools across the supervisor and GUI.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

The agent renames something across 80 files in one step. I look through the list and conclude it touched 64. I'd review
and commit on that basis, and nothing would tell me otherwise.

More often, one step has a large edit and a dozen tiny ones. The large one is cut short although there was plenty of
room.

#### Decision

Fix both. A step with more edits than Farhelm keeps says how many are missing, and long edits use the room that short
ones leave over.

#### Why

The silent drop is the serious part. This is where I check what happened to my files, and a list that looks complete but
isn't is worse than no list. The maintainer has called not failing silently a basic principle.

Farhelm already has a line that says how many parts were left out. It just doesn't count the ones dropped at this
earlier point, so that half is simple.

Sharing the room is also contained: give small edits what they need and divide the rest among the large ones. The same
change should cover something the brief doesn't mention. A new file gets only half of its share, because the other half
is reserved for old text that doesn't exist. Fixing that would show about twice as much of a long new file.

It belongs in one piece of work with Q1 and Q2, since all three concern the same cut.

#### What the user would still run into

- Past 64 edits in one step, I see how many are missing but not their contents. This is avoidable by raising the limit.
  It's small, because so many edits in one step are unusual, the count is stated, and an approval request still shows
  everything.
- Very large edits are still shortened, with a note. This is avoidable with more room, and small, because the file
  itself is there to read.

#### Doubts

Nobody has checked how often Antigravity puts many files into one step.

Option: C Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I ask the agent to make a mechanical change across a project. Later I look through its work to see which files it
touched. If the list stops after 64 entries without saying so, I might conclude that a file near the end was left alone.
I'd also be frustrated to find one substantial edit cut short among dozens of tiny ones.

#### Decision

Report how many parts of a tool call were omitted, visibly even before expanding it. Give longer edits the room shorter
ones leave unused, regardless of their order.

#### Why

An incomplete list that looks complete can mislead me about the scope of the agent's work. This is a direct application
of the maintainer's decision about silent omissions.

The first limit discards parts before the later size check can count them. Carry that count forward and combine it with
any further omissions, without counting Farhelm's own notices. Say “parts” unless Farhelm actually knows how many
distinct files were omitted.

For sharing, first reduce the edits to what would be drawn, give short parts what they need, and divide the remainder
fairly among longer ones. The list is bounded, so there's little inherent complexity. Keep approval requests separate
and complete.

#### What the user would still run into

Some large calls would still need inspection outside chat. Retaining more would mean larger histories or a separate way
to retrieve details. That's a small limitation for an explicitly bounded summary, especially since the 64-part cutoff
requires that many parts in one call, rather than across a whole task.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

An agent edits 75 files in one tool call, or makes 19 tiny one-line edits alongside one 4 KB edit in a single call. In
the first case, I review all 64 edits shown in the transcript and believe I checked the whole call, never realizing 11
more file changes were silently dropped. In the second case, the single 4 KB edit gets chopped at ~800 bytes even though
the 19 tiny edits barely used any space. Silent omission makes me trust an incomplete record of changes to my files, and
arbitrary early truncation wastes my time opening files just to read a small edit.

#### Decision

Fix both in a follow-up (paired with Q1): always show a notice when a tool call omits edits or parts past 64, and
distribute the call's text room dynamically so longer edits use room left over by shorter edits in the same call.

#### Why

Silently dropping edits past 64 directly violates `2026-12-24-no-silent-failures.md` and `R-PS4ZX`—especially since
`cut_tool_event` in the same file already has `cut_marker` to report omitted parts, while `fit_body` just runs
`.take(MAX_KEPT_LIST)` without counting what it discarded. Dynamic room sharing (water-filling) in `cut_body_text` is
~15–20 lines: reduce each diff to its changed lines first, let parts smaller than the equal share keep what they need,
and redistribute the unused bytes to larger parts (and similarly let a pure insertion or deletion use room left unused
by the empty side of its diff). Combining this with Q1 fixes all three truncation weaknesses in one cohesive pass over
`crates/farhelm-supervisor/src/direct_agent/transcript.rs` with no protocol change.

#### What the user would still run into

- Very large multi-file calls still cap inline display at 64 parts and the per-event size budget, though every omission
  is now explicitly reported (avoidable only by raising or removing per-event bounds, which risks checkpoint and
  snapshot bloat; small once omissions are clearly named and full changes live in the repo).
- Pre-upgrade checkpoints that already dropped parts past 64 cannot recover how many were dropped (necessary).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I'd notice that replies, tables and edits now read properly. I looked for something else in this work that would trip me
up in ordinary use, and found nothing beyond the earlier questions.

#### Decision

Nothing else is needed. Q1, Q2 and Q5 should be done as one follow-up, including the two points I added there: the note
can appear under the wrong file, and new files get only half of their room.

#### Why

I read the plan, the report, and the code behind Q1–Q5. The report's other leftovers don't justify work:

- After `/clear` and a reconnect, a thought can open or close by itself. It needs an unusual sequence, and one click
  fixes it.
- One or two backticks can flash while a code block arrives. It corrects itself at once.
- The systemd check that sometimes gives up too early isn't part of this plan, and it's already recorded in the flake
  log and the to-do list.

Two edits far apart in one file still appear as a rewrite of everything between them. That matters more than any of
these, but it predates this plan and already waits in the review queue.

#### What the user would still run into

- The `/clear` case and the backtick flash. Both are avoidable: the first by giving thoughts a lasting identity, the
  second by holding back a partial fence. Both are small, because they're brief or rare and lose nothing.
- Older saved edits can still show untouched lines as changed. This is necessary, because the text that was cut away is
  gone.

#### Doubts

I read code and reports but ran nothing. Nobody has tried these changes with a real Antigravity conversation or on a
Mac.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

Two other things would bother me. If I change the agent's effort during a reply and it refuses, the rest of a code
example can turn into prose. And two small edits far apart in one file look like a rewrite of everything between them,
even when I'm asked to approve them.

#### Decision

Nothing new needs to be opened here. Both problems should be fixed, and both already wait in the review queue, where the
maintainer decides on them.

#### Why

B is right about both. But each already has a full description, a cause and a suggested fix in the queue. Both came from
a separate review and weren't caused by this work. A second item would only repeat them.

The queue should note one connection. Fixing distant edits changes which lines count as changed, and therefore the
totals in Q2 and how often anything is cut in Q1 and Q5. It should be triaged before that follow-up is planned, so the
same code isn't reworked twice.

#### What the user would still run into

- The two problems above remain until they're triaged. This decision doesn't accept them; it only leaves them where
  they're already tracked.
- After `/clear` and a reconnect, a thought can open or close by itself. This is avoidable with a lasting identity for
  thoughts, and small, because it's rare and one click fixes it.
- One or two backticks can flash while a code block arrives. This is avoidable by holding them back, and small, because
  it lasts a moment.

#### Doubts

The queue is long. If it won't be triaged soon, distant edits deserve to be moved ahead, because they affect what people
approve.

#### What changed

I hadn't mentioned the split reply in my first answer. B's description is accurate: the landed fix covers only refusals
that aren't saved in the conversation. That makes the finding worth fixing, but doesn't call for a second item. I added
the advice on order because of B's point about distant edits.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I change the agent's effort while it's writing a shell example. The agent refuses the change, and suddenly the rest of
the example is formatted as prose. Reopening the session doesn't fix it.

I'd also care if adding an import and changing one call near the bottom of a file made the approval look like a rewrite
of the entire file.

#### Decision

Follow up on both existing findings. Keep replies intact across ordinary recorded notices, and show separate changes
within a file separately in approvals and conversation history.

#### Why

Both are gaps in the claim that the conversation shows what the agent wrote and changed.

The landed refusal fix covers notices seen only by the current viewer. An agent's refusal of a setting change is a saved
warning. It still breaks the reply and resets code-block formatting. Preserve the warning and the continuity of the
reply, including on replay. A genuine output gap should still break that continuity.

The edit comparison removes identical beginnings and endings only. Everything between two distant changes consequently
counts as removed and added. This can even make an otherwise small approval exceed its size limit. A bounded line
comparison shared by approvals and history deserves separate work. Both findings are already queued.

#### What the user would still run into

A thought can inherit another's open state after `/clear` if the new conversation produces a thought before its first
turn and the viewer reconnects. Preventing that needs stronger conversation identity. The combination and the one-click
recovery make it small. I'd also leave the momentary backticks while a fence arrives. Hiding them would delay
potentially literal text.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I'd still be bothered if a warning about an agent setting broke a code example, or if two small changes far apart in a
file looked like a complete rewrite. Neither problem is resolved by the improvements to shortened edits and refused
input.

#### Decision

No additional follow-up item is needed from this review. Keep both existing findings in ordinary triage, where I'd
recommend fixing them.

#### Why

The plan deliberately distinguished temporary refusals seen by one viewer from warnings saved in the conversation.
Preserving a reply across saved warnings requires deciding how those warnings retain their place and meaning.

Likewise, finding separate changes within one file is a larger question about how Farhelm compares edits, including what
it presents for approval. The landed change addresses the damage caused by shortening the texts before comparing them.

Both problems predate this plan, have specific findings in the queue, and warrant decisions on their own merits.
Duplicating them here adds no useful coverage.

#### What the user would still run into

After `/clear`, a thought arriving before the new conversation's first turn can inherit an earlier open or closed state
on reconnect. Tracking conversation identity would prevent it. The required sequence and one-click recovery make it
small.

A partial fence can briefly appear while a reply streams. Suppressing it would delay ordinary text that starts the same
way. That's small too. Text discarded from older saved edits cannot be recovered.

#### Doubts

None.

#### What changed

I previously treated recommending fixes for the two queued findings as a reason to choose B. The chair's distinction
between ordinary triage and a separate follow-up here changes my answer. Neither needs a second route to a decision.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

After using the chat view with all eight landed fixes—double-backtick code, one-line and nested fences, indented tables,
link and repeat-click handling, uninterrupted replies on refused input, stable thought folds, hiding `Turn complete`
before a new prompt, and diffs showing only changed lines—the remaining issues I could plausibly hit are already covered
by Q1 through Q5.

#### Decision

Nothing else needs to happen beyond Q1–Q5.

#### Why

All thirteen decided findings landed cleanly across `#6246`–`#6279`, passed code, spec-compliance, and user-facing
wording reviews, and were verified by full unit, GUI smoke/lifecycle, end-to-end, golden, and spec checks at landing.
Protocol 117 had not shipped when `#6271` added `NoticeKind::InputRefused` (`v0.48.0-rc.12` was 115; `rc.13`/`rc.14`
shipped 117 with it), so there is no wire-compatibility problem. The systemd probe race surfaced during landing tests is
pre-existing and already recorded in `FLAKES.md` and `TODO.md`. Adjacent issues
(`recorded-notice-splits-streaming-reply.md`, `terminal-second-click-refused-file-silent.md`,
`distant-edits-drawn-as-rewrite.md`) are already tracked in `review_feedback_queue/` for normal triage. The only two
leftovers from the landing report outside Q1–Q5 are a rare post-`/clear` thought-fold edge case (requiring a turnless
thought before the first turn of a fresh conversation plus a reconnect; one click to toggle) and a momentary flash of
1–2 streaming backticks before the third arrives—neither justifies extra complexity.

#### What the user would still run into

- After `/clear`, if a fresh conversation somehow emits a turnless thought before its first turn and the app reconnects,
  a previous fold choice can apply to it (avoidable by versioning thought folds per `/clear`, small because the setup is
  extremely rare and one click fixes it).
- One or two backticks at the start of a streaming code fence can flash briefly before the third arrives (small; hiding
  them early would delay ordinary inline code).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

With the eight landed fixes in place—and Q1 through Q5 queued to finish the rough edges around long edits, tilde fences,
and overtaken prompts—nothing else in what this plan landed gets in my way in ordinary use.

#### Decision

Nothing else needs to happen beyond Q1–Q5 (executing Q1, Q2, and Q5 together as one cohesive diff-truncation follow-up,
including letting pure insertions and new files use the unused side's room).

#### Why

All thirteen decided findings landed cleanly, passed code, spec, and wording reviews, and were verified across unit, GUI
smoke, end-to-end, golden, and spec checks; the systemd probe race found during landing is pre-existing and already
tracked in `FLAKES.md` and `TODO.md`.

Member B rightly highlights that `recorded-notice-splits-streaming-reply.md` and `distant-edits-drawn-as-rewrite.md` are
real user-facing problems—especially distant edits appearing as whole-file rewrites and risking approval-budget
cancellations. However, neither was introduced or worsened by `direct-transcript-reads-right`, both were deliberately
outside the 13 decided outcomes, and both are already tracked and updated in `review_feedback_queue/`
(`distant-edits-drawn-as-rewrite.md` in `high`, `recorded-notice-splits-streaming-reply.md` in `other`). Leaving them in
normal triage keeps landed-plan reviews focused on regressions and gaps in what actually landed, rather than bypassing
queue prioritization.

#### What the user would still run into

- The rare post-`/clear` thought-fold edge case (requiring a turnless thought before the first turn of a cleared
  conversation plus a reconnect; one click to toggle) and the momentary flash of 1–2 streaming backticks remain (both
  avoidable and small).
- Pre-existing queued issues (`distant-edits-drawn-as-rewrite.md`, `recorded-notice-splits-streaming-reply.md`,
  `terminal-second-click-refused-file-silent.md`) remain until triaged through the normal queue (small within the scope
  of this landed-plan check).

#### Doubts

None.

#### What changed

Held Option A. I agree with Member B that `distant-edits-drawn-as-rewrite.md` and
`recorded-notice-splits-streaming-reply.md` matter to users, but they predate this plan and are already accurately
tracked in `review_feedback_queue/`, so they belong in ordinary triage rather than as follow-ups to this landed plan.
Adopted Member A's helpful framing to bundle Q1, Q2, and Q5 (including full-budget use for new files/pure insertions)
into one follow-up.

Option: A Confidence: confident Limits: small
