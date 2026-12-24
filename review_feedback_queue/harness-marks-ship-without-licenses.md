# The desktop app ships MIT-licensed agent logos without their license notices

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The desktop app contains drawings copied from three MIT-licensed projects, and nothing a user receives with the app
holds those projects' notices, which the MIT License requires with every copy.

## Details

Bucket: `other`. A license obligation; no effect on how the app works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-4/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: None found: no rule or recorded decision accepting the omission in the spec tree, lore,
docs or the commits that added the notices (#3410, #3421). R-973H7 says 'code', so the maintainer may decide that marks
need no shipped notice.

Location: `crates/farhelm-desktop/src/lib.rs:140`.

`marks.rs` holds upstream path data unaltered (OPENCODE_RING at 219, OMP_PI at 207, MUSE_STEM and MUSE_DOTS at 225), and
assets/icons/harness-opencode.svg, harness-omp.svg and harness-muse.svg are generated from it and embedded by
`assets.rs`. `THIRD_PARTY_NOTICES.md` ('OpenCode sidebar mark', 'OMP sidebar mark', 'Muse sidebar mark') records the
source as MIT and quotes the notice, including the sentence that it 'shall be included in all copies or substantial
portions'. `licenses_text` (`lib.rs:140-147`) joins only the GUI crates' ported-code notices, the supervisor's, the
Unicode notice, dependencies.txt and the two font licenses. A search of dependencies.txt for the three copyright holders
('2025 opencode', 'Mario Zechner', 'Can B', 'Muse Code') finds nothing. The release archive adds only Farhelm's own
LICENSE and the icon file (dist-workspace.toml include, packaging/farhelm-desktop/dist.toml binaries), and no packaging
file names `THIRD_PARTY_NOTICES.md`. So the notices exist only in the source repository. R-973H7 (root
`INTERNALS.md:70`): 'Every binary that links code ported or derived from another project carries that project's license
notice, however small the part.' The mark data is copied source compiled into the binary; the rule says 'code', so
whether it means artwork too is a reading, but the MIT text quoted in the repository applies either way.
`docs/harness-marks.md`, 'Adding or changing a mark', step 2 asks only for the `THIRD_PARTY_NOTICES.md` entry, which is
how the shipped text was missed. The two notices tests (`the_desktop_binary_carries_the_dependency_notices`,
`licenses_carry_both_terminal_crates_ported_code_notices`) do not look for the marks. The Pi mark (MIT project, press
kit art) is in the same position with a less clear source; the Goose mark is Apache-2.0, whose license text the window
does show.

Settled from source; the built binary's output was not run.

Confidence: high that the notices are absent, medium that R-973H7 is meant to cover marks.

Possible cover: None found: no rule or recorded decision accepting the omission in the spec tree, lore, docs or the
commits that added the notices (#3410, #3421). R-973H7 says 'code', so the maintainer may decide that marks need no
shipped notice.
