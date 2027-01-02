+++
summary = "The layer manager and notices: the one owner of overlays (dialogs, popovers, menus, approval region, pills, cues, tooltips), the z-order ladder and link-cover check; the notice center (alone posts and withdraws banners and approval cards), the session row bell, the host rail's notices and downloads panels and status sounds."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/voice"]
wire_depends = ["crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/ui_channel","crates/farhelm-supervisor/src/service/status"]
implements = ["keyboard-focus","desktop-chrome-and-ui","agent-cli-approvals","terminal-links","file-links","notifications-alerts","notifications-notices","hosts-ui","helm-connection","launcher-flow","templates-quick-launch","session-status-row","open-url-and-tunnels","direct-agents","session-list","session-view","checkouts-trash"]
implements_rules = ["R-3J7J9","R-GP73S","R-6VHWT","R-E34JP","R-BBMQG","R-FN8KY","R-818J3","R-5YFKT","R-DYVZK","R-G7ACS","R-W9PAV","R-07RYQ","R-Q8HQG","R-PHXYW","R-ZQ22V","R-6Y7V6","R-CP3RF","R-FYHV7","R-RY0KN","R-EDBS2","R-632BV","R-S3ZQR","R-Z6GFB","R-N3XXK","R-9V9W1","R-G5AX6","R-74JV4","R-7KJS4"]

[[owns]]
path = "crates/gui/farhelm-gui/src/layers_tests.rs"
tag = "move"
reason = "the layer manager's tests; belong in layers/tests.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/layers.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/notices_bell.rs"
tag = "move"
reason = "(from notices) the session row's notification bell; belongs in layers/notices/bell.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/notices_bell/tests.rs"
tag = "move"
reason = "(from notices) the bell's tests; move with notices_bell.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/notices.rs"
tag = "move"
reason = "root file of the former notices module, merged into layers; moves under crates/gui/farhelm-gui/src/layers/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/rail_notices.rs"
tag = "move"
reason = "(from notices) the host rail's notices bell and panel; belongs in layers/notices/rail.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/rail_notices/tests.rs"
tag = "move"
reason = "(from notices) rail notices' tests; move with rail_notices.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/sounds.rs"
tag = "move"
reason = "(from notices) status sounds; belongs in layers/notices/sounds/"

[[owns]]
path = "crates/gui/farhelm-gui/src/sounds/owner.rs"
tag = "move"
reason = "(from notices) status sounds; move with sounds.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/sounds/owner/tests.rs"
tag = "move"
reason = "(from notices) status sounds' tests; move with sounds.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/sounds/rules.rs"
tag = "move"
reason = "(from notices) status sounds; move with sounds.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/sounds/synth.rs"
tag = "move"
reason = "(from notices) status sounds; move with sounds.rs"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "two foundations (layer manager, notice center) with about 70 atomic consumer-facing rules; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "85 rule summaries come to 9.0 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Layers and notices

What feature code may rely on and must do when it draws anything above the window's ordinary content, or posts a notice.
Two owners share this module: the layer manager (`crates/gui/farhelm-gui/src/layers.rs` and `layers/`), the one owner of
the dialog slot, the popover stack, the approval region, the pill slots, attention cues and tooltips; and the notice
center (`crates/gui/farhelm-gui/src/notices.rs`), with the notification surfaces that sit beside it (the session row
bell, the host rail's notices and downloads panels, status sounds).

## Summary

**Overlays and how they close**

- R-3G09N: Only the layer manager draws overlays; GPUI's and GPUI Kit's overlay APIs are banned elsewhere, the component
  layer included.
- R-B73XR: GPUI Kit Input's built-in right-click menu is disabled, so text fields have no context menu.
- R-MRDFC: An overlay placed against page content (popover, menu, anchored question, cue, tooltip, pill) is anchored to
  an element, never to coordinates alone. Pointer menus stay at their opening point, anchored to the row's ⋯ button for
  sidebar menus and to the live link occurrence for a transcript web menu. Dialogs and the launch pill are placed
  against the window.
- R-X7RG1: Armed keyboard capture takes Escape first. An Escape caught by R-XBPQ5 after a rejected or stray move closes
  nothing. Otherwise, while a focus-taking layer is open, Escape closes only the topmost layer (a never-focus popover
  over it closes alone first, R-RWZ0K), unless the topmost layer's dismissal hook prevents it or focus is on an approval
  card, which returns focus instead (R-P1QYF). With no focus-taking layer, an Escape that the half-second after-close
  guard takes goes nowhere and closes nothing (R-B6QNX, R-REG31). A menu that closed itself can arm it too. Any other
  plain Escape goes to active dictation first. If dictation is inactive, a focused approval card returns focus
  (R-P1QYF). Otherwise a focused terminal keeps it unless dictation consumes the key under R-6VHWT (exceptions in
  detail).
- R-DBKX9: The topmost layer's dismissal hook decides each dismissal; an editor with a save in flight or an unsaved
  draft stays (an unsaved draft asks first). Rename, including group and quick-launch naming, can dismiss an unsaved
  name without asking when no save is in flight.
- R-6E7NY: A question drawn inline in a dialog takes Escape first while focus is in it, as its Cancel.
- R-KB711: A dialog's Close control goes through the dismissal hook; a popover's outside press (unlike a dismissible
  dialog's veil) and closes by opener, anchor/subject loss, or reset do not.
- R-H223C: Only dialogs that opt in dismiss on a backdrop press, through Escape’s dismissal hook. Window title-bar input
  never counts as a backdrop press.
- R-9VHNH: Dialogs are centered, or near the window's top when the opener asks.
- R-SH3DN: An overlay closes when its subject is gone, not when it moves.
- R-7W585: Auto-closing a menu that opted in (`layers::close_auto`: its items, header or offers changed, the attention
  list above it changed (R-M37S7), or its anchor or subject went) returns focus without asking its dismissal hook. When
  no focus-taking layer stays open, it also makes the after-close guard take unmodified Enter as well as Escape on their
  way to a session, timed from the close (R-REG31, R-B6QNX). No other close holds back a fresh Enter. A close made with
  Escape arms the Escape guard as before.
- R-Z0P6X: A popover is as wide as its content, or exactly its anchor's width when the opener asks.
- R-JARBF: A popover placed above its anchor flips below only when it does not fit above but fits below, unless its
  opener caps it to the room above: then it never flips, its content must shrink to that room, and it is not drawn where
  even the opener's least height does not fit.
- R-RWZ0K: A popover opened as never-focus takes no focus, traps no Tab, returns no focus, and closes alone.
- R-9B0KF: Closing a layer closes the layers opened from it (exceptions in detail).
- R-X9JFN: The launcher's floating lists, a direct agent's slash-command menu and prompt setting previews, and the
  terminal's overlays on a zero-size anchor use never-focus popovers; "the topmost layer" in the focus rules means the
  topmost layer that holds focus.
- R-G5V54: One popover lets the pointer through (the drag-copy notice): only its × takes input, and neither Escape nor
  an outside press closes it.
- R-6Z885: A popover may take focus without trapping Tab (list panels such as tunnels, notifications and downloads);
  leaving it closes it.
- R-HW2AY: A tab-through popover holds the keyboard but is neither a Tab trap nor the topmost modal.
- R-PCB77: Whether a click on a dialog's empty space keeps focus on the control in use is a per-dialog property.
- R-PKRA3: A link disclosure is covered when a later-drawn mouse-blocking hitbox or a display-only surface painted above
  floating popovers (sequence pill, launch pill, tooltip) overlaps it; pass-through popovers do not count.
- R-2B4KQ: The raised refusal line and the drag-copy notice stay off the disclosure panel.
- R-35JH4: Things the user did not start never open a layer over what they are doing.
- R-6MZVY: The initial announcement batch opens on a UI-session-start mark and waits if the user acts first; the upgrade
  highlights check uses that mark with no batch, or a fresh one when the user dismisses the batch.
- R-56JNK: A hover-opened submenu starts without focus and gets the keyboard when the pointer or a key enters it.
- R-PQ8Y1: Hover replaces a submenu only from its parent while the submenu is the top usable layer.
- R-RC5MA: A key activates a command under pointer-moved focus only once the highlight is on screen.
- R-D2GV0: After every test step every open popover's anchor was drawn and a never-focus popover holds no focus.

**Display-only slots and the z-order**

- R-00MG6: The sequence pill is drawn above every layer without being one.
- R-FQ0R9: A pill is display only: a press on it reaches what it covers.
- R-TP5EW: A pill opens no layer and is not counted by `any_open`, Tab's trap, focus recovery or Escape.
- R-JF74J: The sequence pill sits on an anchor element and goes when hidden, on a reset, or when its anchor is not
  drawn.
- R-8WQ97: Sequence pill and launch pill have separate slots, each hidden only through the id its show returned. A Cmd+N
  refusal can replace "Started" but never launch progress or a host wake.
- R-T05PQ: The launch pill is unanchored, centered 20 px above the window's bottom and 20 px from its sides.
- R-FV5SS: A third slot raises a terminal's or direct-agent transcript's refused-link explanation above the approval
  cards.
- R-GZTRS: Each window draws in one bottom-to-top order, the z-order ladder, and a new slot gets a rung on it first; a
  raised link refusal drops below the layers while a layer holds the keyboard (rungs in detail).

**The approval region and the raised warning**

- R-YNWCW: The approval region is drawn above every dialog and popover but a raised one, takes presses, and can hold
  keyboard focus.
- R-0FVHQ: The approvals feature installs the region once per window; it is not a layer.
- R-8JN3P: The region's view occludes what it draws and draws nothing with a size or listener when empty.
- R-EN4P4: Approval cards over a dialog keep their presses and any focus already on them. A press on a card leaves focus
  where it was. Over a dialog or menu, Tab from a card stays in the approval region or goes into a raised tunnel
  warning. When Escape leaves the cards, a focused card control goes away without focus moving to another card
  (R-613A0), or a layer opened from a focused card control closes after that card has gone, focus returns to the topmost
  open dialog or menu, or with none open to where the user came from or home, never to a destructive control (detail).
  When a return skips an editor’s discard action, focus lands on a field or neutral control where Enter neither submits
  nor discards edits. On a page fallback from a card or its dialog or warning, keep the editor’s neutral return if
  available. Otherwise, with a missing or skipped control in chat, use the neutral question frame for a question the
  user took up, or the transcript for a draft or untouched open question. Provide a neutral target for the group
  containing Stop turn outside the form frame too, even when the only answer is a choice. When a dialog or warning
  opened from a card closes over a confirmation or menu, follow the same safe order (including R-BTVHC for inline
  questions), even if the card remains or never held focus, however opened or closed (R-DK175). For any card dialog or
  warning, including Add host, its setup confirmation and a reopened Add host, also protect returns to controls that
  discard work, withdraw unsent answers, cancel live dictation or delete a kept recording in an editor or on the page.
  Apply the page fallback when the prior control disappears, including on the first frame after closing.
- R-P1QYF: Escape on an approval card returns focus to where the user came from, or to a safe control or home when that
  is gone or destructive (R-EN4P4), without answering a card or closing a layer behind it. Without a focus-taking layer,
  active dictation still takes Escape first (R-X7RG1).
- R-B9746: A view reading `drawn_bounds` picks its anchor from its own state, not from `None`.
- R-B0G0D: A card's hitbox covers a link disclosure; the raised refusal may cover the card's top.
- R-4PRNS: The tunnel warning's box is raised above the approval region however it was asked.
- R-JTDP4: The raised warning's veil stays under the approval cards.
- R-Z5KZB: Every layer opened over the raised one goes above the region with it, whole.
- R-PB8A8: While a layer opened over the raised warning is up, the approval cards are not usable (known gap against
  R-1Q5TH: the UI is behind, R-R42A3).
- R-XNZ0F: No other opener raises its layer.
- R-YXHDK: The layer manager's popover and anchored cards occlude, so presses do not pass through them.

**Hover and focus help**

- R-F4JWS: One tooltip shows at a time.
- R-T3YQ8: With nested hover help, the innermost control under the pointer shows its help.
- R-AVV1M: Short help is one line of wording on a card at most 280 px wide, cut at eight lines.
- R-VVCRW: Help whose closing sentences matter is drawn in paragraphs at most 440 px wide, with a blank line between
  paragraphs and no line clamp.
- R-GQFTN: Card help draws a caller's view on a fixed-width card with caller-supplied accessible words.
- R-FJ226: A costly card help view is made when the tooltip shows and dropped when it hides.
- R-KYSGE: A re-render refreshes a hovered control's help but never makes the view or changes a showing tooltip, except
  that a control drawn without help loses it (detail).
- R-AXZPT: Hover help also shows when the keyboard moves focus onto a control, after the same delay.
- R-EN0DJ: A press on an unavailable (disabled or busy) shared control with hover help shows that help at once, or keeps
  it if it already shows, as pointer help. Any other press puts help away.
- R-MJM9P: Escape with no layer open, or a press, puts focus help away until focus next lands (except an Escape
  swallowed by the after-close guard or taken by active dictation or by a direct-agent prompt editor or its form's
  buttons, R-X7RG1, and a press on the unavailable control whose help shows, which keeps it as pointer help, R-EN0DJ).
- R-42WBP: Pointer and focus share one tooltip and the latest call wins.
- R-GXHZE: Focus and hover help use the same placement; keyboard help uses the control's own stop.
- R-8JZA6: Every keyboard focus landing shows help; a quiet landing (ring without help) is not built (known gap).
- R-D37B0: Pointer help stays up when the window loses focus (known gap); focus help goes.
- R-S87Y5: No cached view holds a control with hover help unless it re-renders when that help shows.
- R-FF25S: A pointer moving inside a control restarts its help's 300 ms wait.

**Beside help edges**

- R-MGBQ4: Menu help uses the topmost containing popover; in the page the smallest in-tree edge wins.
- R-EEJDD: The host rail registers a full-height edge following its expanded or collapsed width.
- R-WEG51: Session groups, attention rows, Hosts panel rows and Show all use the full sidebar edge.
- R-8EQFY: Named lists register in-tree help edges; their rows find their own edge under a crossing popover.
- R-WRPBN: Divider, terminal scrollbar and scroll boxes use their clipped bounds as their help edge.
- R-X6MVG: Sidebar, rail and list help draws a 1 px ring inside the control's border; `StatusMark`'s help suppresses it.

**Attention cues**

- R-PVK90: An attention cue paints above the page and below every layer, and takes no pointer input.
- R-DVFK9: An attention cue's flight and fade go through the one-shot transition owner.
- R-RX6R0: Under reduced motion a cue is a stationary flash with the ticker's deadline, even mid-flight.
- R-DE802: A cue for an inactive window waits for activation while its target exists.

**Notices, bells and sounds**

- R-48FS7: The notice center alone decides when approval cards, banners and its own notices are posted and withdrawn.
- R-M97AP: A top banner uses the neutral style for a saved background download that also opened if requested, and for an
  SSH Remove or confirmed Forget that the helm says is still running. Every other top banner uses the red alert style. A
  new notice is added only where the product requires one.
- R-V5WP6: The banners for an interrupted upload, for an upload failure that reports in a notice (R-EDBS2), for a
  download that reports in a notice (R-9XT34), for a file-contents copy that reports in a notice (R-NY7J3), for a
  refused tab close, for typing discarded out of sight (R-8E0C9), for a host command (R-1AZV3) and for a waiting launch
  form (R-1ZYR9) carry host text as `HostText`, or as a `HostSentence` already built from it, and draw it in a
  `HostSentence`.
- R-53H0K: The banners for an interrupted upload, for an upload failure (R-EDBS2), download (R-9XT34) or file-contents
  copy (R-NY7J3) that reports in a notice, for a refused tab close and for typing discarded out of sight (R-8E0C9) stay
  posted across resets until dismissed.
- R-HNHN8: Each upload interruption, each upload failure (R-EDBS2), download (R-9XT34) or file-contents copy (R-NY7J3)
  that reports in a notice, each refused tab close and each discard of typing out of sight (R-8E0C9) has its own banner
  identity.
- R-PNXHJ: The banner stack scrolls at half the window's content height; new banners scroll into view without moving
  focus.
- R-85PA5: Session-row bells, the rail's notices and downloads panels and the status chimes are not notice-center
  surfaces.
- R-J9MZ8: Closing the rail notices panel sends one read mark if the last drawn list had unread notices, otherwise none.
  A notice that arrived after that frame stays unread.
- R-3K871: Clear resolved sends the last drawn list's resolved ids; the helm deletes those still resolved when it acts.
- R-N4R0V: The trash cleanup notice's Retry now and Open Trash go through the Trash dialog's own command and guards.
- R-GJKXH: The session row bell's list draws notification text as peer text and greys resolved entries, leaving them out
  of unread counts without moving the read mark.
- R-AN2DN: The desktop remembers the SSH question IDs it has seen for its current UI session; host-level sign-in ignores
  the selected session's mute.

## Rules

### R-3G09N: One owner of overlays

The layer manager owns everything drawn above the window's ordinary content: the dialog slot, the popover stack, the
approval region, the pill slots, attention cues and tooltips. GPUI's `deferred` and `anchored` are banned outside it;
GPUI Kit's and GPUI Base's overlay types (dialogs, sheets, popovers, hover cards, menus, notifications, tooltips, and
the Select, Combobox and DatePicker, which draw their dropdowns through `deferred` and `anchored`) are banned as types;
Kit's `open_dialog`, `open_alert_dialog`, `open_sheet`, `open_sheet_at` and `push_notification`, the `.tooltip(..)`
methods on Kit controls and GPUI elements, and the `context_menu`, `dropdown_menu` and `dropdown_menu_with_anchor`
methods are banned as methods (`DropdownMenu` is banned through its methods, not as a type). The bans apply inside the
component layer too.

enforced_by: lint:crates/gui/clippy.toml::gpui::deferred, lint:crates/gui/clippy.toml::gpui_component::popover::Popover,
check:scripts/check-gui-lints.py

### R-B73XR: No right-click menu on text inputs

`crates/gui/farhelm-gui/src/components/text_input.rs` turns it off.

enforced_by: review

### R-MRDFC: Overlays are anchored to elements

Pointer menus stay at their opening point (`Anchor::at_point`), anchored to the row's ⋯ button for sidebar menus
(session row, marked selection or group header) and to the live link occurrence for a transcript web menu (R-NFHM0).
Moving the row or link leaves the menu in place. Losing the anchor closes it (R-SH3DN, R-7W585). Dialogs are centered or
placed near the window's top (R-9VHNH), and the launch pill sits against the window's bottom edge (R-T05PQ).

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_menu_at_a_press_opens_there_and_stays_inside_the_content_area,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::menu_stays_at_opening_point

### R-X7RG1: What Escape closes

An armed `arm_key_capture` handler gets Escape first (R-ZTWH0). It cancels a quick-launch sequence (R-APRGK) without
cancelling dictation, or cancels shortcut rebinding without dismissing Settings. Next, while a focus-taking layer is
open (a dialog, a menu such as the microphone picker, or a tab-through list panel, R-6Z885, R-HW2AY), Escape closes only
the topmost layer, which may be a never-focus popover over it that closes alone (R-RWZ0K, R-NE0C2), one layer per press
(R-RPNXY). Once clear of capture, focus-taking layers and the after-close guard (which a menu that closed itself also
arms, for keys headed into a session, R-B6QNX, R-REG31), plain Escape while dictation is active (opening or listening)
cancels dictation and arms the 500 ms Escape guard, leaving any never-focus popover open (R-Y35VV, R-B6QNX, R-QHC43).
Otherwise a focused terminal keeps Escape unless dictation consumes the key under R-6VHWT.

Exceptions: an Escape that the after-close guard takes, whether the user or the menu itself did the closing, closes
nothing, not even a tooltip, and leaves dictation that is opening or listening running, except that it still cancels a
held modifier recording (R-6VHWT). While a mode the product says captures the keyboard (the quick-launch sequence) is
armed, or while the topmost layer's dismissal hook keeps it open, Escape closes nothing, not even a tooltip. Nor does an
Escape that finds focus outside a layer that keeps Tab inside it: it only brings focus back (R-XBPQ5). An Escape caught
after a rejected move (R-XBPQ5) leaves focus in place and closes nothing. Escape also passes over the pointer-through
popover (R-G5V54). A direct-agent prompt editor, whatever it holds, keeps every Escape that takes back a prompt, stops
something, puts a form away or finds its target gone (a stale press), and every held repeat of one, so such a press
neither closes a tooltip nor puts focus help away; only an idle press, with nothing shown that a stop would end, goes on
(R-DBDAA). `Answer →`, `Minimize` and `Stop turn` on its activity line do the same.

With focus on an approval card, Escape returns focus and closes no layer or popover (R-P1QYF). Armed capture still comes
first, as does active dictation when no focus-taking layer is open.

A direct agent's form (R-YC4WY) is no layer. With focus in it, Escape is its own once no focus-taking layer is open and
no dictation is active: out of its text field first, then the form is put away. While an input method composes in that
field, the form keeps the press and does nothing with it, since the input method reads it first. Over a form that opened
by itself, the editor's Escape puts the form away and goes no further.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/stopping.rs::escape_works_from_the_buttons_beside_a_forms_line,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_on_an_approval_card_cancels_recording_first,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::auto_close_keeps_dictation_listening,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::an_input_method_in_the_form_keeps_its_keys,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::escape_stops_a_turn_that_waits_on_a_form_and_ctrl_c_never_does,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_after_the_open_menu,
test:crates/gui/farhelm-gui/src/actions_tests.rs::escape_in_a_terminal_goes_to_the_program_and_leaves_a_tooltip_open,
test:crates/gui/farhelm-gui/src/layers_tests.rs::escape_closes_a_menu_over_a_dialog_and_leaves_the_dialog,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_that_may_not_be_dismissed_ignores_escape,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_idle_escape_in_an_empty_editor_still_closes_a_tooltip,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popovers_dismissal_hook_is_asked_by_escape_and_by_no_other_close,
test:crates/gui/farhelm-gui/src/launcher/folder_list_tests.rs::a_held_escape_closes_one_list_and_keeps_the_launcher

### R-DBKX9: The dismissal hook

The topmost layer's dismissal hook (`Dialog::on_dismiss` or `Popover::on_dismiss`) decides each dismissal: an editor
whose save is in flight stays open; an editor leaving an unsaved draft stays and asks first, then closes itself if the
answer says to leave. Rename, including group and quick-launch naming, can dismiss an unsaved name without asking when
no save is in flight.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_can_ask_before_it_closes_and_each_answer_does_its_part,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_card_leaves_an_edited_name_neither_saved_nor_discarded,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popovers_dismissal_hook_is_asked_by_escape_and_by_no_other_close

### R-6E7NY: Inline questions take Escape first

A question drawn inline in a dialog takes Escape first while focus is in it, as its Cancel, so the dialog stays open.

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::an_inline_questions_link_opens_without_answering_and_escape_on_it_cancels,
test:crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::escape_in_the_question_cancels_only_the_question

### R-KB711: Close goes through the hook

A dialog's own Close control goes through the same dismissal hook as Escape. A popover's outside press (unlike a
dismissible dialog's veil, R-H223C), leaving a popover by focus or Tab, a close its opener makes, its anchor or subject
going, and a reset do not ask.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/dialog.rs::the_dialog_close_comes_first_in_tab_order_and_runs_its_handler,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popovers_dismissal_hook_is_asked_by_escape_and_by_no_other_close,
review

### R-H223C: Veil presses

A dialog that asks for it (the quick switcher or Keyboard shortcuts) also closes on a press its veil takes, through
Escape's path, so the same dismissal hook decides. The veil never treats window title-bar input as a backdrop press. A
press on something drawn above the veil (an approval card, or a menu opened from inside the dialog) is not such a press.
Any other dialog's veil only takes the press.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_outside_a_dialog_that_asks_for_it_dismisses_it,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::a_veiled_title_band_keeps_window_gestures_and_leaves_focus_in_the_dialog,
test:crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs::title_bar_input_leaves_the_switcher_and_shortcuts_open,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_outside_an_ordinary_dialog_leaves_it_open,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_on_the_veil_beside_a_menu_over_the_dialog_closes_only_the_menu

### R-9VHNH: Where dialogs sit

Dialogs are centered, or placed near the window's top for an opener that asks (the quick switcher, so it does not move
as its results grow).

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_placed_by_default_is_centered,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_placed_at_the_top_sits_near_the_top_and_is_capped

### R-SH3DN: Subjects, not positions

An overlay closes when its subject is gone, not when it moves; anchoring to the element makes a moved row's
element-placed menu follow the row, while a pointer-opened context menu (`Anchor::at_point`, R-MRDFC) stays where it
opened until its row disappears.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_closes_when_its_subject_is_gone,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_follows_its_anchor_and_closes_when_the_anchor_is_gone

### R-7W585: Menus that close themselves over a session

The session, group, marked-session, host and transcript web link menus opt in, however they were opened. Focused prompt
setting menus opt in on automatic closure (R-2805S). Preview, ordinary dismissal and connection reset never arm this
guard. Every other `Popover::menu` caller stays ordinary when its anchor or subject goes, the session header's Restart
and Replace menus and the all-tabs list included (as are sign-in, tunnels, notices and pickers), and so do dialogs and
anchored questions. A reset of the connection to the helm is an ordinary close too. A submenu closes with its parent
(R-9B0KF).

enforced_by:
test:crates/gui/farhelm-gui/src/focus_tests.rs::a_second_escape_after_the_last_layer_closed_reaches_nothing_within_the_interval,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::auto_close_on_linux_click_focus_rule,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::lost_menu_protects_draft,
test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::auto_close_on_macos_click_focus_rule,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::a_changed_attention_list_guards_the_session_below,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::a_host_menu_guards_the_session_on_either_click_focus_rule,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::only_the_sidebar_menu_guards_the_next_session,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::a_press_caught_after_auto_close_stays_caught_while_held

### R-Z0P6X: Popover width

A popover is as wide as its content, or exactly as wide as its anchor when its opener asks (`Anchor::matching_width`: a
select's list, a list floating under its field). The width is taken from the frame being drawn, so a resize never leaves
it at the old width.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_matching_its_anchor_is_as_wide_as_it_in_the_same_frame

### R-JARBF: Popovers above their anchor

A popover placed above its anchor (`Anchor::above`) sits above it, left edges aligned, and flips below only when it
would run past the content area's top and fits below, as a popover below its anchor flips above. An opener that must
keep what lies below the anchor clear caps it instead (`Anchor::capped_to_room_above`): the popover is never taller than
the room between the anchor's top and the content area's top, measured against the anchor in the frame being drawn, so
it never flips; and where that room is less than the least height the opener names, the popover is not drawn at all,
though it stays open, and the anchor answers whether that is so (`Anchor::lacks_room_above`) for the opener's keys. The
cap clips nothing, so the popover keeps its shadow and its content must shrink itself. For a prompt setting, align
horizontally with the setting inside the pane and measure vertical clearance above the whole prompt area.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_above_its_anchor_stays_above_and_flips_below_only_when_it_cannot_fit,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_above_an_anchor_without_room_falls_back_below_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_room_above_an_anchor_is_what_keeps_a_popover_above_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_capped_popover_without_its_least_room_is_not_drawn

### R-RWZ0K: Popovers that never take focus

A popover may be one that never takes focus: opening it moves no focus, it traps no Tab, closing it returns no focus,
and a press on it leaves focus where it was, so the field the user types in keeps the keys. Escape, an outside press and
its anchor going close it as any popover, but it closes alone.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_that_never_takes_focus_leaves_focus_and_tab_with_the_field

### R-9B0KF: Closing takes descendants

Closing any layer closes the layers opened from it.

Exceptions: a layer opened from an approval card belongs to no layer and stays open when another owner closes the dialog
under it. The exit question (R-WP6AH) is about the whole app, so it stays open when the layer under it closes, and then
belongs to the layer that one was opened from, if any, and returns focus where that one would have. A popover that never
takes focus owns nothing above it, so a dialog opened while it shows stays open, with focus inside, when the popover
goes.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::closing_a_layer_that_takes_focus_closes_what_was_opened_over_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_layer_a_card_opened_outlives_the_dialog_under_it_where_a_press_moves_no_focus,
test:crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_exit_warning_outlives_a_transfer_that_ends_under_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_layer_that_outlives_a_cards_dialog_returns_to_cancel,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_exit_warning_outlives_a_launcher_that_hides_under_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_over_a_popover_that_never_takes_focus_outlives_its_close

### R-X9JFN: Who uses never-focus popovers

The launcher's floating lists, a directly integrated agent's slash-command menu and prompt setting previews (above its
prompt editor, R-JARBF), and the terminal's overlays on a zero-size anchor element use the never-focus popover. Wherever
the focus rules say "the topmost layer" (Tab's trap, where focus recovers) they mean the topmost layer that holds focus,
which such a popover never is.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::focus_moves_go_on_under_a_popover_that_never_takes_focus

### R-G5V54: The pointer-through popover

One never-focus popover may also let the pointer through (`Popover::passes_pointer`): the terminal's drag-copy notice.
It registers no hit area of its own, so a press, hover or wheel turn reaches whatever it covers, and only a control
inside it that takes the pointer (the ×) is its own. Neither an outside press nor Escape closes it, and a dialog's veil
skips it when deciding whether a press is the dialog's; only its owner, its anchor going and a reset close it. It is an
ordinary layer otherwise, so a dialog opened later covers it. A second such popover, or a second popover placed by its
owner's own rule, is the layer manager owner's decision (R-PCNBW).

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_popover_that_lets_the_pointer_through_hands_press_hover_and_wheel_to_the_page,
test:crates/gui/farhelm-gui/src/layers_tests.rs::escape_passes_over_a_popover_that_lets_the_pointer_through,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_reset_or_its_anchor_going_closes_a_popover_that_lets_the_pointer_through

### R-6Z885: The tab-through popover

A popover may take focus without trapping Tab (`Popover::tab_through`), for the product's list panels. Focus starts
where the opener says, on the first control or on the panel itself so that a stray Enter presses nothing. Escape returns
focus to where it was before the popover opened (R-DK175; focus already on the toggle stays there), but Tab walks its
controls as if they stood right after the toggle that opened it in the page and goes on out of it, and focus leaving it
(Tab, a press elsewhere) closes it with no focus returned. Focus on the toggle is not leaving.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::tab_and_shift_tab_walk_a_list_that_lets_tab_through_in_page_order,
test:crates/gui/farhelm-gui/src/layers_tests.rs::escape_closes_a_list_that_lets_tab_through_and_returns_focus_where_it_was,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_elsewhere_closes_a_list_that_lets_tab_through_without_reclaiming_focus

### R-HW2AY: Tab-through popovers hold the keyboard

A tab-through popover holds focus, so it counts as a layer that holds the keyboard (a shortcut that refuses under a menu
refuses under it too, also while focus is on its toggle) and focus recovers inside it. It is not a trap: Tab's trap
concerns only the layers that keep Tab in, and so does the focus invariant (R-8GH0R), so focus may leave such a popover.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_list_that_lets_tab_through_keeps_focus_when_its_focused_control_goes

### R-PCB77: Clicks on a dialog's empty space

Beyond R-JM7S7 (Enter on a focused dialog presses its main action): whether a click on a dialog's empty space (label
text included) keeps focus on the control in use is a property of each dialog, set as the product's list says. A dialog
without it takes focus itself.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_dialog_without_the_rule_takes_focus_on_an_empty_space_click,
test:crates/gui/farhelm-gui/src/layers_tests.rs::enter_on_the_dialog_itself_presses_its_main_action

### R-PKRA3: The link-cover check

Whether a terminal or direct-agent link disclosure is covered checks both later-drawn mouse-blocking hitboxes (clipped
to the covering hitbox's content mask) and the boxes that display-only surfaces drawn above floating popovers visibly
paint: the quick-launch sequence pill's capsule and candidate list, the launch pill, and a tooltip's card and notch.
Those surfaces remain display-only with no mouse-blocking hitboxes (R-FQ0R9). Their shadows and halo, the transparent
clearance around a pill, and a focus help's 1-pixel ring do not count. Nor does anything over the outer 2 pixels of a
transcript web link's menu, which hold no words or commands (R-NFHM0). Pass-through popovers contribute no blocker of
their own, and the raised refusal line stays off the disclosure (R-2B4KQ).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_real_approval_card_covering_the_link_panel_refuses_the_click,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::adjacent_and_pass_through_popovers_do_not_refuse_a_link,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_sequence_pill_over_a_link_display_refuses_the_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_sequence_pill_over_a_remote_loopback_display_refuses_the_click,
test:crates/gui/farhelm-gui/src/layers_tests.rs::display_only_surfaces_over_a_link_display_cover_it,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_pill_hidden_by_the_press_still_covers_in_the_frame_the_user_pressed_in,
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_raised_link_refusal_does_not_cover_a_link_display,
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_sequence_pills_hanging_candidates_cover_a_link_display,
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_clearance_around_the_sequence_pills_capsule_covers_nothing

### R-2B4KQ: Terminal surfaces stay off the disclosure

A terminal's or transcript's own raised refusal line is kept off the reopened disclosure panel instead of counting as a
blocker: it is raised only while the panel is held back. The drag-copy notice stays off the disclosure by never opening
while the disclosure is shown.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::hovering_again_after_a_refusal_shows_the_display_and_a_click_opens,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_link_refusal_is_raised_above_an_approval_card_while_the_link_is_held_back,
review

### R-35JH4: Only what the user started opens a layer

Beyond R-GF2M4 (things the user did not start never open over their work): every open carries the mark (`focus::Mark`)
its feature took when the user acted, and the layer manager refuses an open once the user has moved on since that mark.
The drag-copy notice takes its mark later, when its grace window ends (R-5QGED): the user's own drag raises it, a copy
key pressed right after the drag is when it is needed, and it takes no focus and lets the pointer through.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::a_layer_does_not_open_once_the_user_moved_on

### R-6MZVY: The announcement batch's mark

The initial announcement batch uses `focus::Mark::at_ui_session_start` when its owner first sees a new UI session,
before its first snapshot is drawn. If the user types or clicks before the open, the layer manager refuses it and the
batch stays pending for a later window start or reset. The upgrade highlights check uses that same mark if there is no
batch, or a fresh mark when the user dismisses the batch.

enforced_by: review

### R-56JNK: Hover-opened submenus

A submenu opened on hover starts without focus and records its parent at open, like a submenu opened by a key. The layer
manager gives it keyboard ownership when the pointer or a key enters it, so Tab and focus recovery then see the child.

enforced_by: review

### R-PQ8Y1: Hover replacing a submenu

Hover can replace a submenu only when its parent contains the hovered item and the submenu is the top layer the user can
interact with.

enforced_by: test:crates/gui/farhelm-gui/src/components/submenu.rs::a_menu_hover_does_not_replace_an_anchored_question,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::hovering_switches_submenus_and_preserves_the_expanded_parent_highlight,
review

### R-RC5MA: Keys act on a shown highlight

enforced_by: review

### R-D2GV0: The overlay invariant

The overlay invariant (`layers::invariant_violation`) is checked after every in-process test step: every open popover's
anchor was drawn, and a popover that never takes focus does not hold focus. The step harness runs it with the focus
invariant (`check_invariants` in `crates/gui/farhelm-gui/src/test_support.rs`), and the harness's own self-tests break
the anchor clause on purpose to prove each step checks.

enforced_by: test:crates/gui/farhelm-gui/src/test_support.rs::redraw_checks,
test:crates/gui/farhelm-gui/src/test_support.rs::keys_checks,
test:crates/gui/farhelm-gui/src/test_support.rs::click_checks,
test:crates/gui/farhelm-gui/src/test_support.rs::advance_checks, review

### R-00MG6: The sequence pill

One feature-supplied element is drawn above every layer without being one: the pill (`layers::show_pill`), for the
product's quick-launch sequence pill and its candidate list, which stay in view over the launcher's veil while taking
neither focus nor pointer input.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_on_the_pill_reaches_what_it_covers_and_the_pill_is_not_a_layer

### R-FQ0R9: Pills take no input

A pill is display only, like the tooltip: its view has no listener, hover style, cursor, help or focus-tracked control,
so GPUI gives it no hit area and a press on it is a press on what it covers (the control under it, or a dialog's veil).
That is held by review: the layer manager cannot see inside the view, and its tests only show a press passing through a
view that asks for nothing.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/sequence_pill.rs::a_click_on_the_sequence_pill_reaches_what_it_covers,
review

### R-TP5EW: Pills are not layers

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_on_the_pill_reaches_what_it_covers_and_the_pill_is_not_a_layer

### R-JF74J: Where the sequence pill sits

The pill sits centered over an anchor element or centered across that element's bottom edge, and goes when its feature
hides it, on a reset (`layers::close_all`), and when the element is no longer drawn. So the feature anchors it to the
main area in every connected state (R-CST41, R-SG8P5), one element drawn under the same key whether or not a session is
open, so a session opening or closing does not take the pill down.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_pill_sits_centered_over_its_anchor_or_on_its_bottom_edge,
test:crates/gui/farhelm-gui/src/layers_tests.rs::hiding_the_pill_or_a_reset_takes_it_down

### R-8WQ97: Two pill slots

The sequence pill has its own slot. The launch pill (`layers::show_launch_pill`) holds launch progress, a host wake, the
"Started" report or the brief reason Cmd+N cannot open New (R-VM3S6). The launcher chooses which to show. A shortcut
refusal can replace a "Started" report but never progress or a wake. Its timer hides only its own pill. It can show
while a sequence is armed. Each slot's show replaces only that slot's pill, and hiding takes down only the pill that
show returned.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::the_launch_pill_shows_beside_the_pill_and_each_hides_alone

### R-T05PQ: The launch pill's place

The launch pill follows the pill's rules (display only, not a layer, gone on a reset) but has no anchor: it is centered
across the window 20 pixels above its bottom edge and kept 20 pixels from its sides.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_launch_pill_sits_at_the_windows_bottom_and_a_press_passes_through

### R-FV5SS: The refused-link explanation slot

A third anchored slot (`layers::show_terminal_refusal`) puts a terminal's or direct-agent transcript's refused-link
explanation above the approval cards. The ordinary line's placeholder supplies its location and keeps room for a tunnel
notice below. The raised line takes no input. Moving the pointer off the link lowers the explanation, and a new press in
that surface clears it.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_link_refusal_is_raised_above_an_approval_card_while_the_link_is_held_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_refusal_hold_ends_when_its_row_is_rebuilt_with_another_link,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_raised_refusal_stays_above_the_card_when_a_key_is_pressed,
review

### R-GZTRS: The z-order ladder

The z-order ladder is the one order in which a window draws everything, bottom to top; every overlay's place is a rung
on it, and a new slot gets a rung on the ladder first:

1. The page: the window's ordinary content.
2. The layers, each over the one opened before it: dialogs over their veils, popovers and anchored questions, up to the
   lowest raised one.
3. The launch pill, over every dialog but a raised one.
4. The lowest raised dialog's veil, under the approval cards (R-JTDP4).
5. The approval region.
6. A terminal's or direct-agent transcript's link refusal while the pointer stays on the refused link. While a layer
   holds the keyboard the refusal is drawn below the layers instead, leaving a confirmation readable.
7. The lowest raised layer's box and every layer opened over it, whole, veils included.
8. The quick-launch sequence pill.
9. The tooltip, at the top.

So where the launch and sequence pills overlap (a sequence pill on the main area's bottom edge while the launcher is
open) the sequence pill covers the launch pill, and the launch pill is above every dialog but the raised tunnel consent
dialog, the same for the launcher and every other dialog that starts a launch.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::the_pills_are_drawn_above_every_layer_in_the_old_order_and_under_the_tooltip,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_raised_layers_box_is_drawn_above_the_cards_and_an_ordinary_dialog_under_them

### R-YNWCW: The approval region

Beyond R-1Q5TH (independent approval cards stay usable over a modal dialog): the approval region
(`layers::install_approval_region`) is a feature-supplied element drawn above every dialog and popover but a raised one
without being a layer, and the cards live in it. Unlike the pills it takes presses, and Tab can put focus on its
controls (R-EN4P4).

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_still_scrolls_and_answers_from_the_keyboard

### R-0FVHQ: Installed once, never shown or hidden

The approvals feature installs the region once per window and never shows or hides it. Its view draws nothing while no
request waits and no late-answer notice shows. A reset leaves it installed. It opens no layer and is not counted by
`layers::any_open`. While focus is inside it, Tab's trap, focus recovery and Escape follow R-EN4P4, R-613A0 and R-P1QYF.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_empty_approval_region_covers_nothing_and_no_region_is_a_layer

### R-8JN3P: The region's view occludes

The approval region's view occludes whatever it draws, and draws nothing with a size or a listener when empty. This is
held by review.

enforced_by: review

### R-EN4P4: Cards over dialogs

A press on a card is the card's, since it is drawn above the veil and occludes. A press anywhere on it, its buttons and
scrolling text included, leaves focus where it was on every platform, so a question under it keeps focus on the answer
that had it. A dialog closing, or its subject going, leaves focus on a card. The dialog's late focus moves refuse while
focus is on a card. If the user chooses a waiting header that already has focus, the header goes away and R-613A0
applies even for a click.

While focus is on a card over a dialog or menu, Tab and Shift+Tab stay inside the approval region. The dialog's own Tab
never reaches it. With a raised tunnel warning open (R-4PRNS), Tab from a card goes into the warning instead.

When Escape leaves the cards (R-P1QYF), a focused card control goes away without focus moving to another card (R-613A0),
or a layer opened from a focused card control closes after that card has gone, focus returns to the topmost focus-taking
layer. Only controls still drawn inside it and not marked destructive (R-XY93X) qualify. When skipping an editor’s
discard action, only fields or neutral controls where Enter neither submits nor discards edits qualify, including for a
named replacement or the nearest control. The editor must supply such a control.

Try the last control that had focus there (never the container itself), then the neutral control the open editor
supplies, then a replacement named for a vanished control (R-RW94D), then the layer's safe-return control (R-BTVHC for
questions), then the closest qualifying control. A named replacement goes ahead of the editor's own control only if the
editor marks it as neutral. Only if none qualifies does focus go to the container.

With no such layer, focus returns to the page control the user came from, or home when that control is gone or
destructive. Keep a still-available safe control, including the editor or answer field the user left. When skipping a
destructive control, prefer its own editor’s neutral return. If a missing or skipped control would otherwise send focus
home in chat, use the neutral question frame for an open question the user took up, or the transcript for a draft or
untouched open question. Enter there sends nothing even after the guard expires. Keep ordinary home elsewhere, including
the terminal. Provide a neutral target for the group containing Stop turn outside the form frame too, even when the only
answer is a choice.

When a dialog or warning opened from a card closes over a confirmation or menu, follow the same safe order (including
R-BTVHC for inline questions), even if the card remains or never held focus, however opened or closed (R-DK175). For any
card dialog or warning, including Add host, its setup confirmation and a reopened Add host, also protect returns to
controls that discard work, withdraw unsent answers, cancel live dictation or delete a kept recording in an editor or on
the page. Apply the page fallback when the prior control disappears, including on the first frame after closing. Keep a
safe opener, including a control on the card itself if it is still there and ordinary return to it is safe.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_press_on_an_approval_card_answers_it_and_leaves_the_quick_switcher_open,
test:crates/gui/farhelm-gui/src/layers_tests.rs::focus_on_an_approval_card_outlives_the_dialog_and_goes_home_with_the_card,
test:crates/gui/farhelm-gui/src/layers_tests.rs::answering_a_card_returns_to_the_questions_prior_control,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_warning_returns_safely_while_its_opener_survives,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::card_warning_skips_settings_cancel,
test:crates/gui/farhelm-gui/src/layers_tests.rs::card_warning_keeps_a_focused_card_over_an_editor,
test:crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_card_warning_skips_delete_in_an_edited_template,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_skips_recording_discard,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_return_skips_delete_without_sending_the_draft,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_loses_its_opener_over_review,
test:crates/gui/farhelm-gui/src/focus_tests.rs::card_return_waits_for_the_first_drawn_chat_home,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::agent_add_and_its_replacements_skip_discard,
test:crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::card_warning_skips_unconfirmed_marked_actions,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_skips_unconfirmed_header_actions,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_protects_both_recording_and_review,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::card_warning_leaves_an_untouched_question_unanswered,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_card_preserves_a_choice_without_writing,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::approval_return_skips_stop_turn_with_unsent_answers,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_returns_safely_when_the_prior_control_goes,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_skips_a_neutral_discard,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_over_inline_replace_returns_home,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_over_an_inline_question_uses_the_owners_safe_return,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_dialog_skips_delete_in_a_menu,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_expiring_over_delete_returns_to_cancel,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_expiring_after_the_prior_control_vanishes_returns_to_cancel,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_outlives_the_question_and_returns_to_the_dialog_below,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_never_returns_to_a_destructive_questions_container,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_never_returns_to_a_danger_menu_item,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_skips_a_danger_item_outside_the_tab_order,
test:crates/gui/farhelm-gui/src/layers_tests.rs::closing_a_layer_after_its_card_is_undrawn_returns_to_cancel,
test:crates/gui/farhelm-gui/src/layers_tests.rs::returning_from_a_card_uses_the_covered_dialogs_named_target,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_returns_to_the_current_editor_before_a_nearby_save,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_skips_a_named_save_when_the_prior_control_vanishes,
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_card_keeps_a_neutral_named_replacement,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_editor_waits_for_the_last_approval_card,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_card_skips_discard_in_settings,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::a_question_leaves_focus_on_the_host_mark,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_card_returns_to_the_ssh_question_without_sending_revealing_or_cancelling,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_card_skips_controls_that_clear_an_optional_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_card_skips_decline_and_cancel_after_typing,
test:crates/gui/farhelm-gui/src/session_list/rename/tests.rs::a_card_leaves_an_edited_name_neither_saved_nor_discarded,
test:crates/gui/farhelm-gui/src/feedback/tests.rs::a_card_skips_both_exits_while_feedback_has_edits,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_card_keeps_the_launcher_draft,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::a_card_keeps_the_template_name,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_card_keeps_a_typed_template_field,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_card_keeps_unparsed_template_text,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_card_keeps_a_refused_model,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_card_skips_credential_exits_only_while_they_drop_writing,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::a_card_skips_remove_on_an_edited_recipe_tunnel,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_card_skips_connection_cancel_and_section_switches,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_card_skips_removing_an_edited_tunnel,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::a_card_never_discards_or_probes_the_ssh_draft,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_card_keeps_the_sandbox_name,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_card_keeps_the_sandbox_offer,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_card_keeps_the_new_host_offer,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_card_skips_the_ssh_tab_after_a_refused_probe,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_card_skips_close_with_a_hidden_endpoint,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_refused_use_default_keeps_a_typed_override,
test:crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::a_sign_in_answer_alone_makes_close_and_cancel_destructive,
test:crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::hiding_an_invalid_size_restores_the_saved_fields,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::reset_waits_for_save_before_clearing_the_override,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::an_expiring_tunnel_warning_returns_to_cancel_over_delete,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_clicked_approval_card_leaves_a_machines_deletion_on_cancel,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_press_on_a_card_leaves_the_keyboard_where_it_was,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::add_host_opened_with_a_click_returns_focus_to_where_it_was,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_focused_header_over_a_dialog_takes_focus_to_copy_id,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::keyboard_focus_follows_waiting_cards_until_the_queue_empties,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::clicking_a_header_from_deny_returns_to_the_dialog,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::cancelling_a_tunnel_warning_preserves_the_way_back_to_the_page,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::denying_in_add_host_returns_to_the_page_even_with_another_card_waiting,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_never_returns_to_the_interrupted_sessions_replace_answer,
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/layers_tests.rs::cards_beside_a_raised_dialog_stay_usable

### R-P1QYF: Escape on a card

Focus returns safely into the topmost focus-taking layer, or to the page control the user came from, or home (R-EN4P4).
With no focus-taking layer open, leaving the card arms the after-close guard (R-REG31). Over an open one only the held
key's repeats do nothing (R-RPNXY). With no focus-taking layer open, active dictation takes plain Escape first
(R-X7RG1).

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::an_approval_card_stays_usable_over_a_dialog,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::cancelling_a_tunnel_warning_preserves_the_way_back_to_the_page,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_card_never_returns_to_the_interrupted_sessions_replace_answer,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_on_an_approval_card_cancels_recording_first,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::approval_shortcut_from_terminal

### R-B9746: Reading drawn bounds

A view that reads `layers::Anchor::drawn_bounds` picks its anchor from its own state, not from `None`: the bounds turn
`None` only after the frame that stopped drawing the element, and nothing redraws then.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::an_anchors_drawn_bounds_follow_its_element_in_the_frame_that_moves_it,
review

### R-B0G0D: Cards and the link test

A card's ordinary occluding hitbox counts as covering a terminal link's disclosure. The raised refusal can cover the top
of the card while the card still receives pointer input.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_real_approval_card_covering_the_link_panel_refuses_the_click

### R-4PRNS: The raised tunnel warning

One layer's box is drawn above the approval region: the product's tunnel warning, whose opener raises it as it opens
(`layers::above_approval_region`), however it was asked (a Cmd-click in a terminal or a directly integrated agent's
transcript, Settings' switch, a card's Tunnel and open), so the card that asked cannot cover it.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::a_raised_layers_box_is_drawn_above_the_cards_and_an_ordinary_dialog_under_them,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::the_approval_shortcut_stops_at_the_tunnel_warning

### R-JTDP4: The raised veil stays under the cards

The raised warning's veil stays under the approval cards, as an ordinary dialog's does, but above the launch pill. So a
press on a card beside the warning is the card's and leaves focus where it was (R-EN4P4), while a press on the warning's
box where it overlaps a card is the warning's, so the cards stay usable beside it (R-1Q5TH).

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::cards_beside_a_raised_dialog_stay_usable

### R-Z5KZB: Layers over the raised one go with it

Every layer opened over the raised one goes above the approval region with it, whole, veil included, so the drawn order
stays the stack's and "the topmost layer" names the same layer for drawing, presses, Tab's trap and Escape.

enforced_by:
test:crates/gui/farhelm-gui/src/layers_tests.rs::closing_a_dialog_takes_its_descendants_and_leaves_the_cards_raised_layers

### R-PB8A8: Cards under a layer over the raised one

Against R-1Q5TH (independent agent approval cards stay usable over a modal dialog): while a layer opened over the raised
one is up, its veil covers the cards too.

Known gap: the one case where approval cards do not remain usable over a dialog. R-1Q5TH is the intended behavior and
the UI is behind (R-R42A3).

Why: under the region, that veil would sit under the raised box, which would then take presses meant for the dialog
above it.

enforced_by: review

### R-XNZ0F: Nothing else is raised

No other opener raises its layer: every other layer a card opens draws under the cards, and a question or menu anchored
to a card would too; raising one is not built.

enforced_by: test:crates/gui/farhelm-gui/src/layers_tests.rs::whether_a_layer_raised_above_the_approval_region_is_open,
review

### R-YXHDK: Cards occlude

Why: a press reaches every element under the pointer until one blocks it, so a card drawn over the page without a veil
passed a click on it through (a click on an anchored question's answer also focused the terminal under the card).

enforced_by:
test:crates/gui/farhelm-gui/src/prompt_tests.rs::a_click_on_an_anchored_question_over_a_terminal_stays_with_the_question

### R-F4JWS: One tooltip

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::one_controls_leave_never_hides_anothers_tooltip

### R-T3YQ8: Innermost help wins

When a control with hover help sits inside another that has its own (a session row's marks inside the row), the
innermost one under the pointer shows its help, and moving from it back onto the control around it shows that control's
help.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_pointer_landing_on_a_mark_inside_a_row_shows_the_marks_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::moving_between_a_mark_and_its_row_shows_the_help_under_the_pointer,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_mark_no_longer_drawn_under_the_pointer_gives_its_row_its_help_back

### R-AVV1M: Short help

Hover help comes in three forms: short help, help in paragraphs and card help. Short help is one line of wording on a
card at most 280 pixels wide, cut at eight lines. Every form is clipped at the window's height less 8 pixels.

enforced_by: review

### R-VVCRW: Help in paragraphs

Help whose closing sentences matter (the agent mark's and the permission shield's, which end in the permission's caveat
and the stored command) is drawn in paragraphs on a card at most 440 pixels wide, a blank line between paragraphs and no
line clamp.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/tooltip_tests.rs::paragraph_help_is_wider_and_unclamped_with_a_blank_line_between_paragraphs

### R-GQFTN: Card help

A third form, for the session row's summary card, draws a view of the caller's on a card of fixed width (310 pixels, or
the window's width less 8 when that is smaller) with no padding and no clamp, with words of the caller's for assistive
technology.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::card_help_draws_its_view_at_its_width_beside_the_sidebar

### R-FJ226: Costly card views live only while shown

The card's view is either made with the help or, for a view that costs something while it lives (one holding the
ticker's clock or a running step's pulse, as the host progress card is meant to), made by the tooltip when it shows,
drawn as that one view while it shows, and dropped when it hides or is replaced, so a row nobody hovers keeps no card
alive.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::a_lazy_card_is_made_once_when_its_tooltip_shows_and_kept_while_it_shows,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::a_lazy_cards_view_goes_with_its_tooltip_and_a_new_hover_makes_another

### R-KYSGE: Re-renders refresh help lazily

A re-render refreshes the help a hovered control keeps, builder and all, so a card shown later is built for what the
latest render described; the re-render never makes the view, nor changes a tooltip already waiting or showing. The
exception is a control that has no help for a while, such as a transcript line while a link in it is under the pointer:
drawn without help, it loses the tooltip that waits or shows, and once drawn with help again under the pointer it shows
it as if the pointer had just come onto it (R-7WYCK). After a press on the control, unless that press showed or kept its
help (R-EN0DJ), help that returns before the pointer has moved stays down.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::a_lazy_card_shown_after_its_control_changed_is_built_for_the_latest_render,
test:crates/gui/farhelm-gui/src/layers/tooltip_tests.rs::a_tooltip_goes_and_returns_with_its_controls_help

### R-AXZPT: Help on keyboard focus

Beyond R-7WYCK (hover text after about 300 ms, or at once when moving on): hover help also shows on keyboard focus, for
every control that can hold focus. Focus the keyboard moves onto a control (the user's latest press was a key, as for
the focus ring) shows its help after the same 300 ms, or at once in the grace after another, and focus leaving takes it
down. A click that focuses a control does not show help for that focus (a press on an unavailable control shows its
pointer help, R-EN0DJ), nor does a later key press on it, since only the move counts.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::keyboard_focus_shows_a_controls_help_after_the_delay_and_a_click_does_not

### R-EN0DJ: Pressing an unavailable control

This applies when the unavailable control is the innermost one with help under the pointer. Its help replaces another
control's, focus help included, and goes when the pointer leaves. A secondary press that opens a surrounding layer's
menu still puts help away when that layer opens. A control that refuses but still takes the click (`Button::refused`)
handles the click itself and is not unavailable here. Neither are the locked answers of a chat form, whose help only
names the action.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_a_disabled_button_shows_its_reason_immediately,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_a_busy_button_keeps_pointer_help_even_when_the_click_focuses_it,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_a_busy_button_takes_over_its_focus_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_a_disabled_button_replaces_another_buttons_focus_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_stationary_press_after_tab_shows_the_disabled_buttons_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::the_press_position_wins_over_the_last_hover,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::leaving_before_the_first_hover_cancels_the_explanation,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_an_enabled_child_dismisses_an_unavailable_rows_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pressing_again_after_save_became_busy_shows_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::disabled_controls_show_their_own_help_on_press,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_surrounding_menu_cancels_the_pressed_buttons_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_refused_button_answers_the_click_and_hides_help,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_press_puts_a_controls_help_away_while_the_pointer_rests_on_it

### R-MJM9P: Putting focus help away

Escape with no layer open, or a press, puts focus help away until focus next lands on a control, the same one included.
With a layer open, Escape goes to the layer instead. An Escape swallowed by the after-close guard (R-B6QNX), or taken by
active dictation or by a direct-agent prompt editor or those buttons (R-X7RG1, R-DBDAA), leaves focus help up. A press
on the unavailable control whose focus help shows keeps that help and makes it the pointer's, so it goes when the
pointer leaves (R-EN0DJ).

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::focus_help_goes_with_focus_and_escape_keeps_it_down_until_focus_moves,
test:crates/gui/farhelm-gui/src/focus_tests.rs::auto_close_leaves_focus_help_up,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_press_on_empty_space_puts_focus_help_away

### R-42WBP: Pointer and focus share the tooltip

The pointer and focus share the one tooltip, and the latest call wins: focus landing on a control replaces the pointer's
help; the pointer coming onto another control replaces focus help; the pointer leaving keeps focus help; and focus
landing on the control whose help the pointer shows makes it focus-owned.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::pointer_and_focus_help_share_one_tooltip_and_the_latest_call_wins

### R-GXHZE: One placement policy

Focus and hover help use the same placement policy. Ordinary keyboard help uses the focus stop's recorded bounds, so it
follows the control through a scroll or reflow. Only the control's own focus stop counts, not one inside it.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::dialog_footer_help_appears_below_with_pointer_and_keyboard

### R-8JZA6: No quiet focus landings

Known gap: a few host flows want a quiet landing that keeps the ring but shows no help (the host add dialog's
provisioning confirm and Cancel, the remembered first focus of host settings and the uninstall confirmation, the
attention row's handoff to a host row's menu); none is built, so every keyboard landing shows help until those flows
bring one.

enforced_by: review

### R-D37B0: Help when the window loses focus

Help that focus owns goes when the window loses focus, and does not come back when the window regains focus.

Known gap: pointer help stays up when the window loses focus.

enforced_by: review

### R-S87Y5: Cached views and hover help

A cached view does not re-render when its control's help shows, so its controls' help would be placed against bounds an
earlier render recorded, or, with none, below and right of the pointer without the beside cues. No cached view holds a
control with help, and one that does must re-render when that help shows (`crates/gui/farhelm-gui/src/cache.rs`).

enforced_by: review

### R-FF25S: Help waits for the pointer to rest

A pointer moving inside a control while its help waits starts the 300 ms again, so help shows only once the pointer
comes to rest.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::moving_inside_a_control_while_its_help_waits_starts_the_wait_again

### R-MGBQ4: Which surface wins

Menu help uses the topmost containing popover. The sidebar and other in-tree containers register their edges with
`layers::beside_edge`. For a control in the page, the smallest containing in-tree edge wins, even if a popover partly
covers the control. A control outside any eligible surface uses ordinary placement.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_with_no_edge_drawn_sits_where_ordinary_help_does

### R-EEJDD: The host rail's edge

The host rail registers a full-height edge spanning its separately drawn scrolling entries and footer. Its right edge
follows its measured expanded or collapsed width.

enforced_by: review

### R-WEG51: Rows on the sidebar edge

Session groups, host attention rows, Hosts panel rows and the list's Show all actions use the full sidebar edge for
beside help.

enforced_by: review

### R-8EQFY: Lists with help edges

The quick switcher, Templates, Trash, recent setups, browsed folders, queued approvals and Settings navigation, recipe
and credential lists register in-tree help edges. In-tree rows find their own edge even when a popover crosses it.
Launcher suggestions use their popover surface instead.

enforced_by: review

### R-WRPBN: Tall controls

The divider, terminal scrollbar and scroll boxes use their clipped bounds as their help edge. While the pointer owns the
help, a move along the control redraws the card at the current pointer height. Keyboard help uses the visible center.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_follows_pointer_height_and_uses_the_roomier_box_side,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::keyboard_focus_centers_existing_scroll_box_help

### R-X6MVG: The ring

Sidebar, rail and list help for a control also draws a 1-pixel ring inside its border, with its corner radius and clip,
in the accent or the on-fill color of a selected row. `StatusMark` keeps the notch and suppresses the ring when it
registers its help. Menu help uses the active item's own highlight instead.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::a_selected_rows_ring_takes_the_on_fill_color_and_its_controls_corners,
test:crates/gui/farhelm-gui/src/components/tests/status_mark.rs::a_status_mark_keeps_beside_help_without_a_ring

### R-PVK90: Where cues paint

enforced_by: test:crates/gui/farhelm-gui/src/layers/cue.rs::a_cue_leaves_input_and_focus_on_its_anchor

### R-DVFK9: Cues use the transition owner

An attention cue uses the one-shot transition owner (`crates/gui/farhelm-gui/src/components/transition.rs`) to paint its
flight and fade at display rate.

enforced_by: lint:crates/gui/clippy.toml::gpui::AnimationExt::with_animation, review

### R-RX6R0: Cues under reduced motion

Beyond R-GE1TY (the cue's flight and flash): when the setting calls for reduced motion, the layer stack shows a
stationary flash and removes it through the ticker's one-shot deadline. A flight already under way switches to that
flash and keeps its original deadline. A cue that has shown the flash stays stationary for the rest of its lifetime.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/cue.rs::reducing_motion_mid_flight_keeps_the_flash_until_the_original_deadline,
test:crates/gui/farhelm-gui/src/layers/cue.rs::activation_paints_and_expires_the_stationary_flash

### R-DE802: Cues wait for activation

enforced_by: test:crates/gui/farhelm-gui/src/layers/cue.rs::an_inactive_cue_waits_and_a_clipped_target_does_not_flash

### R-48FS7: The notice center decides

The notice center is a code owner, not a new surface: the single place that decides when to post to and withdraw from
approval cards and banners (the version-mismatch and outage cards, among others) and its own generic notices. GPUI Kit's
notification APIs are banned in the GUI crates.

enforced_by: lint:crates/gui/clippy.toml::gpui_component::notification::Notification, review

### R-M97AP: Existing surfaces, existing styles

A top banner uses the neutral style for a saved background download that also opened if requested, and for an SSH Remove
or confirmed Forget that the helm says is still running. Every other top banner uses the red alert style. A new notice
is added only where the product requires one. Each uses one of the existing styles.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_late_removal_failure_replaces_or_renews_the_notice,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::only_a_fully_successful_download_gets_a_neutral_banner,
test:crates/gui/farhelm-gui/src/theme.rs::neutral_banner_and_buttons_are_readable_in_both_appearances, review

### R-V5WP6: Notices carry data

Notices can carry data as well as fixed text. An interrupted upload carries the host-supplied names as `HostText`; a
batch uses the first nonempty session title captured when its files were offered. An upload failure's banner carries the
file name, the session title captured when the file was offered, and the failure's reason the same way. A download's
banner carries the file name, the session title captured at the click, and the saved path or the failure's reason the
same way. A file-contents copy's banner carries the file name, the session title captured at the click, and any failure
reason the same way. A refused tab close carries the session's title and the host's message so too. A discard of typing
out of sight carries the session's title the same way, and never the typed text. A host command's notice carries the
host's name as its row in Hosts shows it, which is a `HostSentence`, because a session-owned environment's label mixes
the app's words with host text (R-3YMM2). A waiting launch's notice carries a session title as `HostText` when one is
known. For Replace with and Restart with this is the source session's live title or the one it had when the form opened.
For New and Clone it is the name the form shows. A lost Restart reply also leaves the helm's warning in the notice as
`HostText` (R-Q8HQG). For an uncertain sandbox or container launch, the notice carries the complete run message
(R-0NTQR). The banner draws the host text with the app's words in a `HostSentence`.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::interrupted_upload_batches_use_the_first_nonempty_title,
test:crates/gui/farhelm-gui/src/main_view_tests.rs::every_window_notice_is_announced_in_its_own_words,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::waiting_forms_follow_the_source_title_until_it_disappears,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::only_an_unconfirmed_restart_with_omits_the_error_lead,
test:crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs::waiting_container_launches_keep_their_own_cleanup_warnings,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_outlives_the_hover_and_the_terminal,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::leaving_with_the_file_display_open_cancels_one_copy,
test:crates/gui/farhelm-gui/src/hosts/notice_tests.rs::a_late_result_posts_a_notice_that_opens_the_hosts_row

### R-53H0K: These banners survive resets

enforced_by: test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_refused_closes_notice_outlives_a_reset,
test:crates/gui/farhelm-gui/src/terminal/set/tests/away.rs::discarded_typing_posts_one_notice_per_tab,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::identical_upload_failures_survive_reset_and_dismiss_separately,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::identical_copy_failures_survive_a_reset_and_dismiss_separately,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::deleting_the_only_filtered_session_shows_interrupted_uploads_without_a_terminal

### R-HNHN8: One banner per event

Each upload interruption, each upload failure, download or file-contents copy that reports in a notice, each refused tab
close and each discard of typing out of sight has its own banner identity, so identical wording neither hides a new one
nor lets one Dismiss withdraw both.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::two_saves_of_one_name_give_two_notices,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::identical_upload_failures_survive_reset_and_dismiss_separately,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::identical_copy_failures_survive_a_reset_and_dismiss_separately,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::two_refusals_in_the_same_words_are_dismissed_one_by_one,
test:crates/gui/farhelm-gui/src/terminal/set/tests/away.rs::discarded_typing_posts_one_notice_per_tab,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_full_notice_stack_reveals_the_latest_upload_without_hiding_the_pane,
review

### R-PNXHJ: The banner stack scrolls

The banner stack scrolls when it reaches half the window's content height, leaving the workspace and every Dismiss
reachable. New banners scroll into view without moving keyboard focus.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::a_full_notice_stack_reveals_the_latest_upload_without_hiding_the_pane

### R-85PA5: Bells and chimes are not the notice center's

The session rows' bells with their lists and the rail's notices panel are not the notice center's surfaces: they draw
the notification records the helm keeps and pushes, straight from the store, with no notice-center step. The rail's
downloads panel in `crates/gui/farhelm-gui/src/layers/downloads.rs` isn't one either. It draws the window's own
downloads from the download store. The three status sounds (chimes) are decided by the one sound owner
(`crates/gui/farhelm-gui/src/sounds.rs`), not by the notice center.

enforced_by: review

### R-J9MZ8: One read mark per panel close

Beyond R-K4XZ4, one read mark covers all unread notices in the last drawn list. If there are none, the panel sends
nothing. Drawing can include an arriving notice before that frame reaches the screen; a notice that arrived after that
frame stays unread.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::every_close_path_marks_only_the_unread_notices_shown,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::the_close_marks_only_what_a_frame_drew

### R-3K871: Clear resolved

Beyond R-Q48J6 (Clear resolved removes the last drawn list's resolved items): the GUI sends that list's resolved ids,
and the helm deletes those that are still resolved when it acts.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::clear_resolved_removes_only_the_resolved_notices_shown

### R-N4R0V: The trash notice's actions are the Trash's

The trash cleanup notice's Retry now and Open Trash go through the Trash dialog's own command, guards and entry point,
so the bell adds no second cleanup owner.

enforced_by: test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::retry_now_follows_the_trashs_guards,
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::open_trash_opens_the_dialog_and_closing_it_returns_focus_where_it_was

### R-GJKXH: How the session row bell draws its list

Beyond R-CX011 (resolved notifications stay visible, greyed and count as read): the UI renders each notification's text
as peer text, marks a resolved entry grey with a "Resolved" word, and leaves it out of unread counts and "new" styling
without moving the helm's read mark.

enforced_by:
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::entries_are_newest_first_with_new_ones_set_apart_and_resolved_greyed,
test:crates/gui/farhelm-gui/src/notices_bell/tests.rs::only_unresolved_entries_above_the_read_mark_are_unread, review

### R-AN2DN: SSH question chimes

Beyond R-H5SGN (an SSH question chimes as soon as the app sees it, whatever the selection or mute): the desktop keeps
the SSH question IDs it has already seen for the life of its current UI session, so a question chimes once, and
host-level sign-in does not inherit the selected session's mute.

enforced_by:
test:crates/gui/farhelm-gui/src/sounds/rules.rs::ssh_questions_ring_once_and_disabled_questions_are_consumed, review
