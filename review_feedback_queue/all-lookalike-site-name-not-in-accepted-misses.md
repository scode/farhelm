# A site name spelled entirely in look-alike letters gets no warning, and the spec doesn't list that miss

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Link text can imitate a familiar site using only foreign letters that look like the English ones, and Farhelm shows no
warning, although the same trick with one English letter left in does warn. The panel shown when hovering the link still
names the real destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`. The likely outcome is a spec amendment.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The doc comment at `link_claims/scan.rs:269-274` calls this an 'Accepted gap', but it is a
code comment. No rule accepts it: R-6KVKF doesn't list it and R-4880G's text reads the other way.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:285`

`lookalike_ending` requires an ASCII letter somewhere in the name (`scan.rs:285`), so a bare host with every letter
replaced matches no ending and mentions no address. Its doc comment (`scan.rs:269-274`) calls this an accepted gap, and
the reason is sound: glued abbreviations in Russian or Greek prose would otherwise warn. But R-4880G
(`CONTRACT/terminal-links.md`) says a dotted host counts when its ending `looks like one with a non-ASCII letter`,
without that condition, and R-6KVKF, the list of accepted misses, does not include it. So code and spec disagree about a
deliberate tradeoff. With a path (a `/` after it) the host is still not recognized, because the ending is not real; the
doc comment's `with a scheme or path in front of it, it is still compared` holds only for a scheme. No test pins the
miss itself.

Route: any OSC 8 hyperlink with such a label. Verify by reading.

Fix: either add the gap to R-6KVKF, or count such a name when a `/` follows it, which prose abbreviations rarely have.

Confidence: confirmed by source reading, not executed.

Possible cover: the code comment at `scan.rs:269-274`; no rule text.
