# Spec text errors in the GUI's module specs

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Spec text only; the code is right or the behavior is decided elsewhere. These GUI module rules describe mechanisms the
app does not have, lists that miss cases, or owners that do not exist. The one with the most weight: R-VKBN0 still
describes create keys and a retry identity that would guard against duplicate launches, which the app no longer sends.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 8
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### R-VKBN0 still describes create keys, a fresh-checkout retry identity and asynchronous key minting that the GUI no longer has.

Reviewer record `m02/l1` (finding); location: crates/gui/farhelm-gui/src/launcher/CONTRACT.md:57.

Reviewer's TLDR: The launcher contract tells a reader that the initial prompt is tied to a per-create request key and a
retry identity, re-read after the key is minted. The app sends no such keys, and other rules say so outright, so a
reader trying to understand duplicate-launch protection would believe a safeguard exists that does not.

crates/gui/farhelm-gui/src/launcher/CONTRACT.md:57-58 (summary) says "The full raw initial prompt is bound to the create
key and the fresh-checkout retry identity and sent by one body builder for every kind of create"; the detail at :137-142
adds "The prompt is re-read after asynchronous key minting". This was copied from the old spec-lore/frozen/SPEC_impl.md
unit I0874.3 (spec-lore/frozen/SPEC_impl.md:9890-9892, `spec-for --old R-VKBN0`). The maintainer decision recorded in
spec-lore/HISTORY.md:92 (2026-11-12, R-8BYNK) removed launch request keys from the GUI, and the tip says so in several
places: CONTRACT/helm-connection.md:57 R-8BYNK ("the GUI keeps no launch request keys or retry rules"),
CONTRACT/session-creation.md:171 R-2DHS2 ("the GUI sends none"), crates/gui/farhelm-gui/src/store/CONTRACT.md:94
R-B403W, and the same module's own launcher/INTERNALS.md:570 R-QH0VN ("The GUI sends no request keys (R-8BYNK)"). The
code agrees with those: LaunchDraft::create_body/create_request (crates/gui/farhelm-gui/src/launcher/request.rs:658-718)
build CreateSessionBody with no key or retry-identity field, and nothing in src/launcher mints one; the only launch key
is the GUI-local OpKey::new_launch for wake/pending tracking (launcher/launch/wake.rs:82,101), which is not sent with
the create. The one-body-builder half is true (create_request serves ordinary, environment, managed-checkout and Replace
with via create_body/replace_body). So the code is right and the rule is stale: the migration carried I0874.3 without
applying the recorded 2026-11-12 decision, and the rule now contradicts R-QH0VN in the same module. Fix: drop the
create-key and retry-identity binding and the key-minting sentence, keeping 'the full raw prompt is sent by one body
builder for every kind of create'.

Reviewer's suggested bucket: other. A documentation error about a safeguard against duplicate launches; it could at most
lead a reader to assume duplicates are deduplicated, which R-8BYNK already accepts as not the case, and no security or
data loss follows.

Confidence: confirmed (source: spec text, history record and request.rs; grep of src/launcher for create_key/retry
identity/request_key/mint found nothing).

proposed_drop: none

possible_cover: none known

### R-12H9H's closed list of effective-waiting readers ("and nothing else does") is false at the tip.

Reviewer record `c04/f1` (finding); location: crates/gui/farhelm-gui/src/session_list/CONTRACT.md:170.

Reviewer's TLDR: A reader of the session list contract is told that exactly four places in the app treat a blocked
session as waiting (the status mark, the mute bell, the status filter, the sounds) and that nothing else consults the
blocked mark. In fact the decision whether a switch to a session tells the helm the user has seen it, and whether typing
into a session tells the helm the same, also treat a blocked session as waiting. Someone changing effective waiting, or
auditing where the blocked mark can change behavior, would miss these two and could break the rule that switching to or
typing into a blocked session clears its alert.

crates/gui/farhelm-gui/src/session_list/CONTRACT.md:170 says "The surfaces that ask `effectively_waiting`, and nothing
else does:" and lists status::live, mute::after_title, filters Status::shows and the sounds owner. At the tip,
crates/gui/farhelm-gui/src/session_list/selection.rs:333-342 (reads_waiting, used by switch_to to decide whether to send
the switch attention signal, R-B7W3Y) and crates/gui/farhelm-gui/src/session_pane.rs:245-254 (the interaction attention
check added by c05's 1792b8d4e) both call SessionRow::effectively_waiting. Verify with: grep -rn 'effectively_waiting'
crates/gui/farhelm-gui/src. Neither call is wrong behavior: R-B7W3Y requires the switch to fire only for a row that
reads as waiting, and a blocked row must count. The fault is the exclusivity claim. A fix reframes the list as the
status surfaces (drop "and nothing else does", or add the two attention checks, citing R-B7W3Y and the interaction rule)
and keeps the point that lifecycle guards read the raw status.

Reviewer's suggested bucket: other. Spec text defect with no user-visible misbehavior today; it misleads maintainers
about the blast radius of the blocked mark.

Confidence: confirmed (source read at the tip).

proposed_drop: none

possible_cover: none known

### R-S3PJN's list of timer-ban owners names owners that do not exist in the GUI crates.

Reviewer record `m01/l3` (finding); location: crates/gui/farhelm-gui/src/components/CONTRACT.md:476-486.

Reviewer's TLDR: A reader of the GUI timer rule is told that the connection's heartbeat and watchdog are exempt users of
GPUI's timer and frame callbacks inside the GUI crates. No such code exists there. The heartbeat and watchdog run in the
helm client crate on tokio, outside the GUI crates' lint. So the listed exemption is fictional, and a contributor could
take it as licence to add a GPUI timer to GUI-side channel code.

components/CONTRACT.md R-S3PJN says `BackgroundExecutor::timer`, `request_animation_frame` and `on_next_frame` 'are
banned in the GUI crates outside their owners (the ticker, the channel's watchdog and heartbeat, and ...
prompt::when_shown)'. At the tip the only non-test uses in crates/gui are ticker.rs:660 (`executor.timer`) and
prompt.rs:1202 (`on_next_frame` in `when_shown`); every `clippy::disallowed_methods` allow in crates/gui non-test code
is checked (cache, prompt, focus, theme, layers, ticker, actions, transition), and none of them is a watchdog or
heartbeat. The heartbeat and watchdog are crates/farhelm-helm-client/src/terminal.rs:580-598 and 715
(`tokio::time::sleep_until`), governed by helm-client R-5SWCC, and that crate sits outside crates/gui/clippy.toml.
crates/gui/clippy.toml:92-98 carries the same stale 'the channel watchdog' wording. Migration is faithful: frozen
spec-lore/frozen/SPEC_impl.md:1458-1460 has the identical list, so this is a stale statement carried over, not a
migration change. Fix: drop 'the channel's watchdog and heartbeat' from R-S3PJN's owner list, or say that they live in
the helm client on its own runtime (R-S6WTM/R-MMSW3). Do the same for the clippy.toml comment and its reason string.

Reviewer's suggested bucket: other. It is documentation only, with no security or data consequence, and the ban itself
is enforced by the lint.

Confidence: confirmed (grep of crates/gui for timer and on_next_frame and request_animation_frame, plus every
disallowed_methods allow site).

proposed_drop: none. Weak case: the wording is pre-existing and carried over faithfully.

possible_cover: none known. The separate R-8MRC4 enforced_by omission of the SystemTime::now lint is set aside as c1.

### R-9KBGZ's 'printable ASCII' wording admits the space that R-ZTSHZ and the code escape.

Reviewer record `m01/f1` (finding); location: crates/gui/farhelm-gui/src/components/CONTRACT.md:62.

Reviewer's TLDR: The spec rule for how installation and session IDs are drawn says every 'printable ASCII' character
except `<`, `(` and `)` shows as itself. Printable ASCII ordinarily means 0x20-0x7E, which includes the space. Read that
way, spaces in a compared identity would be drawn as plain spaces. That contradicts the product rule (R-ZTSHZ: compared
identities 'also show spaces visibly') and the code, which escapes spaces. A change made to match R-9KBGZ's wording
could make two IDs that differ only in spaces look alike.

crates/gui/farhelm-gui/src/components/CONTRACT.md:62 (summary) and :171-175 (detail) both say 'only printable ASCII
other than `<`, `(` and `)` shows as itself'. The code is crates/gui/farhelm-gui/src/host_text.rs:258-263
`identity_token`, which keeps a character only when `ch.is_ascii_graphic()` (0x21-0x7E, no space). Its neighbor
`identity_spelling` (:265-272) says 'every space has a spelling of its own'. The test
an_identity_spells_everything_but_plain_ascii (host_text.rs:1595-1616) pins a space as <U+0020>. The product rule is
CONTRACT/security.md R-ZTSHZ. The code is right and the spec wording is loose; the docstring at host_text.rs:255 repeats
the loose wording. The wording comes verbatim from frozen spec-lore/frozen/SPEC_impl.md:1244 (I0152.4), so it is
pre-existing. Fix: say 'visible (graphic) ASCII, so not the space' in the summary, the detail and the docstring.

Reviewer's suggested bucket: other. This is documentation imprecision: the code and its test are correct, and R-ZTSHZ,
which this rule refines, states the space case explicitly.

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### R-GV0F6's summary widens 'no notice timer' into 'the trash mounts no timer or channel of its own', which R-63DS4 in the same contract contradicts.

Reviewer record `m02/f4` (finding); location: crates/gui/farhelm-gui/src/session_list/CONTRACT.md:105.

Reviewer's TLDR: The session-list contract says, as a flat summary statement, that the checkout trash runs no timer of
its own. A few lines later it says a host that is freeing space is reread every three seconds, and the code does that
with a timer. A reader of the first line would wrongly conclude the trash never polls, for example when looking for the
source of periodic trash reads or judging whether the trash can's state can go stale.

crates/gui/farhelm-gui/src/session_list/CONTRACT.md:105-106 (R-GV0F6 summary): 'Trash notices arrive through the pushed
`Notices` collection; the trash mounts no timer or channel of its own; ...'. Same file :109-110 (R-63DS4): 'A host whose
last good listing says `removing` is reread every 3 s ...'. The code: crates/gui/farhelm-gui/src/trash.rs
TrashButton::listed schedules `entry.recheck = Some(ticker::after(RECHECK, cx, ...))` while removal is active;
ticker::after (crates/gui/farhelm-gui/src/ticker.rs:559-566) spawns a one-shot timer task per call, so the trash does
mount timers of its own. The old text (spec-lore/frozen/SPEC_impl.md:4155-4156, I0423.4, `spec-for --old R-GV0F6`)
scoped the statement to notices: 'Trash notices arrive in the helm's pushed `Notices` collection like every other
notice, so no timer or channel of the trash's own is mounted', in the same paragraph that described the three-second
rechecks; the summary line dropped that scope. The detail (:237-244) keeps the notice-scoped wording but adds no
correction. Fix: say 'trash notices need no timer or channel of the trash's own' in the summary (and detail), leaving
R-63DS4's rechecks as the one timer.

Reviewer's suggested bucket: other. A wording error with no security or data consequence.

Confidence: confirmed (spec text, frozen text and trash.rs/ticker.rs read at tip).

proposed_drop: none

possible_cover: none known

### The store contract's list of operation-key kinds is incomplete

Reviewer record `m03/f2` (finding); location: crates/gui/farhelm-gui/src/store/CONTRACT.md (R-RY5HT detail).

Reviewer's TLDR: No user-visible effect. A reader of the store contract would believe the GUI files in-flight work only
under a session, host, template, preferences, launch or host-add key, and so would misjudge which actions block each
other (for example that closing a terminal tab, opening a tunnel, answering an approval or saving a credential or recipe
shares a session's or the preferences' key).

store/CONTRACT.md, R-RY5HT detail: "The key kinds: a session, a host, a template, the preferences, or a launch or a host
being added, neither of which has its ID yet." The private `Key` enum in
crates/gui/farhelm-gui/src/operations.rs:369-399 also has SessionGroup, NewSessionGroup, Tunnels ("apart from the
session's own key, so opening or closing a tunnel never makes the session's lifecycle actions busy"), Approval,
Feedback, Trash (R-1BFZ9), Credential, CustomAgent, Tab ("never makes the session's lifecycle actions busy") and Recipe.
Several of those exist precisely to keep work off the session's or host's key, which is the behavior a reader of R-RY5HT
would get wrong. The operations.rs module doc (line 10) repeats the same short list. Fix: say "for example" or list the
kinds, and note that tunnels, tabs and trash have keys apart from their session or host so they never make its lifecycle
actions busy.

Reviewer's suggested bucket: other (documentation accuracy; no security or data consequence).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### R-BH250 describes the old app's template reread, not the GPUI launcher

Reviewer record `m03/f3` (finding); location: crates/gui/farhelm-gui/src/templates/INTERNALS.md:131 and :574.

Reviewer's TLDR: No user-visible defect; the spec is wrong about how the launcher stays current. A reader would believe
the launcher holds a template list fetched at opening and refreshed only when the Templates dialog closes ("using the
existing revision bump and focus return"), and could wrongly conclude that a template changed by an agent or the CLI
while New is open stays stale until Templates closes, or add a reread that is not needed.

templates/INTERNALS.md R-BH250 (summary line 131; rule at 574-579) is carried verbatim from old unit I0876.11
(spec-lore/frozen/SPEC_impl.md:9937-9939). At the tip the launcher makes no template read: its module docs
(crates/gui/farhelm-gui/src/launcher/view.rs:33-38) list its reads as the model catalog and the Tensorlake account, with
hosts, sessions and preferences read from the store while drawing; `tl:` rows come from the one row search over the
pushed templates collection (R-ZXYFC, R-66XHN, `rows.rs`), and direct shortcuts read the pushed store at the press
(R-8WRYM). No code mentions a templates revision bump or a reread on the Templates dialog's close (grep for
`templates_revision`, `R-BH250`, `Templates closes` finds only the spec). R-BH250's own `enforced_by: review` means no
test pins either reading. Also contradicts the module's own R-8WRYM framing ("that store is the fresh read R-NRZS2 asks
for"). Fix: rewrite R-BH250 to say the launcher reads templates from the pushed store on every draw, so changes made
anywhere show at once, or retire it in the templates module history.

Reviewer's suggested bucket: other (spec truth; the code's behavior is the stronger one).

Confidence: confirmed (launcher/view.rs:33-38 module docs; launcher/view/search/start.rs:74-88 reads the pushed
collection through templates::rows on each draw; no templates revision or close-triggered reread exists).

proposed_drop: none

possible_cover: none

### R-AH1B8's 'Delete with no usable reply' behavior does not exist in the GPUI app, and the rule contradicts store R-B403W.

Reviewer record `m03/f4` (finding); location: crates/gui/farhelm-gui/src/templates/CONTRACT.md:60.

Reviewer's TLDR: The templates contract says that a template Delete that gets no usable reply tells the user the
deletion may have happened, clears Undo and refreshes only the template list. The app has no such path. A template
Delete ends either as done or refused with the helm's words. A Delete cut off by a lost connection resets the whole
window, with only the generic connection-lost notice. A reader trusting the rule would expect, and might test for or
build on, an outcome-unknown message that does not exist. The rule also contradicts the store contract, which says the
GUI has no outcome-unknown reports for commands.

- What the rule says: crates/gui/farhelm-gui/src/templates/CONTRACT.md:60 (summary) and :165-170 (detail): 'A Delete
  with no usable reply reports that deletion may have happened, clears Undo, and refreshes only the template list; helm
  refusals retain their existing error. This is a local stopgap, not lost-reply reconciliation.' enforced_by: review
  only.
- What the code does:
  - templates/editor.rs:878-921 (Editor::settled) has two outcomes only. Outcome::Done/Accepted on Writing::Delete
    returns Ended::Deleted. Outcome::Refused puts the helm's words in the status line (helm_said) and drops the Undo
    copy with the Writing.
  - Nothing says the deletion 'may have happened': grep over crates/gui/farhelm-gui/src/templates finds that wording
    only in the dispatcher's missing-template error.
  - Nothing 'refreshes' the list: the templates collection is pushed (R-TZWDV).
  - A lost reply never reaches the editor. operations.rs:47-49 says a reset retires the store and drops every
    completion, 'and the generic connection-lost notice is the only report (R-XC6EG, R-B403W)'. operations.rs:1058-1060
    says the same.
- The contradiction: store/CONTRACT.md:94 and :217-222 (R-B403W) say the GUI side has 'no lost-reply reconciliation,
  request fences, or outcome-unknown reports for commands, and no tests for them'. R-AH1B8 calls its report an
  outcome-unknown report ('may have happened'). The two rules cannot both hold, and the code follows R-B403W.
- Migration: `spec-for --old R-AH1B8` maps it to I0876.7 (spec-lore/frozen/SPEC_impl.md:9921-9939), which already held
  this sentence. The migration copied it without checking it against the GPUI code. This is the same stale-I0876 pattern
  as f3 (R-BH250). No spec-lore HISTORY entry mentions R-AH1B8.
- To verify: read editor.rs:878-921 and operations.rs:40-50, and grep the templates directory for 'may have'.
- Fix: retire R-AH1B8, or rewrite it to the GPUI behavior: a refused Delete shows the helm's words and drops Undo; a
  Delete cut off by a reset reaches nobody, per R-B403W.

Reviewer's suggested bucket: other. This is a documentation error about a stopgap message. A reader would not make a
security or data-loss mistake from it; at worst they would expect a message that never shows.

Confidence: confirmed (source analysis of editor.rs, dialog.rs and operations.rs at the tip).

proposed_drop: none

possible_cover: f3 (R-BH250, also stale I0876 text in the same module) could be merged with this into one 'templates
contract carries old-app I0876 sentences' item.
