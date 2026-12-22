# Screen readers speak plain label text

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

## Goal

Much of the plain text Farhelm draws is silent to a screen reader: billing notes in Settings, the reason a tunnel could
not be allowed, a direct agent's activity line, key hints. The app gives each of these an accessible name, but the
accessibility library speaks a plain label from its _value_, and most labels have none. Each fix so far has set the
value on one label by hand, and the tests kept passing on the silent ones because they read the name.

After this work a label with a name and no value exposes its name as the text a screen reader reads, everywhere, without
the author doing anything. Tests that read a label read that same text. On approval cards, the line saying who is asking
exposes the host and the session title, as "From host: <host>" and "From session: “<title>”", not only the words "From
host" and "From session". The rows of an approval card that hold Farhelm's own words are readable too, among them what a
new Tensorlake sandbox costs and, once another plan adds them, its size and possible billed preparation.

Acceptance criteria:

- A `Role::Label` element with an accessible name and no value of its own exposes that name as its value.
- A label that sets its own value keeps it. A label with neither name nor value exposes no value.
- Elements with any other role (buttons, inputs, pickers, status regions) are unchanged: no value appears that the app
  did not set.
- Host text stays escaped in what is spoken, since the value is the already escaped name.
- A shortened transcript title inside a row that already names it is not spoken a second time.
- An approval card's From line exposes "From host: <host>" and "From session: “<title>”", or "From session: title
  unknown", without quotation marks, when the title isn't known.
- Every approval card row that holds Farhelm's own words (`Fact::Words`) exposes "<label>: <words>", for example "What
  this does: Allow creates a new Tensorlake sandbox for this session. …".
- The size and preparation rows on the card for a new Tensorlake sandbox are readable by a screen reader as soon as both
  this plan and `agent-launch-env-card-size-prepare` have landed, in either order.
- The shared test helpers return the spoken text for a label and the accessible name for everything else.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:
  > **Make screen readers speak label text by default.** Most plain labels are silent, and the tests can't tell. Item 5.
- **The maintainer's decisions** (2026-12-22):
  - The new sandbox size and billing rows on the approval card are made readable here, because the plan that adds them,
    `agent-launch-env-card-size-prepare`, leaves them silent.
  - Session titles are in quotation marks in what a screen reader gets, so a session named "title unknown" can't pass
    for Farhelm's own words.
  - Some approval text stays silent after this plan and is listed as follow-ups.
- **Repository rules**: see `## Spec compliance`.
- **Planner's choices**:
  - The default goes in the vendored GPUI core, where every `div` label passes through one function. A Farhelm wrapper
    would have to be remembered at about 88 places, which is how the gap arose.
  - It is a new patch layer, `label-value`, not an edit to an older layer. It has its own reason and can be dropped by
    itself if upstream does the same.
  - `HostSentence::with_live_value` and the hand-set values that repeat the label go away, since they would do nothing
    and would suggest that other labels still need them.
  - The fix to `HostSentence::folded_title` is included because this change would otherwise turn a silent duplicate
    label into a spoken one.
  - The approval card's From line is fixed for the same reason. Its host and title labels are named only for their
    fields, so the default alone would expose "From host" and leave out the host.
  - The card's own-words rows are fixed where all of them are drawn, not only on the sandbox card. That is the smaller
    change, and it covers the size and preparation rows whichever plan lands first, so this plan waits for nothing.

Background, evidence and rejected alternatives: `lore/2026-12-22-structural-improvement-assessment.md`, item 5. That
file is a dated record. Where it and this file differ, this file wins.

## Out of scope

- **A sweep of every screen for unnamed or silent elements**, and a check for duplicate element ids. Both were
  considered and dropped: large, and not needed for this defect.
- **Announcing changes by themselves.** A `Role::Status` element is announced as it changes only with a live setting and
  a value. Many status elements have neither. Adding live regions decides what interrupts the user, so it is separate
  work. Don't add any here, including on the two named by the queue files this plan narrows.
- **Giving roles to text that has none** (a plain string child, such as the headings "Custom approval flags" and
  "Wrapper prefix" in the launcher). Some approval text has the same gap: the approval card's host values that wrap or
  are drawn as a chip (the `Fact::Value` rows other than one-line ones, such as Recipe and a chosen title), its fixed
  notes (`approvals/card.rs`, `value` and `note`), the text inside its command, resume command, wrapper and prompt boxes
  (`long_text`: only the box's label is exposed), and the reason an answer was refused (`card`, `refusal`: an alert with
  no name), and in an agent's Add host request, who asks and the details being approved (`approvals/host_add.rs`,
  `facts`). Leave them, record them as a known gap (`R-R42A3`, see `### Must change`), and list those still silent in
  the report as follow-ups under `R-R6TZG`. Say there that whoever exposes a session's title has to put it in quotation
  marks: step 6 makes an unknown one read "Session: Title unknown", and a session can really have that title (`R-V4DS0`,
  `R-XERM0`). The one exception is step 6.
- **Adding the size and preparation rows.** `agent-launch-env-card-size-prepare` does that.
- **Rewriting every test that reads `node.label` directly.** Only the shared helper, its local copies and the tests
  named below change.
- **Any claim about VoiceOver.** The basis is the source of the accessibility library and its Linux and macOS adapters.
  Nobody has listened to it. Say so in the report.

## Implementation outline

**How it works today.** `Element::write_a11y_info` for `Div` calls `Interactivity::write_a11y_info`
(`vendor/gpui-pre/src/elements/div.rs`), which copies `aria.label` to the node's label and `aria.value` to its value,
independently. The node is made with its role before the call (`Drawable::prepaint` in
`vendor/gpui-pre/src/element.rs`), both for the real accessibility tree and for the driver record tests read, so one
change reaches both. `accesskit_consumer`'s `Node::label_comes_from_value` is true only for `Role::Label`. GPUI's own
text elements already set a value.

**1. The default (vendored core).** At the end of `Interactivity::write_a11y_info`, when `node.role()` is
`accesskit::Role::Label`, `node.value()` is `None` and the node has a label, set the value to that label. Comment why:
assistive technology reads a label's text from its value. Nothing else in the function changes.

**2. The patch layer.** Follow `vendor/README.md`, "GPUI": the tree and its patch file change together.

- Add `vendor/patches/gpui/label-value/gpui-pre-0.3.12.patch`, last in the order. It holds the `div.rs` change and the
  test below. Generate it as "Upgrading" there describes, with paths starting at the tree's root.
- `div.rs` and `tests/driver_record.rs` already carry the modification notice, so `modified-notices` doesn't change.
- In `vendor/README.md`, add the layer to the table, the bullets, the ordered `git apply` list and the sentence that
  lists Farhelm's own layers, and update the added/removed line totals.
- Check the layer: in a scratch copy of the tree, the patch reverses cleanly, and applying it again reproduces the
  checked-in tree. It is the last layer, so no other layer has to be reversed first.

**3. Remove what the default replaces (`crates/gui/farhelm-gui/src/`).**

- `host_text.rs`: delete `with_live_value`, the `live_value` field and its use in `render`. Move the still useful part
  of its docstring (why a label's words are its value) to where `render` sets the name. Update the three callers:
  `hosts.rs`, `terminal/tunnels.rs` (`consent_question`) and `launcher/view/checkout.rs` (`checkout_folder_line`).
- Drop the `aria_value` that repeats the same element's `aria_label` in `session_pane/trust_band.rs` (`copy`) and
  `approvals/card.rs` (`FactLine`, `permission` and any other label in this file whose value repeats its name), and
  correct their comments. Their live settings stay.
- Drop the same duplicate in `components/checkbox.rs`: `value_unknown` gives the control `Role::Label`, so the default
  covers it. `settings/tests.rs` already checks that value.
- Leave `settings/card.rs` (`help`) alone: it sets a value and no name, which already speaks. Leave every value on a
  role other than `Role::Label` alone.

**4. The shortened title.** `HostSentence::folded_title` in `host_text.rs` sets `Role::Label` and a name even when the
sentence is `named_by_parent`. Set them only when it is not, as `render` does. The text still draws either way.

**5. Labels whose name is now the wrong thing to read.** Fix the two named below, any other consent, warning or status
label named only for its field, and any duplicate this change makes audible. Read the `Role::Label` sites once for both,
and the places that draw a `HostSentence` inside a button, option, list item or label, since each of those is a label
too. Record what you checked in the working log. Planning found no others named only for their field.

- _The name leaves out the words the label draws_, since the name is now what is exposed. Fix the approval card's From
  line (`approvals/card.rs`, `from_line`): name the parts "From host: <host>", "From session: “<title>”" and "From
  session: title unknown". The quotation marks are the ones the card already draws. They keep a session titled "title
  unknown" from passing for Farhelm's own words (`R-V4DS0`, `R-3PVQA`). Build the first two with `HostSentence`, as the
  session ID beside them already is, so host text stays escaped. Call `.described(false)` on the host and title marks,
  because their hover help would only repeat the name. What is drawn, the hover help and Copy ID stay the same. Fix any
  other consent, warning or status label with this defect in the same way, because `R-R6TZG` covers it. List other
  labels named only for their field in the report as follow-ups, unless this change makes one worse than silence because
  its name says something untrue about what is drawn. Fix those too.
- _A nested label repeats its row._ Where a nested label repeats the name of a parent that is read as one item (a label,
  button, option or list item), use `named_by_parent` or drop the inner role. Planning found these: `taken_note` in
  `templates/checkout_name.rs`, the two answers that name a host in `approvals/card.rs` (`answer_button`), "Delete all
  on <host>" in `trash/dialog.rs`, the folder buttons in `launcher/view/browse.rs` (`browse_choice`), the options in
  `launcher/view/model_field.rs`, and the Quick launch row in `session_list/quick_switcher.rs` (`quick_row`), whose
  option name contains the nested one. Expect a few more of the same kind. Correct the comments that call these nested
  sentences labels of their own (`row_words` in `model_field.rs`, `answer_names` in `approvals/card_tests.rs`). Leave
  titles and headings inside a dialog, region, group or list alone, even when the container takes the same name:
  `R-R6TZG`'s cited test requires a dialog's title to stay a label. Leave text inside a status or alert region alone
  too, such as the launch pill's: nobody has confirmed that a screen reader reads the region's own name, so hearing it
  twice is better than losing it. A nested label that says something else (a running time beside an activity line) is
  right as it is.

**6. The approval card's own words.** In `approvals/card.rs`, `value` draws a `Fact::Words` row as a plain
`div().child(sentence_case(words))` with no id and no role, so no screen reader gets it. Give that inner element, in
both the wrapped and the chip case, the row's existing `id`, `Role::Label` and the name "<label>: <words>", with the
words as drawn. The default from step 1 supplies the value. What is drawn doesn't change. The row's key now also forms
these labels' ids, so say that in the comment on `Fact::key` in `approvals/model.rs`.

`agent-launch-env-card-size-prepare` adds the size and preparation rows. Its plan puts them in `Fact::Words`, with an
owned string, "or an owned app-wording variant". This plan doesn't wait for it:

- If it hasn't landed when you start, build and test against the rows that exist. Its rows go through the same code.
- If it has landed with `Fact::Words`, step 6 covers its rows as they are.
- If it has landed with a variant of its own, expose that one the same way.

The test for this step is written so that a new variant added later can't stay silent unnoticed (see `## PRs`).

**7. The test helper.** In `test_support.rs` add one small function that takes a `DriverNode` and returns its spoken
text: the value for `Role::Label`, the accessible name for every other role. `label(cx, id)` and `last_label(cx, id)`
both use it, and their docstrings say so. Local copies of the helper use it too: `update_readout/view/tests.rs`,
`session_list/host_rail/tests.rs`, `session_list/menu_tests.rs`, `settings/tests.rs` (`label_of`),
`settings/transfer_tests.rs` (`labels`), `hosts/tests.rs`, `hosts/menu/tests.rs`, `hosts/settings/tests.rs`,
`hosts/remove/tests.rs`, `hosts/progress/card/tests.rs`, `trash/dialog/tests.rs`, `launcher/view_tests.rs` (`name_of`,
which other launcher tests share) and `direct_agent/tests.rs` (`exposed`, which also returns the role). Never fall back
from a missing value to the name: that would hide the defect again.

If a test fails because a label has a value and no name, the new reading is the right one. If one fails because a label
now has a value where the test demanded none, find out why the test wanted that before changing it.

## Expected complexity

Small. One condition in one vendored function, one new patch file with its README entries, one two-line fix in
`folded_title`, deletions in seven GUI files, new names for two parts of the approval card's From line, a role and name
on one kind of approval card row, `named_by_parent` on about half a dozen sentences that repeat the control they sit in,
and one test helper with its copies.

- **Mechanisms extended**: GPUI's accessibility write, the vendored patch-layer process, `HostSentence`, `StatusMark`'s
  existing `described` switch.
- **New types, state, messages, saved fields**: none.
- **Modules touched**: `vendor/`, `crates/gui/farhelm-gui`, `CONTRACT/keyboard-focus.md`, `review_feedback_queue/`,
  `TODO.md`, `releasing/changelog.d/`, and `.agents/validation.md` for one sentence.
- **Most likely to grow**: the README and patch bookkeeping, and step 5 if many labels repeat their rows.

Signs that the work has exceeded this plan and must go through the complexity gate:

- The default needs a per-element opt-out, a flag, or knowledge of the parent element.
- It has to change in more than one place in GPUI, or in an accessibility adapter.
- Step 5 finds a general pattern that needs a new rule for composing rows or naming labels, or a long list of unrelated
  local fixes instead of a few (`named_by_parent` on sentences that repeat their control is expected and doesn't count).
- Something needs a live region, or a throttle on how often a label's value changes.
- Tests need a new harness, a screen sweep or a new lint to show the behavior.

## PRs

1. Bookmark `plan/screen-reader-labels/01-label-value`, title `fix: let screen readers speak plain label text`.
   - **Contains** all seven steps. The helper can't change without the default, and the deletions are safe only with it.
   - **Tests**:
     - `vendor/gpui-pre/tests/driver_record.rs`, new test `a_plain_label_exposes_its_name_unless_it_sets_a_value`: a
       named label records its name as its value, a label with its own value keeps it, a label with no name records
       none, and a named button and a named status record none. This proves the default and its limits.
     - `host_text.rs` tests: a sentence with a hidden or direction-changing character has a value equal to its escaped
       name; a shortened `folded_title` with `named_by_parent` adds no label, and without it adds one whose value is the
       whole title. This proves that spoken host text stays escaped and that rows aren't repeated.
     - `test_support.rs`, `shared_helper_tests`: the helper returns the value of a label and the name of a button. Use a
       label whose value and name differ, so reading the wrong field fails.
     - `approvals/card_tests.rs`, new test: the From line's host and title labels expose the field and its escaped
       value. Use a host and a title with a direction-changing character. A session titled "title unknown" has a
       different value from one whose title isn't known. This proves that the card says who is asking and that an
       agent's title can't pass for Farhelm's words. `an_untitled_requester_reads_as_title_unknown` now expects "From
       session: title unknown", and its docstring says so.
     - `approvals/card_tests.rs`, new test: on the drawn card for a new Tensorlake sandbox, every row that holds
       Farhelm's own words has a label whose name and value are both "<label>: <words>" (`assert_fact_label`). Take the
       rows from `model::facts` for the same action, and match on `Fact` with no wildcard arm, so that a new kind of row
       doesn't compile until someone says whether it holds Farhelm's words. Also check the whole "What this does"
       sentence as literal text and, if `agent-launch-env-card-size-prepare` has landed, the whole size and preparation
       rows. If it hasn't, the loop picks them up when it does. This proves that a screen reader user can learn what
       Allow costs. Say so in the docstring, citing `R-R6TZG` and `R-VC2HW`. Run the same loop on a card for writing a
       template with a YOLO claim, and check "Claimed YOLO: Yes" as literal text, since only template cards draw own
       words as a chip.
     - `test_support.rs`, `last_label`: its existing test uses a status, so it keeps passing; extend it to a label.
     - Existing tests that now check speech through the helper, with no new assertions: the settings idle and billing
       notes (`settings/tests.rs`, `settings/tensorlake_tests.rs`), the tunnel refusal (`approvals/tunnel_tests.rs`,
       `terminal/attached/tests.rs`), and `launcher/recents_view_tests.rs`.
     - Tests that read `node.label` directly for text named in the queue files move to the helper:
       `each_hint_strip_reads_as_one_sentence` (`session_list/quick_switcher/tests.rs`),
       `a_title_with_hidden_characters_is_also_shown_escaped` (`session_list/rename/tests.rs`),
       `launcher/restart_with_tests.rs`, and in `direct_agent/tests.rs` `a_commands_status_is_named_folded_and_open`,
       `a_request_waiting_between_turns_shows_on_the_activity_line` and `check_times`.
   - **Spec edits**: the `R-R6TZG` detail, the `R-R42A3` known gap, and `R-R6TZG` in `vendor/CONTRACT.md`'s
     `implements_rules`, since the core now decides whether a plain label's text is exposed (see `### Must change`).
   - **Changelog fragment**: `screen-reader-labels.md`, `kind: fixed`. For the user: screen readers now read notes,
     hints, warnings and status words that Farhelm drew but left silent, who is asking on an approval card, and what the
     card says in Farhelm's own words, such as that a new sandbox bills while it runs. Say in the body that this rests
     on the accessibility library's behavior and was not checked by listening to VoiceOver, and that some approval
     details, an agent's Add host request among them, are still silent.
   - **Queue files removed**, each with its `INDEX.md` line: `trailing-settings-idle-notes-missing-aria-value.md`,
     `trailing-launcher-role-label-missing-aria-value.md`, `trailing-rename-host-sentence-missing-live-value.md`,
     `trailing-quick-switcher-hints-missing-aria-value.md`, `trailing-folded-title-ignores-named-by-parent.md`.
   - **Queue files narrowed** to what remains, with their `INDEX.md` lines:
     `trailing-launcher-recent-footer-missing-live-value.md` (the two section headings have no role),
     `trailing-tunnel-consent-refusal-missing-aria-value.md` (the refusal is no longer an alert),
     `trailing-direct-agent-role-label-missing-aria-value.md` (the connecting placeholder is not announced),
     `trailing-voice-overlay-readiness-missing-aria-live.md` (readiness is not announced).
   - **Not covered, leave as they are**: `trailing-voice-notice-banner-static-label.md` (needs a live region) and
     `trailing-config-import-blocker-dup-id.md` (duplicate ids).
   - Before removing or narrowing a file, read it in full and check each element it names against the change. Follow
     `review_feedback_queue/AGENTS.md`, "Lifecycle", if an outcome is already recorded for it.
   - Removes the TODO entry.

## Validation

Read `.agents/test-evidence.md` and the applicable entries of `.agents/validation.md` first.

- The vendored GPUI core selection in `.agents/validation.md` (it includes `driver_record`). Add the label default to
  that entry's description.
- The `farhelm-gui` library tests, through the recorder. The helper is used across the crate, so run the whole library.
- Formatting and clippy for the workspace, `python -B scripts/check-test-sleeps.py`, and
  `python3 -B scripts/spec-for check`.
- Skip the screenshot goldens unless a drawn pixel could change: accessible values are not drawn. Skip supervisor, helm,
  installer and real-agent tests.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/screen-reader-labels`: find its `log.md` with
  `cargo xtask records path plan/screen-reader-labels` once you hold the claim. If it exists, read it, check it against
  the open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-screen-reader-labels-watchdog.json` in the parent directory of the checkout. Run its `check` before each
  heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- `R-R6TZG` (`CONTRACT/keyboard-focus.md`): consent, warning and status text is available to assistive technology.
- `R-07RYQ` (`CONTRACT/security.md`): host text is escaped, accessible names included. The value copies the escaped
  name.
- `R-N9C6S` and `R-V21EK` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): host text meets the app's words only
  through a `HostSentence`, and a host value drawn alone is its own element.
- `R-GMSQZ` (`vendor/INTERNALS.md`): patched GPUI crates are vendored with their patch files.
- `R-HT9A2` (`CONTRACT/sessions-lifecycle.md`): the rename editor shows an escaped view of a title that needs one.
- `R-EF4P7` (`CONTRACT/voice-dictation.md`): both microphone states are exposed as an accessible status. Unchanged here.
- `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): "Keep ticks out of live announcements (R-R6TZG)." A
  running time now has a value but must not sit in a live region.
- `R-3WY57` (`CONTRACT/direct-agents.md`): assistive technology can read what each time measures and its current value.
- `R-67S0N` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): the activity line's name leaves out the ticking
  seconds and the glyph, so its value does too.
- `R-E733N` (`CONTRACT/launcher-flow.md`) and `R-XVXMX` (`CONTRACT/environments-sandbox-sessions.md`): the launch pill's
  step message is readable but not announced as it changes, so it stays outside any live region.
- `R-1SNM2` (`CONTRACT/launch-agent-options.md`): the trust band is still announced once its hand-set value is gone.
- `R-3PVQA` (`CONTRACT/agent-cli-approvals.md`) and `R-CA3FM` (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`): the
  From line's parts stay separate, the whole title is in the accessible name, the ID is complete there, and Copy ID
  copies the raw one.
- `R-V4DS0` (`CONTRACT/agent-cli-approvals.md`): text an agent controls is labelled data, in values as in names. A real
  title is quoted in its label, and the stand-in for an unknown title is not.
- `R-FAE6X` and `R-XERM0` (`CONTRACT/agent-cli-approvals.md`): the card names the asking session and its host, and IDs
  stay distinct from titles.
- `R-VC2HW` (`CONTRACT/agent-cli-environments.md`): the sandbox card's Allow is the only creation confirmation, so what
  it costs has to be readable there.
- `R-SAMRN` (`crates/gui/farhelm-gui/INTERNALS.md`): each card row keeps its own key, which its label's id is built
  from.
- `R-GHTWC` (`CONTRACT/agent-cli-environments.md`): what the new-environment card shows. Its words are exposed
  unchanged.
- `R-6FZ3Q` (`CONTRACT/agent-cli-approvals.md`): a command launch's YOLO claim is the agent's, never Farhelm's verdict,
  so the row's label stays in the name ("Claimed YOLO: …").
- `R-NXJE0` and `R-PQBQ7` (`CONTRACT/agent-cli-approvals.md`): the card's layout and content don't change.
- `R-95RYK` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): the From line's hover help still names host values
  through host sentences.
- `R-X7A0R` (`CONTRACT/direct-agents.md`): the held agent's label and the model options still say "Experimental".
- `R-NM54E` (`CONTRACT/open-url-and-tunnels.md`): the tunnel warning's paragraphs stay readable in full and in order.
- `R-12NBF` (`SHARED/test-automation-bridge.md`): the automation bridge stays out of shipped builds. This work changes
  what the bridge reads, not where it is built.

### Must change

- `R-R6TZG`, detail, `CONTRACT/keyboard-focus.md`, PR 1. The promise in the summary does not change. Current text: "All
  consent, warning and status text shown in the desktop app is exposed to assistive technology (screen readers and
  similar). The cited tests cover one instance each: a consent question's title as its accessible name, and a status
  line announced as a status. Every other surface is checked in review." New text: "All consent, warning and status text
  shown in the desktop app is exposed to assistive technology (screen readers and similar). A plain label exposes its
  accessible name as its text unless it sets a value of its own, so a consent, warning or status label named only for
  its field does not expose what it shows. The cited tests cover that default and one instance each of a consent
  question's title as its accessible name and a status line announced as a status. Every other surface is checked in
  review." Add `test:vendor/gpui-pre/tests/driver_record.rs::a_plain_label_exposes_its_name_unless_it_sets_a_value` to
  `enforced_by`. Follows from the request.
- `R-R42A3`, detail, `CONTRACT/keyboard-focus.md`, PR 1. The summary does not change. Add to the list of known
  differences: "Some approval text reaches no assistive technology (R-R6TZG). On an approval card: host values that wrap
  or are drawn as a chip, the text inside the command, resume command, wrapper and prompt boxes (only each box's label
  is exposed), the fixed notes, and the reason an answer was refused. In an agent's Add host request: who asks and the
  details Add approves." Leave out any item you find already readable. Follows from the maintainer's decision
  (2026-12-22) to leave this text for follow-ups.
- `vendor/CONTRACT.md` manifest, PR 1. No rule text changes. Current: `implements_rules = ["R-6VHWT","R-AM5N4"]`. New:
  `implements_rules = ["R-6VHWT","R-AM5N4","R-R6TZG"]`. Without it, a GPUI upgrade that drops the layer would not be
  routed to the rule. Follows from the settled behavior.

### Concern checklist

- Wire messages, protocol versions, saved formats or field meanings: no.
- What survives a restart, or what a running session needs after an update: no.
- Installer, updater, Mac bundle or release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: no.
- Outbound connections, credentials, trust decisions or destructive actions: no. Consent text becomes audible; what each
  answer does is unchanged. Opened `CONTRACT/keyboard-focus.md`, `CONTRACT/agent-cli-approvals.md` and
  `CONTRACT/agent-cli-environments.md`.
- A per-harness or per-provider branch: no.

## Release note

No release note needed.
