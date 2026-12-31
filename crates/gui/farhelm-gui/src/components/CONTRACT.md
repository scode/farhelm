+++
summary = "Components, host text and time: controls over GPUI Kit that require label, help and role; theme tokens as the only color source; dialog frames; the one owner of one-shot transitions; Kit confinement; host-supplied text as a type (one escaping element, direction isolation); the one ticker, shared clocks and clock text in the viewer's zone."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-grid-model","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-input-mapping","vendor"]
implements = ["desktop-chrome-and-ui","keyboard-focus","security","session-status-row","terminal-links","launcher-composer","launch-agent-options","templates-quick-launch","session-view","sessions-lifecycle","templates","file-links","direct-agents","attachments","terminal-core","session-creation","hosts-ui","environments-sandbox-sessions","app-updates","agent-cli-approvals","environments-recipes","launcher-flow","agent-cli-launch"]
implements_rules = ["R-RZVT2","R-JWFRY","R-DKAHM", "R-M0DN7", "R-Z8SP5", "R-35CEX", "R-GG4C8", "R-3J7J9", "R-27FD6", "R-D9SQ8", "R-SD38R", "R-WWGDW", "R-2743Q", "R-G9KB0", "R-P2EH0", "R-QH32R"]

[[owns]]
path = "crates/gui/farhelm-gui/src/host_text.rs"
tag = "move"
reason = "root file of the former host_text module, merged into components; moves under crates/gui/farhelm-gui/src/components/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/local_time_tests.rs"
tag = "move"
reason = "(from ticker) local time's tests; belong beside local_time.rs in components/ticker/"

[[owns]]
path = "crates/gui/farhelm-gui/src/local_time.rs"
tag = "move"
reason = "(from ticker) clock times are the time module's; belongs in components/ticker/local_time.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/theme.rs"
tag = "move"
reason = "theme tokens are the component layer's; belongs in components/theme.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/ticker_tests.rs"
tag = "move"
reason = "(from ticker) the ticker's tests; belong in components/ticker/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/ticker.rs"
tag = "move"
reason = "root file of the former ticker module, merged into components; moves under crates/gui/farhelm-gui/src/components/ later"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "three merged owners (component layer, host text, ticker and local time) with about 60 atomic consumer rules; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "59 rule summaries come to 6.4 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Components, host text and time

What feature code may rely on and must do when it draws controls, shows text a host wrote, animates, or shows a time.
Three owners share this module: the component layer (`crates/gui/farhelm-gui/src/components/mod.rs` and `theme.rs`),
host text (`crates/gui/farhelm-gui/src/host_text.rs`), and the ticker with local time (`ticker.rs`, `local_time.rs`).

## Summary

**Host-supplied text**

- R-7KPFS: Host-supplied text is its own type (`HostText`) from the moment it is decoded.
- R-BHA03: Only one element draws host text, escaping hidden characters and isolating direction with the escape table
  shared with the CLI, the only framework-free GUI piece the CLI shares (terminal grid content excepted). Text drawn
  with its line breaks kept has each line escaped and isolated on its own (which text, in detail).
- R-3K9DF: Host text yields only its escaped spellings, its raw value and its plain stretches to act on; an escaped
  spelling never becomes a saved value. A launcher or template editor field that R-YQCPT names shows hidden characters
  spelled out and reads each complete spelling back as its character, for as long as that rule says. A direct agent's
  prompt editor shows a completed choice ID escaped and uses the raw ID the pick records (R-51AQN). A picked agent
  command goes out by raw name (R-QHC43). A returned message goes out as shown, with hidden characters in its first
  slash word escaped. A draft with hidden characters has an escaped copy beside it. For permission choices escape the
  label instead of the ID.
- R-9KBGZ: A compared identity shows only visible (graphic) ASCII other than `<`, `(` and `)` as itself (spaces are
  escaped); its compact form is named in full.
- R-V21EK: A host value drawn alone is its own text element or a `HostSentence` of its own; where it wraps on an
  approval card it is always the sentence, as it is on a directly integrated agent's surface (R-67S0N). A `HostSentence`
  puts each host value in a left-to-right isolate, except that an approval card's prose drawn alone keeps its own
  direction inside its isolate. Wrapped rows stand in reading order, whatever the text's direction.
- R-N9C6S: Host text meets the app's words only through a `HostSentence`.
- R-95RYK: Hover help names a host value only through host sentences, drawn escaped and described escaped. A menu item's
  description has its visible line and its help, or only the fuller one where both say the same.
- R-TRNS6: A dialog title names a host value only through a host sentence, drawn and named escaped.

**The component layer**

- R-DB88V: Choice dropdowns (`Select`) and the launcher's host picker share one prefix matcher
  (`components::Typeahead`). Each caller decides which options can match and whether anything besides the pause restarts
  the typed text (R-PNDBS, R-VEBV5).
- R-NJES0: Component constructors require a label, hover help and an accessibility role.
- R-XWXS5: A constructor's visible description counts as its hover help.
- R-XY93X: Danger-tier buttons, danger menu items, Discard buttons that throw away a kept recording or unsaved edits,
  Cancel on a live recording, Stop turn when stopping would withdraw an unsent answer (even on a minimized form), and
  any other control that immediately throws away unsaved writing, a file attached to an unsent prompt or an unsent
  answer, including a choice, register as destructive for focus return from an approval card (R-EN4P4), regardless of
  label or style.
- R-1A6DV: Options driven by their owning field (`OptionRow`) never take focus.
- R-EC8PY: Launcher and quick switcher option rows keep focus on their field as the selection moves.
- R-0X2W3: A pointer control whose action its owner offers by keyboard may take no focus (today `MarkToggle`,
  `Scrollbar`, a wide reply table's side arrows and prompt setting previews).
- R-KNSJK: A region with nothing focusable gets its named tab stop from the component layer's one scroll stop. An
  approval card adds that stop only when its body overflows and the whole region doesn't scroll. Dialogs and approval
  cards keep a focused body stop until focus leaves it. If the whole approval region starts scrolling, the stop's keys
  scroll that region.
- R-2ZY9Q: Scroll stops take the region role (the status role for an upload strip, a terminal's or a direct agent's),
  the inset ring and the scroll keys, and count as text fields for macOS Tab reach. Only a reply table splits axes.
  Unmodified Left and Right pan it and the other scroll keys scroll its transcript. While an open form shows options,
  its stop gives Up, Down and Space to them (R-7Q1B1).
- R-PQ114: Scroll stops are built on `components::focus_stop`, on a focus handle the caller passes. Only a reply table's
  stop, an approval card's and a terminal's upload strip differ: a press on them doesn't take focus (detail).
- R-Q56DY: A place where focus rests uses `focus_stop`, inside an area that scrolls (R-4QMTF) if it can outgrow that
  area, or `scroll_stop_on` if it scrolls itself and may hold no control, on a handle it owns.
- R-N004A: A stop's keys are its own only while the stop itself holds focus.
- R-73S9R: A dialog's notices region supports keyboard scrolling by default. With no focusable content it gets the
  body's kind of named stop. `DialogFrame::notices_stop` overrides its name.
- R-4QMTF: Page Up/Down, Home and End scroll an enabled region from a control inside it unless the control uses the key.
  Dialog bodies and notices enable this by default. From an approval card's buttons these keys scroll the body or, when
  the whole region scrolls, that region.
- R-8AQQD: Arrows and Space stay the control's, and the keys scroll only the nearest region that takes them.
- R-D4YBF: A focused `TextInput` gets a one-shot deferred reveal in enclosing `focus::scroll_region`s only on a user
  edit, when a permission bar appears or changes above its form, or when Enter in Save as template's name field requests
  a save. Starting, revising or cancelling composition counts in a growing box and whenever it changes an escaped copy.
  Show the caret line in a growing box (bounds and fallback in detail), the whole field otherwise. Leave focus and
  subsequent manual scrolling alone.
- R-ZXHK1: Colors come only from theme tokens, and each component and each dialog frame has a golden screenshot.
- R-GN61V: One dialog frame pins the answers and scrolls the body; if those do not fit, the whole frame scrolls.
- R-AXB3B: Command dialogs share one set of parts; callers supply only text and actions.
- R-MH2DV: A long option list supplies a computed text width.
- R-PPBCM: Enter on a choice control runs the dialog's main action only when the owner hands it one
  (`components::enter_choice`).
- R-XBXJ6: The shared tab strip takes the choice controls' Enter rule through `components::on_enter_choice` when its
  owner gives it a main action, as the launcher does for its Agent and Command tabs.
- R-FD7CR: With the main action, a segment, chip or tab applies its option first. In the session launcher, an agent
  choice that raises permissions above the displayed mode (R-5RZZ4) shows the change and waits for a fresh launch action
  (R-YPHS5). Other choice controls run the action with the values shown.
- R-YPT41: Under the Enter rule a held Enter does nothing, a modified Enter goes on, and Space or a click only chooses.
- R-BN6N3: GPUI Kit is used only for `Root`, text inputs and named primitives, and only in the app crate.
- R-BB5SS: GPUI Kit's own overlays are never used, even inside the component layer.
- R-CEG08: Controls take clicks through `components::activate_on_click`.
- R-665XY: A mouse press ends when a frame draws the control disabled or busy and it stops taking clicks. No later
  release completes that press. A button marked only with `Button::refused` still takes clicks.
- R-KB6F9: Every clipboard write the app makes, and every file-contents copy started to read from a host, is counted
  through `write_clipboard` or `note_clipboard_write`, so an earlier pending file copy stands down for any newer copy.
- R-5AS7H: A shared Copy button (`copy_button`) shows and names itself "✓ Copied" for about 1.5 seconds after each
  click, without changing size. It confirms the click only for the text copied. Clipboard failures remain silent
  (R-3FK26). With `copy_button_then` the owner supplies the confirmation instead.

**Time: the ticker, one-shot transitions and clock text**

- R-YHQG8: Periodic animation ticks come at most 10 times a second and only to active windows.
- R-XNP4W: The ticker stops the animation loop while motion is reduced and restarts it when motion returns.
- R-2HHWP: One-shot deadlines fire on time regardless of window activity or motion.
- R-6JJR1: Ages use the shared 30-second clock unless the view itself holds the one-second clock for a live count. That
  handle refreshes both. Switch back if only ages remain, even in inactive windows and under reduced motion.
- R-43P5B: Counts of whole seconds use one shared one-second clock on its own loop.
- R-S3PJN: A view holds one clock handle for all its rows; a view showing an age or count draws uncached; no row or view
  runs a timer of its own.
- R-SCPF4: New code showing a count of seconds holds the one-second clock (older views excepted).
- R-7SK9F: No lint stops GUI code reading GPUI's scheduler clock outside the ticker; review holds it.
- R-3Z621: One-shot transitions bypass the ticker, one component-layer owner alone draws them, and an entrance asks for
  no frame once it ends.
- R-Y86XV: Transition callers pass no animation of their own and keep an entrance's id stable across frames.
- R-8YJCP: An inactive window gets the same one-shot transition as an active one.
- R-5EKBR: The transition owner follows the live reduced-motion preference without replaying finished entrances.
- R-MWZE0: Under reduced motion entrance and slide draw their final state at once (an entrance starts opaque and asks
  for no frame); the outline stays full color.
- R-7KSHE: GPUI's `with_animations` and `with_spring` are not used in the GUI crates.
- R-WFSDX: The quick-launch sequence pill's entrance (R-20AN9) goes through the transition owner.
- R-20AN9: The quick-launch sequence pill fades in over 200 ms at full size, without scaling, and has no entrance motion
  under reduced motion.
- R-RP3SV: A prompt setting menu fades in over 100 ms without moving its rows, and has no entrance motion under reduced
  motion.
- R-R7J8W: The launcher's permission-escalation banner slides in over 200 ms and its outline fades over 2.5 s.
- R-R29H5: The banner's slide is a layout offset, not a transform.
- R-QM4AY: Vertical scrollbars in terminals and direct agents' chats show and hide without a fade (known gap).
- R-SAQ39: Every instant the app shows as a clock time is written in the viewer's local time, with no zone named
  (surfaces in detail).
- R-Z07QC: Each instant is written with its own UTC offset, daylight saving included.
- R-RQR6E: The GUI crates never query the time zone; the desktop binary hands it in, and without one times are UTC.
- R-Z8AEY: The zone setting is read at start and again at most once a minute, from a draw.
- R-FAKFJ: Re-reading the zone never wakes an idle app.
- R-Y3VKS: A view reads the zone once per draw; tests pin their own offset.
- R-J6PT4: No lint stops a view formatting a time by hand; review holds the one local-time owner.

## Rules

### R-7KPFS: Host text is a type

Host-supplied text is its own type (`HostText`) from the moment the GUI decodes it. It has no other conversion to a
string (no `Display`, `Deref` or `AsRef<str>`), and the component layer accepts it only through the escaping element.

enforced_by:
test:crates/gui/farhelm-gui/src/host_text.rs::every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing, review

### R-BHA03: One element escapes and isolates

Beyond R-07RYQ (host text is shown escaped outside a terminal): the only element that can draw host text escapes hidden
characters and isolates text direction, using one escape table shared with the command line (`farhelm_proto::text`, in
`crates/farhelm-proto/src/text.rs`; of the GUI's framework-free pieces only this table is shared with the CLI). It
covers host-authored text shown anywhere outside the terminal, link disclosures and accessible names included.

A line feed is spelled out like any other control character unless the caller asks to keep line breaks. Callers ask only
for text that is meant to have lines, such as a failure's output, a sign-in question (R-D1FSJ), a saved post-clone
command or an approval card's long text. Each line then goes through the same table and its own isolate, and everything
else, a lone carriage return included, stays spelled out. A name, path or other one-line value shown on its own never
keeps a line break, and neither does a notice that is one sentence naming a path, since the rest could pose as a line of
the app's own. A value quoted inside a failure's output follows that output.

Exception: terminal grid content keeps its own rendering contract.

enforced_by:
test:crates/gui/farhelm-gui/src/host_text.rs::every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing,
test:crates/gui/farhelm-gui/src/host_text.rs::host_lines_escape_and_isolate_each_line_of_output,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::host_text_is_drawn_escaped,
test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_rows_host_text_is_painted_and_named_escaped,
test:crates/farhelm/src/render.rs::a_hidden_selector_in_a_cell_is_escaped_and_an_emoji_is_not, review

### R-3K9DF: Escaped to show, raw to edit

A permission completion displays the escaped label. The action retains the native ID and offer separately. Never recover
an ID by parsing the completion.

Host text yields only its escaped spellings for display and accessibility, its raw value for editing and operations, and
its plain stretches (`HostText::plain_stretches`). The two escaped spellings match except for abbreviated identities and
shortened paths, both named in full. Raw values keep their bytes, and an escaped spelling never becomes a saved value.

Two exceptions put an escaped spelling in a text field the user edits. First, a direct agent's prompt editor shows a
completed choice ID escaped and uses the raw ID the pick records (R-51AQN). Tab writes a picked agent command's name
literally, even a `<U+`. It goes out by that name. R-QHC43 excludes names that need spelling out. A message that comes
back is exactly what went out, except that a first word beginning with `/` and holding a character R-99X1Y spells out
comes back escaped and goes out as shown, since the agent can have supplied it. Typed and pasted text stays literal.
Show hidden characters anywhere in the draft in a separate escaped copy (R-67S0N). An agent can have supplied more than
the first word, and escaping an argument in the editor itself could change what the user sends. A choice is matched by
its escaped ID as well as its raw one, since setting it sends no text (R-51AQN, R-67S0N).

Second, a launcher or template editor field that R-YQCPT names shows each hidden character in its value spelled out, and
an edit reads every complete spelling in the field back as its character, one the user typed by hand, or one that stood
as text in a loaded value, included. This lasts as long as R-YQCPT says for that field. The draft, the launch and a
saved template hold the raw text, and a value nobody edited is sent or saved byte for byte, except that saving a
template trims outer whitespace from its model ID (R-FFS9P).

A plain stretch is a piece of the presentation that a finder picks out (a web address or a file path) and that the
escaping left exactly as the host wrote it, clear of every escape and touching none. It exists so a directly integrated
agent's transcript can act on a link exactly as drawn (R-Z6HX9, R-2VP7A): its text is the host's own bytes, for opening
or checking, never for drawing. A value whose spelling is not the shared escaping, such as an identity, has none.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/slash_menu.rs::permission_names_require_an_exact_unique_label_and_live_identity,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_hidden_character_pasted_into_a_field_shows_at_once_and_saves_raw,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::saving_trims_the_model_in_the_write_and_the_editor,
test:crates/gui/farhelm-gui/src/host_text.rs::every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing,
test:crates/gui/farhelm-gui/src/host_text.rs::plain_stretches_are_unescaped_host_text_clear_of_every_escape,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::typed_or_pasted_text_naming_an_agent_command_goes_out_as_written,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recalled_literal_prompt_never_takes_a_lookalikes_raw_name,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::replay_escapes_only_the_slash_word,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::a_hidden_argument_stays_visible_through_edits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::tab_writes_literal_command_names_and_escapes_choice_ids,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cleared_draft_keeps_the_users_joined_emoji,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recalled_prompt_keeps_the_users_joined_emoji_after_the_command,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_paste_over_a_completed_agent_command_goes_out_as_written,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_paste_from_another_program_over_a_written_name_ends_its_record,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::new_spells_out_the_hidden_characters_of_its_folder,
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::clone_shows_its_copied_folder_and_name_escaped_and_editable,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_spells_out_the_hidden_characters_of_its_name

### R-9KBGZ: Identities never look alike

Beyond R-ZTSHZ (compared identities never look alike): an identity the user compares (an installation or session id) has
a stricter presentation in the same notation: only visible (graphic) ASCII other than `<`, `(` and `)` shows as itself
(spaces are escaped), so no two identities look alike. Its compact form keeps the start and end of a session's bare id
without splitting an escape, is drawn short, and is named in full: its accessible text is the strict spelling of the
whole reference, as the product's From line requires.

enforced_by: test:crates/gui/farhelm-gui/src/host_text.rs::an_identity_spells_everything_but_plain_ascii,
test:crates/gui/farhelm-gui/src/host_text.rs::an_abbreviated_identity_keeps_escapes_whole_and_the_bare_suffix

### R-V21EK: Direction isolation

Direction isolation is the host-text element's too, so a right-to-left value reorders only within itself. A host value
drawn alone is its own text element or a host sentence of its own. It has to be the sentence where it wraps on an
approval card, and on a directly integrated agent's surface (R-67S0N). A host sentence (`HostSentence`) is one text
element, so it wraps between words, with each host value inside a left-to-right isolate (U+2066 … U+2069).

Wrapped rows of host text stand in reading order: the first row holds the words read first, and a right-to-left value
reorders only within each row. This holds in a host sentence and for a value drawn alone.

An approval card's commands, flags and addresses need the isolate to stay left to right whatever letter they start with.
The card's prose drawn alone (messages, names, titles and the reason an answer was refused) goes in an isolate that
takes the direction of the value's first letter (U+2068), the direction it has when drawn alone. In a left-to-right one,
the words around a file name in a Hebrew or Arabic message would trade places, and the card would say something the user
did not agree to.

enforced_by: test:crates/gui/farhelm-gui/src/host_text.rs::a_sentence_wraps_between_words_not_at_its_parts,
test:crates/gui/farhelm-gui/src/host_text.rs::a_right_to_left_host_part_reorders_only_within_its_isolate,
test:crates/gui/farhelm-gui/src/host_text.rs::a_wrapped_right_to_left_value_stays_inside_its_box,
test:crates/gui/farhelm-gui/src/host_text.rs::wrapped_right_to_left_rows_stand_in_reading_order,
test:crates/gui/farhelm-gui/src/host_text.rs::on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::every_value_that_can_wrap_is_isolated_and_read_out

### R-N9C6S: No other concatenation

Host text is never concatenated with the app's words in any other way than a host sentence.

enforced_by: review

### R-95RYK: Host values in hover help, and what a menu item's description says

Hover help may name a host value (the agent mark's, the permission shield's) only as a host sentence, or as several, one
per paragraph. The tooltip draws each through the escaping element, and the control's accessible description is the
sentences' accessible text: the same words with each host value escaped. A menu item's description also has its visible
line and leaves out help that only repeats its label or that its name already says. Of a line and a help that say the
same, only the fuller one is spoken.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::help_naming_a_host_value_draws_it_escaped_in_the_tooltip,
test:crates/gui/farhelm-gui/src/components/menu_item.rs::the_spoken_description_adds_help_that_says_something_else,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::commands_that_wait_for_a_launch_are_greyed_and_say_so

### R-TRNS6: Host values in dialog titles

A dialog's title, which is also its accessible name, may name a host value only as a host sentence (the host setup
confirmation's "Set up host · <name>"). The title draws it through the escaping element, and the dialog's accessible
name is the sentence's accessible text.

enforced_by: test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_title_that_names_a_host_value_is_drawn_and_named_escaped

### R-DB88V: Shared prefix matching

enforced_by: test:crates/gui/farhelm-gui/src/components/typeahead.rs::repeated_whole_keys_cycle_when_the_prefix_fails,
test:crates/gui/farhelm-gui/src/components/typeahead.rs::cycling_after_a_doubled_prefix_keeps_one_key,
test:crates/gui/farhelm-gui/src/components/typeahead.rs::the_longest_candidate_bounds_the_prefix,
test:crates/gui/farhelm-gui/src/components/tests/select.rs::typeahead_cycles_over_available_labels_only,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::typeahead_finds_a_host_and_escape_cancels,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::host_typeahead_prefers_a_doubled_prefix,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::host_typeahead_cycles_when_no_name_starts_with_both_letters,
review

### R-NJES0: Every control is labelled, helped and roled

Beyond R-4J7VJ (every control has hover text): component constructors require a label, hover help and an accessibility
role, so that rule is something the compiler checks. The test bridge also finds controls by role and label.

enforced_by: review

### R-XWXS5: A description is help

Beyond R-4J7VJ's exemption for row-menu items that show a description line: a constructor's visible description counts
as its hover help.

enforced_by: review

### R-XY93X: Which controls count as destructive on return from a card

Marking these controls where they are drawn lets the coordinator skip them on return from an approval card (R-EN4P4)
without a list per dialog or menu. Danger styling alone does not mark a radio option. Mark it when choosing it erases
unsaved writing, such as Custom flags. Mark Discard on the kept recording's bar and notices, in a page footer, beside a
field and in an unsaved-changes question. In Settings the question returns to Keep editing when Discard had focus
(R-BTVHC). The mark leaves the Mac Tab order alone (R-HHRNV).

This includes Cancel on a live recording, even while the microphone opens or when only the new part would be lost
(R-2P4J5). It also includes Cancel, ‹ Credentials and header Close when they immediately drop writing. A Cancel that
preserves the draft, or an exit that first asks whether to discard it, does not count on that basis. Count an unsent
choice or a file attached to an unsent prompt as well as text, even where the file alone doesn't call for a confirmation
(R-CR7XB, R-MSEN9). The mark does not add a confirmation to Stop turn.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_expiring_over_delete_returns_to_cancel,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_card_skips_discard_in_settings,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_card_returns_to_the_ssh_question_without_sending_revealing_or_cancelling,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_card_skips_controls_that_clear_an_optional_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_card_skips_decline_and_cancel_after_typing,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::card_warning_skips_unconfirmed_marked_actions,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_skips_unconfirmed_header_actions,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_protects_both_recording_and_review,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_return_skips_live_cancel,
test:crates/gui/farhelm-gui/src/session_pane/card_tests.rs::card_warning_preserves_an_attachment_on_the_recovery_card,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_card_preserves_a_choice_without_writing,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::approval_return_skips_stop_turn_with_unsent_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::stop_turn_counts_a_displaced_write_in,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_card_warning_skips_delete_in_an_edited_template,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_card_leaves_an_edited_name_neither_saved_nor_discarded,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_card_skips_both_exits_while_feedback_has_edits,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_card_keeps_the_launcher_draft,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::a_card_skips_listing_entries_that_replace_a_typed_folder,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_card_keeps_the_template_name,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_card_keeps_a_typed_template_field,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::every_departure_from_an_unsaved_draft_asks_first,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_refused_folder_stops_the_page_save_before_the_command,
test:crates/gui/farhelm-gui/src/settings/tests.rs::discard_keeps_the_restart_id_and_save_releases_it,
test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::every_way_out_asks_first_and_keep_editing_stays,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_card_skips_credential_exits_only_while_they_drop_writing,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_card_skips_remove_on_an_edited_recipe_tunnel,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_footers_discard_puts_back_what_the_host_stores,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::an_unsaved_folder_asks_before_a_close_discards_it,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::tunnels_follow_pushes_until_edited_and_freeze_on_identity_change,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_card_keeps_the_sandbox_name,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_card_skips_the_ssh_tab_after_a_refused_probe,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_card_skips_close_with_a_hidden_endpoint,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_refused_use_default_keeps_a_typed_override,
test:crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::a_sign_in_answer_alone_makes_close_and_cancel_destructive,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::hiding_an_invalid_size_restores_the_saved_fields,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::reset_waits_for_save_before_clearing_the_override,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_card_skips_discard_on_the_recording_bar_and_notice,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_never_returns_to_a_danger_menu_item,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_skips_a_danger_item_outside_the_tab_order, review

### R-1A6DV: Options driven by their field

One exception to keyboard reach per control: a list's options driven by the field that owns them (`OptionRow`; Up and
Down move the selection, Enter picks, focus stays in the field) are reached through that field and never take focus. The
next such list reuses `OptionRow`. The options of a direct agent's open form (R-7Q1B1) are worked from the form's scroll
stop, not from a field, and draw their own checked state, with the same label, hover help and role.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/option_row.rs::an_option_row_activates_on_a_click_and_never_takes_focus

### R-EC8PY: Option rows leave focus on the field

Launcher and quick switcher option rows keep keyboard focus on their field or picker button as the selection moves (the
component layer's `OptionRow`).

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/option_row.rs::an_option_row_activates_on_a_click_and_never_takes_focus

### R-0X2W3: Pointer controls the owner covers by keyboard

A second exception: a pointer control whose action its owner offers by keyboard may take no focus. A prompt setting
preview offers every action through its keyboard menu. The same exception covers three other controls.

- `MarkToggle`, a session row's status dot that marks it read or unread, which the row's menu item does by keyboard.
- `Scrollbar`, whose owner offers keyboard scrolling through the terminal's Shift+PageUp/PageDown, the same keys and the
  Transcript stop in a direct agent's chat, or a reply table's Left and Right.
- The arrows at that table's ends, which do what its Left and Right do.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/mark_toggle.rs::a_mark_toggle_takes_its_click_from_the_control_around_it_and_no_focus,
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::transcript_scrollbar_tracks_user_scrolling_without_taking_focus,
test:crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs::table_arrows_pan_without_taking_focus,
test:crates/gui/farhelm-gui/src/components/tests/scrollbar.rs::a_press_on_the_track_jumps_there_and_a_drag_follows_the_pointer,
review

### R-KNSJK: One scroll stop

A prompt setting preview leaves keyboard scrolling to its focused menu (R-W4PPP). The named tab stop R-A06TZ requires
comes from the component layer's one scroll stop. A region can use `components::scroll_stop` directly, as the permission
details in a direct agent's ask bar do. A `ScrollBox` around a card's bounded text gets the same stop whenever drawn.
`DialogFrame::scroll_stop` gives a dialog body the stop whenever the body holds no tab stop (a button counts as one).
The focus coordinator detects that during layout, so the stop follows one frame behind with one redraw, without each
dialog having to declare whether its body holds a tab stop. An approval card body with no tab stop gets one only when
the body itself overflows and the region does not scroll as a whole (R-AVDHZ). A short card adds no tab stop.

Dialogs and approval cards keep a focused body stop until focus leaves it, even when the body gains a control (R-1AA63).
The card keeps it when the body fits again or the region starts scrolling as a whole. While the whole region scrolls,
the stop's keys scroll the region.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_dialog_body_has_its_own_stop_whenever_it_holds_nothing_to_focus,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_body_stop_keeps_focus_when_the_body_gets_a_control,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::tab_reaches_a_long_links_request_details,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::request_details_keep_focus_when_the_whole_region_scrolls,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::request_details_keep_focus_when_the_link_fits,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::request_details_keep_focus_when_the_site_gains_a_stop,
test:crates/gui/farhelm-gui/src/trash/dialog/tests.rs::under_the_macos_click_rule_cancelling_returns_focus_to_the_lists_own_stop,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_labelled_box_is_a_tab_stop_with_its_role_and_every_scroll_key_scrolls_it

### R-2ZY9Q: What a scroll stop is

Scroll stops take the region role, the inset focus ring and the scroll keys (unmodified Up, Down, Page Up, Page Down,
Space, Home and End). The one exception to the role is an upload strip, a terminal's (R-QGTVP) or a direct agent's
(R-7Q1B1), which takes the status role: it holds a status, and each failure line in it is announced as it arrives
(R-R6TZG, R-EDBS2) by a live setting of its own, not by the role, which is silent. A stop that scrolls sideways
(`scroll_stop_on_axis`, for a line too wide to show) also takes Left and Right, and its other scroll keys move it
sideways. Only a reply table splits axes (`split_scroll_stop_on`). Unmodified Left and Right pan it and the other scroll
keys scroll its transcript. While an open form (R-YC4WY) shows options, Up and Down move among them and Space picks one
instead of scrolling. The page keys, Home and End still scroll. Scroll stops count as text fields for macOS's Tab reach,
so plain Tab reaches them whatever the Keyboard navigation setting.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::the_scroll_keys_scroll_a_dialog_body_through_its_stop,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_labelled_box_is_a_tab_stop_with_its_role_and_every_scroll_key_scrolls_it,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_split_stop_pans_with_left_and_right_and_scrolls_its_region_with_the_rest,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_held_space_leaves_the_options_where_they_are,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::the_strip_is_read_with_the_keyboard_from_outside_the_terminal,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_named_launch_draws_and_names_the_escaped_conversation,
review

### R-PQ114: Built on the focus stop

Scroll stops add the scroll keys to `components::focus_stop`, which supplies the ring, accessible role and name, and Tab
reach. Its caller gives it the role, ring geometry and focus handle. `components::scroll_stop` keeps the handle in
element state. `components::scroll_stop_on` takes a handle its caller owns (R-Q56DY).

A reply table's stop (`components::split_scroll_stop_on`) has the same parts, but a press on it doesn't take focus. It
counts as a press on the region around it, so clicking in a table leaves the prompt editor ready to type in. If Tab had
already focused the table, a press in it leaves focus there.

An approval card's scrolling boxes, values and body don't take focus from a press either, so a click there can't leave
focus on a card that is about to go (R-EN4P4).

A press on a terminal's upload strip doesn't take focus either, on its text or on its Copy and Dismiss buttons, which
Tab still reaches, so a click or a selection drag that starts there leaves the terminal focused. A direct agent's upload
strip takes focus as other stops do (R-7Q1B1).

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/focus_stop.rs::plain_tab_reaches_the_stop_which_shows_its_ring_role_and_name,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_press_on_a_split_stop_belongs_to_its_region,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::copy_takes_the_raw_path_and_leaves_focus_alone,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_press_on_a_card_leaves_the_keyboard_where_it_was,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::clicking_request_details_leaves_focus_alone,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_press_on_the_strip_is_one_on_the_terminal_for_focus

### R-Q56DY: Resting places own their handle

A place where focus rests that does not scroll, or that always holds a control (the session pane's interrupted card, and
the product's stopped session's card once it is built), is to use `components::focus_stop` alone, with a handle it owns,
so it can make the stop home before the stop is first drawn. If such a place can outgrow its area, the area around it
scrolls through `components::scroll_from_controls` (R-4QMTF), which also takes the page keys, Home and End while the
place itself holds focus. A place where focus rests that scrolls and may hold no control (the session pane's unavailable
card) takes the scroll stop on a handle it owns (`components::scroll_stop_on`) for the same reason.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/focus_stop.rs::a_callers_handle_made_home_before_the_stop_is_drawn_takes_focus_once_it_is,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_question_too_tall_for_the_recovery_card_keeps_its_focused_answer_in_view

### R-N004A: Keys only while focused

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::a_press_focuses_the_box_and_neither_modified_keys_nor_its_controls_scroll_it

### R-73S9R: Keyboard access to dialog notices

Every populated notices region supports keyboard scrolling. A message with no focusable content gets the same kind of
named stop as the body. A dialog can give it a more specific name with `DialogFrame::notices_stop`. Its ring reaches out
to the card's sides, since the notices sit inside the footer's padding.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::the_scroll_keys_scroll_the_notices_through_their_stop,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::plain_messages_have_a_named_stop_until_focus_leaves_it

### R-4QMTF: Scrolling from a control inside

Page Up, Page Down, Home and End scroll a region enabled through `components::scroll_from_controls` from a control
inside it. Dialog bodies and notices enable this by default. The answers to an anchored question also scroll its capped
host-value line. An approval card's buttons scroll its body, or the whole region when that scrolls instead (R-AVDHZ). In
the launcher the user can read a long failure and can scroll the sandbox question's disclosure (R-1FQYB) from Cancel.

A control keeps a key it uses itself. Text fields and tab strips keep Home and End. A multi-line box also keeps Page Up
and Page Down.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::page_keys_scroll_a_dialog_body_from_a_button_inside_it,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::end_from_allow_reveals_the_link_and_local_network_note,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_text_field_in_a_dialog_body_keeps_the_keys_it_uses,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_text_field_in_notices_keeps_the_keys_it_uses,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::page_keys_scroll_the_notices_from_an_answer_inside_them,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::the_yolo_warning_can_be_read_from_cancel_in_a_small_window

### R-8AQQD: The control keeps its arrows and Space

From a control, the arrows and Space stay the control's. Page Up, Page Down, Home and End scroll only the nearest region
that takes them and stop at its end; they never go on to scroll the containers outside it.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::page_keys_scroll_the_notices_from_an_answer_inside_them,
review

### R-D4YBF: Keeping the typing line in view

Inside a `focus::scroll_region`, a focused `TextInput` defers one reveal with `window.defer` from the render after a
user edit. That way the bounds include any wrapping, even of an escaped copy above the field (R-YC4WY). Starting,
revising or cancelling composition counts in a growing box even without an escaped copy or a committed edit. In any
field, changing the escaped copy during composition or on cancellation counts too. A newly presented or replaced
permission request above an open form can push the typing line out of view without an edit. On that draw the form also
requests a reveal after layout. In Save as template, a fresh Enter in the name field that requests a save gets one
reveal on the next draw. The pinned progress or refusal line can leave less room for the name. Clicking Save and
receiving the reply request none. The reveal moves no focus and leaves subsequent manual scrolling alone. A pointer
press, moving the caret alone, programmatic `set_text`, idle redraws and timer ticks never trigger it.

For a growing box (`Field::Area` or `Field::Composer`), pass the caret line to `focus::reveal_bounds` (R-3ZXYP). Use
Kit's documented `range_to_bounds` at the end of the selection, clamped vertically to `input_bounds()` so the outer
region doesn't scroll past a box that scrolls internally. Fall back to the input bounds if Kit returns no line. For a
single line (`Field::Line` or `Field::Row`), reveal the whole field with `focus::reveal_control`.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_growing_dialog_field_reveals_the_typing_line_until_it_scrolls_internally,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_dialog_keeps_the_users_scroll_until_the_next_edit,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_dialog_follows_composition_changes_but_not_caret_moves,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::replacing_marked_text_leaves_the_dialog_where_the_user_scrolled,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_form_follows_plain_composition_through_cancellation,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::the_form_follows_the_typing_line_across_wraps_and_shift_enter,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_wrapping_escaped_answer_keeps_the_typing_line_in_view,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::cancelling_a_composition_keeps_the_typing_line_in_view,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_long_permission_request_leaves_the_answer_in_view,
review

### R-ZXHK1: Theme tokens only

Colors come only from theme tokens (`crates/gui/farhelm-gui/src/theme.rs`). Struct-literal colors, colors parsed from
strings and GPUI Kit's palette functions cannot be banned by path and are held by review. Each component and each dialog
frame has a golden screenshot (`crates/gui/farhelm-gui/tests/goldens.txt`), whose rendered appearance the GUI golden
check verifies; whether every component and frame has a case is held by review.

enforced_by: lint:crates/gui/clippy.toml::gpui::rgb, check:scripts/check-gui-lints.py,
check:scripts/check-gui-goldens.py, review

### R-GN61V: One dialog frame

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_long_dialog_body_scrolls_and_the_answers_stay_visible,
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::a_frame_too_tall_for_the_window_scrolls_as_a_whole

### R-AXB3B: Shared command dialog parts

Command dialogs (the quick switcher and its kind) share the field's icon tile and key cap, the chips beside their
instructions, the uppercase result labels and the contents of their option rows. The caller supplies only text and
actions; the existing input handles focus and `OptionRow` handles selection.

enforced_by: review

### R-MH2DV: Long lists give a text width

A short option list can let text take the space next to the badges. A long list supplies a computed text width.

Why: to avoid shaping every label during layout probes.

enforced_by: review

### R-PPBCM: The Enter rule for choice controls

Enter on a choice control is one rule of the component layer (`components::enter_choice`). A control takes it only when
its owner hands it the dialog's main action, through an `on_enter` builder on the radio group, the checkbox, the select
and the tab strip. Without the action, every control keeps its own Enter.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/checkbox.rs::enter_on_a_checkbox_with_a_main_action_runs_it_without_toggling,
test:crates/gui/farhelm-gui/src/components/tests/radio_group.rs::space_chooses_a_focused_radio_and_enter_goes_on_to_the_owner

### R-XBXJ6: The tab strip's Enter rule

The launcher's Agent and Command tabs are the shared `components::TabStrip`, not tabs of its own, so a change to the
strip reaches them. Without a main action, as in Add Host, Enter only chooses the tab.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/enter_choice.rs::an_areas_own_tab_takes_the_enter_rule_through_the_helper,
test:crates/gui/farhelm-gui/src/components/tests/tab_strip.rs::the_tab_strip_moves_with_the_arrows_and_enter_chooses_then_launches,
review

### R-FD7CR: What Enter applies

On plain Enter a segment, chip or tab applies its option before calling the owner's main action. That lets the launcher
compare the resulting permissions with the mode shown before the press and wait for a fresh launch action on an increase
(R-YPHS5). A radio, a checkbox and a closed select run the action with the values shown.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/select.rs::enter_on_a_closed_select_with_a_main_action_runs_it_with_the_value_shown,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_shows_the_higher_permission_before_launch,
test:crates/gui/farhelm-gui/src/components/tests/tab_strip.rs::the_tab_strip_moves_with_the_arrows_and_enter_chooses_then_launches

### R-YPT41: Held, modified and other keys

Beyond R-9RDJC (a held Enter never launches): a held Enter is taken by the rule and does nothing. A modified Enter
(Shift+Enter, say) is not the rule's and goes on under the shared key rule. Space and a click only choose and never run
the main action.

enforced_by: review

### R-BN6N3: What GPUI Kit is for

GPUI Kit is used for `Root`, text inputs and named primitives (the primitives are not enumerated), and only the GPUI app
crate may depend on it.

enforced_by: check:scripts/check-crate-layering.py, review

### R-BB5SS: No Kit overlays

Kit's own overlays (dialogs, sheets, popovers, menus, notifications, tooltips) are not used anywhere, not even inside
the component layer; the layer manager draws every overlay instead.

Why: Kit moves focus internally and has its own modal, notification and popover layers, which Farhelm's lints cannot see
into.

enforced_by: lint:crates/gui/clippy.toml::gpui_component::dialog::Dialog, check:scripts/check-gui-lints.py

### R-CEG08: Clicks ignore the keyboard's click

Controls take clicks through `components::activate_on_click`, which ignores the click GPUI makes from a key.

Why: GPUI turns the release of Enter or Space on a focused element into a click when focus stayed on it from the
key-down (and also turns a held key's repeat into one), so a control that activates on key-down and on click acted twice
per press, and a held Enter that answered one question answered the next one too.

enforced_by: test:crates/gui/farhelm-gui/src/components/tests/button.rs::enter_or_space_on_a_focused_button_runs_it_once

### R-665XY: A press ends when its control stops taking clicks

The next click needs a fresh press. The vendored GPUI drops the press when an element is painted without a click,
auxiliary-click or drag listener, which is how `components::activate_on_click` draws an unavailable control. A control
that goes unavailable and back with no frame drawn between keeps its press. A button marked only with `Button::refused`
still takes clicks even though it looks unavailable (R-R6TZG).

enforced_by: test:vendor/gpui/tests/interrupted_press.rs::releasing_while_unavailable_cannot_arm_a_later_release,
test:vendor/gpui/tests/interrupted_press.rs::a_press_held_through_an_unavailable_frame_ends_there,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_moved_approval_needs_a_fresh_press_after_the_pause,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_close_needs_a_fresh_press_after_the_busy_frame

### R-KB6F9: Every app clipboard write is counted

A file contents copy reads for seconds and must not land over anything copied inside Farhelm meanwhile (R-1JGRX). It
learns of a newer copy only from the app's count of its own clipboard writes and started copies, so every clipboard
write the app makes goes through `components::write_clipboard`, which counts and writes. A write the app does not make
itself, but causes—and a file-contents copy that begins reading from a host—is counted by
`components::note_clipboard_write` instead: GPUI Kit's text fields note Copy and Cut from a capture listener only when
Kit will write, and `FileLinks::copy` notes a copy at the click before reading so a newer copy cancels an earlier
pending one even if the newer read or classification later fails. A write that skips both silently lets a pending copy
land over it.

Known gap: nothing mechanical refuses a direct `write_to_clipboard`; review does.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::a_copy_button_click_counts_as_a_clipboard_write,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_fields_copy_and_cut_count_as_clipboard_writes_only_when_they_write,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_later_clipboard_write_in_the_app_cancels_a_pending_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_cancelled_by_a_newer_copy_that_fails_says_only_that_it_was_skipped,
review

### R-5AS7H: Copy confirms in place

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::each_click_confirms_for_a_full_second_and_a_half,
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::a_new_value_under_the_same_id_is_not_confirmed,
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::a_button_with_its_own_confirmation_line_keeps_its_label,
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::copy_confirmation_keeps_each_button_in_place

### R-YHQG8: Ten ticks a second, active windows only

Periodic animation ticks come at most 10 times a second and reach only active windows, so nothing redraws on its own
more often (one-shot transitions, R-3Z621, are the exception).

Why: without it, one animating row redraws its whole list at display rate.

enforced_by:
test:crates/gui/farhelm-gui/src/ticker_tests.rs::an_animating_view_redraws_at_most_ten_times_a_second_and_not_while_inactive,
lint:crates/gui/clippy.toml::gpui::Window::request_animation_frame

### R-XNP4W: The ticker follows reduced motion

The ticker observes GPUI's live reduced-motion preference and cancels the animation loop when motion is reduced. When
motion returns, it restarts the loop if any animation handles still live.

enforced_by: test:crates/gui/farhelm-gui/src/ticker_tests.rs::a_live_motion_change_pauses_drawing_without_pausing_time,
test:crates/gui/farhelm-gui/src/ticker_tests.rs::reduced_motion_delivers_no_animation_ticks

### R-2HHWP: Deadlines are on time

One-shot deadlines (hover delay, the approval card's pause, banner expiry, copy confirmation, "still waiting"
thresholds) fire on time regardless of window activity or motion.

enforced_by:
test:crates/gui/farhelm-gui/src/ticker_tests.rs::a_deadline_fires_on_time_whatever_the_activity_and_dropping_it_cancels_it

### R-6JJR1: The 30-second age clock

The ticker reads the time of day from GPUI's scheduler, which tests advance like every other clock. One shared 30-second
clock refreshes ages in session rows, the details bar, the stopped card and direct-agent replies. A view that itself
holds the one-second clock (R-43P5B) for a live count uses that handle alone for both. When the last count goes, switch
back to the 30-second clock if ages remain. This applies in active and inactive windows under any motion setting.

Why: an age is information rather than motion, and an inactive window is often still on screen.

enforced_by:
test:crates/gui/farhelm-gui/src/ticker_tests.rs::a_clock_redraws_its_view_every_period_in_an_inactive_window_until_the_view_goes,
test:crates/gui/farhelm-gui/src/ticker_tests.rs::the_wall_clock_follows_the_executors_clock,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_inactive_surface_switches_between_one_clock_and_none

### R-43P5B: The one-second clock

Counts of whole seconds (how long a Restart has waited, a host setup's elapsed time) are read the same way, and a shared
one-second clock notifies each view that shows one on the same terms (active or inactive window, any motion setting). It
has its own loop, so a view that shows only ages is never woken every second.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recording_beside_reply_ages_shares_the_one_second_clock,
test:crates/gui/farhelm-gui/src/ticker_tests.rs::a_second_clock_redraws_its_view_every_second_in_an_inactive_window,
test:crates/gui/farhelm-gui/src/ticker_tests.rs::the_second_clock_runs_until_its_last_holder_goes_and_starts_again,
test:crates/gui/farhelm-gui/src/ticker_tests.rs::the_second_clock_and_the_age_clock_keep_separate_loops

### R-S3PJN: One handle per view, no private timers

A view holds one clock handle for all its rows. A view that draws an age or a count is drawn uncached; other views may
be cached. No row or view runs its own timer: GPUI's `BackgroundExecutor::timer`, `request_animation_frame` and
`on_next_frame` are banned in the GUI crates outside their owners (the ticker, and `prompt::when_shown`, the one-shot
signal that a frame is on screen, R-TS3VJ, R-45WFZ; the channel's watchdog and heartbeat run outside `crates/gui/` in
`crates/farhelm-helm-client`).

Why: the cache wrapper cannot see the time.

enforced_by: lint:crates/gui/clippy.toml::gpui::BackgroundExecutor::timer,
lint:crates/gui/clippy.toml::gpui::Window::on_next_frame,
test:crates/gui/farhelm-gui/src/ticker_tests.rs::a_clock_redraws_its_view_every_period_in_an_inactive_window_until_the_view_goes

### R-SCPF4: New second counts use the clock

New code that shows a count of seconds holds the one-second clock rather than building one from a chain of deadlines.

Exception: views written before that clock existed may still use such a chain until they are moved over; which views
those are is not listed.

enforced_by: review

### R-7SK9F: The scheduler clock is held by review

The wall clock itself is held by review, not by the clock bans: no lint stops GUI code from reading GPUI's scheduler
clock outside the ticker, or a view from reading the time without holding a clock handle.

enforced_by: review

### R-3Z621: One owner of one-shot transitions

One-shot transitions are the exception to R-YHQG8 and do not go through the ticker. One owner in the component layer
draws them (`components::entrance`, `setting_entrance`, `slide_down` and `outline_fade`, in
`crates/gui/farhelm-gui/src/components/transition.rs`), the only caller of GPUI's `with_animation` in the GUI crates'
own code. GPUI Kit's internals animate inside the dependency, where the bans do not reach. An entrance asks for no frame
once it ends.

enforced_by: lint:crates/gui/clippy.toml::gpui::AnimationExt::with_animation, check:scripts/check-gui-lints.py,
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::an_entrance_asks_for_no_frame_once_it_has_ended

### R-Y86XV: Callers pass no animation and keep the id

Callers of the transition owner pass no animation of their own, so none is told to repeat. A caller keeps the entrance's
id the same from frame to frame: an id that changes every frame starts a new entrance each frame, which never finishes
and asks for a frame on every display frame.

enforced_by: review

### R-8YJCP: Inactive windows get the transition too

Why: pausing it there leaves it invisible, and skipping it there would replay it when the window is activated.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::in_an_inactive_window_an_entrance_ends_on_time_and_does_not_replay_on_activation

### R-5EKBR: Transitions follow reduced motion

The transition owner follows the same live GPUI preference as the ticker and Kit, and keeps an element's animation state
through a preference change, so an entrance that already finished does not play again.

enforced_by: review

### R-MWZE0: Final state under reduced motion

Beyond R-2456G (no slide and an unfaded outline under reduced motion): the entrance and the slide draw their final state
at once (an entrance starts opaque and asks for no frame), while the outline keeps its first, full color for as long as
it is drawn.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::under_reduced_motion_an_entrance_starts_opaque_and_asks_for_no_frame,
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::under_reduced_motion_the_banner_does_not_slide,
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::under_reduced_motion_the_outline_stays

### R-7KSHE: No other GPUI animation

`with_animations` and `with_spring` have no owner: they are banned everywhere in the GUI crates.

enforced_by: lint:crates/gui/clippy.toml::gpui::AnimationExt::with_spring, check:scripts/check-gui-lints.py

### R-WFSDX: The pill's entrance

Beyond R-CST41 (the sequence pill's look): the quick-launch sequence pill's entrance (R-20AN9), a 200 ms ease-out fade,
uses the one-shot transition owner (`components::entrance`, called from
`crates/gui/farhelm-gui/src/components/sequence_pill.rs`) because the ticker cannot carry it.

Why: at ten ticks a second a 200 ms entrance is two or three frames (a jump, not a fade); a ticker handle carries no
elapsed time and needs a subscribing view; and an inactive window gets no ticks, so the entrance would sit invisible.

enforced_by: test:crates/gui/farhelm-gui/src/components/tests/transition.rs::the_entrance_curve_is_css_ease_out,
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::an_entrance_fades_in_on_the_old_curve_and_ends_at_the_elements_own_opacity

### R-20AN9: The sequence pill fades in

The quick-launch sequence pill fades in over 200 ms at its full size, once per armed sequence, and does not scale. Under
reduced motion it has no entrance motion.

Why: scaling the pill needs a GPUI patch (GPUI transforms only sprites, not quads or shadows), and stepping its text
size instead would re-lay out the text every frame and fill the glyph atlas, which never evicts.

enforced_by: test:crates/gui/farhelm-gui/src/templates/armed_tests.rs::the_pill_fades_in_once_per_sequence

### R-RP3SV: The setting menu fades in

The hover preview and the focused menu both use the one-shot transition owner (`components::setting_entrance`). Rows
take clicks at their final position from the first frame.

enforced_by: review

### R-R7J8W: The escalation banner's motions

Beyond R-2456G (the escalation banner and its motion): the launcher's permission-escalation banner uses the transition
owner for its two motions: `components::slide_down`, the banner sliding into place over 200 ms, and
`components::outline_fade`, the permission control's red outline fading over 2.5 s.

enforced_by: test:crates/gui/farhelm-gui/src/components/tests/transition.rs::the_banner_slides_down_into_place,
test:crates/gui/farhelm-gui/src/components/tests/transition.rs::the_outline_fades

### R-R29H5: The slide is a layout offset

The banner's slide is a layout offset, `top` going from -12 pixels to 0 on an element drawn `relative`, not a transform:
GPUI transforms only sprites (R-20AN9).

enforced_by: test:crates/gui/farhelm-gui/src/components/tests/transition.rs::the_banner_slides_down_into_place

### R-QM4AY: No scrollbar fade

Known gap: a scrollbar fade is a show and hide that can reverse midway, from wherever the fade has got to, which a
one-shot transition cannot express, so these scrollbars appear and go without one.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs::transcript_scrollbar_tracks_user_scrolling_without_taking_focus,
review

### R-SAQ39: Clock times are local

The surfaces: a session's last activity and start, when a credential was saved, when a snapshot or container image was
built or prepared, when a snapshot build or preparation failed, when a sandbox or container was created, an archived
checkout's times, a host's suspension, a directly integrated agent's reply timestamp hover and "None found · checked
HH:MM". Local time (`crates/gui/farhelm-gui/src/local_time.rs`) is the one place an instant becomes clock text.

enforced_by:
test:crates/gui/farhelm-gui/src/local_time_tests.rs::an_offset_moves_the_time_and_the_date_across_midnight_both_ways,
test:crates/gui/farhelm-gui/src/local_time_tests.rs::times_before_1970_land_on_their_own_day,
test:crates/gui/farhelm-gui/src/local_time_tests.rs::an_offset_across_the_end_of_february_lands_on_leap_days_only_in_leap_years,
review

### R-Z07QC: Each instant its own offset

Each instant is written with its own offset, daylight saving time included, so a time from summer shown in winter reads
as the clock read then.

enforced_by: test:crates/gui/farhelm-gui/src/local_time_tests.rs::each_instant_takes_its_own_offset_from_the_platform

### R-RQR6E: The desktop binary hands in the zone

The GUI crates do not query the platform. The desktop binary hands in the zone (`Host::time_zone` in the bootstrap, read
with the C library's `tzset` and `localtime_r` on macOS and Linux), and a GUI with no host's zone, as in every test and
the screenshot goldens, writes UTC. A platform that cannot place an instant counts as UTC.

enforced_by: test:crates/gui/farhelm-gui/src/local_time_tests.rs::a_platform_that_cannot_say_counts_as_utc,
test:crates/gui/farhelm-gui/src/local_time_tests.rs::without_the_hosts_zone_times_are_utc_until_a_test_pins_one

### R-Z8AEY: The zone is re-read at most once a minute

The platform reads its zone setting when the app starts and again at most once a minute, on a draw that finds the last
reading a minute old. Turning an instant into an offset in between reads no file.

enforced_by:
test:crates/gui/farhelm-gui/src/local_time_tests.rs::the_setting_is_read_again_on_the_first_draw_a_minute_on

### R-FAKFJ: Re-reading never wakes the app

Nothing wakes the app to read the zone: the re-read must not add a wakeup to an idle app, so a view that nothing redraws
keeps its times until it draws again (the ages' 30-second clock redraws the session list anyway).

enforced_by:
test:crates/gui/farhelm-gui/src/local_time_tests.rs::the_setting_is_read_again_on_the_first_draw_a_minute_on

### R-Y3VKS: Once per draw, pinned in tests

A view reads the zone once per draw and hands it, with the time now, to its pure helpers. Tests pin the zone with an
offset of their own and never read the machine's.

enforced_by: review

### R-J6PT4: Hand-formatted times are held by review

enforced_by: review
