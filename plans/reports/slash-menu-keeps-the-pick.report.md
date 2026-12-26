# The slash menu keeps what you picked

## What this was about

In Farhelm's chat view, `/clear` can mean start a new conversation, run the agent's own command or resend a message.
Farhelm used to guess which you meant from the text and the agent's latest list. If you picked the agent's command, set
it aside with Ctrl+C and brought it back with Up, Enter could start a new conversation.

You initially accepted that case. The rebuild you chose the same day fixes it too. The draft remembers your pick,
including across a reconnect or a switch to another session and back. A message you sent before or dictated stays a
message until you edit its first word. Pasting the same word over it counts as an edit.

## Things you should know

- One Enter runs the highlighted command. A bare `/` starts on `/model`. An exact name wins over a longer one. Rows stay
  put while you choose. The first agent list can fill an empty section once. If a command disappears, Farhelm refuses it
  and keeps your pick, text and attachments. You can try again when it comes back.
- When the menu goes away the strip names your pick and whose it is. Escape in the menu gives up a highlight you moved
  to with the arrows. A command Tab wrote stays picked. You can edit an agent command's arguments freely.
- If the menu went away over an unfinished `/cl`, Enter reopens it where there's room and no form waiting. Escape lets
  you send the fragment. With no room, once the menu is off screen, Enter sends the fragment as text.
- Agent commands with whitespace, controls or hidden characters no longer appear in the menu. You can still type them to
  the extent the editor accepts them. I moved that change into the first PR to cover recalled commands too. In an old
  message a hidden character after a space could be part of a command name. Farhelm shows an escaped spelling alongside
  the draft so you can see it without changing your arguments. You may also see the joiner in a joined emoji there. The
  emoji itself survives. A hidden character in a leading slash word comes back escaped in the editor and goes out as
  shown.

## Open questions and possible follow-ups

I found no remaining use in the chat editor of the guesses the earlier message delivery plan removed. The issues found
during this rebuild included late settings, resizing and typing with an input method. Those were ordinary menu bugs. The
menu rule fell from 3,915 words to 829 including the summary and heading, excluding test references.

I recommend adding experimental Codex to Farhelm’s chat view next, using the host’s existing sign-in. It can use the new
draft and message handling without depending on how Antigravity starts conversations. Leave background `/clear` for a
separate decision once there’s evidence on how long a clear takes, which parts of Codex setup can be shared, and whether
Antigravity keeps mode, model and effort separate between two conversations in one process. That last check matters
because preparing another conversation could otherwise change permissions on the live one. This editor change didn't
test that.

The website's “Slash commands” section still says an unrecognized command always goes to the agent. The next docs
refresh should cover reopening a partial command and correct the older queue discard wording. This plan leaves user
documentation to that flow.

## Pull requests

- [#6812](https://github.com/scode/farhelm/pull/6812/changes) remembers which command you picked and protects recalled
  messages.
- [#6821](https://github.com/scode/farhelm/pull/6821/changes) keeps the rows still and checks the target of Enter, Tab
  and clicks.

## Checks run, reused and skipped

I ran the chat and draft tests on Linux with the test recorder and
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::|drafts::/)'`. They cover the draft kinds
across 88 combinations of input and interruptions, command withdrawal and return, partial commands, message history,
dictation, narrow panes, screen changes and input before redraw.

- First PR. All 1,043 passed at `12161124` (`273afbaf-6636-49c0-aa0a-dd985dd0fafb`). I reused that result for `3650c001`
  since only the archived decision's PR link changed. Earlier passes were `c2fed323-7c13-4f7d-a01f-3a4fccb35b61`,
  `0558a2ab-7243-4b30-b93c-21f593dfa3b4` and `43e3782f-1e27-4f3d-bffb-89334dd09177`. The focused description check
  passed (`7ca70b19-a6ac-4214-a744-ab50334d66b6`).
- Four history and menu fixtures needed correction (`d7fc6705-cdc7-4407-b4a9-224344e1445a`). All four passed on the
  exact rerun (`e9f45c19-10b1-4862-a56c-1751dca5d43d`). Two borrowed test IDs then needed longer lifetimes
  (`a081c992-9600-43c9-8906-f1a07db1ac38`).
- Second PR. I fixed a menu borrow that stopped compilation (`3a17f2c7-15aa-49d4-8c9b-2e3c107032ce`). One upload test
  expected the old order (`f12588a2-6116-483c-83ad-1d1c00eca824`). It passed with the new order
  (`888f809b-f9a0-41a1-a9f7-8390fcb9ea9f`). After one worker failure without a run ID, 1,051 passed
  (`355aa588-674f-4325-a29d-dfe3b1a47d6b`).
- I compared the GUI screenshots with `python3 scripts/check-gui-goldens.py` because the prompt strip and menu changed.
  The comparisons passed (`d1866817-dfe7-4580-8e00-014a9246d1b9`, `ab37c27a-3de7-42db-9848-d9c9b7149367`,
  `b282bcdb-dbea-4645-af38-ae5fe41b8fe4`).
- After the presentation fixes all 1,054 tests passed (`67aa84a9-2f66-4687-b505-da5c84f5c299`) and the screenshots
  matched again (`f06bd1b8-803e-4608-b87a-79cc78bc1453`) on the tree of `07293190`.
- I checked whitespace, Rust formatting, Markdown formatting on changed files except the historical archive (existing
  formatting drift), test delay rationales, changelog format, agent instructions and spec structure. No runtime skips in
  the selected tests. I skipped the workspace suite and real agents. The changes are local to the desktop editor and the
  tests drive it with controlled agent updates and screen timing.
- I reproduced a dropped paste changing a recalled message into a command with two simulated external clipboard tests
  (`1ff888fe-b0a4-44bb-9af7-b0eb5516a247`). Both passed after the fix (`f9b9a700-91fa-47af-a08f-bfc18cba4d92`). Adding
  `text_input::` to the selection above gave 1,083 passes on the first PR (`a53d2fbe-7754-4fc8-9724-8df9cb04b5bb`) and
  1,094 on the stack (`4ea5fc05-1a86-44f9-8776-583a8cb52dc3`).
- Undoing a voice instruction then reproduced the same problem (`9e0cf0c4-ccb2-4567-bf4a-483870e74e87`). The exact test
  passed after the fix (`d9295cee-09c3-497f-81e5-b5e3e822de0b`). All 1,095 selected tests passed on `df2c6a49`
  (`9b597294-b7ab-40fe-baca-7eca7a6e7081`). I reused that run after correcting a comment citation. I reused the
  screenshot comparison from `07293190` because the later edits affect how the editor handles pastes and Undo, with no
  drawing changes.

- After the wording change I reran the expanded selection on the final stack (`6eb1f22a`). All 1,095 passed
  (`12c3b375-cbc5-41b6-8b5e-0865aa96ed9d`).

### Tests retired or combined

- Pasting the same first word counts as an edit even for ordinary names. The draft tests cover this now.
  `a_paste_ends_a_written_names_record_only_inside_the_name_or_spelling_it`.
- There's no sent-name cache or guess about where an old command ended. The new tests check literal recall, escaped
  first words and the visible spelling of hidden text. `look_alike_command_names_recall_and_clear_as_themselves`,
  `look_alike_command_names_come_back_after_a_reattach_as_themselves`,
  `put_back_escapes_a_literal_look_alike_name_once`, `put_back_escapes_a_look_alike_name_that_starts_with_a_space`,
  `a_recalled_multiword_command_shows_its_whole_name_escaped`,
  `a_put_back_multiword_command_shows_its_whole_name_escaped`,
  `a_recalled_prompt_with_an_unproven_name_shows_every_hidden_character`,
  `put_back_escapes_the_whole_command_name_and_leaves_what_follows`,
  `an_unplaced_stretch_falls_back_to_its_first_word_as_shown`,
  `a_prompt_that_went_out_comes_back_with_a_record_a_cleared_draft_without`,
  `sent_prompt_records_are_bounded_and_the_newest_send_decides`.
- A command containing spaces can no longer appear as a choice in the menu.
  `an_agent_command_named_like_a_choice_keeps_what_tab_completed`,
  `tab_then_enter_on_an_agent_command_named_like_a_choice_sends_what_a_click_sends`.
- Recalls stay messages and have no menu until you edit the first word.
  `a_hidden_menu_reopened_over_a_recalled_agent_clear_still_sends_the_prompt`,
  `a_hidden_menu_refuses_an_arrow_pick_of_another_row_over_a_recalled_prompt`, `the_arrows_never_end_a_recalled_prompt`,
  `enter_on_a_row_arrowed_to_over_a_recalled_prompt_runs_that_row`,
  `a_recalled_prompts_own_row_withdrawn_unseen_still_sends_the_prompt`.
- When a command comes back the original pick works again without waiting for a new picture of the refusal.
  `a_frame_drawn_before_a_hidden_refusal_never_shows_the_pick_back`,
  `a_menu_over_a_refused_completed_command_waits_for_a_frame_showing_it`,
  `a_refused_pick_the_agent_lists_again_waits_until_it_is_shown`,
  `a_refused_agent_clear_listed_again_waits_for_a_frame_showing_it`,
  `tab_then_enter_on_a_relisted_pick_waits_for_a_frame_showing_it`,
  `a_relisted_pick_shown_only_before_its_refusal_waits_for_a_frame_after_it`.
- An agent update can no longer shrink or empty the rows under the cursor.
  `the_menu_announces_that_nothing_matches_when_the_agent_withdraws_the_last_row`,
  `down_ignores_a_frame_replaced_before_it_went_up`.
- There's no longer a swapped default or a request to choose again. The reordering test covers both Enter and Tab.
  `a_default_the_agent_swapped_before_redraw_asks_to_choose_again`,
  `tab_on_a_default_the_agent_swapped_before_redraw_asks_to_choose_again`,
  `an_edit_ends_the_note_for_a_swapped_default`, `an_arrow_ends_the_note_for_a_swapped_default`,
  `the_agent_restoring_the_seen_default_ends_its_note`,
  `a_restored_default_shown_only_before_its_refusal_waits_for_a_frame_after_it`,
  `a_default_refused_over_an_empty_menu_ends_its_note_once_the_empty_menu_is_shown_again`,
  `a_refused_default_withdrawn_at_once_never_sends_the_fragment_before_a_shown_frame`.

## Review

Opus reviewed both PRs. I addressed its findings, including how history treats two picks with different labels for the
same command, settings that arrive as you type `/model`, and clicks after the menu moves.

The independent spec reviews found issues with hidden text in old messages, picking a row that's no longer visible and
typing before a reconnect has reached the screen. Both PRs were reviewed, corrected and verified by independent delta
reviews. Before the whole-stack review, only the feedback links changed. I checked those locally and reused the test
results because the code and tests were identical.

The whole-stack review caught the dropped paste on Wayland. The first independent delta review then caught Undo of an
appended voice instruction. Both could turn a recalled `/clear` into Farhelm's command. The editor now counts only
applied edits, and Undo of the instruction leaves the original word alone. A second delta review verified that behavior.
I corrected two comments and verified the final citation locally.

Antigravity's wording review found that the notice for a missing model called it a command. I checked the replacement
locally and changed the shared notice to “The agent isn't offering that choice right now.”
