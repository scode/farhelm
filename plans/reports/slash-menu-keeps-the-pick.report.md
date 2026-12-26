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

### Landing

#### What else landed

Four plans landed together in this round, this one first. The others are:

- `returned-prompt-missing-file-row` (#6823)
- `recent-agent-views` (#6818)
- `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826)

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- `ignore-remote-shell-startup-banners` (#6776, #6784, #6797 and #6800) and `tensorlake-snapshot-and-setup-follow-ups`
  (#6777, #6783 and #6802).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).

The plan on file transfers touches the same part of the chat view. In the area that shows upload messages, it added a
**Copy** button beside an uploaded file's path, a **Dismiss** button for the messages, and keys that scroll the area
from those buttons. This plan adds a scrollable copy of a draft that has hidden characters. Both plans changed the
written rule on what the Tab key visits. The landed rule keeps both changes, so both places can be reached and scrolled
with the keyboard. The plan on recent conversations, in this round, keeps the five most recent conversations connected,
counting the one on screen. A pick already survived switching away and back, and still does.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the four plans against each other and against what main gained. They found no bug in this plan's
work and nothing that needs a decision from you.

The landing changed no code of this plan. It made these changes, all in #6821:

- Two findings that still waited for triage describe problems this plan fixes, so they are removed. One was that a slash
  menu closed by a click or a session switch didn't come back. The other was that a recalled slash message showed codes
  in place of joined emoji.
- A third finding said that `/` or `/c` and Enter clears the conversation at once. It now covers only `/c`, since a bare
  `/` starts on `/model`. With `/c`, Enter still runs Farhelm's `/clear`, even if you were on the way to the agent's own
  `/compact`.
- The draft release note said that you can run a picked command as soon as the agent offers it again. It now adds that
  you may have to press Escape first (see Leftovers).

These are changes to one draft release note and to findings that wait for triage only. I checked them against the code
myself, and nobody else reviewed them.

#### What changed in the report

- "You can try again when it comes back" has an exception, described under Leftovers.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

Found by the landing's reviewers:

- If you open the slash menu while your picked command is missing, nothing is highlighted. If the agent then offers the
  command again while that menu is open, Enter and Tab do nothing and say nothing until you press Escape, or choose one
  of the listed commands instead. Nothing is sent or lost. I left it because the plan's rule keeps the open menu still
  on purpose. Nothing but the release note mentions it.
- If you type `/model`, press Escape and then Enter, the box shows `/model ` and no list of models opens, however often
  you press Enter. Editing the text opens it. Main already did this, and it is a change of behavior outside this plan,
  so I left it. Nothing tracks it.

From the report:

- The page of the website on slash commands is out of date, and so is the order of the commands on the page of keyboard
  shortcuts, which the reviewers found. Neither says that Enter can reopen the menu. Only a docs refresh may edit those
  pages, so the plan and the landing left them.
- The executor recommends adding experimental Codex to the chat view next, and leaving a background `/clear` for a later
  decision. `TODO.md` already has both in that order: Codex has a plan waiting to be executed (`direct-agent-codex`),
  and the background `/clear` is to be planned after it. You only need to act if you want a different order.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit c9127fb9. Merging gives
the commits new ids. Commit 348c726b is the version the reviewers read. After it, the landing changed only comments in
the code, rules, two draft release notes and four findings that wait for triage, so the runs on it still count.

On the test worker (Linux on arm64):

- On c9127fb9: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6538 passed, 19 are
  ignored by design (run c212ddd0-7033-4ed3-8c91-90d471f14749).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. Both had also passed on
  348c726b, with 6538 tests (run 79570152-6ea2-4c8c-ba29-89754b32a3d8).
- On 348c726b: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  c15018fc-2fe2-456e-bd3e-8de53cfc2d5f). Every step of the second passed (run d2b84c06-57bf-4688-a68a-1a2c2488f158).

On two rented cloud machines (Linux on x86_64):

- On 348c726b: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  894fcd4f-7210-487f-b6ca-f9c36026ff6a).
- On 348c726b: the unit tests of the areas the plans touch, `cargo nextest run --locked -p farhelm-gui --lib` with a
  filter; 3992 passed (run d049cd36-dc37-4e25-a86d-f40da8da172e).
- On c9127fb9 with a temporary change to one test, which does not land: the trial behind a leftover of
  `returned-prompt-missing-file-row`, a form in a very small pane beside a failed upload. It failed on the button that
  is out of view (run bad3283a-ec5b-42f0-9ae7-c323d39130e4). Three earlier attempts never got that far, because the
  trial itself was wrong (runs 3fb06a04-8ea1-45aa-89f7-2d7ffb2c74da, 4367a583-1e4d-4d13-ab96-c89942e595cd and
  dc331fe6-8104-4c41-889e-51af86b23cd3).

On the development machine, on c9127fb9, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 8 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
4aaceb34-e39d-4dd8-9da9-4e9d7e2ae3c7), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The
archive of triage decisions is left out of the formatting check, because it already fails that check on main.

Reused:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, from the last round, on
  commit 894dab9f (7928 passed, 180 are ignored by design, run 722e4c5f-7d41-4afa-a8fe-7f93f7578e60). One of those that
  passed checked nothing, because it needs zsh and the machine had none. The run still counts because main changed only
  plan files after that commit, and outside the app the four plans change only one comment in the code.

Skipped:

- A Mac, a real agent and a real screen reader. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
