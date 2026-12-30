# Grid model: internals

Rules for changing how this crate recognizes printed file paths and judges a hyperlink's visible label against its
destination. The GUI-wide rules (no gpui here, no unwrap or expect) come from `crates/gui`.

## Summary

**Path recognition**

- R-M9PZS: Path recognition maps each byte of its text to its owning cell, keeping wide and combined glyphs.
- R-1ZDXK: A path a program broke over two rows is rejoined only for one isolated pair of rows meeting every condition
  in the detail; consecutive possible cuts are left alone.
- R-JTMKN: File links introduce no shell directory tracking and no hover cache.

**Address recognition**

- R-K8Q84: Link-claim scanning matches addresses on a view folded per grapheme cluster: NFKC, the look-alike table,
  format characters and most combining marks removed (scripts in detail).
- R-BT6PW: Link-claim scanning stays linear in the label's length: at most twelve counted steps per UTF-16 unit on
  adversarial labels.
- R-PQ8AW: Which dotted names count as sites rests on a snapshot of IANA's root zone list; every two-letter ending in
  that snapshot and outside the excluded list counts as a site with nothing after it. A refresh keeps IANA's `# Version`
  first line.

**Label reading**

- R-XZPGE: A seam between label rows is soft only where the hyperlink's own runs meet edge to edge; a hard seam with
  unseen target ink beside it always separates.
- R-F5PSM: The label reader notes unseen runs with ink and the hyperlink's target on the label's rows, matched by target
  rather than identity.

## Rules

### R-M9PZS: Path text maps to its cells

enforced_by: test:tests/paths.rs::path_cells_map_through_wide_combining_and_wrapped_cells

### R-1ZDXK: One program-broken pair of rows is rejoined, under strict conditions

A deliberate exception reconstructs one isolated pair of rows broken by a program rather than the terminal. All of these
must hold:

- neither row is part of a soft wrap: the head neither continues the row above nor wraps, the tail does not wrap onto a
  row that exists, and the head is not the last row above an alternate screen;
- the head's last token has no whitespace, quote, bracket or mark R-N67K8 lists after it apart from space padding, and
  the existing tokenizer recognizes it as a path (a plain word before an absolute path is not a cut) that ends exactly
  there, with nothing stripped from its end (sentence punctuation, a diagnostic location suffix per R-N67K8) and no
  trailing colon;
- the tail's first token has only space indentation before it and does not begin with `,`, `;`, `!`, `?` or `:`, with
  `~/`, a box-drawing or block glyph, or a divider of three or more consecutive glyphs in any mix of box drawing, block
  elements and ASCII `-`, `=`, `_`, `*` and `~`;
- that token is longer in terminal columns than the head's unused columns minus a four-column right-margin allowance;
- the existing tokenizer recognizes the joined token.

Both checks read the full line, so URI chunk exclusions and diagnostic suffixes still apply. Both halves share the whole
target and mapped range, with padding and indentation left out of the target. Consecutive possible hard cuts are left
unchanged rather than reconstructing a three-row path. Terminal wrap handling and the 8192-unit bound (R-1A6GH) remain
in force. The model can also give a row's own path without the join, which the terminal offers when the host reports the
joined path missing or unreadable (R-1TGWM). The terminal's view remembers that for the current hover; the model
doesn't.

The head and tail exclusions exist because the fit rule cannot tell a cut from a TUI's own hard-wrapped output, whose
full-width rows end in a sentence or label and whose next row can be another path or a drawn rule. A tail may still
start with `/` or `.`, since a program may break a path before a slash or a hidden name's dot; a path broken right after
a `.`, another sentence mark or a colon (a `:line` location included) is not joined, because its head reads as finished
there. One or two leading ASCII marks can belong to a file name. Check the raw row for a divider before splitting at a
table border so `--│` still counts as three glyphs.

enforced_by: test:tests/paths.rs::a_cut_counts_internal_brackets_in_the_tail,
test:tests/paths.rs::a_path_cut_near_the_right_edge_joins_through_a_soft_wrap_and_a_program_break,
test:tests/paths.rs::cut_paths_keep_delimiters_column_limits_and_the_two_row_boundary,
test:tests/paths.rs::a_cut_paths_continuation_ends_at_a_cjk_mark,
test:tests/paths.rs::a_plain_word_cannot_donate_a_head_to_a_cut_path,
test:tests/paths.rs::a_head_ending_in_punctuation_or_a_label_never_joins_the_path_below,
test:tests/paths.rs::a_tail_that_opens_a_new_home_path_is_never_a_continuation,
test:tests/paths.rs::a_divider_line_below_a_path_is_never_its_continuation,
test:tests/paths.rs::the_divider_rule_needs_three_rule_glyphs_at_the_tails_start,
test:tests/paths.rs::a_cut_of_the_reported_path_still_joins_wherever_it_falls,
test:tests/paths.rs::the_row_lookup_gives_each_rows_own_path_under_a_join

### R-JTMKN: No shell directory tracking or hover cache

enforced_by: review

### R-K8Q84: Addresses are recognized on a folded view

The scanner (`src/link_claims.rs`, folding in `src/link_claims/fold.rs`) folds one extended grapheme cluster at a time:
NFKC through `icu_normalizer`, the look-alike table, format characters removed, and combining marks removed except on
letters of scripts other than Latin, Greek and Cyrillic, where they are spelling. This decides which disguised addresses
the hover's warning catches.

enforced_by: test:src/link_claims/tests.rs::disguised_addresses_still_warn,
test:src/link_claims/tests.rs::honest_marks_do_not_disguise_a_host,
test:src/link_claims/tests.rs::invisible_characters_inside_an_address_still_warn

### R-BT6PW: Label scanning is linear

Some passes count bytes, so labels of multi-byte characters cost more per unit.

enforced_by: test:src/link_claims/tests.rs::scanning_takes_at_most_twelve_steps_per_unit

### R-PQ8AW: Site endings come from IANA's root zone snapshot

The snapshot is `src/link_claims/tlds.txt`; the excluded list is in `src/link_claims/endings.rs`. To refresh the
snapshot, download https://data.iana.org/TLD/tlds-alpha-by-domain.txt with plain `curl` (no credentials or identifying
headers are needed), replace the file whole, keeping IANA's `# Version` first line, and run the grid model's tests. A
refresh can change which bare names count as sites.

enforced_by: test:src/link_claims/tests.rs::the_ending_lists_come_from_the_snapshot, review

### R-XZPGE: Soft and hard seams

`GridModel::edge_seam` finds a soft seam when the previous row's piece reaches its last text column and this row's
starts at column 0. A program that fills a row and writes CR LF draws exactly what a wrap draws. Generated ids can
continue both there and across an indented break that passes the wrap-fit test (R-4F29C). In the latter case the seam
stays hard for the two readings (R-6P3VV). An identity lookup includes up to 128 preceding rows so that even the last
piece of an over-budget chain sees the overflow (R-6JPXJ).

The recorded link oracle (`tests/fixtures/links-oracle.json`) checks each queried row's coverage even when the link
extends beyond that row. It guards warnings only in the safety direction. The cases these rules quiet are listed in
`tests/fixtures/links-oracle-exceptions.json` (documented in `tests/fixtures/README.md`).

enforced_by: test:tests/links.rs::a_seam_is_soft_only_where_the_hyperlink_itself_wraps,
test:tests/links.rs::a_hyperlink_that_fills_its_row_joins_the_next_row_without_a_wrap,
test:tests/links.rs::pinned_cell_links_and_label_join_oracle, review

### R-F5PSM: Unseen runs are matched by target

An unseen run has no visible identity, so target is the only match available.

enforced_by: test:tests/links.rs::a_hidden_suffix_leaves_the_label_and_warns_hidden,
test:tests/links.rs::a_hidden_middle_piece_warns_from_either_visible_piece
