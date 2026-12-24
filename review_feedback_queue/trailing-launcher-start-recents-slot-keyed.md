# Empty-field recent setups in launcher start pane remain slot-keyed (`launcher-recent-{index}`), allowing mid-press shift clicks and stale hover tooltips

Reviewed commit: d42f0bf9a615c70f135a107dec69b15bc05803f2

## TLDR

In the wide launcher's Recent list (when the search box is empty), rows are still identified by slot number rather than
by which setup they represent. If the list updates while hovering or between mouse-down and mouse-up, an Experimental
warning tooltip can linger over an unrelated setup, and releasing a click can apply whichever different setup slid into
that slot.

## Details

Bucket: `high`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Empty-field recent setups in launcher start pane remain slot-keyed (`launcher-recent-{index}`), allowing mid-press shift clicks and stale hover tooltips

Reviewer record `retired-cursor-and-experimental-labels/l2` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/launcher/view/search/start.rs:306`.

Reviewed commit: d42f0bf9a615c70f135a107dec69b15bc05803f2 Suggested bucket: high Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: In the wide launcher's Recent list (when the search box is empty), rows are still
identified by slot number rather than by which setup they represent. If the list updates while hovering or between
mouse-down and mouse-up, an Experimental warning tooltip can linger over an unrelated setup, and releasing a click can
apply whichever different setup slid into that slot. Details: Commit d42f0bf9a615c70f135a107dec69b15bc05803f2 fixed
slot-keying for typed search results (including `Row::Recent` via hashed `(entry.host, setup_key(entry))` in
`search_option_id` at crates/gui/farhelm-gui/src/launcher/view/search.rs:1014-1051 at
eb65f30ac97ace103892d916d4adaabb1ef9858b) and updated R-WHFSN in CONTRACT/launcher-composer.md:101-103 and 430-433 to
promise that a mid-press removal and redraw on a search result or empty-field template clicks no row and never reaches
the row drawn in its place. However, empty-field recent setups in
crates/gui/farhelm-gui/src/launcher/view/search/start.rs:305-306 still assign slot-index element IDs:
`let id = format!("launcher-recent-{index}");`, and pass that `id` to `OptionRow::new` at start.rs:373 (whose own
contract at crates/gui/farhelm-gui/src/components/option_row.rs:88-90 requires `id` to be stable for the item shown, not
its position, per R-SAMRN). Because `recent_rows` is recomputed live from launch history and pushed host/recipe
collections (start.rs:78, view/recents.rs:53-70), a live update while the launcher is open (e.g. launch history arriving
or refreshing after opening or reconnect per R-28N2Z, or a host/recipe update changing placement) can remove or shift
the top setup at slot 0. While the pointer rests on slot 0 (e.g., an Antigravity (ACP) experimental setup), GPUI retains
the hover state and tooltip owner under `launcher-recent-0`, leaving the removed setup's Experimental warning tooltip
over the replacement setup. Worse, if the user presses mouse-down on `launcher-recent-0` and a redraw shifts another
setup (potentially with different host, directory, agent, or YOLO permission) into slot 0 before mouse-up, GPUI
completes the click on the reused element ID `launcher-recent-0` and invokes the replacement row's `on_click` handler at
start.rs:379-383 (`launcher.take_start_choice(&key, false, window, cx)` with the replacement's `key`), violating
R-G9KB0, R-DT3YT, and R-SAMRN. Bucket note: clicking an empty-field recent row passes `keyboard = false` to
`take_start_choice`, which fills the launcher draft rather than launching immediately (start.rs:158), so the user still
confirms with Launch (and any host YOLO gate still applies); therefore bucketed as `high` rather than `highest`.
Verification: inspect start.rs:305-306 and 373-384 alongside option_row.rs:179-216 and
search_view_tests.rs::a_press_whose_template_is_removed_before_release_applies_nothing. Fix: key empty-field recent rows
by setup identity (sharing the hashed `(entry.host, setup_key(entry))` encoding from `search_option_id`, or
`SetupSource`) instead of `index`, update `R-WHFSN` to cover empty-field recent setups alongside search results and
templates, and update test/golden selectors that hardcode `launcher-recent-0`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `retired-cursor-and-experimental-labels/l2` (finding), group `retired-cursor-and-experimental-labels`, findings log
  line 9

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-search-1/f4`, `gui-launcher-search-2/f1`.

Found again in a whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`, from source only. Two reviewers
suggested `other`, because a click only fills the form and Enter is not affected (the highlight follows `SetupSource`).

Another route: open New while the chosen host's history has answered but the separately read new-environment history has
not. That answer is merged into the same list (`view/recents.rs:222-253`, `view/history.rs:308-322`) and can insert or
reorder rows. A draft edit that re-filters the rows changes them too.

The stale-choice check cannot catch this. The handler captures the key of the row drawn last, so `take_start_choice`
(`start.rs:113-135`) compares a live key with the live rows and finds it.

The GPUI premise was checked in the vendored source: the pending press is kept in element state looked up by the global
element id (`vendor/gpui/src/window.rs:5476-5493`, `vendor/gpui/src/elements/div.rs:3110-3134`), and the release takes
it from there (`div.rs:3260-3262`), so a row drawn under the old id inherits the press.

Possible cover that does not fit: R-NX2GG accepts using a control the screen still shows after its target changed, but
here the click acts on a different setup from the one pressed. R-2J825 is about moves by two input means between
controls.

Test gap: `clicking_a_withdrawn_empty_pane_recent_warns` (`recents_view_tests.rs:710-725`) clicks before any redraw. Add
a press, reorder, release test for a recent row.
