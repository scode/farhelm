# In a narrow sidebar a retired session's row shows no title and paints its prefix over the agent mark

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With the sidebar dragged close to its narrowest, sessions of the old container kind all read just 'Retired container ·',
with no title and the words drawn over the agent's icon. While a sandbox session is suspending there, its title
disappears too and its age slides under the row's menu button.

## Details

Bucket: `other`. Display only and near the minimum sidebar width; the hover card, the accessible name and the Delete
question still name the session. The widths are computed, not rendered.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The doc of title_element accepts that the title gives way to the retirement prefix. It
does not mention the prefix covering other marks, and it is not a spec rule.

Location: `crates/gui/farhelm-gui/src/session_list/row.rs:663`

`title_element` (`row.rs:663-698`) puts a `flex_none`, nowrap prefix in a `flex_1`/`min_w_0` box that has no overflow
clip, so when the box is narrower than the prefix the title gets zero width and the prefix paints past the box onto the
marks after it. `progress_title` before the title is `flex_none` as well (`row.rs:414-437`, 703-731), so there the later
fixed tracks move right instead. ListRow (`components/list_row.rs:120-175`) and the row's own wrapper do not clip.

Widths, from constants and the bundled font's advances (Inter SemiBold at 14 px, kerning ignored); nothing was rendered:

- Narrowest sidebar 296 (farhelm-proto `ui_channel.rs:1009`), list 239. Less the menu button 26 (`button.rs`: 5+14+5,
  plus 2 margin), its gap 6 and the row's left padding 12: 195 for the line.

- Fixed parts: two 12 px slots, 22 px agent track, at least 28.8 px age track, four 6 px gaps = 98.8. Title box: about
  96 px.

- "Retired container ·" is about 124 px: 28 px too wide, which is the 6 px gap plus the whole 22 px agent track. The
  title gets no width until the sidebar is about 328 px or wider. At the default 396 it has about 68 px.

- "Suspending…" with its spinner and gaps is about 118 px: the title gets nothing and the tracks move right by about 22
  px, or 38 px in a group (16 px indent), into the menu button's area. "Stopping…" is about 98 px: 2 px over, or 18 px
  in a group.

Route: drag the sidebar to its minimum with a retired containerized session listed, or suspend an environment session
there. `title_element`'s doc accepts that the title gives way so the retirement stays readable; it does not mention the
prefix covering other marks. `retired_tests.rs:75-77` uses the widest sidebar, so no test covers this.

Verify: render a retired row at `SIDEBAR_WIDTH_RANGE`.start() and compare the prefix's bounds with the agent track's.

Fix: let the prefix truncate or use a shorter mark when the line is narrow, keep some minimum width for the title, and
clip the box.

Reviewer's suggested bucket: other. It is cosmetic for the transient words; for retired rows it hides which session a
Delete-only row is, but the summary card, the accessible name and the Delete question still name it, and it needs a
sidebar near its minimum.

Confidence: likely; the unverified premise is the computed widths, never measured in a rendered frame.

Possible cover: none known.
