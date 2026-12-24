# Japanese or Chinese text touching a site name hides it from the link warning or causes a false one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In languages written without spaces, link text such as `paypal.com` followed directly by Japanese words gets no warning
when the link goes elsewhere, and honest text with Japanese words directly before `github.com` warns although the link
does go to github.com. The panel shown when hovering the link still names the real destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`. The other half is a false alarm.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6KVKF (`CONTRACT/terminal-links.md`) accepts a listed set of misses. This one is not
listed.

Location: `crates/gui/farhelm-grid-model/src/link_claims/scan.rs:42`

NAME (`scan.rs:41-42`) accepts letters of every script, so neighbouring prose becomes part of the host. (1) Prose after:
the last label is `com` plus the prose. It is no real or bare ending, and `lookalike_ending` (`scan.rs:281-290`) only
considers Latin, Greek and Cyrillic letters, so qualify refuses and nothing is judged. (2) Prose before: the last label
is `com`, which qualifies, but the host is prose plus `github.com`, which parses to a different (punycode) host;
`host_only` comparison (`compare.rs:69-70`) differs and the hover says the text mentions another address. The module
knows such scripts put no space around a URL and handles exactly that for schemes (`scan.rs:383-413`,
`because those scripts don't put a space before a URL`; `tests.rs:322-345`), but not for bare hosts. R-4880G says an
address counts in prose. The accepted misses in R-6KVKF do not include this. No test covers a bare host touching such
prose; `only_confusable_scripts_make_a_look_alike_ending` (`tests.rs:678-706`) covers prose with no address in it.

Route: ordinary OSC 8 output from a program writing Japanese or Chinese. Verify by reading.

Fix: treat a change between ASCII and `OTHER_SCRIPT_LETTER` as a possible host boundary when the ASCII part qualifies on
its own, keeping genuine mixed-script hosts judged as today when a scheme or path marks them.

Confidence: confirmed by source reading, not executed.
