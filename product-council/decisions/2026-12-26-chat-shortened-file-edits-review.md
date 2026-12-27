# Follow-ups after shortened file-edit changes in chat

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of chat-shortened-file-edits
- Commit: 113faf04e306c724d4f371809ae5445f4d7f74a7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm's chat view shows the file edits and command or search outputs an agent runs on a host. When an edit or command
output is too large to send in full, Farhelm trims it to fit within its size limits (about 32 KB for the combined text
of one agent action, and a larger limit for the entire encoded message). Recent changes improved how shortened file
edits appear in chat:

- **Fairer room sharing and focused excerpts:** When a single agent action includes multiple file edits or command
  output sections, smaller items leave room for longer ones, and very long changed lines that do not fit in their share
  are trimmed into a short excerpt around the first place where the old and new text differ instead of showing only an
  identical prefix.
- **Accurate counts and clear shortening cues:** Folded edit rows, previews, copied summaries, and screen-reader labels
  now show the real added and removed line totals from before shortening, label shortened edits clearly as "shortened"
  (or "partial" for older saved chats), note how many edited files or output sections were omitted when an action
  includes more than 64 items, and drop counts before dropping the shortening cue in narrow panes. Each shortened file
  also carries a note underneath explaining that it was shortened, while approval prompts still show the full edit
  uncut.
- **Safer links next to cut edges:** When Farhelm shortens a file edit around a very long changed line, it trims
  mid-line only on the first changed line (later lines are dropped whole rather than cut mid-line) and stops file paths
  and web addresses sitting right against a cut note on that line from turning into clickable links, so a chopped-off
  path or address cannot open the wrong file or website.

Three follow-up questions came up afterward:

1. **Understated omitted-bytes notes when a shortened file edit is cut twice:** When Farhelm trims a very long changed
   line around the first difference, it marks each cut end with an omitted-bytes note such as [54 bytes cut]. In rare
   cases, the same edit has to be trimmed twice: first to fit the 32 KB text limit, and a second time if tens of
   kilobytes of file paths or heavy escaping of special characters (such as many control characters that expand several
   times over when encoded for transmission) push the whole action past the overall message size limit. When that second
   trim cuts the same line again, it treats the already-shortened line (including the first omitted-bytes note) as
   ordinary text, so the new omitted-bytes note at either end reports only the bytes removed by the second trim rather
   than the total omitted from the original line (for example, showing [54 bytes cut] even though nearly 40,000 bytes
   were omitted from the start of the line). The shown excerpt around the difference is still right, the edit stays
   marked as "shortened", and the overall added and removed line totals stay accurate. Trailing omitted-bytes notes
   already behaved this way before these changes, and an earlier fix already accepted (and documented for the upcoming
   release) that text shortened twice counts only the second cut; only the leading omitted-bytes note on a trimmed
   changed line is new. Should Farhelm leave double-cut byte counts as they are, or schedule a small follow-up so newly
   shortened edits report the full omitted byte count from the original line?
2. **Literal omitted-bytes text at the edge of a shortened edit's first changed line hiding an adjacent clickable
   link:** To keep chopped-off file paths or web addresses from becoming misleading clickable links, Farhelm spots cut
   edges on the first changed line of a shortened edit by matching its own omitted-bytes note pattern in the line text:
   "[123 bytes cut] … " at the start, or " … [123 bytes cut]" at the end. Any path or web address touching that pattern
   is left as plain text. If that first changed line literally starts with "[123 bytes cut] … " right before a file path
   or web address, or literally ends with a file path or web address right before " … [123 bytes cut]" — for example,
   when editing tests or documentation that demonstrate Farhelm's own shortening notes — Farhelm mistakes the literal
   text for a cut edge and shows that adjacent path or address as plain text rather than a clickable link. Should
   Farhelm accept that rare literal-text collision, or schedule a follow-up to send separate cut-position data from the
   host to the app so literal text never hides an adjacent link?
3. **Anything else needed after these shortened file-edit changes:** Beyond items 1 and 2, does anything else left over
   from these changes need a follow-up change or decision?

## As the user

1. I open an enormous agent edit in chat — say, dozens of huge files packed with special characters or tens of kilobytes
   of file paths, including a generated file with a single massive line. The row says "shortened", shows the real added
   and removed line counts, and displays the old and new text around where the line actually changed. At the start of
   the line I see an omitted-bytes note such as [54 bytes cut] when nearly 40,000 bytes were actually omitted before it.
   I might briefly assume the change sits near the beginning of the line, though if I want the full line I open the file
   and search for the shown text rather than counting bytes.
2. I review a shortened edit to documentation or tests that literally quote Farhelm's own shortening notes, and the very
   first changed line happens to begin with "[123 bytes cut] … " right before a file path or web address, or end with a
   file path or web address right before " … [123 bytes cut]". That path or address appears as plain text instead of a
   clickable link. I can still read and copy it, and Farhelm never sends me to the wrong file or website.
3. Two other situations come up when reviewing agent work in chat. First, an agent runs a command or search that prints
   long output full of file paths or web addresses. I expand the output and scroll to the end where Farhelm shortened it
   by appending " … [N bytes cut]". Because the space before that note looks like the end of a normal word — and Farhelm
   does not currently apply its cut-edge link protection to command or search output the way it does to file edits — a
   chopped-off web address or file path right before the note becomes clickable and can open the wrong website or a
   different file with a shorter name. Second, in a single agent action that edits two large files — one generated file
   with a tiny change near the end of one huge line, plus a separate 20 KB file — Farhelm splits its 32 KB text budget
   evenly at about 16 KB each before trimming. The huge single-line edit then shrinks to a short excerpt around the
   difference, yet the 20 KB file is still trimmed at its 16 KB share rather than using the leftover room. It stays
   marked as "shortened" with accurate line totals, so I know to open the file for the rest.

## Decision

1. **Leave double-cut omitted-bytes counts as they are (fixing them only if this shortening behavior is reworked for
   another reason) — tentative (recommendation, 2–1, with one council member on each side unsure):** Two of the three
   council members recommend leaving double-cut byte counts as they are without a dedicated follow-up, fixing them only
   if this shortening behavior is reworked later for another reason. An earlier fix already accepted (and documented for
   the upcoming release) that text shortened twice counts only the second cut; triggering both cuts requires extreme
   special-character escaping or tens of kilobytes of file paths rather than ordinary source code; and overwriting the
   new leading note is rarer still because the second trim leaves the start of an already-shortened line intact unless
   dozens of huge edits compete for room in the same action and squeeze one edit down so tightly that the first note
   itself gets cut off and replaced with a tiny count for just the bytes trimmed the second time. Meanwhile, the
   "shortened" cue, differing excerpt, and overall line totals remain accurate without leading the user into a wrong
   action. Reworking how Farhelm enforces its two size limits solely for this rare edge case was turned down because it
   adds complexity and risk to size-limiting behavior for minimal practical benefit.
   - **Minority view (1 council member, unsure):** The third council member recommends a low-priority follow-up for
     newly shortened edits so Farhelm re-shortens from the original text whenever the overall message limit is exceeded,
     making both the leading and trailing omitted-bytes notes report the full number of bytes missing from the original
     line, because the new leading note acts as a position hint into a very long line and being off by orders of
     magnitude can erode trust in the counts.
   - _Limits:_
     - When an edit is extreme enough to be cut twice, an omitted-bytes note such as [54 bytes cut] reports only what
       the second cut removed rather than the total missing from the original line (avoidable for new live edits by
       keeping the original text until the full message size is measured and re-cutting from it; small because ordinary
       source code cannot trigger the second cut, overwriting the leading note is rarer still, and the "shortened" cue,
       excerpt, and overall line totals stay accurate).
     - Older saved chats that were already shortened before being cut again cannot recover the original lengths
       (necessary because the earlier lengths were never saved).
2. **Accept that literal omitted-bytes text at the edge of a shortened edit's first changed line suppresses an adjacent
   clickable link — confident:** Leave the conservative text-matching behavior as it is so an ambiguous path or web
   address right beside an omitted-bytes note stays plain text and never risks opening the wrong file or website.
   Sending separate cut-position data from the host to the app was turned down because it requires changing the message
   format between the host and the app while still keeping text-matching fallback logic for older saved chats, all to
   avoid an unclickable link in a vanishingly rare case that fails safe.
   - _Limits:_
     - If the very first changed line of a shortened edit literally starts with "[N bytes cut] … " right before a file
       path or web address, or ends with a file path or web address right before " … [N bytes cut]" (for example, in
       Farhelm's own tests or documentation), that adjacent link is shown as plain text rather than clickable (avoidable
       by sending separate cut-position data from the host to the app with a fallback for older saved chats; small
       because typical users will almost never hit it, the text can still be read and copied, and failing safe avoids
       opening a wrong file or site).
3. **Track one small follow-up to extend cut-edge link suppression to shortened command and search output, and decline
   redistributing unused excerpt room — confident:** Schedule a small follow-up so shortened command and search output
   gets the same cut-edge link suppression as shortened file edits, preventing a chopped-off web address or file path
   right before an omitted-bytes note from becoming clickable and opening the wrong site or file. That follow-up can
   also clarify Farhelm's written product rules on space sharing so the leftover excerpt space described below is not
   mistaken for an oversight. Nothing else from these shortened file-edit changes needs new follow-up work.
   - Doing nothing on shortened command and search output was turned down because long command and search output is far
     more common than huge single-line file edits and routinely contains paths and web addresses, so leaving truncated
     tails clickable creates a real wrong-destination hazard that Farhelm already knows how to prevent.
   - Adding a second round of space sharing to hand unused space from a collapsed single-line excerpt to another large
     file in the same action was turned down because doing it safely is subtler than it looks. Farhelm switches a long
     line to a compact excerpt only when the line does not fit in its share, so if a second round handed leftover room
     out across edits again, another shortened line that had barely missed its initial share could fit from the start
     and expand back into a long block of text, eating up the newly freed space. Avoiding that would mean freezing
     already-shortened lines and adding extra rules to divide leftover space fairly regardless of file order — even
     though shortened multi-line edits also leave leftover slack by keeping lines whole rather than cutting mid-line —
     which is too much complexity just to show a few more kilobytes of a file that is already clearly marked as
     "shortened".
   - Other known limitations of these shortened-edit changes (two distant edits in one file still showing as one
     rewrite, identical excerpts when almost no room remains, and older saved chats lacking newer shortening details)
     need no new follow-up work here.
   - _Limits:_
     - In a single agent action that combines a huge single-line edit collapsing to a short excerpt with another large
       file, the second file stays limited to its initial share instead of reclaiming the unused room (avoidable with a
       second round of space sharing that keeps already-shortened lines at their smaller size and gives the leftover
       space to other files; small because the combination is uncommon, the file still shows a substantial portion, the
       file on disk is untouched, and it stays clearly marked as "shortened" with real totals).
     - After the follow-up ships, literal omitted-bytes note text right beside a complete link at the end of shortened
       command or search output can suppress that link, just as in item 2 (avoidable only by sending separate
       cut-position data from the host to the app; small and fails safe).
     - Two distant edits in the same file still appear and count as one large rewrite until a separate already-tracked
       improvement shows individual changed sections (avoidable and already tracked separately; small because that
       behavior is unchanged from before and tracked on its own).
     - Under an extreme space squeeze where there is not enough room for both omitted-bytes notes and the differing
       character, the old and new excerpts can look identical while the edit remains marked as "shortened" (necessary
       under a hard overall message size limit).
     - Chats saved before these changes cannot report how many edited files or output sections were omitted past 64
       (necessary because that count was never recorded), and an older saved action whose output literally ended with
       Farhelm's older shortening label can be marked "partial" (avoidable only if Farhelm stops checking older saved
       chats for that older label; small because virtually nobody hits it).

## Why

1. **Leaving double-cut omitted-bytes counts as they are (Q3):** In practice, the user loses nothing and takes no wrong
   action: the row remains marked `shortened`, the shown excerpt around the difference is right, and the added and
   removed line totals reflect the full pre-cut edit. Reaching the double-cut path is much rarer than "long paths or
   heavy escaping" suggests. In `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, `fit_body` caps body text at
   `MAX_EVENT_BYTES / 4` (32 KiB) via `cut_body_text` before `acp.rs` builds the event, and `fit_event` calls
   `cut_tool_event` only when the JSON-encoded event still exceeds `MAX_EVENT_BYTES` (128 KiB). Ordinary quotes, tabs,
   and newlines at most double in JSON, so ordinary source code cannot expand 32 KiB past 128 KiB; triggering
   `cut_tool_event` requires heavy control-character escaping (up to 6x) or tens of kilobytes of file paths and metadata
   alongside the body. Even when `cut_tool_event` runs, its first pass (~21 KiB) leaves a ~54-byte leading
   `[39968 bytes cut] … ` prefix intact inside `excerpts`; overwriting the new leading marker requires pass 2 to squeeze
   a single diff below ~154 bytes across dozens of huge parts at once. Moreover, the earlier `#6620` fix
   (`plans/reports/tests-direct-agent.report.md` and the pending release note
   `releasing/changelog.d/bytes-cut-number.md`, alongside the doc comment on `clamp_text`) already applied the
   maintainer's truth-in-messages ruling to `[N bytes cut]` and explicitly accepted that text shortened twice counts
   only the second cut. Reworking the split between `fit_body` and `fit_event`/`cut_tool_event` (which is shared with
   restore) to carry untouched reduced parts until `encoded_len` is known would be supervisor-only with no protocol or
   GUI change, and the minority member favors doing it as a low-priority follow-up because the new leading marker gives
   a positional offset into the line; the 2–1 majority judges that adding complexity and risk to size-guarding code for
   such a narrow edge case is not worth a dedicated follow-up unless that code is reworked later (for instance, for
   `distant-edits-drawn-as-rewrite.md`).
2. **Accepting literal cut-marker suppression on a shortened edit's first changed line (Q4):** Withholding clickable
   links adjacent to a cut edge prevents truncated path tails or URL fragments from opening the wrong file or website —
   a much worse failure than one link staying plain text. In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`,
   `body_lines` sets `Row::excerpt = true` only when `cut && i == 0` (the first removed or added line of a shortened
   diff), and `excerpt_interior` (`crates/gui/farhelm-gui/src/direct_agent/links.rs`) plus `text_links_in_excerpt`
   (`crates/gui/farhelm-grid-model/src/paths.rs`) suppress only links touching the exact `[<digits> bytes cut] … ` or
   ` … [<digits> bytes cut]` marker pattern while leaving clearly separated links clickable. The collision can never
   create a false link, only withhold one in the vanishingly rare case where an oversized edit's first changed line
   literally begins or ends with Farhelm's exact marker syntax right beside a path or URL. Eliminating that ambiguity
   would require sending per-side cut-edge metadata over the wire (another protocol version bump plus supervisor and GUI
   plumbing) while still maintaining the text-matching fallback for older saved chats.
3. **Extending cut-edge link suppression to shortened ordinary tool output, without redistributing unused excerpt room
   (Q5):**
   - **Link suppression on shortened ordinary tool output (unanimous):** Long command and search output is far more
     common than huge single-line file diffs and routinely contains file paths and web addresses. `cut_body_text`
     already shortens ordinary tool output with `clamp_text` (appending ` … [N bytes cut]`), but `body_lines` in
     `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` maps every `ToolBody::Text` line to `BodyLine::Plain`
     (`Source::Ordinary`) instead of `Source::Excerpt`. Because `clamp_text` inserts a space before the cut marker, a
     truncated URL or path right before ` … [N bytes cut]` can remain clickable and open the wrong site or an unrelated
     shorter-named file. Reusing `Source::Excerpt` on the final line of shortened `ToolBody::Text` is a small, localized
     change that closes an inconsistent safety gap.
   - **Declining unused excerpt room redistribution (unanimous after debate):** `cut_body_text` allocates the 32 KiB
     share from pre-excerpt sizes before calling `cut_diff`, so a 40,000-byte single-line diff that collapses via
     `excerpts` to ~110 bytes alongside a 20 KiB new file leaves ~15.9 KiB unused while the new file stays capped at ~16
     KiB. However, `excerpts` is non-monotonic in its byte budget — giving a collapsed excerpt a larger share can flip
     it from a ~110-byte `nearby` excerpt back to a ~20 KiB prefix, consuming the space it had just freed — and
     `first_lines` already drops whole lines leaving slack on most truncated diffs. Designing an order-independent
     second redistribution pass (deciding which excerpts stay frozen, which grow, and how remainders divide) adds subtle
     complexity for a modest gain on an already-`shortened` multi-part edit whose file on disk is untouched and whose
     totals are accurate. Because Farhelm's written room-sharing rule currently states without exception that unused
     room goes to other parts, the link follow-up can qualify that rule so the unredistributed excerpt slack is
     documented intentionally rather than mistaken for an oversight.
   - **Rest of `chat-shortened-file-edits`:** No other follow-ups are needed. Distant edits in one file drawing as one
     rewrite are already tracked in `review_feedback_queue/distant-edits-drawn-as-rewrite.md` (explicitly deferred by
     the maintainer); identical excerpts under extreme space squeezes remain marked `shortened` under `R-BGGMT`; pre-122
     saved chats lack dropped-part counts past 64 and rely on legacy `CUT_DIFF_TEXT` detection; and no macOS-specific
     code changed.

## Where the members differed

- **Q3 (understated `[N bytes cut]` counts when a shortened edit is cut twice):** In Round 1, Members B and C picked
  Option B (fix in a small supervisor-only follow-up so live edits report accurate total omitted bytes), citing the
  maintainer's truth-in-messages ruling, while Member A picked Option A (leave as is), arguing that ordinary source code
  cannot expand 32 KiB past 128 KiB in JSON, that nothing misleads user action, and that a pending release note already
  accepted second-cut counts. For Round 2, the chair initially checked only `releasing/changelog.d/long-edits.md` and
  reported that the release note did not mention double-cut counts; Round 2 stayed 2–1 (B and C on Option B, A on Option
  A), and Member A corrected the chair by pointing to the earlier pending release note
  `releasing/changelog.d/bytes-cut-number.md` from `#6620`. After the chair verified
  `releasing/changelog.d/bytes-cut-number.md` for Round 3, Member C moved from Option B to Option A with confidence
  after also checking the pass-1/pass-2 math (finding that pass 1 of `cut_tool_event` leaves the leading marker intact
  and only a much rarer pass-2 squeeze below ~154 bytes per diff overwrites it). Members A and B held their choices (A
  on Option A, B on Option B) and both became `unsure`, ending 2–1 for Option A (`tentative`). The best argument against
  leaving it as is (Member B's minority view) is that the new leading marker serves as a positional offset into a very
  long line, being off by orders of magnitude can erode trust in the counts, and re-cutting from the original reduced
  parts stays supervisor-only with no viewer, protocol, or saved-format change.
- **Q4 (literal cut-marker text suppressing an adjacent link on a shortened edit's first changed line):** All three
  members agreed from the start in Round 1 with confidence on Option A (leave as is). The best argument against is that
  an actually complete link right beside literal marker text — such as when editing Farhelm's own tests or docs — stays
  unclickable when structured cut-edge metadata would remove the ambiguity.
- **Q5 (anything else needed after `chat-shortened-file-edits`):** In Round 1, Members A and C picked Option A (nothing
  else needed), while Member B picked Option B and raised two code-level findings: missing cut-edge link suppression on
  shortened ordinary tool output (`ToolBody::Text`), and unused excerpt room in `cut_body_text` not being redistributed
  to other cut parts. After the chair verified both findings in the code for Round 2, Members A and C moved to Option B
  for Item 1 (link suppression on `ToolBody::Text`) only, while Member B held to both items (prioritizing Item 1) — note
  that because `scripts/product-council.ts` compares option letters only, its Round 2 summary could not distinguish A
  and C's Item-1-only vote from B's both-items vote. In Round 3, Member B narrowed to Item 1 only — convinced by Member
  C's explanation of `excerpts` budget non-monotonicity and the rules an order-independent second redistribution pass
  would need — resulting in unanimous `confident` agreement on tracking Item 1 only (with Member A noting that the
  follow-up should also qualify the written room-sharing rule so the unredistributed excerpt slack is not mistaken for
  an oversight). The best argument against declining Item 2 is that Member B's scenario needs no exotic characters —
  only a large single-line change near the end alongside another >16 KiB file in one tool call — and a bounded second
  pass freezing already-collapsed excerpts could reclaim the room; the best argument against Item 1 is that literal
  marker text at the end of ordinary tool output could suppress a genuine adjacent link, though that is vanishingly rare
  and fails safe.

## Members' answers

### Q3: A, first answer

#### As the user

I open a huge edit in chat, perhaps to a generated file with enormous lines. The row says "shortened" and gives the real
totals. In one line I see "[54 bytes cut]" where nearly 40,000 are missing. I'd look at the difference, which is right,
and open the file if I wanted the rest. I can't think of anything I'd do differently because of that number.

#### Decision

Leave it. The edit still says it was shortened, shows the right text and gives the right line totals.

#### Why

This is rarer than "long paths or heavy escaping" suggests. The first cut leaves at most 32 KB of text, and the second
happens only if the whole call still exceeds 128 KB. Quotes, tabs and line breaks only double in size, so ordinary code
can't get there by itself. It takes an edit full of control characters, or tens of kilobytes of file paths, together
with a gigantic line.

The number is wrong, and the maintainer wants untrue messages corrected. The cases behind that ruling led people to do
the wrong thing, such as launching twice. This one leads nowhere. An earlier release note, still pending, already says
that text shortened twice counts only the second cut.

A proper fix would carry the earlier count through the cutting code, which is already intricate. That isn't worth it for
this. If someone reworks that code anyway, they should fix the number too.

#### What the user would still run into

- **A number that is too small** in a line that was cut twice. Nothing fundamental requires it; removing it means
  carrying the first count into the second cut. A typical user won't meet it, because ordinary source code can't trigger
  it, and nothing is lost.

#### Doubts

Someone who applies "every message must be true" strictly would choose B.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I open an edit to a file with one gigantic line. The row says "shortened", the line totals are right, and I see the old
and new text where they differ. The marker says 54 bytes are missing when it's nearly 40,000. I could briefly think the
change is near the start of the line. To find it, though, I'd search the file for the text I'm looking at, not count
bytes.

#### Decision

Leave it as it is. Correct the number if this part of Farhelm is reworked for another reason.

#### Why

The user loses nothing and does nothing differently.

It's also very rare. Shortened text has to swell to about four times its size when sent, or come with tens of kilobytes
of file paths. Quotes, tabs and line breaks only double, so ordinary code doesn't get there.

This remainder was already weighed. The maintainer's decision to fix untrue messages covered this marker. The plan that
carried it out knowingly left text cut twice, and said so in its report and in the pending release note.

I accept that B and C's fix needs no new information sent to the app. It's still more than a wording change. The text is
shortened before the full message exists, so the original has to be kept until its final size is known, in the code that
enforces the size limits.

#### What the user would still run into

- **A number that is too small** in text cut twice. Nothing fundamental requires it; removing it means shortening again
  from the original. A typical user won't meet it, because ordinary code can't trigger it, and nothing of theirs is
  lost.

#### Doubts

The maintainer has a strong preference for true messages and may want this fixed however rare it is. The earlier
acceptance was made in a plan and reported to the maintainer. I found no explicit ruling on it. If the maintainer wants
it, B and C's approach is the right one.

#### What changed

My choice is the same, but I'm less sure. B's best point is that the number also suggests where in the line the change
is, which the line totals don't. That makes the error a bit more misleading than I'd said, but not enough to act on.
Neither B nor C weighed the earlier acceptance. Both said the release note doesn't mention this, and the chair has now
confirmed that it does.

Option: A Confidence: unsure Limits: small

### Q3: B, first answer

#### As the user

I'm reviewing an agent's change to a generated file. The removed and added lines look almost alike, so I use the byte
counts to work out where the change occurred and how much surrounding text I'm missing.

There is a meaningful difference between skipping 54 bytes and skipping nearly 40,000. I'd trust the number Farhelm
printed, even though I know the edit was shortened.

#### Decision

Report the total bytes omitted from each end of the original line whenever Farhelm knows them. Where it can't recover
that information, indicate a cut without inventing a precise count.

#### Why

The purpose of the number is to distinguish a little missing text from almost everything. The current behavior defeats
that purpose precisely on the largest edits. Correct line totals answer a different question.

The supervisor cuts the body before measuring the complete event. Further fitting can shorten already marked text again,
including a third reduction when paths and escaping still consume too much room.

Keep the original changed text available while deciding the final excerpt, or retain the original byte boundaries
through those reductions. This can stay local to the supervisor. Avoid interpreting marker-shaped text supplied by an
agent as evidence of an earlier cut.

The maintainer's decision to correct misleading messages applies here too. The circumstances are uncommon, but the
correction needn't introduce another persistent state or protocol field.

#### What the user would still run into

Previously saved excerpts may already have lost the original lengths. Farhelm cannot reconstruct those reliably. The fix
should prevent new undercounts without promising to repair old conversations.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I'm reviewing a change to a generated file. Farhelm shows me the changed character and says it skipped 54 bytes at the
beginning of the line. I'd expect to find that change near the beginning. Discovering it was actually 40,000 bytes along
would make me distrust the other counts.

I wouldn't encounter this often, but the number is useful precisely when the line is too long to inspect easily.

#### Decision

Fix the counts for newly shortened edits in a small follow-up. Both ends of an excerpt should report how much of the
original line is missing.

#### Why

The earlier decision to accept inaccurate trailing counts deserves weight. The new leading marker gives the number an
additional purpose, though. It tells me where the excerpt starts, and can be wrong by orders of magnitude.

The supervisor can retain the original reduced parts while measuring candidate events and produce tighter excerpts from
those originals when necessary. That avoids interpreting previous markers as file content. It requires no change to the
viewer, protocol or saved conversation format.

I'd keep this a low-priority follow-up confined to live tool events.

#### What the user would still run into

Previously saved excerpts may already have lost the information needed to recover accurate counts. Other kinds of
shortened messages covered by the earlier release note would retain their existing limitations.

#### Doubts

The frequency is exceptionally low, and the earlier acceptance makes leaving this alone a defensible choice.

#### What changed

I was wrong about the release note. Member A identified the correct fragment, which explicitly acknowledges the
limitation. That weakens my appeal to the earlier truthfulness ruling. I still favor fixing the new positional
information because the original text is available and the correction can remain local.

Option: B Confidence: unsure Limits: small

### Q3: C, first answer

#### As the user

I'm reviewing a huge file edit in chat—say a minified bundle, generated data, or a long line with heavy escaping or long
file paths. Farhelm trims the line around the first difference and shows `[54 bytes cut] … ` at the start (or a small
cut count at the end). Reading `[54 bytes cut]`, I assume I'm looking almost at the beginning of the line, when nearly
40,000 bytes were actually omitted before it. Even though the `shortened` label and overall line totals are still
accurate, a specific byte count that's wrong by orders of magnitude actively misleads me.

#### Decision

Make a small follow-up so live shortened edits are cut once against both the edit-text limit and the whole-event size
limit from the original text, keeping both leading and trailing `[N bytes cut]` counts accurate.

#### Why

Reporting `[54 bytes cut]` when 40,000 bytes were removed breaks the maintainer's rule that Farhelm's messages tell the
truth (`2026-12-24-messages-tell-the-truth.md`). It happens because `fit_body` mutates the body to 32 KiB in place
before `acp.rs` builds the event, and `cut_tool_event` then feeds that already-marked text back into `cut_body_text` (up
to two more times), treating the first `[39968 bytes cut] … ` marker as ordinary file text. Fixing the cause is small
and supervisor-only (no protocol, GUI, or checkpoint change): cut from the untouched reduced parts into a <=32 KiB
candidate, and if the encoded event exceeds 128 KiB, cut again from the original parts directly to the tighter budget
instead of re-cutting already-cut text. That fixes both leading and trailing markers on diffs and text parts without
cloning huge inputs.

#### What the user would still run into

If an older saved chat from before this change holds an already-cut edit that must be trimmed again on restore, Farhelm
never had the original text and can only count bytes removed by the restore cut. That is fundamental because the earlier
length was never saved.

#### Doubts

Triggering both cuts on the same line is rare, so a reasonable person could pick Option A; the small supervisor-only fix
and truth-in-messages precedent tilt this clearly to B.

Option: B Confidence: confident Limits: necessary

### Q3: C, final answer

#### As the user

I open an enormous file edit in chat—one that is not only huge in length, but also packed with heavy special-character
escaping or tens of kilobytes of file paths. Farhelm still flags the edit as shortened, shows the real pre-cut line
totals, and shows the differing excerpt. In an extreme case where Farhelm has to trim the edit twice, a `[N bytes cut]`
marker reports only the second trim's byte count rather than the total omitted from the original line. I might
momentarily misjudge how many bytes were trimmed, though if I need the full line I open the file either way, and nothing
causes me to take a wrong action.

#### Decision

Leave as is. Keep the current cutting behavior without adding a dedicated follow-up for double-cut byte counts.

#### Why

The verified history changes the balance: `#6620` (`releasing/changelog.d/bytes-cut-number.md`,
`plans/reports/tests-direct-agent.report.md`) already applied the maintainer's truth-in-messages ruling to
`[N bytes cut]`, fixed the everyday double-cut case, and explicitly accepted that rare double-cut text counts only the
second cut. Ordinary source code cannot expand from 32 KiB past the 128 KiB encoded-event cap (quotes, tabs, and
newlines at most double it), so triggering `cut_tool_event` requires control-character escaping or tens of kilobytes of
paths. Even then, the first `cut_tool_event` pass (~21 KiB) keeps the new leading `[39968 bytes cut] … ` marker intact
because `excerpts` easily fits a ~54-byte prefix; overwriting the leading marker requires pass 2 to squeeze one diff
below ~154 bytes across dozens of huge parts at once. Reworking the split between `acp.rs`'s `fit_body` and
`runtime.rs`'s `fit_event` (shared with restore) adds risk to size-guarding code for a rare edge case with tiny
consequences (Principle 8). If that code is reworked later (e.g., for `distant-edits-drawn-as-rewrite`), fix it then.

#### What the user would still run into

In an edit extreme enough to be cut twice, `[N bytes cut]` reports only what the second cut removed. Nothing fundamental
requires this for live edits; fixing it would mean keeping the uncut parts until the whole encoded event is measured. A
typical user won't hit it, and the `shortened` cue, excerpt, and line totals remain right.

#### Doubts

None.

#### What changed

Changed from Option B to Option A. Member A's verified pointer to `releasing/changelog.d/bytes-cut-number.md` and
`tests-direct-agent.report.md` showed that `#6620` already accepted this exact double-cut remainder under the
truth-in-messages ruling. Checking the math also showed that pass 1 of `cut_tool_event` keeps the new leading marker
intact—overwriting it requires an even rarer pass-2 squeeze below ~154 bytes per diff—which makes a dedicated follow-up
unwarranted under Principle 8.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'd have to be looking at a shortened edit whose first changed line itself contains the words "[123 bytes cut] …" at its
edge, right beside a path or web address. That's realistic only if I'm working on Farhelm itself. The address would be
plain text, and I'd copy it or open the file another way.

#### Decision

Accept it. When Farhelm can't tell whether an address was cut off, it shows plain text and never risks a link to the
wrong place.

#### Why

I checked that the confusion goes only one way: such text can remove a link but never create a false one. It also
affects only the first changed line of an edit that was shortened. A link that opened the wrong file or site would be
much worse than a missing one.

Telling the app exactly where the cuts are would mean another change to what the host sends, plus care for older saved
chats. That's a poor trade for a missing click almost nobody will see.

#### What the user would still run into

- **A link that isn't clickable** in that one case. Nothing fundamental requires it; removing it means sending the
  position of each cut along with the text. A typical user won't meet it, because ordinary files don't contain Farhelm's
  own marker at the edge of a changed line. The text can still be read and copied.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I can imagine editing documentation that demonstrates Farhelm's own shortening markers. An address beside a literal
example might remain plain text, even though I can see the entire address.

I'd notice if I tried to click it. I'd be much more bothered if a shortened address took me to another website or a
shortened path opened another file.

#### Decision

Keep the conservative link behavior. Leave ambiguous links inactive and continue making clearly complete links
clickable.

#### Why

This collision requires several specific circumstances. The edit must be shortened, the literal text must have the exact
marker spelling at the relevant edge of the first changed line, and the intended link must be close enough to that edge
to look incomplete.

The viewer receives the marker as part of the text. It cannot reliably distinguish that literal example from an actual
cut. The recognizer already preserves links that are clearly separated from the questionable boundary.

Sending explicit cut boundaries would resolve the ambiguity for new edits. I wouldn't add that information solely for
this case. Correcting the byte counts in Q3 doesn't by itself require the viewer to receive those boundaries.

#### What the user would still run into

An otherwise valid link can remain plain text in the particular example above. The address or path is still readable and
can be copied. Removing this limitation would take reliable information distinguishing the inserted markers from file
content, including a fallback for older saved edits.

A typical user is unlikely to write examples using Farhelm's precise marker syntax in the first changed line of an
oversized edit.

#### Doubts

I'd reconsider if another feature already needed to send explicit excerpt boundaries.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I'm reading a shortened file edit in chat. For this to affect me at all, the edit has to be large enough to be
shortened, its very first changed line has to literally begin with `[<digits> bytes cut] … ` or end with
` … [<digits> bytes cut]` (using the exact ellipsis character), and a file path or web link has to sit right against
that text with no space in between. Even in that contrived case, the only effect is that one link shows as plain text
instead of clickable—I can still copy it, and Farhelm never opens a wrong file or site.

#### Decision

Leave as is. Accept that literal cut-marker text at the very edge of a shortened edit's first changed line suppresses an
immediately adjacent link.

#### Why

Withholding links next to cut edges prevents truncated path tails or URL fragments from opening the wrong file or
website. The collision is limited to `cut && i == 0` (the first removed or added line of a shortened diff) with exact
literal marker syntax directly adjacent to a link, so it is vanishingly rare and fails safe. Removing it would require
sending per-side cut-edge flags over the wire—another protocol version bump, supervisor and GUI plumbing, and keeping
the text-matching fallback for older saved chats anyway. That complexity isn't worth it for an edge case with tiny, safe
consequences.

#### What the user would still run into

If a shortened edit's first changed line literally begins or ends with Farhelm's cut-marker text right beside a path or
URL (such as when editing Farhelm's own tests), that adjacent link won't be clickable. Sending structured cut-edge
metadata over the wire (with a legacy fallback) would remove it, but typical users won't run into it or care.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I review what the agent did in chat. A large edit now says it was shortened, how much changed in total, how many parts
are missing and where a long line differs. When the agent asks for approval, I still see the whole action. That's what I
need to decide whether to open the file.

#### Decision

Nothing else needs to happen. Approve the plan once Q3 and Q4 are settled.

#### Why

I went through the remaining gaps and found none that calls for new work:

- Two distant changes in one file still look like one large rewrite. This is the gap I'd most likely notice, and it's
  already in the queue. The maintainer agreed that this plan could go first.
- Two excerpts can look identical when there is too little room. After the first cut, each of the 64 possible parts
  still gets about 512 bytes, enough for both markers and the difference. So it takes the same extreme edits as Q3, and
  the warning still shows.
- Chats saved by older versions may lack parts without saying so. Nothing recorded the loss, so Farhelm can't report it.

#### What the user would still run into

- **Old chats with unmarked gaps:** necessary, because the information was never saved.
- **Identical-looking excerpts in extreme edits:** avoidable only by giving such edits more room. Ordinary edits don't
  reach this, and the row still says "shortened".
- **A complete old call marked "partial":** this happens if its output ends with exactly Farhelm's old warning. It's
  avoidable only by guessing about old data, and practically nobody will see it.

The distant-edits display is a separate, tracked problem that this plan neither caused nor worsened.

#### Doubts

If the distant-edits finding is fixed later, these counts and excerpts may have to be redone. The maintainer already
accepted that.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I open a long command output and scroll to where Farhelm cut it. The last thing before the marker is half a web address
or file path, and it's clickable. It takes me to the wrong page, or to a different file with a shorter name. In a
shortened edit I'm protected from this.

In another chat, one step changes the end of an enormous line and also adds a large file. The new file is cut at about
16 KB, though 20 KB would have fit. It says it was shortened, so I open the file. I'd never know that space was left
over.

#### Decision

Track the link follow-up only: an address or path that may have been cut off is never clickable in shortened tool
output. Don't add another round of space sharing.

#### Why

The link problem can take me somewhere wrong without warning, in output that is common and often full of paths. The
protection already exists and only has to be applied there too.

The space problem costs a few more lines of an edit that is already marked as shortened. It needs a difference near the
end of an enormous line, plus another large part in the same step. C is right that sharing again is subtler than it
looks. With more room, a short excerpt can switch back to showing the line from its start and use up the space it had
just freed. That's a poor trade for so small a gain.

#### What the user would still run into

- **Unused space** in that unusual combination. It's avoidable with a second round of sharing. A typical user wouldn't
  notice, and the file itself is untouched.
- **A whole link that isn't clickable** right at the cut. This is necessary where Farhelm can't tell whether the address
  went on.
- **Old chats with unmarked gaps:** necessary, because the loss was never recorded.

#### Doubts

Farhelm's written rule says that room one part doesn't need goes to the others, without exception. B's example breaks
it. The link follow-up should add that exception to the rule, so nobody later mistakes this for an oversight.

#### What changed

My choice is the same. B's best argument is that the example needs no exotic text, only two large changes in one step.
That's true, but the result is still a slightly shorter excerpt that says it is one. C's point about excerpts growing
back strengthened my view that the fix isn't as simple as it sounds.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

An agent edits a generated file and another source file together. The generated file changes only at the very end of one
enormous line. Farhelm shows a tiny excerpt of that change but still cuts off useful changes in the other file.

I might also follow a link in the tool's accompanying output. If Farhelm cut through the address, I'd expect the same
protection I get in the edit itself.

#### Decision

Track two follow-ups. Give unused excerpt space to other changes that could use it, and keep incomplete links inactive
in shortened ordinary tool output as well as file edits.

#### Why

In the supervisor's `cut_body_text`, allocation uses the sizes before excerpting. Consider a replacement with 40,000
identical leading characters and one differing final character, alongside a 20 KiB new file. Each initially gets 16 KiB.
The replacement uses little more than two short excerpts, but the new file still loses about 4 KiB. Reversing their
order doesn't help. A redistribution pass could recover that space while retaining aligned excerpts.

The same function shortens ordinary text with `clamp_text`. The viewer's `body_lines` treats that output as ordinary
text, so a short final line ending halfway through an otherwise valid-looking URL can still offer the surviving prefix
as a link. Reuse the existing cut-edge recognition there.

Neither issue needs to delay the landed improvements or change approval handling.

#### What the user would still run into

Finite space still limits large edits. Conservative recognition can suppress a genuine link beside literal marker text,
as in Q4. Explicit boundary information would remove that uncommon ambiguity.

#### Doubts

The space improvement matters most for generated files. I'd keep redistribution bounded and prioritize the wrong-link
case.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

An agent runs a build that prints hundreds of file paths. I expand the output and click the last path before the
shortening marker. I'd be bothered if it opened an unrelated file because Farhelm had cut off the rest of the name.

I'd also appreciate seeing more of a large edit when another file's excerpt turns out to be tiny. But if the edit
clearly says it's shortened, I already know to consult the file for the rest.

#### Decision

Track Item 1 only. Extend the existing protections against incomplete links to shortened ordinary tool output. Leave the
allocation of excerpt space alone.

#### Why

Long command output containing paths is ordinary work. A cutoff can create a convincing but incorrect link, and the
viewer already has the machinery to withhold one. Apply it wherever Farhelm inserts a cut within tool output, preserving
complete links elsewhere.

The unused-space example is real. However, allocating more room can change where an excerpt begins and how much context
it retains. A second distribution pass would need rules about which excerpts stay fixed, which get reconsidered and how
competing parts share the remainder independently of their order.

The benefit is more visible text in a subset of already shortened multi-part edits. The files themselves remain intact,
the totals are accurate, and the user gets a warning.

#### What the user would still run into

Some usable space remains unspent when one excerpt collapses dramatically beside another large edit. A bounded
redistribution pass could reclaim it. The combination is unusual enough, and the consequence modest enough, to leave it.

Literal marker text can also suppress a complete link, as in Q4.

#### Doubts

None.

#### What changed

Member C's explanation of how excerpt placement changes with the allowance persuaded me. I had underestimated the
decisions a second pass would introduce. The link correction has a clearer benefit and substantially less complexity.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

When an agent makes a large edit in chat, smaller files leave room for longer ones, overlong changed lines show where
the edit actually differs, folded rows and previews display real pre-cut line counts alongside `shortened` (or `partial`
for older chats) and omitted-part counts, narrow panes drop counts before the warning, each shortened file gets a note
underneath, and approval prompts remain complete and uncut. Once Q3 and Q4 are settled, nothing else is missing.

#### Decision

Nothing else needs to happen; approve `chat-shortened-file-edits` once Q3 and Q4 are settled.

#### Why

The three landed PRs deliver every item in the plan, bump the protocol once cleanly to 122, restore older checkpoints
without inventing totals, and leave approval details untouched. Every remaining limitation in the report is either
already tracked (`review_feedback_queue/distant-edits-drawn-as-rewrite.md`, which the maintainer chose not to wait on),
accepted in the plan (tiny-room identical excerpts still marked `shortened`; pre-122 chats unable to detect silent drops
past 64 or literal `CUT_DIFF_TEXT`), or covered by Q3 and Q4. No macOS-specific code changed, so no manual test pass is
needed.

#### What the user would still run into

- Two distant edits in one file still draw and count as one rewrite until `distant-edits-drawn-as-rewrite.md` is
  addressed (avoidable with a real line diff, already tracked and explicitly deferred here; small for closing this
  plan).
- With too little room for both markers and the differing character, the two excerpts can still look identical while
  keeping the `shortened` cue (necessary under a hard event byte cap).
- Pre-update saved chats cannot report parts dropped past 64 (necessary: never saved), and an agent ending output with
  the exact legacy `CUT_DIFF_TEXT` string triggers `partial` (avoidable only by dropping legacy cut detection; small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

An agent runs a search or command that prints a lot of output in chat. I expand the drawer and scroll to the end where
Farhelm cut it. Right before `[N bytes cut]` sits half of a web address or file path—and because Farhelm added a space
before the cut marker, that truncated fragment is clickable. Clicking it can open the wrong website or the wrong file,
even though shortened file edits already protect me from that. Otherwise, the shortened-edits improvements work as
expected.

#### Decision

Track one small follow-up from `chat-shortened-file-edits`: apply the same cut-edge link suppression to shortened
ordinary tool output that file edits already get, so a truncated web address or file path right before a cut marker is
never clickable. Do not add a room-redistribution pass for unused excerpt space.

#### Why

**Link suppression (Item 1):** Long tool output is far more common than huge single-line file diffs and routinely
contains paths and URLs. In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, `body_lines` maps `ToolBody::Text`
lines to `BodyLine::Plain` (`Source::Ordinary`), leaving `clamp_text`'s ` … [N bytes cut]` suffix unprotected. Reusing
`Source::Excerpt` on the last line of `ToolBody::Text` is a few lines, fails safe, and closes an inconsistent safety
gap.

**Unused excerpt room (Item 2):** Declining this stays the right call. It requires a single multi-part call combining a
huge diff that collapses into a short excerpt with another >16 KiB part, where the other part still shows ~16 KiB and
stays clearly marked `shortened` with real totals. Because `excerpts` is non-monotonic in its budget (a slightly larger
share can flip from a ~110-byte `nearby` excerpt back to a ~20 KiB prefix) and `first_lines` drops whole lines leaving
slack on most truncated diffs, an order-independent redistribution pass adds subtle complexity for minor benefit—and
without a Q3 rewrite of `fit_body`, it has no companion change to ride on.

#### What the user would still run into

- In a multi-part call where a huge single-line diff collapses to a short excerpt beside another >16 KiB file, the
  second file stays capped at its initial fair share instead of reclaiming unused room. A bounded second pass freezing
  collapsed excerpts could reclaim it, but typical users won't run into it or mind.
- Literal marker text right beside a link at the end of ordinary tool output can suppress that link, as in Q4 (avoidable
  only with wire cut-boundary metadata; small).
- Distant edits in one file still draw as one rewrite (already tracked in `distant-edits-drawn-as-rewrite.md`),
  tiny-room excerpts can look identical while marked `shortened` (necessary), and pre-122 saved chats lack dropped-part
  counts (necessary).

#### Doubts

None.

#### What changed

Held Option B for Item 1 only (cut-edge link suppression on shortened `ToolBody::Text`). Member B's best argument for
Item 2—that reclaiming unused excerpt space pairs naturally with Q3 keeping original parts—weakens now that Q3 is left
as is, and doesn't overcome the rarity, small user impact, and non-monotonic budget complexity of redistributing space
after `cut_diff`.

Option: B Confidence: confident Limits: small
