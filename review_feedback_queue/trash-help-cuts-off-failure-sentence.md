# With several hosts freeing space, the Trash button's help is cut before it says a delete failed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The Trash button's hover help ends with 'Some checkouts could not be deleted. Open the trash to see why.' When several
hosts are freeing space at once, their names push that sentence past the end of the tooltip, where it is cut off.
Hovering then does not show that a delete failed.

## Details

Bucket: `other`. Needs several hosts freeing space at once, and the dialog still shows the failure.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-3/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-AVV1M specifies the eight-line cut for short help. R-VVCRW gives help 'whose closing
sentences matter' the uncut form, but its text names only the agent mark's and permission shield's help. R-WC0GZ
requires the tooltip to say to open the trash to see why.

Location: `crates/gui/farhelm-gui/src/trash/listing.rs:623`.

`Snapshot::help` (`trash/listing.rs`) builds one sentence: 'Emptying the trash: freeing space on' with every freeing
host's name, then what the trash holds, then the refusal sentence last. `trash.rs` `render` passes it to
`HoverHelp::sentence`, the short form, which `layers/tooltip.rs` `tooltip_card` draws on a card at most 280 px wide with
`line_clamp(TOOLTIP_MAX_LINES)`, 8 lines (`theme.rs:631` and 637). A HostSentence is drawn as a single text
(`host_text.rs`, `impl RenderOnce for HostSentence`), so the cut applies to the whole help. Estimate, from character
counts and assumed average widths of 5.6 to 6.4 px at 12 px text: the end is lost from about 3 hosts with 30-character
names, 4 or 5 with 20 characters, or 5 to 8 with 12 characters. Route: Delete all across several hosts, one host refuses
a checkout, and the others are still removing. The sentence is visible again once few enough hosts are freeing space.
The control's accessible description keeps the full text. Naming every host with a delete in flight, instead of only the
last one as today, would make this more common. Fix: put the refusal first, use `HoverHelp::paragraphs`, or shorten a
long host list to a count. Verify: read the lines named, or lay out the help with the real text system as
`layers/tooltip_tests.rs` `paragraph_help_is_wider_and_unclamped_with_a_blank_line_between_paragraphs` does.

Confidence: likely. The cut, the order and the single text are confirmed from source; the unverified premise is the real
font's widths, which set how many hosts it takes.

Possible cover: R-AVV1M specifies the eight-line cut for short help. R-VVCRW gives help 'whose closing sentences matter'
the uncut form, but its text names only the agent mark's and permission shield's help. R-WC0GZ requires the tooltip to
say to open the trash to see why.
