# A split CRLF on a resumed table can leave a valid row out of column sizing

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reply table can wrap differently live and after replay because a row was skipped when choosing column widths.

## Details

Review report selection-2/l2 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

Under crates/gui/farhelm-gui/src/direct_agent/, compare transcript.rs:1244-1250,3920-3933,3941-3947,4001-4012 and
table.rs:193-214. A full-width body row with a closing pipe and pending carriage return has an extra cell until the line
feed arrives. If another item settles the reply first, grid.rs:301-315,344 advances read over this literal surplus row
with measured_tail false. An interleaved append now keeps the occurrence. The line feed removes that carriage return and
makes the row valid, but read stays past it. Compare the measured values to a fresh layout with the complete CRLF under
R-PW8TS. Roll back read for every changed settled tail, popping sizing evidence only when the old tail contributed it.

Suggested bucket: other, requires interleaving at a line break

Confidence: confirmed by source for the documented append sequence

Possible cover: none

Proposed drop: none
