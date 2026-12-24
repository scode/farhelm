# Choosing a retired container setup says nothing while the launcher's Command tab is shown

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Old setups that used the retired container option are still listed among recent setups, and choosing one is supposed to
explain why it cannot be used. If the launcher is on the Command tab, or shows a retired agent's saved launch, choosing
it does nothing at all: no launch, no change, no message.

## Details

Bucket: `other`. Nothing is lost and nothing wrong launches. Only old container setups still in history are affected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-search-3/f3`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-TWC9W asks for an explanation, which is what is missing here.

Location: `crates/gui/farhelm-gui/src/launcher/view/search/start.rs:163`

take_start_row's Err(Retired) arm (view/search/start.rs:163) puts RETIRED_CONTAINER_REASON in self.notice. That field is
drawn in one place, at the end of agent_fields (view.rs:2290-2295, 'launcher-choice-notice'). The render calls
agent_fields only for Tab::Agent (view.rs:3055-3061); command_fields (view.rs:2344) never draws it. agent_fields also
returns early, before that line, when the draft holds a retired agent (view.rs:2210-2223), as in Clone of an old Grok or
Cursor session. The side pane is drawn on both tabs (view.rs:3079-3081) and recent_rows (view/recents.rs:53) does not
look at the tab; recents_view_tests.rs::a_click_fills_and_enter_launches takes a recent setup from the Command tab. The
row is drawn enabled, since row_disabled covers only held fields, so nothing warns beforehand except the missing Enter
cap and the word 'container' in its summary.

Sequence: a history with a launch that used the retired container option; open New in the wide window; choose Command;
click that recent setup, or press Down to it and Enter. The reason is stored but not shown.

Rule: R-TWC9W (CONTRACT/environments-containers.md:173, 743) says such selections are 'dropped or refused, with an
explanation', and names a stored setup as a template or a recent setup. The same choice from a typed recent: search is
explained on either tab, because it uses search_box.refusal, drawn under the command field (view/search.rs,
command_notices), as does the strip's own stale refusal.

The tests that cover the refusal (recents_view_tests.rs::a_retired_container_setup_is_refused and
::taking_a_usable_setup_clears_the_retired_container_refusal) open New on the Agent tab with no agent, the case where
the line is drawn.

Fix: put the strip's Retired refusal in search_box.refusal like the other two paths, and test it from the Command tab.

Confidence: confirmed by source; not executed.

Possible cover: none known.
