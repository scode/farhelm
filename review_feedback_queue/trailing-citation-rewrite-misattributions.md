# Code comments cite or quote rules that do not say what the comment claims (mostly the b77af4809 citation rewrite)

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

No product behavior is affected. b77af4809 replaced citations of the old root specs with rule IDs across the code. In
many places the new ID names a neighbouring rule that does not say what the comment relies on, or the old
spec-lore/frozen/SPEC.md sentence stayed in quotation marks under a rule that does not contain it, so a reader who
follows the citation finds different wording or nothing. A few hunks also broke prose or test docstrings. One more false
comment came from the farhelm-common move (c12/f1).

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 27
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### Restart-without-readable-launch test cites the killed-CLI rule R-HFCDH instead of R-QK3AE, the rule it is the enforcement test of.

Reviewer record `r01/f1` (finding); location: crates/farhelm-helm/src/agent_requests.rs:7684.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader following the citation in this test's docstring lands on a rule about an approval that arrives
after the asking CLI was killed, which says nothing about a plain restart being held to the launch its card showed. The
rule that actually states what the test pins, and lists this very test as its enforcement, goes uncited.

crates/farhelm-helm/src/agent_requests.rs:7676-7688 (tip), docstring of
`a_restart_whose_launch_cannot_be_read_is_refused_without_a_card`. b77af4809c rewrote "spec-lore/frozen/SPEC.md's 'an
approval carries out exactly what the card showed'" to "R-HFCDH's approval that 'carries out exactly what the card
showed'". R-HFCDH (CONTRACT/agent-cli-approvals.md:148) is "An approval that arrives after the asking CLI was killed
still carries out exactly what the card showed"; its subject is a killed CLI, and the quoted phrase was picked for its
wording. The rule the docstring relies on is R-QK3AE (crates/farhelm-helm/src/approvals/CONTRACT.md:321, "A plain
restart is held to the launch its card showed"), whose detail says "A restart whose cached copy the helm cannot read is
refused before any card, since there would be nothing to show or to hold it to" and whose enforced_by names exactly this
test (test:crates/farhelm-helm/src/agent_requests.rs::a_restart_whose_launch_cannot_be_read_is_refused_without_a_card).
Verify: run the rule lookup for R-HFCDH and R-QK3AE and compare with the docstring. Fix: cite R-QK3AE (optionally
keeping a general 'approval covers what the card showed' reference such as R-EAS4J's why), and drop the R-HFCDH quote.

Reviewer's suggested bucket: other (comment-only citation defect; no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Quotes attributed to rule IDs that the rules do not contain.

Reviewer record `r01/f2` (finding); location: crates/farhelm-helm/src/sessions_tests.rs:8802.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Revision (synthesis turn): corrects the provenance claims. The earlier revision said the R-MYHGM and R-08DR0 quotes were
'old spec-lore/frozen/SPEC.md text'; frozen spec-lore/frozen/SPEC.md (spec-lore/frozen/SPEC.md) contains neither, nor
the R-RWJSJ quote. All six quotes or labels were already stale under their old 'spec-lore/frozen/SPEC.md' attribution
before b77af4809c (they trace to milestone-plan wording such as lore/PLAN_M6.md:28, :30, :239-240, and
lore/PLAN_M6_75.md:147 for 'ask-don't-guess'). The rewrite carried them over and pinned them to specific rule IDs
instead of checking them against those rules, which the rewrite was meant to do. Locations, rules and fix are unchanged;
the sessions_tests.rs cross-reference line is corrected to 10980.

Title: Quotes attributed to rule IDs that the rules do not contain.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

TLDR: Several comments now read "R-XXXXX: '<quoted text>'". A reader who opens the rule to check the quoted promise
finds different wording, sometimes with different substance, and cannot tell whether the comment or the rule is current.

Details (tip line numbers):

- crates/farhelm-helm/src/sessions_tests.rs:8801-8803 quotes R-MYHGM as "sessions on an unreachable host stay in the
  list from the helm's last-known knowledge, clearly marked stale, rather than vanishing". R-MYHGM
  (CONTRACT/session-list.md) says "stay listed from the helm's last-known data, with a neutral cause mark, rather than
  vanishing". The quoted wording comes from lore/PLAN_M6.md:30, not from any spec.
- crates/farhelm-helm/src/sessions.rs:3124-3126 quotes R-08DR0 as "opening such a session shows its metadata — title,
  directory, last-known status — behind a clear host-unreachable notice". R-08DR0 (CONTRACT/session-view.md) reads "one
  calm accent card naming the cause ... Its metadata (title, directory, last-known status) remains available". The
  quoted sentence matches lore/PLAN_M6.md:239-240, not a spec. sessions_tests.rs:10980 quotes R-08DR0's real words, so
  the two comments on the same behavior now quote different texts.
- crates/farhelm-helm/src/hosts.rs:2102-2103 quotes R-FMHRZ as "never a ghost, never needing registration". R-FMHRZ
  (crates/farhelm-helm/src/manager/CONTRACT.md) contains no such phrase; the words come only from lore/PLAN_M6.md:27-28.
- crates/farhelm-helm/src/agent_requests.rs:9076-9077 quotes R-RWJSJ as "a flag required by the verb, such as `--cwd` or
  the target host". R-RWJSJ (CONTRACT/agent-cli-launch.md) reads "A verb-required flag (`--cwd`, target host) may be
  omitted when an applied template sets it". The quoted wording appears in no live rule and not in frozen
  spec-lore/frozen/SPEC.md.
- crates/farhelm-helm/src/uploads.rs:1731 attributes "names are never a refusal" to "R-9A5T9/`ControlMsg::BeginUpload`".
  R-9A5T9 (CONTRACT/attachments.md) says only that dropped directories are rejected; it says nothing about names. The
  quoted phrase is from BeginUpload's own docs, and no live rule states the never-refuse/sanitize-the-name contract (the
  e2e test crates/farhelm/tests/e2e/attachment_uploads.rs:606-612 derives it as an inference from R-9A5T9 rejecting only
  directories).
- crates/farhelm-helm/src/agent_requests.rs:1799 calls R-93YW1 an "ask-don't-guess rule". R-93YW1
  (CONTRACT/agent-cli-core.md) says host selectors use display names and acting commands never reinterpret a name as an
  ID; nothing about asking. The ambiguous-name refusal the comment relies on is R-WH3TY
  (crates/farhelm/src/agent/CONTRACT.md). Verify: grep -F each quoted string across CONTRACT/, crates/ spec files and
  spec-lore/frozen; none matches (only lore/ does). Fix: quote the rule's current words or paraphrase without quotation
  marks; for 1799 cite R-WH3TY (and R-93YW1) without the invented label; for uploads.rs drop the R-9A5T9 attribution of
  the quote (whether the attachment-name contract deserves a rule is for the spec owners).

Suggested bucket: other (comment accuracy; no behavior impact). The R-MYHGM and R-08DR0 cases are the most misleading
because the quoted substance ('marked stale', 'host-unreachable notice') differs from the rule's ('neutral cause mark',
'calm accent card').

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Two rewritten citations point at rules that do not say what the comment claims.

Reviewer record `r01/f3` (finding); location: crates/farhelm-helm/src/terminal.rs:488.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Revision (synthesis turn): adds provenance. Neither defect is new in substance; both are stale claims the rewrite pinned
to rule IDs. (1) io.rs: the old comment already said only a viewer that stops consuming entirely may be cut, and quoted
spec-lore/frozen/SPEC.md as serving a slow viewer 'for as long as it takes'. Frozen spec-lore/frozen/SPEC.md (lines
3816-3825, unit P0355, the source of R-FA3JX per spec-for --old) already had the floor and the about-a-minute stall
timeout, so that comment was stale before b77af4809c. The rewrite changed 'for as long as it takes' to 'served slowly'
and kept the 'only'. (2) terminal.rs: the old 'spec-lore/frozen/SPEC.md requires a takeover to be visibly a takeover'
comes from before the single-UI seat decision. spec-for --old maps R-D7EJM to the seat decision
(spec-lore/frozen/SPEC.md 'One GUI at a time' P0659.2, spec-lore/frozen/SPEC_impl.md 'The seat' I0073.2), which is about
whole-window displacement. No live rule requires a terminal-level takeover to be visible. The live rules for this notice
are R-PSX9S (the helm forwards the detach code) and R-NVPBC (crates/farhelm-helm-client/CONTRACT.md: the app reattaches
after `taken_over`). Conclusions unchanged.

Title: Two rewritten citations point at rules that do not say what the comment claims.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

TLDR: A reader following these citations learns the wrong reason for the code. The helm's terminal socket sends a detach
notice before closing because the detach code must reach the client, not because of the window-displacement rule cited.
And the frame writer's comment now says the spec cuts only a viewer that stops reading entirely, while the spec also
cuts slow viewers below a floor.

Details (tip):

- crates/farhelm-helm/src/terminal.rs:457-458 ("R-D7EJM and R-7VNHE require a takeover and a stall to be visibly itself
  rather than a bare connection close") and :488-489 ("R-D7EJM requires a takeover to be visibly a takeover"). R-D7EJM
  (CONTRACT/helm-connection.md) is about a whole window displaced from the helm's seat, announced on the UI channel,
  after which the window goes inert. The code here handles a terminal attachment that the supervisor ended with a
  `taken_over` detach code. The app answers that code by reattaching (R-NVPBC), not by going inert. The rule that
  requires the helm to forward the detach code in its notice is R-PSX9S (crates/farhelm-proto/CONTRACT.md: "Every
  terminal detach carries a DetachCode ... the helm forwards the code in its detached notice"). R-7VNHE ("detached with
  a visible stall reason") is right for the stall half.
- crates/farhelm-proto/src/io.rs:26-27: "R-FA3JX promises a slow viewer is served slowly, and R-7VNHE cuts only one that
  stops consuming entirely." R-FA3JX (CONTRACT/terminal-core.md) is "served slowly, down to a floor below which it is
  detached as stalled". R-X59H1 detaches a paused viewer not caught up within about a minute. R-7VNHE's detail says "The
  floors of R-FA3JX and R-X59H1 apply". The comment's design argument still holds: this layer measures byte progress,
  not whole frames, so it must not cut a link that is still moving. But the sentence attributes to the spec a promise it
  does not make. Fix: in terminal.rs, cite R-PSX9S (and R-7VNHE for stalls). In io.rs, say the spec cuts a viewer that
  stops reading or falls below the floor, and that this transport layer must not cut a peer that is still making
  progress.

Suggested bucket: other (comment accuracy only).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Citation insert dropped the verb of a clause in the provisioning-lock docstring.

Reviewer record `r01/l3` (finding); location: crates/farhelm-helm/src/manager.rs:2925.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: The docstring explaining why the provisioning lock is separate from the cache-write lock now reads
"R-F39XV lets registry edits wait for an install or update, and R-1QVQG never the session list", which a reader has to
reconstruct; the point it makes (the session list never waits on an install) is the reason the two locks exist.

crates/farhelm-helm/src/manager.rs:2923-2926 (tip), docstring of the provisioning-lock accessor. Old text:
"spec-lore/frozen/SPEC.md 'Waiting between operations on one host' lets registry edits wait for an install or update,
never the session list." Making R-1QVQG the subject of the second clause removed its verb. Both cited rules are correct
(R-F39XV, R-1QVQG in CONTRACT/host-operation-waits.md). Fix: "... and R-1QVQG never lets the session list wait".

Reviewer's suggested bucket: other (prose only).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Unknown-status 'no-guessing' comments cite R-RSKP3, which is about exit codes, not unclassified statuses.

Reviewer record `r02/f1` (finding); location: crates/farhelm-proto/src/lib.rs:907.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader following the citation for why an Unknown session status is neither live nor ended lands on a
rule about showing exit codes after supervisor downtime, which says nothing about Unknown status or liveness, so the
stated spec basis for a load-bearing predicate is wrong.

crates/farhelm-proto/src/lib.rs:907-909 (SessionStatus::is_live doc: "`Unknown` is deliberately NOT live, matching
R-RSKP3's no-guessing rule: an unclassified status is uncertainty, and rounding it up to a liveness claim is precisely
the guess that rule forbids") and lib.rs:7544 (test an_unresolved_status_is_neither_live_nor_ended: "R-RSKP3's
no-guessing rule presents an unresolved status as uncertain"). The commit replaced "spec-lore/frozen/SPEC.md's
no-guessing rule" with R-RSKP3. R-RSKP3 (CONTRACT/session-status-row.md, "Exit codes") says only: "Exited sessions show
their exit code when known; an exit during supervisor downtime shows it only if the terminal retains it, else an
explicit unknown" and its detail "never a guess" is about the code. `spec-for --old R-RSKP3` shows it came from
spec-lore/frozen/SPEC.md P0306.2, the exit-code sentence; the rewrite appears to have matched on the word 'guess'.
Nothing in R-RSKP3 governs how an unclassified status is presented or whether it counts as live. Rules that do speak to
unclassified status: R-NDD3T detail ("A session nothing has classified yet shows no status (R-A2A3P)"), R-A2A3P
(CONTRACT/session-status-row.md), R-GPJJR (crates/farhelm-supervisor/src/service/status/CONTRACT.md: provisional
`unknown`), and R-PR742 (helm keeps prior status for `unknown`). None states the 'never round Unknown to live' principle
outright, so a fix either cites the closest of these (R-NDD3T/R-A2A3P) and states the predicate's reasoning in its own
words, or drops the citation. Verify: grep R-RSKP3 in crates/farhelm-proto/src/lib.rs; read
CONTRACT/session-status-row.md "### R-RSKP3".

Reviewer's suggested bucket: other (comment-only citation defect; no behavior change).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### AgentKind doc claims its variants are R-4JAN2's required integrations plus Generic, but the enum also has Omp and Custom, which R-4JAN2 does not list.

Reviewer record `r02/f2` (finding); location: crates/farhelm-proto/src/lib.rs:1683.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader of the integration-kind enum is told every non-Generic variant is one the product contract
requires conversation-identity capture for; two variants (OMP and custom agents) are not in that rule's list, so the
reader gets the wrong idea of which kinds carry a spec obligation.

crates/farhelm-proto/src/lib.rs:1683-1686 now reads "An agent's integration kind (PLAN_M3.md item 7): the ones R-4JAN2
requires conversation-identity capture for, plus `Generic` for everything else". R-4JAN2 (CONTRACT/sessions-restart.md)
lists exactly "Claude Code, Codex, Goose, Pi, Muse, Grok and Antigravity". The enum (lib.rs:1697-1726) is Claude, Codex,
Goose, Pi, Omp, Grok, Antigravity, Muse, Custom, Generic. OMP's integration lives in CONTRACT/harness-omp.md (e.g.
R-QXYF0, R-KZNCQ) and Custom in CONTRACT/harness-custom.md, neither via R-4JAN2. The pre-commit text ("the two
spec-lore/frozen/SPEC.md requires") was already stale; the rewrite replaced one wrong count with a new, specific and
still-wrong claim. Fix: say the variants are the integrated harnesses (R-4JAN2's required set plus OMP and custom
agents, citing their harness parts) and Generic.

Reviewer's suggested bucket: other (comment-only).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### The session-listing cap's doc says R-H5R6G asks for the list to be "served and rendered WHOLE", but R-H5R6G says holding the whole list does not mean drawing it.

Reviewer record `r02/f6` (finding); location: crates/farhelm-proto/src/lib.rs:329.

Reviewer's TLDR: A reader of the listing-cap constant is told the spec requires every session row, up to the few-hundred
cap, to be rendered. The rule says the opposite: the desktop app keeps the whole list but builds only the rows in view,
and every row stays reachable by scrolling. Someone trusting the comment could treat the app's virtualized session list
as a spec violation, or size the cap on the assumption that every row is drawn.

crates/farhelm-proto/src/lib.rs:328-331 (the doc on the listing cap constant above `MAX_FRAME_LEN`'s discussion) reads
"R-H5R6G fixes the scale assumption at tens of sessions on a few hosts, and asks that the list be served and rendered
WHOLE up to R-39S32's 'fixed cap of a few hundred'". b77af4809c changed only "spec-lore/frozen/SPEC.md's Session list
section" to "R-H5R6G" and kept "rendered WHOLE", the old spec-lore/frozen/SPEC.md P0285.1 wording ("The list is served
and rendered WHOLE"). Even at b77af4809c, R-H5R6G avoided that word: it said a client "receives one array and holds all
of it", and whether "rendered" meant drawn was an open question recorded in
crates/gui/farhelm-gui/src/session_list/CONTRACT.md. #5199 settled the question. At the tip, R-H5R6G
(CONTRACT/session-list.md) has the summary "served and held whole at every layer ... the client builds only the rows
near the view, and every row is reachable by scrolling" and the detail "Holding the whole list does not mean drawing it:
the desktop app builds only the rows in view and a few beyond its edges (R-WA74T, R-FPE95)". The comment's main point,
that the cap is a ceiling and not a page size, is unaffected, and the scale assumption and the R-39S32 quote are
accurate. Fix: "asks that the list be served and held whole up to R-39S32's cap". Line 338's "the desktop app holding
and rendering the capped array" would read better as "holding" too. Verify: read lib.rs:325-345 and
CONTRACT/session-list.md "### R-H5R6G"; `git show b77af4809c:CONTRACT/session-list.md` shows the rule's earlier text. A
grep of the group's other files for 'rendered whole' finds no other instance; listing.rs:4-6 says "served WHOLE", which
is accurate.

Reviewer's suggested bucket: other (comment-only; the code is consistent with the rule).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### A test doc that once cited spec-lore/frozen/SPEC.md for two claims now cites only R-H4XZZ, so R-3XDE5's quoted Restart wording reads as R-H4XZZ's.

Reviewer record `r02/f7` (finding); location: crates/farhelm/tests/e2e/hook_identity.rs:2998.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader checking why an unhooked Claude session must not offer Restart is pointed at a rule about how
conversations are identified. The quoted sentence that settles the Restart half ("rather than starting fresh or running
some other command") is in a different rule, which the comment no longer names. The reader cannot find the quote where
the comment points.

crates/farhelm/tests/e2e/hook_identity.rs:2995-3003, the doc of the test
an_unhooked_claude_session_cannot_be_restarted_after_input, reads "Why: R-H4XZZ identifies a conversation only from the
harness's own report, so a record on disk is not an identity, and Restart always resumes: a session with no captured
conversation has Restart unavailable ('rather than starting fresh or running some other command')." Before b77af4809c
the sentence opened "spec-lore/frozen/SPEC.md identifies ...", one citation for both halves. The rewrite replaced it
with R-H4XZZ (CONTRACT/sessions-restart.md: "Farhelm identifies an agent's conversation only from the harness's own
explicit, accepted report"), which covers the first half only. The quoted words are verbatim in R-3XDE5's detail
(CONTRACT/sessions-restart.md: "When Farhelm knows it cannot resume, Restart is unavailable rather than starting fresh
or running some other command"), and the comment does not name R-3XDE5. R-3XDE5's enforced_by names a supervisor test
and an agent_kind test but not this one. R-H4XZZ's enforced_by does name this test, so the test belongs under R-H4XZZ;
only the Restart half lost its citation. Found by work/quotes-tip.ts, which checks quotes in whole tip comment blocks
against the rules cited in the same sentence. Fix: "... has Restart unavailable (R-3XDE5: 'rather than starting fresh or
running some other command')". Verify: read hook_identity.rs:2995-3003 and grep the quote in
CONTRACT/sessions-restart.md; `git show b77af4809c -- crates/farhelm/tests/e2e/hook_identity.rs` shows the single
spec-lore/frozen/SPEC.md citation it replaced.

Reviewer's suggested bucket: other (comment-only citation defect).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Rule-ID citations keep old spec-lore/frozen/SPEC.md wording inside quotation marks that the cited rules do not contain.

Reviewer record `r03/f1` (finding); location: crates/gui/farhelm-gui/src/components/tests/dialog.rs:199.

Revision: corrects two tip line numbers in the previous revision (focus_tests.rs:1556-1557, host_add_tests.rs:928);
content otherwise unchanged. Revision (synthesis pass): a check of whole comment blocks at the tip, rather than only the
commit's added lines, found quotes left on unchanged lines beside rewritten citations. This revision adds
components/text_input.rs:85-88, feedback/tests.rs:254-255 and the locations after them. The bucket and confidence are
unchanged.

Title: Rule-ID citations keep old spec-lore/frozen/SPEC.md wording inside quotation marks that the cited rules do not
contain.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43 (text unchanged at the tip
0707b8918569d7e6cbfe7be26310413179fc1784).

TLDR: In several comments the rewrite swapped the source (spec-lore/frozen/SPEC.md -> a rule ID) but left the old
spec-lore/frozen/SPEC.md sentence in quotation marks. A reader who opens the cited rule to check the quote does not find
those words. In every listed case the rule still says the same thing in other words, so no behavior claim is wrong. Only
the quotation is.

Details (tip lines; for each, the phrase quoted, then what the cited rule actually says):

- crates/gui/farhelm-gui/src/components/tests/dialog.rs:199-200 and components/dialog.rs:11-13: R-HT9A2 "a shared title
  and Close header" (CONTRACT/sessions-lifecycle.md R-HT9A2: "The title field is in the header with Close (×) on its
  right"); R-SA17S "Close, the title field, Cancel, Save" / "Tab follows Close, the title field, Cancel, Save" (R-SA17S:
  "Rename editor Tab order is Close, title, Cancel, Save").
- crates/gui/farhelm-gui/src/announcements/tests.rs:306: R-V6067 "appears after the first successful showing" (R-V6067:
  "after at least one successful showing, Announcements stays in the ? menu").
- crates/gui/farhelm-gui/src/approvals/answers.rs:5-6: "if turning the setting on fails, nothing is approved and the
  card stays up with the reason" (R-J5RH7) (R-J5RH7: "if the setting fails, nothing is approved and the card stays";
  detail: "When turning the setting on fails, the card stays up with the reason").
- crates/gui/farhelm-gui/src/approvals/card_tests.rs:582: R-3PVQA "a quoted, ellipsized session title with its full text
  on hover" (R-3PVQA detail: "the session title, quoted and ellipsized, with its text on hover").
- crates/gui/farhelm-gui/src/components/tests/hover_help.rs:871: R-G2PSX "on keyboard focus too" (R-G2PSX: "in either
  density and on keyboard focus").
- crates/gui/farhelm-gui/src/components/tests/select.rs:464: R-X40DV "lists recipes with a cube mark" (R-X40DV: "Recipe
  lists its options with a cube mark and CPU and memory size").
- crates/gui/farhelm-gui/src/components/tests/text_input.rs:1055: R-NJ651 "starts a sequence only when no text is
  selected; with a selection it keeps Cut" (R-NJ651: "...with a selection it keeps that normal Cut or text-direction
  key").
- crates/gui/farhelm-gui/src/desktop/updates.rs:9: "in a desktop app whose updater is active", R-WJQWR (R-WJQWR: "With
  an active updater, the desktop app's Settings has an App section"; the quoted words are R-AP3N5's, which
  settings/app.rs:9 cites correctly).
- crates/gui/farhelm-gui/src/environment_ui.rs:540-542: R-1FQYB "asks Create a sandbox for this session?, naming recipe,
  CPU, memory and disk, ..." (R-1FQYB detail: "The question Create a sandbox for this session? names the recipe, CPU,
  memory and disk, ...").
- crates/gui/farhelm-gui/src/feedback/tests.rs:280: R-21G3S "starts with the current remembered contact" (R-21G3S: "each
  dialog starts with it and reuse checked"); feedback/tests.rs:371: "Every successful send writes the preference, even
  when it looks unchanged locally" under R-8B8DK (R-8B8DK detail: "A successful send writes the preference even when it
  looks unchanged locally").
- crates/gui/farhelm-gui/src/components/text_input.rs:85-88: R-NJ651 "In the launcher's own text fields it starts a
  sequence only when no text is selected; with a selection it keeps Cut" (R-NJ651 detail,
  CONTRACT/templates-quick-launch.md:413: "In the launcher's own text fields the prefix starts a sequence only when no
  text is selected; with a selection it keeps that normal Cut or text-direction key").
- crates/gui/farhelm-gui/src/feedback/tests.rs:254-255: under R-6M9NX, "Each dialog starts with the current remembered
  contact and reuse checked" (R-6M9NX, CONTRACT/feedback-announcements-help.md:345, says nothing about the contact's
  starting value; the claim is R-21G3S's summary, "each dialog starts with it and reuse checked", and R-21G3S is not
  cited there). Quotes kept beside a rewritten citation whose words belong to another rule or to none (b77af4809c
  replaced a spec-lore/frozen/SPEC.md citation that covered them all):
- crates/gui/farhelm-gui/src/feedback/tests.rs:280-281: under R-21G3S, "A refresh never changes what the user is typing"
  is R-RBT5F (CONTRACT/keyboard-focus.md:494), which is not cited.
- crates/gui/farhelm-gui/src/feedback/tests.rs:405-406: under R-MQZ1J, "A failed send changes nothing" is R-5X29S's
  detail (CONTRACT/feedback-announcements-help.md), which is not cited.
- crates/gui/farhelm-gui/src/feedback/tests.rs:332: cites the file CONTRACT/feedback-announcements-help.md for "is the
  whole submission"; the file says "The displayed fields are the whole feedback submission" (R-F22Q7).
- crates/gui/farhelm-gui/src/focus_tests.rs:1978-1981: cites R-YNKQ8 and keeps the old spec-lore/frozen/SPEC.md sentence
  "Repeated or composing Enter cannot answer the new question", which no rule contains; the rule is R-9K1CK ("A held or
  composing Enter never answers a newly shown question"). The same commit rewrote the identical quote correctly at
  focus_tests.rs:1556-1557. Quotes reworded relative to the cited rule:
- crates/gui/farhelm-gui/src/components/transition.rs:113-117 and components/tests/transition.rs:493-494: R-2456G
  "Reduced motion replaces slide and fade with a static outline while the banner is shown" (R-2456G detail,
  CONTRACT/launch-agent-options.md:375: "Under reduced motion the banner does not slide, and the outline stays, without
  fading, for as long as the banner shows").
- crates/gui/farhelm-gui/src/approvals/host_add_tests.rs:738-739: R-K4QZE "including after a refused setup submission is
  reopened" (R-K4QZE detail: "This holds also after a refused setup submission is reopened").
- Single-word drift, listed for completeness: actions.rs:52-53 R-HMNHB "While armed, typed characters ..." (rule: "While
  a sequence is armed, ..."); components/sequence_pill.rs:6-7 R-CST41 "Neither the pill nor the list takes focus or
  pointer input" (rule: "the candidate list"); components/scroll_box.rs:4-5 R-A06TZ "A region whose content ..." (rule:
  "A scrollable region whose content ..."); approvals/tunnel_tests.rs:323-324 R-2805S "... confirmation that it did not
  open" (rule: "confirmation it did not open"; the same commit dropped the "that" at host_add_tests.rs:928). How found:
  a script compared every double-quoted phrase (first pass: quotes on the commit's added lines only; synthesis pass:
  every comment block that cites a rule ID in the r03 files at the tip, which catches quotes left on unchanged lines
  beside a rewritten citation, followed by a hand check of each hit against the commit's diff so only quotes beside
  citations b77af4809c rewrote are listed) on the commit's added lines against the summary and detail text of the rule
  IDs cited in the same hunk, at b77af4809c and at the tip; old-app test names, UI strings and lint reasons were set
  aside by hand. Fix: quote the rule's own words, or drop the quotation marks and paraphrase. desktop/updates.rs:9
  should cite R-AP3N5 for its quote.

Suggested bucket: other (comment accuracy only; every claim still matches its rule in substance).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none known; other citation groups (r..) may report the same pattern in their own files.

### text_input.rs quotes the effect-flush trap with no source after the rewrite; R-T7BJX is the rule.

Reviewer record `r03/f2` (finding); location: crates/gui/farhelm-gui/src/components/text_input.rs:68.

Reviewer's TLDR: Before the rewrite, the comment on how the text field reports a held Enter cited two named GPUI traps
from the old implementation spec: 'Key bindings beat key listeners' and 'Effects flush only after the outermost update
returns'. The rewrite gave the first one a rule ID (R-RP3S2) and left the second one quoted with no source. A reader
looking for that quote finds only R-RP3S2 nearby, and R-RP3S2 does not contain it.

crates/gui/farhelm-gui/src/components/text_input.rs:65-68 at the tip reads '(R-RP3S2, "Bindings beat listeners") ...
when GPUI flushes effects after the whole keystroke ("Effects flush only after the outermost update returns")'. Before
b77af4809c, lines 64-68 cited 'spec-lore/frozen/SPEC_impl.md, "GPUI cookbook: traps", "Key bindings beat key listeners"'
for both traps. The quoted sentence is the detail text of R-T7BJX (crates/gui/farhelm-gui/INTERNALS.md:153, '###
R-T7BJX: Effects flush after the outermost update': 'Effects flush only after the outermost update returns: emits and
notifies queue until then.'). R-RP3S2 (focus/INTERNALS.md:258) covers only bindings beating listeners. Verify: grep
'outermost' in the spec tree; only R-T7BJX matches. Fix: add R-T7BJX after the quote.

Reviewer's suggested bucket: other (a missing citation on an implementation comment; the claim itself is true).

Confidence: confirmed.

proposed_drop: none.

possible_cover: none.

### Machine deletion's start-on-Cancel is attributed to R-4PAGG, which does not say it.

Reviewer record `r04/f1` (finding); location: crates/gui/farhelm-gui/src/hosts/remove.rs:61.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: The comments explaining why Delete sandbox and Delete container questions start on Cancel now say
R-4PAGG asks that "a risky action that cannot be undone starts on Cancel". R-4PAGG says nothing about irreversible
actions. It covers prompts that warn of an unexpected risk, and its example is a YOLO warning. The rule that does cover
host removal, R-YNKQ8, says removal confirmations start on the confirming button. A reader who trusts the comment thinks
the spec backs this behavior. In fact the tip spec does not back it and arguably contradicts it, so a later "spec
compliance" change could flip the default back to Delete with no signal from the comments.

At the tip, crates/gui/farhelm-gui/src/hosts/remove.rs:60-62 (module docs) reads "its focus starts on Cancel, as R-4PAGG
asks of a risky action that cannot be undone", and remove.rs:283 reads "R-4PAGG: a risky action that cannot be undone
starts on Cancel, so a stray Enter keeps the machine". crates/gui/farhelm-gui/src/hosts/environment_tests.rs:365-367
quotes R-4PAGG correctly ("a prompt that warns of an unexpected risk starts on Cancel") but then treats a user-requested
machine deletion as such a prompt and says it "pins that start for every provider". CONTRACT/keyboard-focus.md:67 and
:363 define R-4PAGG as "Prompts that warn of an unexpected risk start on Cancel", with the YOLO-on-an-asking-host
warning as the example. R-YNKQ8 (keyboard-focus.md:66 and :354) puts host removal among the confirmations that "start on
the confirming button". R-8ZHNE (CONTRACT/tensorlake-hosts.md:194) calls a sandbox host's removal "Delete sandbox". A
grep of the tip spec tree finds no rule that starts an irreversible deletion on Cancel. The sentence the old citation
quoted, spec-lore/frozen/SPEC.md "Opening and closing": "A risky action that cannot be undone starts on Cancel", was
deleted from spec-lore/frozen/SPEC.md in d3c6b76eb (#4216, "clarify keyboard focus for confirmations and warnings"). The
old citation was therefore already stale before this commit. The rewrite mapped it to R-4PAGG, whose ledger unit P0387.2
is the "unexpected risk" sentence, and kept the deleted wording. To verify: `python3 -B scripts/spec-for --old R-4PAGG`,
which shows P0387.2 only; `git log -S'A risky action that cannot be undone' -- spec-lore/frozen/SPEC.md`; and grep 'on
Cancel' under CONTRACT/. One fix is to settle in the spec whether deleting an environment host starts on Cancel. That is
the spec groups' call: either add a rule, or say whether R-YNKQ8's "removal" covers environment deletion. Then cite that
rule in remove.rs:61, remove.rs:283 and environment_tests.rs:365, or change the code if the spec says to start on the
confirming button. remove/tests.rs:195 also states the Cancel start with no citation.
docs/gpui/parity/settings-and-hosts.md:2086 repeats the same attribution to R-4PAGG; that file is outside this group.

Reviewer's suggested bucket: other. This is a comment and citation defect. The behavior itself, starting on Cancel, is
the safer default and loses no data. The underlying spec gap, or its conflict with R-YNKQ8, belongs to the
keyboard-focus spec group.

Confidence: confirmed (rule texts read at the tip; history of the removed sentence checked with git log -S).

proposed_drop: none

possible_cover: a record under review_feedback_queue/records/review-through-00de0b6c/README.md (line 2051, seen only in
a grep hit, not read) mentions the same old "A risky action that cannot be undone starts on Cancel" sentence, so an
earlier review may have raised the underlying spec conflict.

### Host settings' failed-save behavior cites R-CST9V, the automatic-update switch's rule.

Reviewer record `r04/f2` (finding); location: crates/gui/farhelm-gui/src/hosts/settings.rs:40.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: Two comments justify the per-host settings dialog's behavior after a refused save (the switch shows the
stored value again, with an error beside it) by citing R-CST9V. R-CST9V is the rule for one different control: the
**Update remote hosts automatically** switch in Settings → Hosts. Someone following the citation finds a rule that says
nothing about a host's permissions, alias or appearance. They might conclude the host dialog's revert behavior has no
spec backing, or that it is tied to the automatic-update switch. The rules that do govern it go unnamed.

At the tip, crates/gui/farhelm-gui/src/hosts/settings.rs:38-41 (module docs, on every host settings control) reads "so a
refused save shows the stored value again, with the helm's words under the control until its next save starts (R-CST9V:
\"A failed save restores the last known value and shows an adjacent error\")".
crates/gui/farhelm-gui/src/hosts/settings/tests.rs:407 justifies a test of the host permission switches with "R-CST9V,
\"A failed save restores the last known value and shows an adjacent error\"". R-CST9V
(CONTRACT/hosts-provisioning.md:301, "The automatic-update switch") is scoped to that one switch, and the quoted
sentence is its last line. Before this commit the comments cited bare "spec-lore/frozen/SPEC.md", and in
spec-lore/frozen/SPEC.md:2868-2870 the same sentence also sits in the automatic-update switch's paragraph. So the quote
was always borrowed from another control. The rewrite turned that loose borrowing into a precise rule ID that names the
wrong subject. The tip rules that do cover a host settings save are R-ZAXXN (CONTRACT/settings-and-preferences.md:166:
"By default, the GUI reports a failed save, discards the attempted change, and starts the next view or save from what
the helm reports"), R-68T9A (crates/gui/farhelm-gui/src/store/CONTRACT.md:458), and R-XMES4 (same file, which names "a
host's settings" among the editors). For the adjacent error, R-GP73S (settings-and-preferences.md:205) lists the
settings that put back the saved choice and show an adjacent error. R-GP73S does not list the per-host settings (checked
at the tip: quick-launch naming, frame colors, link-click behavior, trust hints, host setup/removal confirmation
choices, opt-out-on), so no tip rule states the adjacent error for the per-host dialog; R-ZAXXN covers
report-and-revert. Fix: cite R-ZAXXN/R-68T9A in both places instead of R-CST9V, and if the adjacent placement is meant
to be a promise, add it to the spec (spec groups own that). Revision: R-GP73S scope now checked.

Reviewer's suggested bucket: other (misleading citation in a comment and a test docstring; no behavior change).

Confidence: confirmed (rule texts read at the tip).

proposed_drop: none

possible_cover: none

### Rewritten test comments attribute claims to rule IDs that do not state them.

Reviewer record `r05/f1` (finding); location: crates/gui/farhelm-gui/src/launcher/environment_tests.rs:215.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader checking why a test pins a behavior follows the cited rule and finds it says nothing about
that behavior. The test then looks like it pins an unspecified behavior that could be removed, or the reader wrongly
believes the rule promises it.

In each place the old comment quoted spec-lore/frozen/SPEC.md text that was already absent from spec-lore/frozen/SPEC.md
at the range base b2d540a8 (git show b2d540a8:spec-lore/frozen/SPEC.md | grep finds neither 'active segment' nor
'reserves no space'), and the rewrite attached the stale claim to a rule ID that does not state it. (1)
crates/gui/farhelm-gui/src/launcher/environment_tests.rs:215-218: 'An active segment keeps its explicit choices, and
Existing host shows the ordinary hosts (R-W2PMD).' R-W2PMD (CONTRACT/launcher-flow.md, 'The Host picker's groups')
covers the Host picker's Existing host / New environment groups and says choosing an existing host leaves the new
environment. It says nothing about a second press of the chosen New container keeping the user's recipe and place, which
is what the test pins. No rule in the spec tree states it: grep for 'explicit choice' or 'active segment' over CONTRACT/
and the module specs finds nothing relevant, and spec-for --old finds no ledger unit. (2)
crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs:385-387 and :428-429 cite R-CHJ9S for 'the dialog reserves no
space for it otherwise' and 'the dialog reserves no space for recent setups when none match'. R-CHJ9S
(CONTRACT/launcher-flow.md) says only 'The Recent group appears in launcher results only when it has matches for the
current filter'. Its detail section has no text, and it says nothing about reserved space. spec-for --old R-CHJ9S traces
it to spec-lore/frozen/SPEC.md P0133.4, which also has no reserved-space clause. The tests also pin the beside-the-form
strip, which R-7Y3X4 (CONTRACT/launcher-composer.md) governs, not the results group. Fix: cite only what each rule
states. Describe the remaining behavior as the old launcher's behavior the test pins (the comments already name the old
e2e cases), or add a rule if it is meant to be a promise.

Reviewer's suggested bucket: other (comment accuracy only; no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Rewritten citations credit rules with guarantees they do not state.

Reviewer record `r06/f2` (finding); location: crates/gui/farhelm-gui/src/session_list/filters/tests.rs:146.

Reviewer's TLDR: In three places the citation rewrite swapped an old spec section for a rule ID, or a part, that does
not say what the comment relies on. A reader who follows the citation to check the claim finds nothing there, and a
future spec change will not be caught as touching these comments' premises. No user-visible behavior is affected.

1. crates/gui/farhelm-gui/src/session_list/filters/tests.rs:146: "The helm replaces its whole query on every send
   (R-EJKGK), so a status sent without the host would silently widen the list to every host ...". R-EJKGK
   (crates/farhelm-helm/src/ui_channel/CONTRACT.md:33 summary, :101 detail) says only that `PUT /ui/session-query` is
   channel-local and never routed. Neither it nor any other rule in ui_channel/CONTRACT.md, gui_api/CONTRACT.md or the
   session-list parts says a send replaces the whole query; the old citation was spec-lore/frozen/SPEC_impl.md, "The UI
   channel", whose lines `spec-for --old` maps partly to R-EJKGK and partly to dropped obligations. The
   whole-replacement semantics is the premise of the test ("every_query_carries_both_the_host_and_the_status"); either a
   rule should state it (ui_channel CONTRACT, beside R-EJKGK) or the comment should stop citing R-EJKGK for it.
2. crates/gui/farhelm-gui/src/operations.rs:141-143 (`Work::Answer`): "Not supersedable: the first answer pressed wins,
   and a second waits for it to settle (`CONTRACT/agent-cli-approvals.md`)." That part has no rule saying the first
   answer wins or that a second answer waits; its Answers section (R-KWAT6, R-J5RH7) and the rest of the part cover what
   a card offers, who decides and how long requests wait. The nearest spec statement is R-3YG60
   (crates/gui/farhelm-gui/src/approvals/CONTRACT.md:25: the Add host dialog's answers and the card's share the
   request's one operation key, first press wins), which covers only that pairing. The old citation
   (spec-lore/frozen/SPEC.md, "Agent-spawned sessions") was also a whole-section pointer, but the rewrite kept a pointer
   to a place that does not hold the claim. Fix: cite R-3YG60 for the shared key, or describe the general
   first-press-wins as the operation store's own choice (or add a rule for it in the approvals module).
3. crates/gui/farhelm-gui/src/rail_notices/tests.rs:760: "R-Q48J6: resolved items \"can be removed with **Clear
   resolved**\", and a failed clear must surface." The quoted words are the old spec-lore/frozen/SPEC.md's; R-Q48J6
   (CONTRACT/notifications-notices.md:86, :381) reads "**Clear resolved** removes the resolved items in the panel's last
   drawn list, including items outside the viewport" and says nothing about a failed clear surfacing, which is R-0GZCQ
   (CONTRACT/global.md), the rule rail_notices.rs's own module doc cites for the same point. Fix: quote R-Q48J6's words
   and cite R-0GZCQ for the failure half. Verify each by reading the cited rule's summary and detail (grep `R-EJKGK`,
   `R-Q48J6`, `R-3YG60` in the spec tree).

Reviewer's suggested bucket: other (documentation/citation accuracy only).

Confidence: confirmed (absence of a stating rule for item 1 checked by searching the spec tree; for item 2 the search
found only the narrower R-3YG60).

proposed_drop: none

possible_cover: none known

### Virtualized-row focus trap is cited to the wrong spec file and without its rule ID.

Reviewer record `r06/f3` (finding); location: crates/gui/farhelm-gui/src/session_list/list_tests.rs:133.

Reviewer's TLDR: A test comment sends readers to the GPUI cookbook in the app's internals spec for the rule that a
scrolled-away list row loses keyboard focus unless registered specially. That cookbook has no such entry; the rule is in
the focus coordinator's internals. A reader checking why the test exists finds nothing where the comment says to look.

crates/gui/farhelm-gui/src/session_list/list_tests.rs:132-134 (doc of
a_rows_menu_button_keeps_focus_when_its_row_scrolls_out_of_view): "a control's focus handle kept in its element state
ends with the row's last frame (a trap in the GPUI cookbook, crates/gui/farhelm-gui/INTERNALS.md)". Before b77af4809c it
read "(spec-lore/frozen/SPEC_impl.md's cookbook trap)".
`python3 -B scripts/spec-for --old 'spec-lore/frozen/SPEC_impl.md:1661'` maps that trap (spec-lore/frozen/SPEC_impl.md
"GPUI cookbook: traps", lines 1660-1661: "A virtualized row keeps focus only if registered with
`ListState::splice_focusable`. Otherwise a focused row that scrolls out, or is re-spliced, fires focus-lost") to R-DQE7Y
in crates/gui/farhelm-gui/src/focus/INTERNALS.md:28/:185, not to crates/gui/farhelm-gui/INTERNALS.md, whose cookbook
summary (lines 36-64) has no entry about focus in virtualized rows. The rewrite was meant to replace section citations
with rule IDs, and here it left a prose pointer to the wrong file. Fix: cite R-DQE7Y ("a trap recorded as R-DQE7Y").

Reviewer's suggested bucket: other (test documentation only).

Confidence: confirmed.

proposed_drop: none

possible_cover: none known

### Stop module docs credit R-9BG71 with an acceptance that lives in R-7KJS4.

Reviewer record `r07/f1` (finding); location: crates/gui/farhelm-gui/src/session_list/stop.rs:15.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader of the Stop module's docs is told that a Stop question naming terminal tabs authorizes closing
every tab, including one opened after the question, and that the spec accepts this "there", meaning R-9BG71. R-9BG71
says nothing about tabs opened after the prompt; the accepted gap is R-7KJS4. A reader checking the rule finds no
acceptance and may treat the behavior as a bug, or miss the rule that actually governs it.

crates/gui/farhelm-gui/src/session_list/stop.rs:12-15 at the tip reads "... both frozen from the row the question, or
the skipped click, was drawn from (R-9BG71). A question that named tabs authorizes closing every tab, one opened since
included (accepted there)." Before b77af4809c the citation was spec-lore/frozen/SPEC.md, "Confirmed 2026-10-01", the old
section that held both the precondition cases and the tabs-opened-since acceptance. The migration split them: R-9BG71
(CONTRACT/destructive-consent.md:20, detail at its `### R-9BG71` section) lists the refusal cases (a Stop whose click
showed no tabs is refused if any tab is open, and so on) and is silent on tabs opened after a tab-naming prompt; R-7KJS4
(CONTRACT/destructive-consent.md:27 and its detail at about line 130: "Accepted gap: a tab opened after such a prompt
was shown is closed without its own consent") is the acceptance. The rewrite kept "accepted there" but its antecedent is
now R-9BG71. Verify: read both rules. Fix: cite R-7KJS4 for the second sentence, e.g. "(R-7KJS4, an accepted gap)".

Reviewer's suggested bucket: other (a misleading citation in docs; no behavior is wrong).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Wrong rule ID for when attention counts against an ntfy alert.

Reviewer record `r07/f2` (finding); location: crates/gui/farhelm-gui/src/session_list/selection.rs:36.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: The selection module explains why switching to a session that does not read as waiting sends no
attention signal: an alert is pending only for waiting or blocked sessions, "and attention before an alert began does
not withdraw it anyway (R-JGNN8)". R-JGNN8 is about an alert being withdrawn when what it reports ends (the wait ends,
the blocked mark clears, the host disconnects or is removed). The rule that earlier attention does not count is R-Q43TG.
A reader following the citation finds nothing supporting the sentence the code's reasoning depends on.

crates/gui/farhelm-gui/src/session_list/selection.rs:36 at the tip. Before b77af4809c it cited spec-lore/frozen/SPEC.md,
"Ntfy alerts", the whole old section. CONTRACT/notifications-alerts.md:56 has "R-Q43TG: Attention counts from the moment
the wait or report began, the 3-second settling time included; earlier attention does not", enforced by
ntfy_tests.rs::attention_before_an_alert_began_does_not_withdraw_it; R-JGNN8 (line 58) lists the withdrawal causes and
its detail mentions no attention timing. Fix: cite R-Q43TG (optionally with R-JGNN8 if the waiting/blocked premise is
also meant).

Reviewer's suggested bucket: other (misleading citation; behavior unaffected).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Quotations attributed to rule IDs whose text does not contain them.

Reviewer record `r07/f3` (finding); location: crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs:609.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Title: Quotations attributed to rule IDs whose text does not contain them.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

TLDR: In most hunks the rewrite also re-quoted the new rule's own words, but in several it swapped the citation to a
rule ID and left the old spec-lore/frozen/SPEC.md wording in quotation marks. A reader searching the cited rule for the
quoted words does not find them, and in one case the quote comes from a rule that is not cited at all. In each case the
meaning is close, so nobody is misled about behavior, but the quotes now look verbatim and are not, which undermines the
point of citing an ID.

Details (tip line numbers; the quotes were checked against each cited rule's summary bullet and detail section,
whitespace-normalized):

- row_marks_tests.rs:609-611, R-X3YRS and R-XJB4D: "changes any shield other than YOLO or asserted-YOLO to the YOLO
  shield" (R-X3YRS says "turns ... into the YOLO shield"); "retaining the launch mode and command" (R-X3YRS: "while
  keeping the launch mode and command"); "never makes the shield safer than its launch choice" is in R-P951M's detail
  (CONTRACT/session-status-row.md:353), which the block does not cite.
- row_marks_tests.rs:174-175, block cited R-C659A: "On a solid selected row, host, agent and permission marks use the
  inverse foreground while retaining their shapes." is R-AVK7G's rule (its wording now "but keep their shapes, hovers
  and accessible meanings"); the line itself is unchanged, but the hunk at 172 replaced the block's
  spec-lore/frozen/SPEC.md cite with R-C659A only, so the quote now reads as R-C659A's.
- marking_tests.rs:183-184, R-6WZNJ: "Pin (only unpinned marks), Unpin (only pinned), Mark read and Mark unread (only
  marks whose own menu offers it)"; R-6WZNJ reads "Bulk Pin applies only to unpinned marked rows, Unpin only to pinned
  ones, and Mark read/unread and Mute/Unmute only to rows whose own menus offer them" (the same file at line 769 quotes
  it correctly).
- marking_tests.rs:852, R-87FAP: "gets the ordinary action-specific not-started message, including a row engaged by its
  own question or rename" joins the summary and the detail's "A row engaged by its own question or rename also gets the
  ordinary not-started message".
- rename.rs:40-41, R-JV4T2: "including when its row is filtered out"; R-JV4T2 says "even if its row is filtered out".
- row_tests.rs:221-223, R-Y12FT: "without either a registry match or a supplied host name it shows only the directory,
  rather than inventing a local identity or a dangling separator"; R-Y12FT's detail: "With neither a registry match nor
  a supplied host name the line shows only the directory, rather than inventing ...".
- seen_tests.rs:111, R-X848T: "sets or clears the stamp directly"; the rule: "sets or clears the session's seen stamp
  directly".
- summary_tests.rs:578, R-SEM24: "the directory in the row's hover summary card"; the rule: "the directory appears in
  full in the row's hover summary card". Verify: for each, read the cited rule's `- R-XXXXX:` bullet and `### R-XXXXX`
  section. Fix: re-quote the rule's current words, drop the quotation marks for paraphrase, or add the missing ID
  (R-P951M, R-AVK7G).

Suggested bucket: other (comment accuracy only).

Confidence: confirmed.

proposed_drop: none

possible_cover: other citation groups' reviewers may report the same pattern in their files; it would batch with them.

### The New-row test's docstring no longer states the query the test types.

Reviewer record `r07/f4` (finding); location: crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs:1574.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: The docstring of enter_on_the_new_row_opens_new_named_and_closing_it_returns_focus is its spec: it said
the query was `  nightly  ` (two spaces each side), the case that shows the name is trimmed. The citation rewrite
reflowed the paragraph and collapsed the inline code to `nightly`. The test still types " nightly " (line 1583), so the
docstring now misstates its own input. This is the only line in the commit's session_list hunks where a reflow changed
text inside a code span.

before, `-/// from a's focused terminal, with ` nightly ` as the query and its row selected`; at the tip,
quick_switcher/tests.rs:1574 reads "with `nightly` as the query", while line 1583 is
`set_query(main.cx, "  nightly  ");`. Found with
`git show b77af4809c -- crates/gui/farhelm-gui/src/session_list/ | grep '^-.*[^/ ]  [^ ]'`, which matches only this
line. Fix: restore the two spaces inside the code span.

Reviewer's suggested bucket: other (docstring accuracy; the test itself is unchanged and still pins trimming).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Reset test quotes R-KD04V's words while citing other rules

Reviewer record `r08/f1` (finding); location: crates/gui/farhelm-gui/src/session_list/tests.rs:886.

Reviewer's TLDR: The docstring of the reset test justifies resetting the seen mark's memory with a quote, "Everything
else starts over", and now cites R-J5DDH and R-SWM7Z. Neither rule says that. The quote is the heading of R-KD04V
(CONTRACT/helm-connection.md:55 and :235). Before the rewrite, the comment cited the whole old section "Losing the
connection to the helm", which contained both the quote and the other rules. A reader who follows the citations will not
find the quoted text and may conclude the claim has no basis.

crates/gui/farhelm-gui/src/session_list/tests.rs:884-890 at the tip (the docstring of
a_reset_rebuilds_the_list_keeps_a_listed_selection_and_shows_a_dismissable_notice). The text reads "R-J5DDH, R-SWM7Z:
after a reset the list is rebuilt ... The seen mark's memory belonged to the old connection and starts over too
(\"Everything else starts over\") ...". R-J5DDH (CONTRACT/helm-connection.md:44/186) covers rebuilding from what the
helm reports now. R-SWM7Z (:46/197) covers the generic notice. R-KD04V (:55/235), "Everything else starts over on a
reset: open dialogs and menus, unsaved edits and half-typed launcher drafts are lost", is the source of the quote. Fix:
cite R-KD04V next to the quote, for example ("Everything else starts over", R-KD04V). Note also that R-J5DDH's own
summary ("everything the window held from the helm is discarded and rebuilt") arguably already supports the claim about
the seen mark, so citing R-J5DDH at that point would also work. Verify with python3 -B scripts/spec-for --old
'spec-lore/frozen/SPEC.md, "Losing the connection to the helm"' and the rule texts.

Reviewer's suggested bucket: other (comment citation accuracy, no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Escape-on-the-card's-question cites a file instead of R-KB8RG

Reviewer record `r08/f3` (finding); location: crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1300.

Reviewer's TLDR: The docstring of the card-is-home test says Escape on the interrupted card's question is its Cancel and
cites `CONTRACT/keyboard-focus.md` as a whole. That file holds no rule saying so. Its Escape rules cover header
questions (R-M8STH), layers (R-RPNXY) and double taps (R-REG31). The rule that applies is R-KB8RG, "Escape on an inline
question is Cancel and does not reach the owner's dialog", in crates/gui/farhelm-gui/src/prompt/CONTRACT.md:69/279.
Another card test calls the card's question inline ("The card's inline question is no layer", card_tests.rs:1038-1040).
A reader who follows the citation either finds nothing or takes R-M8STH, the header's rule, as the one that applies.

crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1298-1300 at the tip (docstring above
the_card_is_home_enter_does_nothing_and_tab_reaches_restart_then_replace). The old citation was
spec-lore/frozen/SPEC.md, "Opening and closing".
`python3 -B scripts/spec-for --old 'spec-lore/frozen/SPEC.md, "Opening and closing"'` maps it to R-YNKQ8, R-4PAGG,
R-VHSJ2, R-9K1CK, R-REG31, R-RPNXY, R-M8STH, R-DJG9G and others, none of which is about an inline question. The old text
was loose too, since frozen spec-lore/frozen/SPEC.md:4169-4171 talks about the header's questions. Fix: cite R-KB8RG.

Reviewer's suggested bucket: other (citation precision, no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### The reset-forgets-the-text-size-hold behavior cites rules that do not state it

Reviewer record `r08/f5` (finding); location: crates/gui/farhelm-gui/src/session_pane/header_tests.rs:3953.

Reviewer's TLDR: The docstring of a_reset_forgets_an_unanswered_text_size_step says "R-KG94Z, R-51HMW: a step held ahead
of the store belongs to the UI session, and a reset forgets it". Neither rule says that. R-KG94Z
(crates/gui/farhelm-gui/src/terminal/CONTRACT.md:68/179) covers the hold until the latest write's reply. R-51HMW
(crates/gui/farhelm-gui/src/store/CONTRACT.md:105/259) says only these two values are held. The old text (frozen
spec-lore/frozen/SPEC_impl.md:618-628, "The store, and how views redraw") said the sidebar's hold ends on "a reset
forgets it" and that the text size is "held the same way", so the reset rule carried over to text size. In the tree the
reset clause survives only for the sidebar, as R-TH7YZ (crates/gui/farhelm-gui/INTERNALS.md:26/132, "a reset forgets the
hold"), and R-KG94Z does not inherit it. A reader of the cited rules cannot find the behavior this test pins, and a
future change that keeps the text-size hold across a reset would break no stated rule.

header_tests.rs:3953-3957 at the tip. The nearest general support is R-PFA82 (store/CONTRACT.md, "A reset drops the UI's
async owners ... transient stores ... live under one UI-session owner, which is dropped"), which this comment does not
cite. Fix, comment side: cite R-PFA82 for the reset part. Fix, spec side (the spec groups' call): add "a reset forgets
it" to R-KG94Z, or state in R-51HMW that both holds end on a reset, the way R-TH7YZ does for the sidebar. Verify with
`python3 -B scripts/spec-for --old R-KG94Z` and `--old R-TH7YZ` and by reading the frozen text.

Reviewer's suggested bucket: other (the text size is a preference; a hold that outlives a reset is a cosmetic or
consistency issue, not data loss).

Confidence: confirmed (that the cited rules lack the claim; the spec-side gap is for the spec groups to judge).

proposed_drop: none

possible_cover: possibly the spec group that migrated spec-lore/frozen/SPEC_impl.md "The store, and how views redraw"
into R-Z9VG6/R-TH7YZ/R-KG94Z/R-51HMW.

### Citations name a rule that does not state the cited claim

Reviewer record `r08/f6` (finding); location: crates/gui/farhelm-gui/src/session.rs:267.

Reviewer's TLDR: Three comments state a rule and cite a rule ID that covers only a special case or a neighboring point,
while a different rule states the claim. A reader following the citation finds a narrower or different contract and may
conclude the stated behavior is unspecified.

(1) crates/gui/farhelm-gui/src/session.rs:265-268, docstring of listing_proves_gone: "A missing row in a truncated,
filtered or unavailable list is not evidence that the session was deleted (R-CTQCG)". R-CTQCG
(crates/farhelm-helm/src/ui_channel/CONTRACT.md:82/283) is only about the helm's one-session read of the open session on
a host whose 500-session list was cut (`selected_cut`). The general rule is R-269TH (CONTRACT/session-view.md:65/306):
"Removal detection needs a complete, unfiltered fleet reply to infer an external deletion or host removal, with one
exception for the open session". This function does not count that exception, as its docstring already notes. Fix: cite
R-269TH for the general clause, optionally with R-CTQCG for the cut case, and keep the note on the exception. (2)
crates/gui/farhelm-gui/src/settings.rs:27-32, module doc "Saving a choice", applies "(R-GP73S: a failed save restores
the last known value and shows an adjacent error)" to "Every switch here, Appearance's choice and Terminal's link
choice". R-GP73S (CONTRACT/settings-and-preferences.md:43/205) applies only to its listed settings: quick-launch naming,
frame colors, link-click behavior, trust-hint visibility, host confirmations, opt-out-on. The default for other saves is
R-ZAXXN (:36). Fix: cite R-ZAXXN with R-GP73S. (3) crates/gui/farhelm-gui/src/settings/recipe_tests.rs:901-902,
docstring of the build test: "the helm accepts it (202) and runs it on its own task (R-JXQ38: recipe builds take the
accepted form)". R-JXQ38 (crates/gui/farhelm-gui/src/store/CONTRACT.md:128/369) says how a reply settles. Its detail
lists host setup, Update, Uninstall and an environment session create as accepted work, and does not mention recipe
builds. The rule that recipe builds answer 202 is R-327ED (crates/farhelm-helm/src/tensorlake/CONTRACT.md:219/570). Fix:
cite R-327ED (and R-JXQ38 for the GUI side, if wanted).

Reviewer's suggested bucket: other (citation precision, no behavior impact).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Rewritten citations point at a neighbouring rule that does not state what the comment relies on

Reviewer record `r09/f1` (finding); location: crates/gui/farhelm-gui/src/sounds.rs:10.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Title: Rewritten citations point at a neighbouring rule that does not state what the comment relies on

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

TLDR: In a few places a reader following a rule ID to learn why the code behaves as the comment says lands on a related
rule that does not say it (or covers a different situation), while the rule that does say it exists nearby; they may
conclude the behavior is unspecified or misjudge its scope.

Details (synthesis revision: tip line numbers corrected for items 2 and 4 and each item re-verified against the rule
text; no later commit in the range touched these lines):

1. crates/gui/farhelm-gui/src/sounds.rs:10-11: StatusSounds is 'the one owner that decides when a sound plays (R-48FS7's
   notice center leaves the sounds to it)'. R-48FS7 (crates/gui/farhelm-gui/src/layers/CONTRACT.md:191, detail :856)
   only says the notice center decides when approval cards, banners and its notices are posted and withdrawn; it never
   mentions sounds. R-85PA5 (same file :198, detail :899: 'The three status sounds (chimes) are decided by the one sound
   owner (crates/gui/farhelm-gui/src/sounds.rs), not by the notice center') is the rule for this point and names this
   very file; sibling sounds/owner.rs:3 already cites it. Fix: cite R-85PA5.
2. crates/gui/farhelm-gui/src/templates/armed.rs:234-235: 'While Save as template's panel is open the prefix changes
   nothing in the launcher (R-Y78T9: "while saving a template, the chord is consumed without changing the draft")'. The
   quoted words are R-Y78T9's sentence about the ⚡ chord in an open launcher (CONTRACT/templates-quick-launch.md:38,
   detail :224-230), not about the sequence prefix this code gates. The rule for the prefix is R-B589R
   (crates/gui/farhelm-gui/src/templates/INTERNALS.md:88, detail :425: 'Beyond R-Y78T9: While Save as template's panel
   is open ... the sequence prefix arms nothing'). Fix: cite R-B589R.
3. crates/gui/farhelm-gui/src/sidebar.rs:3: the module doc's '(the resize, R-HMEQP, and the app bar, R-SJJ3S)'. R-HMEQP
   (CONTRACT/desktop-chrome-and-ui.md:67) is only 'the width is a helm preference ... written when a drag ends'; the
   resize rules the module implements are R-VJJZA (range and default), R-CG77E (reset and step), R-3WZ1J (floor),
   R-WDYX3/R-629FX (rail expansion). R-SJJ3S (:36) is the main pane's merged terminal-tabs-and-session-actions row,
   which merely aligns with the sidebar's app bar; the sidebar's own top row is R-TWR1P/R-N25GD (and the desktop
   INTERNALS rules R-Z7WHP/R-EH6F1/R-S1EJY for the app bar's contents). Fix: cite the 'Sidebar width' rules (R-VJJZA
   onward) and R-TWR1P.
4. crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:1122 (unavailable_templates_refuse_a_press_on_the_page):
   'R-Y78T9: "A missing mark or failed read shows its refusal"'. R-Y78T9's detail opens 'This applies while the session
   launcher is the only visible dialog' and the full sentence ends 'where tl: does, without opening Templates'; this
   test presses the chord on the page with no launcher open and expects New with 'Not launched. Couldn't prepare quick
   launch: busy'. R-RTA1T (crates/gui/farhelm-gui/src/templates/CONTRACT.md:67: '"Couldn't prepare quick launch:" on New
   from the page') states exactly this, and its enforced_by (:178) names this test. Fix: cite R-RTA1T. Verify each by
   reading the named rules' summary and detail.

Suggested bucket: other (comment citation accuracy; no behavior effect).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### Editor code and tests cite the initial-prompt rule R-FFS9P for how every template text field keeps invisible characters and restarts on remove-then-add; the rule's text covers only the prompt

Reviewer record `r09/f3` (finding); location: crates/gui/farhelm-gui/src/templates/editor_tests.rs:1284.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Title: Editor code and tests cite the initial-prompt rule R-FFS9P for how every template text field keeps invisible
characters and restarts on remove-then-add; the rule's text covers only the prompt

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

TLDR: The Templates editor's docs and two tests justify how every text field (name, command, model, folder) handles
invisible characters, and that removing then re-adding a field starts it afresh, by citing a rule whose text speaks only
of the initial prompt. A reader checking the spec finds no promise for those fields, so the behavior looks unspecified
and could be dropped as unneeded.

Details (synthesis revision: adds R-FFS9P's enforced_by, which reframes the defect as the rule's scope wording rather
than a mis-aimed citation alone; tip lines re-verified):

- crates/gui/farhelm-gui/src/templates/editor_tests.rs:674-676 (an_escaped_name_saves_raw_until_replaced) cites
  'R-FFS9P: "Invisible formatting is shown escaped and read-only, retaining its raw value through unrelated saves"' for
  the template's name.
- editor_tests.rs:1284-1285 (an_escaped_field_keeps_its_raw_value_until_replaced) cites the same quote 'for every text
  field, not only the name' (command, model).
- crates/gui/farhelm-gui/src/templates/editor.rs:23-27 (module doc, 'Text fields'): removing and re-adding any field
  starts from its starting value '(R-FFS9P: "removing and adding the field replaces it")', and every read-only field is
  shown escaped with its raw value saved untouched. R-FFS9P (CONTRACT/templates.md:74, detail :335-345) is titled 'The
  editor's initial prompt'; its summary and every sentence of its detail are about the prompt box ('The box grows ...';
  'removing and adding the field replaces it' reads as the prompt field). Yet its enforced_by lists
  editor_tests.rs::an_escaped_field_keeps_its_raw_value_until_replaced, the every-field test above, so the migration's
  author evidently meant the sentence editor-wide while writing it under the prompt rule. In the frozen old spec
  (spec-lore/frozen/SPEC.md:1376-1381) the sentences followed the prompt sentences in one long editor paragraph. No
  other rule at the tip states this for the name, command, model or folder: R-C4JRZ (CONTRACT/session-creation.md:77) is
  the launcher's prompt only, R-07RYQ (CONTRACT/security.md:107) only requires escaping host text, and R-MHSFN
  (CONTRACT/templates.md:93) refuses saving names and commands with such characters. So the comments cite a rule whose
  text does not state what they rely on, and the editor-wide obligation now lives only in an enforced_by link. Fix: move
  the invisible-formatting and remove-then-add sentences into a templates rule that names every editor text field (or
  widen R-FFS9P's title and summary to say so), and keep the citations; otherwise cite R-07RYQ for the escaping and call
  the raw-preserving save this module's choice.

Suggested bucket: other (citation/spec scope gap; no behavior defect shown).

Confidence: confirmed (rule text vs. comments and enforced_by, read at the tip).

proposed_drop: none

possible_cover: a spec-group reviewer of CONTRACT/templates.md may report the same narrowing.

### Rewritten citations quote old spec-lore/frozen/SPEC.md wording as if it were the cited rule's text.

Reviewer record `r10/f1` (finding); location: crates/gui/farhelm-gui/src/templates/sequence_tests.rs:123.

Reviewed commit: b77af4809c9f8861d4b31ab427ddc0b5ef5b8c43

Reviewer's TLDR: A reader who searches the cited rule for the quoted words will not find them, and may conclude the rule
changed or the citation is wrong; quoted text is presented as the spec's authoritative wording when it is the retired
spec-lore/frozen/SPEC.md wording.

b77af4809c replaced `spec-lore/frozen/SPEC.md:` with a rule ID (or a part file) but kept the quoted words verbatim.
Locations at the tip: (1) crates/gui/farhelm-gui/src/templates/sequence_tests.rs:123-124
`(R-1SFYJ: matching "uses the physical digit key, independent of the printed character")`; R-1SFYJ
(CONTRACT/templates-quick-launch.md:76) says "Number shortcuts match the physical digit key regardless of the printed
character" (sequence.rs:45 quotes it correctly). (2) sequence_tests.rs:232-233
`(R-RJXBB: the catalog "never gates Enter or decides what Enter launches")`; R-RJXBB (:524) says "Candidates and Tab are
advisory: they never gate Enter or decide what Enter launches". (3)
crates/gui/farhelm-gui/src/templates/shortcuts.rs:14-15
`R-8J3MK accepts ("a GUI save, which re-reads the bindings first, can undo ...")`; R-8J3MK (:386) says "A GUI save
re-reads the bindings first" and separately "Accepted gap: a GUI save can still undo ..."; the quoted sentence is not in
the rule. (4) crates/gui/farhelm-gui/src/terminal/attached.rs:89 and attached/tests.rs:2422
`R-X2Z4P: ... "is visible in the terminal itself"`; R-X2Z4P (CONTRACT/terminal-core.md:170, :708) says "The recovery
phase shows in the terminal with a way to retry at once". (5) attached.rs:777 and attached/tests.rs:7070
`R-WHJ9X: ... keeps "a retained terminal dimmed and inert beneath" its card`; R-WHJ9X (CONTRACT/session-view.md:195)
says "A terminal already open keeps its last screen and tab strip dimmed and inert beneath the card". (6)
attached.rs:893-894 `R-QT6HH: a viewer detached for stalling "keeps its reason", and comes back "because someone asks"`;
R-QT6HH (CONTRACT/terminal-core.md:156) says it "keeps its last screen (not live) and the reason ... comes back only
when the user asks". attached/tests.rs:1019 quotes the same rule correctly. (7) attached.rs:896-897
`R-X6VMT has a tab whose shell exits disappear "automatically and silently"`; R-X6VMT (CONTRACT/terminal-tabs.md:30)
says it "is reaped silently: it disappears as if closed". (8) attached/tests.rs:8075-8076
`R-CVZHA ... "Dismissal preserves terminal focus and sends no input to the program"`; R-CVZHA
(CONTRACT/terminal-links.md:43) says "dismissal keeps terminal focus and sends no input". (9)
crates/gui/farhelm-gui/src/terminal/set.rs:4-6 quotes `CONTRACT/terminal-tabs.md` as saying tabs "survive client
disconnects and supervisor restarts exactly like the agent terminal" and "a tab whose process exits on its own is reaped
automatically and silently"; the file says (R-W8CDF, :22) "Tabs survive client disconnects and supervisor restarts like
the agent terminal" and (R-X6VMT, :30) "A tab whose process exits on its own is reaped silently"; "exactly" and
"automatically and" appear nowhere in the file. set/tests.rs:412 repeats "... exactly like the agent terminal" under
R-W8CDF. (10) set/tests.rs:450
`R-1TMAS: a shell tab "can be closed individually, which kills that shell and its processes"`; R-1TMAS (:24) says "which
kills its shell and its processes" (wording only). (11) crates/gui/farhelm-gui/src/terminal/files/tests.rs:1197
`(R-VSRPH: it lets Farhelm open "their http(s) target" or not)`; R-VSRPH (CONTRACT/terminal-links.md:48, :214) does not
contain "their http(s) target"; the phrase is R-MMYJW's (:50, "Terminal web links open their http(s) target on click"),
so this one both misquotes and quotes the wrong rule. (12) files/tests.rs:1905-1906
`(R-9XT34: the status "appears at the top of that terminal")`; R-9XT34 (CONTRACT/file-links.md:62) says "Download status
shows at the top of that terminal". (13) moved to f2 in revision 7 (see the revision note). (14)
crates/gui/farhelm-gui/src/trash/listing/tests.rs:476-477 keeps an unattributed quote ("the trash button's tooltip tells
the user to open the trash to see why") right after an R-G5X23 citation, so it reads as R-G5X23's; the words are the old
spec-lore/frozen/SPEC.md's, and the rule that says this is R-WC0GZ (CONTRACT/checkouts-trash.md:78: "the trash button's
tooltip says to open the trash to see why"). (15) crates/gui/farhelm-gui/src/update_readout/view/tests.rs:391-392
`R-VA304: the version's hint "stays dim at rest", and "hover and keyboard focus brighten it and turn it a quarter turn"`;
R-VA304 (CONTRACT/app-updates.md:93, :417) says the check is "hinted by a dim refresh glyph" and "Hover and keyboard
focus brighten the version and the glyph and turn the glyph a quarter"; neither quoted phrase is in the rule. (16)
docs/gpui/screenshot-scenes.json:2378 (scene `app-host-settings-dialog`, title) calls the help-showing keyboard landing
"R-8JZA6's accepted gap"; R-8JZA6 (crates/gui/farhelm-gui/src/layers/CONTRACT.md:168, :748) records it as a "Known gap"
("none is built, so every keyboard landing shows help until those flows bring one"), i.e. drift to fix, not an accepted
behavior. The old text said "spec-lore/frozen/SPEC_impl.md's recorded deviation", which did not claim acceptance either.
(17) scripts/gui-e2e-smoke.py docstrings, each quoting old spec-lore/frozen/SPEC.md words under a rule ID: :692-693
`"always opens sessions and focuses its first switch" (R-7GS15)` (R-7GS15, CONTRACT/settings-and-preferences.md:59:
"always opens the Sessions section and focuses its first switch"); :800-801
`R-ZCG2R: ... "failure opens it for the step and its reason"` (R-ZCG2R, CONTRACT/hosts-provisioning.md:430: "Failure
opens the row for the step and its reason"); :1174-1176
`R-0JGEP keeps its row folded ..., while a failure "still expands the row so its step list and diagnostic remain visible in Hosts"`
(the expansion is R-7RRYK's, CONTRACT/hosts-ui.md:539-541, "Failure or an uncertain outcome expands the row so its step
list and diagnostic stay visible in Hosts"; R-0JGEP does not say it, so the quote reads as R-0JGEP's); :1320
`"including when its row is filtered out" (R-JV4T2)` (R-JV4T2, CONTRACT/desktop-chrome-and-ui.md:87: "even if its row is
filtered out"); :2237-2238 `R-13RXQ: "A setup or Update warning has its own mark and hover explanation"` (R-13RXQ,
CONTRACT/hosts-ui.md:29, :219: "has its own avatar mark and hover"; detail "The warning mark and its hover explanation
sit alongside ..."); :2380-2381 `(R-2G9MF: "Expansion is a helm preference that every client shares")` (R-2G9MF,
CONTRACT/hosts-ui.md:47: "Rail expansion is a helm preference shared by every client"). The meaning survives in every
location except (16), where 'accepted' tells a reader the help-showing landing is intended; elsewhere only the quoted
text is not the rule's. Fix: quote the rule's current words or paraphrase without quotation marks.

Reviewer's suggested bucket: other (comment accuracy only; no behavior).

Confidence: confirmed.

proposed_drop: none

possible_cover: none

### The supervisor socket test's comment says the common crate's tests spawn no processes, which is false.

Reviewer record `c12/f1` (finding); location: crates/farhelm-common/src/supervisor_socket.rs:134.

Reviewed commit: f89868bc7d5d9ce61d1a9532e757743b58472aa7

Reviewer's TLDR: A developer reading the comment on the stale-socket retry in the new common crate is told the fork race
it guards against cannot happen in this crate's test binary. Two tests in the same test binary spawn processes. A reader
who trusts the comment would misjudge why `connect_names_the_socket_and_no_remedy_when_nothing_listens` could flake
there. No product behavior changes.

At crates/farhelm-common/src/supervisor_socket.rs:129-139, the comment the move added reads "This crate's tests spawn no
processes today, so the window is closed here; the retry came with the test from the supervisor's test binary ... It
stays so a spawning test added to this crate later cannot bring that failure back." The same commit moved files.rs into
farhelm-common together with its tests, and two of those tests spawn processes in the same lib test binary.
`write_durable_sync_defeats_a_hostile_creation_time_umask` (crates/farhelm-common/src/files.rs:1229-1271) runs
`sh -c 'umask 0777 && exec <test binary> ...'`, and the shell-words dev-dependency was added to farhelm-common's
Cargo.toml for exactly that. `staged_stream_does_not_grow_memory_with_the_size_of_the_upload` (files.rs:1544-1620,
Linux) runs `Command::new(current_exe())`. Under plain `cargo test`, which runs libtest's threads in one process, these
forks can land between the socket test's `bind` and `drop`. That is the race the comment says cannot happen here. The
retry still covers it, so the test logic is sound; only the stated premise is wrong. To verify, grep farhelm-common/src
for `Command::new`. Fix: reword the comment to say the files tests re-exec the test binary, so the window is open here
too, and the retry is load-bearing rather than precautionary.

Reviewer's suggested bucket: other. This is a false code comment with no product or test-correctness consequence,
because the retry it explains is kept.

Confidence: confirmed

proposed_drop: none

possible_cover: none

### Triage notes

Ten citation reviewers (r01-r10) covered b77af4809 by path; each item below is one reviewer's record, so similar
patterns appear in several items with different locations. The reviewers judged every case comment-only. Two related
records (r02/f5, r04/f3: the commit also changed assertion message strings) were dropped with the independent drop
check's agreement.
