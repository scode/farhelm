+++
kind = "spanning"
scope = "Printed file paths become download links: detection and joining, hover disclosure, save/open/copy gestures, Cmd-click file types and warnings, the Mac downloaded-file mark, the downloads list and Cancel, power-loss allowance for downloads"
+++

# File links

This part is the promise that a file path printed in a session's terminal can be fetched from the session's host to the
user's machine. It spans the terminal's path recognition, the desktop app's hover and click handling, the helm's
transfers and its opening of saved files, the supervisor's file reads and the Settings field for file types to open: any
of them can break it. Program hyperlinks and web addresses are in the terminal-links part, except that R-N67K8 lists the
ideographic and full-width marks that end a printed path or web address.

## Summary

**Which printed paths become links**

- R-0XTTT: File paths printed in terminal output can be downloaded from the session's host, including the local host.
- R-57YR9: Absolute, `~/`, and relative paths with a slash or extension count as file paths; plain words, version
  numbers and scheme-bearing text do not.
- R-N67K8: Paths exclude diagnostic locations (including ranges and `#L` anchors) and trailing punctuation. An absolute,
  `~/`, `./` or `../` path in an option or assignment starts after `=` (detail). Printed paths and web addresses end at
  U+2500–U+259F table borders and ideographic and full-width stops, commas and closing brackets (detail). Relative paths
  resolve against the session's directory even if the shell later changes directories.
- R-7RD79: A printed path never includes a cell a program's hyperlink owns (any scheme, even concealed), and such a cell
  is never skipped when joining a cut path.
- R-017WP: Program hyperlinks are limited to http and https; any other scheme (`file://` included) is inert, yet keeps
  its cells from being read as a URL or path, so only printed paths reach the file check and transfer.
- R-9DENH: File path detection does not support file names containing whitespace (accepted gap).
- R-1TGWM: A path cut by a program's line break links to the joined path from either half under strict conditions, for
  one isolated row pair only (conditions in detail); if the host can't find or read such a file, each row's own path is
  offered instead.

**Hover and disclosure**

- R-F53V8: Hover checks a path silently; only a downloadable file gets an underline and pointing hand, with a disclosure
  of host, full resolved path and size. A readable regular file over the 100 MB limit gets a non-clickable disclosure of
  host, full resolved path, size and why it cannot be downloaded, with no underline or pointing hand; all other
  non-downloadable paths stay silent.
- R-HDDB6: Each file hover checks afresh; a redraw under a resting pointer on the same text, target and position is not
  a new hover; leaving cancels it.
- R-PEJ30: The file hover shows icon and bright name, host and directory, then decimal size and action hints (or the
  over-limit notice), with a size-colored stripe (tiers in detail).
- R-FAC96: Only eligible desktop files (R-EDXZZ, R-E25N5) show the open hint; downloadable files reported at most 10 MB
  show the copy hint, larger ones "too large to copy contents" (exceptions in detail).
- R-KBW56: File disclosures and transfer messages make presentation-unsafe characters visible, distinguish literal
  escape notation, and preserve repeated spaces.
- R-7NSYZ: File names differing only by leading/trailing or Unicode spaces or lookalike letters are not guaranteed to
  render differently (accepted gap).

**When a click counts**

- R-M5XPE: A file transfer needs a press while the disclosure is fully visible and uncovered after having been presented
  on screen that way (re-arming if clipped or covered), and a release on the same unchanged link; a redraw that changes
  the link text, or clipping or a cover observed at press (or a cover at release), blocks it (details in detail). In a
  terminal, only the first click of a double- or triple-click can transfer, open or copy.
- R-FAJVX: Explain a refused click on a downloadable file whose disclosure is clipped, covered, closed after a clear
  presentation (subject to re-arming, R-M5XPE) or held back, including repeat clicks while held back. Advise enlarging
  the window only if the disclosure didn't fit in it or was too tall beside the pointer. Otherwise advise moving the
  pointer away and hovering again. Over-limit files stay silent.
- R-Y1J1E: A refused link's explanation may cover the top of an approval card while the pointer stays; the card stays
  keyboard-answerable (accepted gap).

**What a click does**

- R-N7S0F: A plain click on a file link only downloads.
- R-XRKHP: Downloadable files must be readable regular files of at most 100 MB, including while transferring;
  directories are refused.
- R-M10FN: The desktop app saves into Downloads under a unique name, shows where, and leaves no partial file on failure
  (except a crash or force-quit).
- R-XWERQ: One list, reachable by pointer and keyboard from any session or tab, shows each running download's file, any
  nonempty session title, bytes received and, when known, the total with a thin progress bar. Cancel acts immediately
  without asking, stops only that download and leaves no partial file (double-click and completion race in detail). Once
  the whole file arrives, "Saving…" replaces Cancel. Waiting results (R-9XT34) show the file, any nonempty session title
  and the saved path or failure reason. They survive a reset but not Quit and stay until they move to a notice or the
  user closes the list after they came into view.
- R-9XT34: Download status shows at the top of that terminal: success fades after a few seconds; a failure names the
  file and stays until the next click or download there, a newer failure replaces it, the unreachable-host card moves it
  to a notice, the user leaves the session in the sidebar or the window resets. A download goes on after its session is
  left or its tab closed (Cancel in the downloads list, which reports nothing, Quit and a window reset still end it). If
  the terminal or chat it was started in isn't the one shown when it ends, or is dimmed under that card, a notice that
  stays until dismissed names the file and, when it has a nonempty title, the session, and says where the file was saved
  or why it failed. A result that got no notice and that the user may have missed (cases in detail) waits in the
  downloads list (R-XWERQ). A disconnect covering a still-fading save on the shown terminal or chat leaves its final
  path and any opening error in Downloads without a notice. Leaving a session in the sidebar or a window reset moves
  undismissed download failures to Downloads, including those on hidden tabs. A voluntary switch alone never puts a
  success there. A result cleared from Downloads never goes back.
- R-EDXZZ: Desktop Cmd-click (Ctrl-click elsewhere) also opens the saved file when its final extension is in the helm's
  shared list and still matches the extension disclosed at hover (defaults and conditions in detail).
- R-3RJ9Q: Desktop Shift-Cmd-click (Shift-Ctrl-click elsewhere) copies the file's contents to the clipboard instead,
  saving and opening nothing.
- R-S05N7: A contents copy reads at most 10 MB and accepts only UTF-8 text without NUL or, on macOS, signature-checked
  images of a fixed built-in set of raster formats, independent of the user's list of types to open (AVIF refused).
- R-NY7J3: Copy status reads "Copying…", then "Copied to clipboard" (fades) or "Copy failed:" with the reason and file
  name (stays until next click). A copy refused because its disclosure wasn't shown in full (clipped, covered, closed or
  held back, R-FAJVX) says it cannot copy. One cancelled by a newer write or copy says it was skipped without falsely
  claiming a newer copy succeeded (R-1JGRX). A copy cut off because its terminal or chat went away, or failing where its
  status isn't in view, reports in a notice (detail). If the file stops arriving partway, say it could not be read to
  the end and the host may have disconnected, without blaming the helm.
- R-1JGRX: Any later clipboard write inside Farhelm (a selection, a copy shortcut or button, a program's clipboard
  write) or starting another file-contents copy that begins reading cancels a pending contents copy at the click, even
  if that newer copy later fails; copies in other apps are not seen.
- R-4NRBB: On a Mac, the desktop app sets the macOS quarantine flag on every file it saves, before the file's contents
  appear under its saved name; a save fails and says why if the file can't be marked, Farhelm can't tell whether the
  drive keeps the mark apart, or the mark can't be confirmed after a companion-file rename. Exception: a drive that
  drops the mark as the contents arrive shows them unmarked until Farhelm removes them, or for good if the removal fails
  or after a crash or force-quit at that moment (detail).

**File types to open with Cmd-click**

- R-BTDV3: Desktop apps' **File types to open with Cmd-click** (Ctrl-click off macOS) defaults to a listed set; an empty
  list disables opening (default in detail).
- R-6ZMAP: The desktop settings show a prominent warning beside the open-types field for listed types outside md, txt,
  json, log and the default image types (wording in detail).
- R-66G6T: The file-types field warns once per listed type outside the safe set (HTML-like and unknown types
  differently), following the draft as typed; a refused save changes nothing.

**Trust across the host boundary**

- R-6NG78: Any file the session's account can read is in reach, within existing shell authority; the hover discloses the
  agent-provided target before an explicit click.
- R-MCW64: Only the helm can ask the supervisor for file reads.
- R-XH6XQ: Clicking a disclosed downloadable terminal file path (what counts as a click: R-M5XPE) transfers that file
  from the session's host; the click authorizes the transfer, including for agent-controlled files.
- R-TYWK4: Only an explicit Cmd-click (Ctrl-click off macOS) in the desktop app opens a completed save with the default
  app; a plain click never does.
- R-E25N5: The helm opens a saved file only when its final extension (ASCII case-insensitive) is on the shared list and
  matches the extension shown at hover; an empty list opens nothing, and any listed type, HTML included, can open.
- R-6WGM2: A copy-contents click is the same cross-host transfer into the clipboard: no file saved, nothing opened, only
  text or (macOS) an image of a built-in raster format (R-S05N7).

**Power loss**

- R-45469: Terminal file downloads and managed checkouts need not survive power loss or a system crash, even right after
  reporting success (accepted).
- R-4884P: The power-loss exemption covers only terminal downloads and managed checkouts, not release or provisioning
  downloads; attachments keep their own best-effort rule.
- R-5Z6TC: The power-loss exemption does not weaken the prohibitions on database corruption, bricking an installation or
  similar lasting damage.
- R-5BT61: Only critical state (for example, the installer's installation and the helm's and supervisors' own SQLite
  databases) may carry a power-loss durability requirement, under existing contracts; the exemption adds none.

## Rules

### R-0XTTT: Printed paths can be downloaded

enforced_by: test:crates/farhelm/tests/e2e/file_downloads.rs::stat_and_credit_paced_download_use_the_session_host,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_saves_into_downloads_and_the_line_says_where

### R-57YR9: What counts as a file path

Absolute and `~/` paths, and relative paths containing a slash or a file extension, count; plain words, version numbers
and plain scheme-bearing text do not.

enforced_by: test:crates/gui/farhelm-grid-model/tests/paths.rs::diagnostic_ranges_and_anchors_are_not_part_of_the_path,
test:crates/gui/farhelm-grid-model/tests/paths.rs::table_borders_and_assignments_bound_printed_paths,
test:crates/gui/farhelm-grid-model/tests/paths.rs::paths_exclude_diagnostic_locations_prose_punctuation_urls_and_versions,
test:crates/gui/farhelm-grid-model/tests/paths.rs::version_spellings_stay_out_including_a_long_near_match

### R-N67K8: Suffixes, punctuation and the base directory

The marks are the stops `。` `．` `｡`, the commas `、` `，` `､`, and the closing brackets `〉` `》` `」` `』` `】` `〕`
`〗` `〙` `〛` `）` `］` `｝` `｠` `｣`. Chinese and Japanese text puts no space after them, so they end a link even when
more text follows. A file name or an unescaped address that contains one is cut there.

Diagnostic suffixes include `:line`, `:line:col`, ranges (`:12-58`, `:12:4-20`, `:12:4-15:8`) and anchors (`#L12`,
`#L12-L20`, `#L12-20`). Start after the first `=` if no `/` precedes it and `/`, `~/`, `./` or `../` immediately
follows, as in `--out=/srv/a.csv`. Otherwise keep `=` in the name, as in `dir/a=b.txt`. The text after the prefix must
still qualify as a path (R-57YR9).

One colon after a path, or after its line/column suffix, counts as trailing punctuation, as in `src/a.c:12:5: error`.

enforced_by: test:crates/gui/farhelm-grid-model/tests/paths.rs::diagnostic_ranges_and_anchors_are_not_part_of_the_path,
test:crates/gui/farhelm-grid-model/tests/paths.rs::table_borders_and_assignments_bound_printed_paths,
test:crates/gui/farhelm-grid-model/tests/paths.rs::paths_exclude_diagnostic_locations_prose_punctuation_urls_and_versions,
test:crates/gui/farhelm-grid-model/tests/paths.rs::cjk_marks_end_printed_paths_and_separate_what_follows,
test:crates/gui/farhelm-grid-model/tests/links.rs::cjk_marks_end_printed_urls_on_and_off_the_grid,
test:crates/farhelm-supervisor/src/service/downloads.rs::paths_use_session_cwd_and_captured_home

### R-7RD79: Hyperlink cells are never part of a path

A printed path never includes a cell that a program's hyperlink owns, whatever its scheme and even where conceal hides
it, and such a cell is never skipped as padding or indentation when a cut path is joined.

enforced_by:
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_concealed_program_link_keeps_ownership_over_a_printed_path,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_hyperlinks_space_is_never_padding_or_indentation_for_a_cut,
test:crates/gui/farhelm-grid-model/tests/paths.rs::plain_text_before_a_hyperlink_never_borrows_its_label_as_a_path

### R-017WP: Only http and https hyperlinks are live

Program (OSC 8) hyperlink schemes are explicitly limited to http and https. A hyperlink with any other scheme, `file://`
included, is inert: it gets no pointer, underline, hover, display, file check or click, and with mouse reporting on, a
press on it reaches the program as a press on plain text does. Its cells stay the hyperlink's, so its text is not taken
for a printed URL or path either. Only printed paths reach the file check and transfer path: to offer a file for
download, a program prints its path.

enforced_by: test:crates/gui/farhelm-grid-model/tests/paths.rs::program_hyperlinks_name_no_file_whatever_their_scheme,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_hyperlink_that_is_not_a_web_address_is_inert

### R-9DENH: No whitespace in file names

Accepted gap: detection does not try to support file names that contain whitespace.

enforced_by: review

### R-1TGWM: A path cut by a program's line break

A deliberate exception to conservative recognition. A path cut by a program's line break links to the joined path from
either half when all of these hold:

- the head row ends in an unclosed path-like token with no trailing sentence or label punctuation or diagnostic location
  suffix (R-N67K8, ignoring padding after it);
- the next row starts with its continuation (indentation is ignored), which does not begin a new `~/` path root, a
  repeated decorative divider line, or `,`, `;`, `!`, `?` or `:`;
- that continuation would not fit in the head row's remaining columns after allowing up to four columns for a TUI's
  right margin;
- both the head's final token and the joined token meet the ordinary path rules, so a plain word cannot donate a head.

The exception covers one isolated pair of rows, not chains of hard breaks; soft-wrapped rows never take part. Ordinary
terminal wraps still join as before.

Two complete paths printed one per line can meet all of these conditions. So when the host reports that the joined path
doesn't exist or can't be read (which is what it reports when the first row's path is a file, not a folder), each row's
own path is offered and checked instead, for as long as the pointer stays on the joined path's cells and its text is
unchanged. A later hover asks for the joined path first again. A check that gets no answer from the host, or any other
answer, changes nothing.

enforced_by:
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_path_cut_near_the_right_edge_joins_through_a_soft_wrap_and_a_program_break,
test:crates/gui/farhelm-grid-model/tests/paths.rs::cut_paths_keep_delimiters_column_limits_and_the_two_row_boundary,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_plain_word_cannot_donate_a_head_to_a_cut_path,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_head_ending_in_punctuation_or_a_label_never_joins_the_path_below,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_tail_that_opens_a_new_home_path_is_never_a_continuation,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_divider_line_below_a_path_is_never_its_continuation,
test:crates/gui/farhelm-grid-model/tests/paths.rs::a_cut_of_the_reported_path_still_joins_wherever_it_falls,
test:crates/gui/farhelm-grid-model/tests/paths.rs::the_row_lookup_gives_each_rows_own_path_under_a_join,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::both_halves_of_a_cut_path_check_and_save_the_whole_file,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::two_paths_that_look_like_one_cut_path_are_each_offered,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::only_a_missing_joined_path_gives_way_and_only_while_its_text_stays,
test:crates/farhelm-supervisor/src/service/downloads.rs::stat_checks_kind_readability_size_and_symlink_target

### R-F53V8: A silent check, then a disclosure

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_hover_is_silent_until_the_host_confirms_the_file_is_ready,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::unsuccessful_file_checks_stay_silent_and_admit_nothing,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::the_pointing_hand_waits_for_a_ready_check_on_a_printed_path,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_file_over_the_download_limit_is_disclosed_without_inviting_a_click,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::every_click_on_a_file_over_the_download_limit_does_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_path_over_the_download_limit_is_disclosed_and_its_clicks_do_nothing

### R-HDDB6: Each hover checks afresh

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::each_hover_checks_afresh_and_leaving_cancels,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_rewrite_under_the_pointer_withdraws_the_check_only_when_the_paths_text_changes,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::output_replacing_a_held_back_over_limit_path_checks_the_new_path

### R-PEJ30: The file hover's layout

The hover uses a file icon and bright name, the host and full directory on a second line, and decimal size with the
action hints (or the over-limit notice) on a third. A left stripe and size color show:

- under 1 MB: green;
- 1–10 MB: blue stripe with a neutral size;
- 10–100 MB: amber;
- over 100 MB (too large to download): red stripe and size, with `too large to download (100 MB limit)` in place of
  action hints.

A file with an unknown size uses a neutral stripe.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::sizes_and_tiers_use_decimal_boundaries_including_the_exact_limit,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::icons_distinguish_documents_pdfs_images_and_archives,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::an_over_limit_file_names_the_limit_in_place_of_the_action_hints,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_file_over_the_download_limit_is_disclosed_without_inviting_a_click,
review

### R-FAC96: The open and copy hints

Only an eligible desktop file (one the helm would open: R-EDXZZ, R-E25N5) has the opening hint, which advertises the
platform modifier. A downloadable file whose size the host reported as at most 10 MB has the copy hint ("⇧⌘-click to
copy contents", "Shift-Ctrl-click to copy contents" elsewhere), and a larger one says "too large to copy contents" in
its place; neither applies to an image on Linux. A file of unknown size has neither the copy hint nor the too-large
text. A file over the 100 MB download limit has no opening or copy hint, only the over-limit notice (R-PEJ30).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::hints_offer_opening_only_where_the_helm_does_with_the_platforms_modifier,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::the_copy_hint_appears_only_where_a_copy_can_be_attempted,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::an_over_limit_file_names_the_limit_in_place_of_the_action_hints,
test:crates/farhelm-helm/src/downloads.rs::stat_exposes_open_hint_only_with_native_capability

### R-KBW56: Unsafe characters in file names are shown

File disclosures and transfer messages make presentation-unsafe characters visible, distinguish literal escape notation
from escaped characters, and preserve repeated spaces.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_hosts_file_name_with_format_characters_is_shown_with_them_visible,
review

### R-7NSYZ: Lookalike file names

Accepted gap: file disclosures and transfer messages do not guarantee that names differing only by leading or trailing
spaces, other Unicode spaces, or lookalike letters render differently.

Why: a trailing space only makes a file less openable, and in the usual case the program that could plant such a name
can already write the file it imitates.

enforced_by: review

### R-M5XPE: The press and release that authorize a transfer

A click while the disclosure has yet to paint or is only waiting for presentation does nothing. A painted disclosure
that's clipped, covered, closed after presentation or held back gets the refusal in R-FAJVX. To transfer or open the
file, the user presses while that hover's disclosure is fully visible and uncovered and has been presented on screen
that way, then releases on the same link before the disclosure is replaced. The link text must stay unchanged from
hover. A disclosure drawn clipped or covered starts the wait again: once it is back in full view, a click does nothing
until a frame showing it whole has been presented. The press closes the card. A partial redraw that changes the link
text withdraws transfer and opening permission even if the terminal library retains its old target. A cover over the
disclosure from another Farhelm surface, such as an approval card, a tunnel-error notice, or a display-only indicator
(quick-launch sequence pill, launch pill, keyboard-focus tooltip), blocks the click if observed at press or release.

In a terminal, only the first click of a double- or triple-click can transfer, open or copy the file. Later clicks get
an explanation only on a downloadable file still held back after a refusal or over the pointer (R-FAJVX). A directly
integrated agent's transcript judges each click on its own, as an exception to R-Z6HX9.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_before_the_answer_has_painted_stays_silent,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_before_the_panel_is_shown_stays_silent,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_second_click_before_the_panel_is_shown_stays_silent,
test:crates/gui/farhelm-gui/src/terminal/disclosure/tests.rs::a_panel_first_shown_hidden_waits_for_a_clear_frame,
test:crates/gui/farhelm-gui/src/terminal/disclosure/tests.rs::a_panel_hidden_for_one_frame_waits_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_before_the_file_display_is_shown_stays_silent,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_second_click_before_the_file_display_is_shown_stays_silent,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::an_answer_landing_between_press_and_release_leaves_the_click_silent,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_replacement_file_check_cannot_inherit_a_press,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_closed_file_preview_says_to_hover_again_on_every_click,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_double_click_saves_a_file_once,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_double_click_on_a_held_back_file_leaves_its_explanation,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_double_copy_click_leaves_the_files_contents_on_the_clipboard,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_right_after_output_changed_the_path_is_judged_on_the_new_text,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_covered_file_panel_refuses_the_transfer_even_if_the_press_dismisses_the_cover

### R-FAJVX: When a file click gets an explanation

Refuse a click on a downloadable file with a visible explanation if its disclosure is clipped or covered at the click
(even before presentation), closed after a clear presentation (e.g. with Escape), or was held back over the pointer.
Closing a disclosure while it waits for a clear frame to reach the screen leaves that wait in force, including when a
cover restarted it (R-M5XPE). While the link stays held back, repeat clicks get the same reason. Download and Open both
say the file can't be downloaded. Copy says it can't be copied (R-NY7J3).

Advise enlarging the window and hovering again only if the disclosure extended outside the window's content area or was
too tall to fit either above or below the pointer (R-5V0FF). Otherwise advise moving the pointer away and hovering
again. If another panel covered the disclosure, say so. A file over the download limit is never clickable (R-F53V8).
Clicks on it do nothing and explain nothing in all these cases.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_hold_over_a_dismissed_file_preview_says_to_hover_again,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_closed_file_preview_says_to_hover_again_on_every_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_after_escape_closed_the_file_preview_says_to_hover_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_file_preview_held_back_over_a_moved_pointer_still_fits,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_whose_file_details_are_not_fully_visible_is_refused,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_clipped_or_covered_panel_refuses_even_before_it_is_shown,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_file_panel_held_back_over_its_pointer_explains_the_refusal,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_clipped_or_covered_over_limit_disclosure_refuses_nothing

### R-Y1J1E: A refusal may cover an approval card

Accepted gap: while the pointer stays on a refused link, its explanation may cover the top of an approval card,
including its heading and the requesting session and host. The card stays answerable from the keyboard meanwhile; the
cover ends when the pointer leaves the link.

enforced_by: review

### R-N7S0F: A plain click only downloads

A plain click saves the file; it does not open or copy it.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::each_click_chord_names_exactly_one_action,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_saves_into_downloads_and_the_line_says_where

### R-XRKHP: Which files can be fetched

enforced_by:
test:crates/farhelm-supervisor/src/service/downloads.rs::stat_checks_kind_readability_size_and_symlink_target,
test:crates/farhelm-supervisor/src/service/downloads.rs::credit_paces_read_and_growth_past_limit_fails,
test:crates/farhelm/tests/e2e/file_downloads.rs::oversized_file_refusals_preserve_the_shared_connection

### R-M10FN: Saving into Downloads

The desktop app saves into Downloads under a unique name and shows where it went, with no partial file after failure or
interruption.

Accepted gap: a crash or force-quit mid-transfer can leave its partial file behind. Where the Downloads drive has no
hard links, or on a Mac keeps the download mark in a separate file (R-4NRBB), a crash or force-quit while the finished
file is put in place can leave an empty file under the saved name.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::desktop_save_uses_unique_names_and_cleans_a_failed_transfer,
test:crates/farhelm-helm/src/downloads.rs::cancelled_desktop_save_removes_staging_and_aborts_the_host,
test:crates/farhelm-helm/src/downloads.rs::quit_never_falls_between_reservation_and_rename,
test:crates/farhelm-common/src/files.rs::a_failure_without_hard_links_leaves_no_reservation,
test:crates/farhelm-common/src/files.rs::skipping_links_still_skips_taken_names_and_cleans_up,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_click_saves_into_downloads_and_the_line_says_where, review

### R-XWERQ: The downloads list

The session is left out when its title is empty. Cancel acts at once, without asking, and only on its own download. The
later clicks of a double-click cancel nothing more, since the next row can move under the pointer (R-6V6DF). Cancel is
offered until the whole file has arrived. After that the row says "Saving…", and the save finishes and is reported. The
total is what the host reported, and a file that changes while it is read can pass it. Accepted gap: a Cancel pressed
just as the file finishes arriving can leave the finished file in Downloads with nothing said.

A waiting result names the file and, when it has a nonempty title, the session, and says where the file was saved or why
it failed. One that was never scrolled into view, or that arrived after the list was last drawn, stays for next time. A
close the user didn't make, such as a window reset, removes none. Waiting results survive a window reset (R-TQH4R) but
not Quit.

enforced_by: test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::closing_clears_only_results_brought_into_view,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::a_result_arriving_after_the_last_frame_waits_for_next_time,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::the_row_and_cancel_name_the_escaped_file,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::a_double_click_cancels_only_one_download,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::only_the_bar_is_clamped_to_the_reported_size,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::a_focused_cancel_disappearing_returns_focus_to_the_panel,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::cancel_from_another_session_abandons_only_its_save,
test:crates/gui/farhelm-gui/src/layers/downloads/tests.rs::a_keyboard_user_can_scroll_past_rows_without_buttons

### R-9XT34: Download status

A terminal's saves and its contents copy share one status line (R-GJ3JZ): a success that finishes while a failure shows
is not shown there.

A terminal or chat under the unreachable-host card (R-WHJ9X) draws no status line. A download's failure that is on the
line when the card goes up moves to a notice, and so does each one that a newer failure replaced there: a host that
drops away usually fails all its downloads just before.

A cancelled download reports no outcome, neither on the line nor in a notice. What the line says then is R-GJ3JZ's.

A result waits in the downloads list when it gets no notice and Farhelm's window was inactive or a dialog was open over
it when it ended, or another result kept it off the line or replaced it there before it had faded or been pressed away.
A failure that moves to a notice when the card goes up leaves the list. A cancelled download leaves no result there
either.

A disconnect covering a still-fading save on the shown terminal or chat leaves its final path and any opening error in
Downloads without a notice. Leaving a session in the sidebar or a window reset moves undismissed download failures to
Downloads, including those on hidden tabs. A voluntary switch alone never puts a success there. A result cleared from
Downloads never goes back.

A disconnect here includes a stream reconnect card, the unreachable-host card and a window reset. On sidebar departure
or a window reset remove those failures from the line and from any pending notices on retained surfaces, even for a
result already cleared from Downloads. Leave copy outcomes alone.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_in_an_inactive_window_waits_past_the_fade,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_reconnect_keeps_a_fading_save,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::dimming_keeps_only_a_shown_fading_save,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_reset_keeps_a_fading_save,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::departure_does_not_recreate_a_seen_failure,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::departure_restores_a_replaced_copy_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_disconnect_keeps_only_a_still_visible_chat_save,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::leaving_chat_does_not_keep_a_fading_save,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::sidebar_departure_moves_the_shell_and_parked_chats_failures_once,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_keeps_the_shell_and_chat_failures_once,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::displacement_keeps_a_finished_download_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::file_failures_behind_a_shell_tab_still_post_notices,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_leaves_a_cleared_download_and_its_replacing_copy_failure_alone,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_leaves_a_dismissed_failure_and_a_hidden_success_alone,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_rewritten_reply_keeps_save_results_on_the_chat_line,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_behind_settings_waits,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_replaced_save_and_one_behind_a_failure_both_wait,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_result_seen_before_replacement_stays_seen,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::cancel_from_another_session_abandons_only_its_save,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::cancelling_a_chats_save_clears_its_line_without_a_notice,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_success_fades_and_a_failure_stays_until_the_next_press_or_download,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_outlives_the_hover_and_the_terminal,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_that_fails_after_switching_sessions_says_why,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_that_ends_in_the_terminal_shown_posts_no_notice,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_that_ends_behind_another_tab_posts_a_notice,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_save_that_fails_in_a_dimmed_terminal_posts_a_notice,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_save_that_fails_in_a_dimmed_chat_reports_in_a_notice,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_failure_in_view_moves_to_a_notice_when_the_terminal_is_dimmed,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::every_failure_in_view_moves_to_a_notice_when_the_terminal_is_dimmed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_failure_in_view_moves_to_a_notice_when_the_chat_is_dimmed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_save_that_ends_in_a_parked_chat_reports_in_a_notice

### R-EDXZZ: Cmd-click opens listed file types

In the desktop app, Cmd-click on macOS (Ctrl-click elsewhere) also opens the completed save with the default app when
the saved file's final extension is in the helm's shared list (R-BTDV3), case-insensitively. The list defaults to .md,
.txt, .json and the common image types .png, .jpg, .jpeg, .gif, .webp, .bmp and .avif, and the saved file must still
have the same final extension as the path disclosed at hover. Other types are saved without opening; an opening failure
leaves the save successful and says why it was not opened.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::the_modifier_click_opens_only_what_the_helm_offered,
test:crates/farhelm-helm/src/downloads.rs::only_listed_final_extensions_may_open,
test:crates/farhelm-helm/src/downloads.rs::native_open_uses_only_published_allowlisted_save_and_preserves_failures

### R-3RJ9Q: Shift-Cmd-click copies the contents

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_click_puts_the_contents_on_the_clipboard_without_saving

### R-S05N7: What a contents copy accepts

A copy reads at most 10 MB (10,000,000 bytes), and only an explicit list of contents reaches the clipboard: valid UTF-8
text with no NUL byte (SVG included), and on macOS a .png, .jpg, .jpeg, .webp, .gif, .bmp, .tif, .tiff or .ico image
whose contents begin with that format's signature (`crates/gui/farhelm-gui/src/terminal/files/copy.rs`). That image list
is fixed: the user's **File types to open with Cmd-click** list (R-BTDV3) governs opening only, so an AVIF image is
refused even though that list includes .avif by default, and emptying that list does not stop image copies. A file named
as a listed image whose contents are not that image is refused, never copied as text, and anything else is refused with
a reason. A file the hover measured over 10 MB is refused before anything is read, and so is an image on Linux.

Accepted gap: Linux copies text only for now; images are refused there.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::only_text_and_listed_images_reach_the_clipboard,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::hopeless_copies_are_refused_before_reading,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_file_the_hover_measured_over_the_cap_is_refused_before_reading,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::images_copy_on_a_mac_and_are_refused_before_reading_on_linux,
test:crates/farhelm-helm-client/src/transfers/tests.rs::download_bytes_reads_exactly_the_cap_and_refuses_one_byte_more

### R-NY7J3: Copy status

A copy's status says "Copying…", then "Copied to clipboard", which fades like a save's success, or "Copy failed:" with
the reason and the file name on a separate line. Both stay until the next click. "Copied" means Farhelm handed the
contents to the system clipboard, which stays best-effort. A copy refused because its disclosure wasn't shown in full
(clipped, covered, closed or held back, R-FAJVX) says it cannot copy. A copy cancelled by a newer clipboard write or by
starting another file-contents copy says it was skipped and fades like a success, using wording that stays truthful even
if a newer file-contents copy later fails (R-1JGRX). The copy shares the terminal's one status line with its saves
(R-GJ3JZ), so a copy's success or skipped notice that finishes while a failure shows is not shown.

A copy whose file stops arriving partway says that the file could not be read to the end and that the host may have
disconnected, never that the connection to the helm was lost.

A copy ends with its terminal or chat. Whatever takes that away while the window stays connected, such as opening
another session, closing the tab or deleting the session, cancels the copy, and a notice that stays until dismissed
names the file and, when it has a nonempty title, the session, and says that nothing was copied. A chat kept running out
of view goes on with its copy, but only for as long as it is kept, and its shell tabs go on with theirs only while its
unfinished work keeps them too (R-CZFGC). Letting either go cancels its copy with the same notice. A copy that fails
while its terminal or chat isn't the one shown, or is dimmed under the unreachable-host card (R-WHJ9X), gives the reason
in such a notice, and a copy's failure that is on the line when that card goes up moves to one, as a download's does
(R-9XT34). No notice follows a copy that succeeds out of view, one that a newer clipboard write or copy had already
cancelled (R-1JGRX), or one that a window reset or Quit ends.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::departure_restores_a_replaced_copy_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::leaving_chat_restores_the_file_name_of_a_displaced_copy_failure,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::switching_sessions_cancels_the_terminals_copy,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::deleting_a_session_cancels_its_copy,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::closing_a_tab_cancels_its_copy,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_chat_cancels_its_copy_when_the_prompt_settles,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_recent_chat_keeps_its_copy_until_it_leaves_the_five,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_copy_that_fails_in_a_parked_chat_reports_in_a_notice,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_rewritten_reply_keeps_copy_errors_on_the_chat_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::file_failures_behind_a_shell_tab_still_post_notices,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_copy_that_fails_in_a_dimmed_chat_reports_in_a_notice,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_that_fails_in_a_dimmed_terminal_posts_its_reason,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_that_fails_behind_another_tab_posts_its_reason,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_hidden_copy_can_still_succeed_silently,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::failures_a_copys_failure_replaced_move_to_notices_when_the_terminal_is_dimmed,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::leaving_with_the_file_display_open_cancels_one_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::leaving_after_a_newer_write_abandons_the_copy_silently,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::only_the_latest_copy_reaches_the_clipboard,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::quitting_abandons_the_copy_silently,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_reset_ends_a_copy_silently,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_reset_that_drops_the_terminal_reports_only_the_connection_loss,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::displacement_ends_a_copy_silently,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_click_puts_the_contents_on_the_clipboard_without_saving,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_after_escape_closed_the_file_preview_says_to_hover_again,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_refused_for_a_clipped_display_says_it_could_not_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_refused_for_a_held_back_display_says_it_could_not_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_later_clipboard_write_in_the_app_cancels_a_pending_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_cancelled_by_a_newer_copy_that_fails_says_only_that_it_was_skipped,
review

### R-1JGRX: The newer copy wins

A contents copy can take several seconds to read, a big file on a remote host especially. Any clipboard write inside
Farhelm that comes after the click and before the read finishes — a completed selection in a terminal (R-TASG4), a copy
shortcut, a copy button anywhere in the app, or a terminal program's clipboard write (R-FARNY) — cancels it, and so does
starting another file-contents copy that passes pre-read checks and begins reading (including in another terminal), at
the click, even if that newer copy later fails before writing to the clipboard. A newer contents copy refused before
reading does not cancel an earlier one. The cancelled copy puts nothing on the clipboard, and its status says the copy
was skipped (R-NY7J3), so an abandoned older copy never overwrites what came after it. Copies made in other apps are not
seen, and a contents copy that finishes after one still replaces it.

Why: the last thing the user copied is what a paste should give, as everywhere else.

Coverage: the tests pin each kind of write the terminal makes, the copy controls' shared write and a text field's Copy
and Cut; that no other code writes the clipboard without counting is review.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::only_the_latest_copy_reaches_the_clipboard,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_later_clipboard_write_in_the_app_cancels_a_pending_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_survives_writes_before_it_and_writes_that_leave_the_clipboard_alone,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_file_the_hover_measured_over_the_cap_is_refused_before_reading,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_refused_before_reading_keeps_this_terminals_earlier_copy,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_cancelled_by_a_newer_copy_that_fails_says_only_that_it_was_skipped,
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::a_copy_button_click_counts_as_a_clipboard_write,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_fields_copy_and_cut_count_as_clipboard_writes_only_when_they_write,
review

### R-4NRBB: Saved files are marked as downloaded

macOS then treats a saved file as it treats a browser download, its warnings included, whoever opens it. A contents copy
(R-6WGM2) saves no file and has no mark. A hard link leaves the mark behind on a drive that keeps it in a file beside
the saved one, so a save there takes its name as on a drive without hard links (R-SH24Q). The empty file under that name
is marked before the contents replace it, and the save then checks that the mark is still there. If the mark is missing
or can't be checked, the saved file is removed and the save fails. If removing it fails too, the file stays, and the
error names it and says not to open it. A save also fails when Farhelm can't tell whether the drive keeps the mark
apart. Exception: if such a drive drops the mark as the contents arrive, they are there unmarked until they are removed,
and a crash or force-quit in that moment can leave them. Whether SMB and NFS drives keep the mark through this has not
been checked on a real Mac.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::a_saved_file_carries_the_download_mark_from_the_start,
test:crates/farhelm-helm/src/downloads.rs::a_save_that_cannot_be_marked_fails_and_leaves_no_file,
test:crates/farhelm-helm/src/downloads.rs::a_mark_kept_apart_from_the_file_is_never_left_behind,
test:crates/farhelm-helm/src/downloads.rs::a_failed_companion_lookup_refuses_the_save,
test:crates/farhelm-helm/src/downloads.rs::quit_waits_for_removal_when_the_download_mark_cannot_be_verified,
test:crates/farhelm-helm/src/downloads.rs::a_failed_removal_names_the_unverified_download,
test:crates/farhelm-helm/src/downloads.rs::the_download_mark_has_the_usual_form, review

### R-BTDV3: The file types field

In every desktop app, the **Terminal** section of Settings has a free-form, comma-separated **File types to open with
Cmd-click** field (Ctrl-click outside macOS). It defaults to `md, txt, json, png, jpg, jpeg, gif, webp, bmp, avif`;
saving an empty list disables opening while downloads still save. The field requires an explicit, acknowledged save, but
its value lives in the helm's shared preference row.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::the_field_shows_the_default_then_follows_a_pushed_list,
test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::an_empty_field_saves_an_empty_list,
test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::enter_never_saves,
test:crates/farhelm-proto/src/open_extensions.rs::default_types_are_safe_and_svg_is_not

### R-6ZMAP: The open-types warnings

In the desktop settings dialog, listed types outside `md`, `txt`, `json`, `log` and the default list's image types
(.png, .jpg, .jpeg, .gif, .webp, .bmp, .avif) get a prominent warning beside the field:

- for HTML-like types, the warning explains that an agent-written page can run scripts in the browser, open web
  addresses outside Farhelm's link permissions, and send cross-site requests to services on the user's machine,
  including localhost on other ports; those requests may carry the service's cookies even though the page cannot read
  them directly;
- for other unrecognized types, it explains that Farhelm does not restrict the default app's handling of the file and
  that opening an agent-written file may run code.

enforced_by: test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::a_safe_draft_has_no_warnings,
test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::the_html_family_gets_the_browser_warning, review

### R-66G6T: Warnings follow the draft

Beyond R-6ZMAP (which types are warned about, and the words): the dialog shows one warning beside the field for each
listed type that needs one, HTML-like types with the browser-specific warning and all other unrecognized types with the
generic one. The warnings follow the draft as typed, including when another entry is malformed. A refused save leaves
the draft and the current helm policy unchanged and shows the reason inline.

enforced_by: test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::an_unsafe_draft_warns_once_per_type,
test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::repeated_safe_types_do_not_hide_a_later_warning,
test:crates/gui/farhelm-gui/src/settings/file_types_tests.rs::a_refused_save_keeps_the_draft_and_shows_the_helms_words,
review

### R-6NG78: Reach is the session's own authority

This is the trust boundary for file reads: the transfer reaches nothing the session's shell could not already read.

enforced_by: review

### R-MCW64: Only the helm asks for file reads

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create,
review

### R-XH6XQ: The click authorizes the transfer

Beyond R-F53V8 (the hover shows host, resolved path and size before a click can download): clicking a disclosed
downloadable file path transfers that file from the session's host to the user's machine. Any file the session's Unix
account can read is in reach. The click authorizes this transfer across the host boundary, including for
agent-controlled files.

enforced_by: test:crates/farhelm/tests/e2e/file_downloads.rs::stat_and_credit_paced_download_use_the_session_host,
review

### R-TYWK4: Opening needs an explicit gesture

Beyond R-EDXZZ (which saves open): only an explicit Cmd-click in the desktop app (Ctrl-click on non-macOS desktop
builds) also opens the completed local save with the default app; a plain click only downloads.

enforced_by: test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::each_click_chord_names_exactly_one_action,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::the_modifier_click_opens_only_what_the_helm_offered

### R-E25N5: The helm decides what opens

Beyond R-EDXZZ (the shared list, its default and the final-extension match): the helm makes the check, ignoring ASCII
case, against a shared user-chosen list (default .md, .txt, .json, .png, .jpg, .jpeg, .gif, .webp, .bmp and .avif). An
empty list opens nothing; any listed type can open, including HTML if the user adds it.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::only_listed_final_extensions_may_open,
test:crates/farhelm-proto/src/open_extensions.rs::distinguishes_unset_empty_and_invalid_storage

### R-6WGM2: A copy is the same transfer

Beyond R-3RJ9Q (Shift-Cmd-click, or Shift-Ctrl-click off macOS, copies instead of saving or opening): a copy-contents
click is the same transfer across the host boundary, with the bytes delivered to the local clipboard instead: it saves
no file, opens nothing, and puts on the clipboard only text or, on macOS, an image of one of the built-in raster formats
R-S05N7 lists (not the user's list of types to open).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_copy_click_puts_the_contents_on_the_clipboard_without_saving,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::only_text_and_listed_images_reach_the_clipboard

### R-45469: Downloads and checkouts need not survive power loss

Accepted (confirmed by the maintainer on 2026-10-14): files saved by downloading a file path from a session's terminal,
and managed checkouts, are not required to survive a power loss or system crash, including immediately after an
operation reports success. The checkouts part relies on this rule for checkouts.

enforced_by: review

### R-4884P: What the exemption covers

Release and provisioning downloads are not covered, and attachments keep their own best-effort rule in the attachments
part.

enforced_by: review

### R-5Z6TC: What the exemption does not weaken

enforced_by: review

### R-5BT61: Critical state keeps its existing contracts

Critical state is, for example, the installation the installer writes and the helm's and supervisors' own SQLite
databases. It may be held to a power-loss durability requirement only under its existing contracts.

enforced_by: review
