+++
summary = "One terminal attachment's grid screen, history, selection and links from the supervisor's grid stream, without gpui: decode and order checks, link and file-path recognition, link-label disclosure verdicts, unseen-ink contrast."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/grid"]
implements = ["terminal-core","terminal-links","file-links","direct-agents","open-url-and-tunnels"]

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "what ends a printed address or path (R-D3RVW, R-E1B0S) and how the length bounds apply to addresses (R-1A6GH) take the summary to 2.74 KB, over the 2.5 KB cap; left for summary maintenance"
+++

# Grid model: contract

The GPUI terminal and the direct-agent pane use this crate to recognize links, check where they go and decide where a
word ends. The calling contract for the grid stream itself is in the crate's `README.md` and has no rules here yet.

## Summary

**Selection**

- R-PDQXS: Terminal and direct-agent double-click share one exported set of word separators. Changing it changes both.

**Printed file paths**

- R-NGDBY: Printed file paths are recognized conservatively, after program hyperlinks (OSC 8) and printed web links, in
  link order; `text_links` applies the same rules to one plain-text line, offering no links past the length limit
  (R-1A6GH).
- R-2F1VQ: Plain schemes and protocol-relative tokens are never file paths.
- R-E1B0S: Whitespace, quotes, braces, angle brackets, U+2500–U+259F and the marks in R-N67K8 delimit printed paths.
  Parentheses and square brackets also delimit them unless a balanced pair has path text on both sides and the contents
  aren't a path (detail). Farhelm can't offer a file name containing a delimiter whole.
- R-H06PD: A cell a program's hyperlink owns never becomes part of a printed path, a path cut, or a cut's padding
  (details in detail).
- R-1A6GH: A logical line over 8192 UTF-16 units, or reaching more than 128 rows past its first, is not linkified; for
  printed web addresses on the grid the bounds apply to the rows read around them (detail).

**Hyperlinks and hidden text**

- R-PZBP1: `TerminalLink::file_path` names a file only for a printed path, never for a program's hyperlink of any
  scheme.
- R-458GX: `web_target` admits only http and https; the terminal acts on a program's hyperlink only through it: a plain
  click opens its parsed serialization, and a Mac tunnel click hands the helm the target as received. `loopback_port`
  judges the parsed host; `tunnel_port` whether the raw link can be tunneled.
- R-V6974: A run is unseen when it has something to draw and its WCAG contrast against its background is below 1.35:1
  (dim text modeled as a half-alpha blend of encoded sRGB): printed URL detection blanks it and hyperlink identity
  leaves it out.
- R-D3RVW: U+2500–U+259F and the marks R-N67K8 lists delimit printed URLs on the grid and in `text_links`; of the
  punctuation and `*` emphasis around a URL, only what the detail lists is left out of it.
- R-53NPC: One OSC 8 resolver gives all visible ranges and one disclosure per link (R-CS2FZ). Over budget (R-6JPXJ),
  return only the hovered range and warn incomplete with no label on every row.
- R-WESKB: Within budget, changes to visible text or unseen target ink on any row change the link, prompting a fresh
  hover judgment and invalidating a press.

**Link warnings**

- R-6JPXJ: A hyperlink label over 128 rows or 8,192 UTF-16 units is incomplete from every row (on a one-row label the
  unit budget applies to each visible stretch separately); reading stops at a row with no visible stretch.
- R-QFVNG: The disclosure verdict is incomplete when over budget or ambiguous (cases in detail), otherwise the per-seam
  judgment, whose mismatch stands only if a second judgment with every hard seam joined also mismatches; Hidden is added
  whenever unseen evidence exists.
- R-B0RDQ: Only a plain mismatch marks the differing middle of the target; a disguised or credentials warning marks
  nothing.

## Rules

### R-PDQXS: Word separators

Both the terminal and the direct-agent pane (R-85GG7) use `WORD_SEPARATORS`. Only the separators are shared. For
example, double-clicking the opening parenthesis of `(foo)` selects `(foo` in a terminal and only `(` in a transcript.
The transcript needs no grid state.

enforced_by: test:tests/model.rs::selection_word_and_line_ranges_match_cell_owned_text, review

### R-NGDBY: Printed file paths come last and are recognized conservatively

The recognizer is `src/paths.rs`; the order is the order in which a line's links are offered. `text_links` applies the
same web-address and path rules to one line of plain text that has no cells (a directly integrated agent's transcript
row): web addresses own their bytes first, and a line past the 8192 UTF-16 unit limit (R-1A6GH) is not linkified (offers
neither web addresses nor paths). `text_links_in_excerpt` applies them to a line cut at one or both ends and withholds
any match that may continue past a cut. The cut markers count toward the limit.

enforced_by: test:tests/paths.rs::hyperlinks_and_web_addresses_own_their_cells_and_a_path_never_opens_a_browser,
test:tests/paths.rs::a_line_of_plain_text_offers_web_addresses_and_paths_in_order,
test:tests/paths.rs::a_plain_text_line_past_the_unit_limit_offers_no_web_addresses_either,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_excerpt_does_not_link_fragments

### R-2F1VQ: Schemes are not paths

enforced_by: test:tests/paths.rs::paths_exclude_diagnostic_locations_prose_punctuation_urls_and_versions

### R-E1B0S: Paths containing a delimiter cannot be offered whole

Refines R-0XTTT. Keep a balanced pair and its nested brackets when a name character or `/` immediately precedes the
opening bracket, a name character, `/` or an extension immediately follows the closing bracket, and the contents don't
themselves qualify as a path. This keeps `app/[id]/page.tsx` and `report(1).pdf` whole. In `Update(src/main.rs)`,
`open(src/main.rs).read()`, `src/app.ts(12,5): error` and `[name](src/main.rs)`, only the path links. A bracket at an
excerpt cut can't establish the end of a path (R-NGDBY).

enforced_by: test:tests/paths.rs::only_internal_brackets_belong_to_printed_paths,
test:tests/paths.rs::brackets_do_not_settle_a_cut_excerpt,
test:tests/paths.rs::table_borders_and_assignments_bound_printed_paths,
test:tests/paths.rs::cut_paths_keep_delimiters_column_limits_and_the_two_row_boundary,
test:tests/paths.rs::cjk_marks_end_printed_paths_and_separate_what_follows, review

### R-H06PD: A printed path never takes a hyperlink's cells

A cell a program's hyperlink owns (`GridRow::owns_cell`, any scheme, concealed or not) is read as text, so tokens split
where they do on screen, but a candidate covering one is dropped before cuts are weighed against single-row fragments,
so it never displaces a valid neighbour. Such a cut still counts as a possible cut in the chain check, so refusing it
never lets a neighbouring cut join two rows of a three-row path. A cut's padding and indentation stop at such a cell, so
a hyperlink's space is never skipped to join across it.

enforced_by: test:tests/paths.rs::plain_text_before_a_hyperlink_never_borrows_its_label_as_a_path,
test:tests/paths.rs::a_hyperlinks_space_is_never_padding_or_indentation_for_a_cut,
test:tests/paths.rs::a_cut_refused_for_a_hyperlink_still_makes_its_rows_a_chain,
test:tests/paths.rs::a_concealed_program_link_keeps_ownership_over_a_printed_path

### R-1A6GH: Long logical lines are not linkified

The unit bound is `MAX_TEXT_UNITS` in `src/paths.rs`. For printed web addresses on the grid, both bounds apply to the
wrapped rows read above the asked row and to those below it, each ending at a row containing a blank or at the end of
the wrapped line, and to the address itself. Where the rows read pass a bound before such an end, an address with no
blank between it and that bound is not offered. An address that itself passes one is not offered. The bounds never cut
an address short.

enforced_by: test:tests/paths.rs::the_detector_reaches_129_rows_and_8192_units_of_a_wrapped_line,
test:tests/paths.rs::a_plain_text_line_past_the_unit_limit_offers_no_web_addresses_either,
test:tests/links.rs::a_long_wrapped_url_links_whole_or_not_at_all

### R-PZBP1: Only a printed path names a file

`TerminalLink::file_path` is in `src/paths.rs`.

enforced_by: test:tests/paths.rs::program_hyperlinks_name_no_file_whatever_their_scheme

### R-458GX: Only http and https hyperlinks are actionable

Beyond R-017WP: `web_target` (`src/links.rs`) sorts a program's hyperlink by its parsed target before the terminal acts
on it. A click sends the parsed serialization to the opener. A Mac Cmd-click the display offered a tunnel for instead
hands the helm the hyperlink's target as received, the same bytes `tunnel_port` measured; the helm parses it again and
opens only the rewritten tunnel URL (R-CBPTF). A hyperlink of any other scheme is still returned by the model, since its
cells stay owned, but it is not actionable.

Whether a link points at loopback and whether a tunnel can carry it are two questions. `loopback_port` answers the first
for any target `web_target` returned, by its parsed host (R-RN9SB's set), and reports port 0 as 0. `tunnel_port` answers
the second from the raw link: it must also be strictly written, at most 4096 bytes long, and not on port 0. So
`tunnel_port` returning nothing doesn't mean a link is safe to open on this Mac (R-47Y29).

enforced_by: test:tests/paths.rs::program_hyperlinks_name_no_file_whatever_their_scheme,
test:tests/links.rs::prose_detection_and_native_browser_scheme_boundary,
test:tests/links.rs::tunnel_ports_are_offered_only_for_normalized_loopback_and_wildcard_hosts,
test:tests/links.rs::loopback_is_judged_by_the_parsed_host_even_where_no_tunnel_can_go, review

### R-V6974: Unseen ink

`colors::unseen` (`src/colors.rs`, `HIDDEN_CONTRAST`) calls a run hidden when it has something to draw and its WCAG
contrast with its background is below 1.35:1, with dim text modeled as a half-alpha blend of the encoded sRGB values.
Printed URL detection blanks unseen runs exactly as it blanks concealed ones, and program hyperlinks leave them out of
their visible identity (`visible_link` in `src/links.rs`).

Why: GPUI's surface is a non-sRGB format and its blend unit mixes encoded values, so dim text is modeled on encoded
values.

enforced_by: test:src/colors.rs::unseen_is_concealed_or_low_contrast_with_something_to_draw,
test:src/colors.rs::a_dim_glyph_is_the_srgb_midpoint_of_its_colors,
test:tests/links.rs::a_printed_link_ends_before_hidden_text

### R-D3RVW: What ends a printed URL

Box Drawing and Block Elements often frame table cells. A border against a host name can make the URL unparseable.
Against a path it can silently include the next column.

`'`, `!`, `*`, `(` and `)` may stand inside a URL after its host. The URL ends before the first `)` that closes no `(`
in the URL, before a `(` that nothing in the URL closes, before the `](` of a Markdown link, before `';`, `*;` or `','`,
and before the next `'` or `*` when the same character stands directly before the URL. Trailing `'`, `:`, `,`, `.`, `!`,
`?`, `~`, `[`, `]` and `*` are dropped; a balanced `)` stays, and so does a `;`. A quote or `*` that opened further back
ends the URL only in the cases above. With other text directly behind it, as in `'See https://a.test/x'and`, it and that
text become part of the URL (accepted).

enforced_by: test:tests/links.rs::table_borders_end_printed_urls_on_and_off_the_grid,
test:tests/links.rs::cjk_marks_end_printed_urls_on_and_off_the_grid,
test:tests/links.rs::printed_urls_keep_their_parentheses_and_drop_the_texts

### R-53NPC: One extent for the link and its warning

The same resolution supplies `TerminalLink::ranges` with every visible stretch in row order and `link_disclosure` with
the rows, seams and unseen evidence it judges. Separate stretches confined to a single row resolve independently
(R-CS2FZ). The fallback range for an over-budget label must never be judged as a complete label.

enforced_by: test:tests/links.rs::pinned_cell_links_and_label_join_oracle,
test:tests/links.rs::an_explicit_label_over_the_row_budget_is_incomplete_from_every_row, review

### R-WESKB: Unseen evidence is part of link equality

Within budget, every stretch of a multi-row hyperlink gives an equal `TerminalLink`. Equality covers the whole label,
its visible ranges, unseen ink, ambiguity and whether the label exceeded the budget. Moving between rows keeps the same
hover, but a redraw can change the warning even when the text under the pointer stays put.

enforced_by: test:tests/links.rs::a_run_turning_hidden_on_the_hovered_row_changes_the_link,
test:tests/links.rs::sibling_row_edits_change_the_link_even_when_the_ranges_stay_put,
test:tests/links.rs::a_default_color_change_that_hides_a_run_changes_the_link

### R-6JPXJ: Label reading budget

The resolver (R-53NPC) reads each row's visible stretches of the hyperlink, stops at a row with none, and gives up past
128 rows or 8,192 UTF-16 units (a one-row label's stretches each get the unit budget).

enforced_by: test:tests/links.rs::an_explicit_label_over_the_row_budget_is_incomplete_from_every_row,
test:tests/links.rs::an_explicit_label_over_the_text_budget_is_incomplete_from_every_row,
test:tests/links.rs::a_generated_chain_over_the_row_budget_is_incomplete_from_every_row,
test:tests/links.rs::a_concealed_only_row_breaks_a_program_link_label

### R-QFVNG: The warning's verdict

The verdict is:

- incomplete with no text when over budget;
- incomplete when a multi-row label has a row with several stretches and any stretch mentions an address (the stretches
  are scanned one by one), or when unseen text with its target is on its rows;
- otherwise the per-seam reading judged by `link_claims::judge`, with a second judgment with every hard seam joined when
  the first mismatches; the mismatch stands only when both do.

enforced_by: test:tests/links.rs::a_row_with_several_stretches_makes_a_multi_row_label_incomplete,
test:tests/links.rs::stretches_of_a_one_row_label_are_judged_on_their_own,
test:tests/links.rs::labels_over_several_rows_join_and_separate_at_their_seams,
test:tests/links.rs::a_hidden_suffix_leaves_the_label_and_warns_hidden,
test:src/link_disclosure.rs::pinned_disclosure_policy_oracle

### R-B0RDQ: Only a plain mismatch marks the difference

`LinkDisclosure::difference` gives the mark. Only a plain mismatch has one: the target's middle left after the longest
common prefix, and then the longest common suffix, with the first mismatching address's parsed form
(`LinkWarning::address_parsed`), compared by character, with the suffix taken only from what the prefix left of the
shorter string so the two never overlap. A disguised or credentials warning marks nothing, because the parsed form of a
folded address, or of one with userinfo, does not spell the place the text shows.

enforced_by:
test:crates/gui/farhelm-grid-model/tests/links.rs::only_a_plain_mismatch_marks_where_the_destination_differs,
test:crates/gui/farhelm-grid-model/src/link_disclosure.rs::the_difference_is_the_targets_middle_between_a_common_prefix_and_suffix
