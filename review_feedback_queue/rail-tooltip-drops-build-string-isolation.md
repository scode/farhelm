# A rail avatar's tooltip lets a too-new host's version string rearrange the surrounding words

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A host running a newer Farhelm reports a version string. If that string holds right-to-left letters, they can visually
rearrange the words around it in the host's rail tooltip, including the advice on what to update.

## Details

Bucket: `other`. Display only; no action follows from it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_list/host_rail/status.rs:93`

`state_words()` returns a String and, when `runs_newer_version` is true, appends `phase::hover`(&host.state)
(`host_rail/status.rs:91-94`). `phase::hover` builds a HostSentence but returns only `accessible_name()`, a plain string
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:207-239`). avatar() puts that string into the tooltip through
`.text(...)` (`crates/gui/farhelm-gui/src/session_list/host_rail.rs:824-827`), which stores it as `Part::App`
(`crates/gui/farhelm-gui/src/host_text.rs:503`). R-N9C6S (`crates/gui/farhelm-gui/src/components/CONTRACT.md`) says host
text is never concatenated with the app's words except in a host sentence. The rail test
`a_rail_tooltip_keeps_its_host_values_in_separate_isolates` checks alias and destination only.

Route: a VersionSkew host with a higher protocol, shown on its avatar's hover help. Hidden and control characters are
still escaped; only ordinary right-to-left letters keep their effect. From source, not observed.

Fix: have `state_words` build a HostSentence (`HostSentence::line` exists for this).

Reviewer's suggested bucket: other; display only, no action follows from it.

Confidence: confirmed from source for the rule break; the visual reordering is inferred.

Possible cover: none known; R-N9C6S is the rule contradicted.

The helm does not clean the string: the skewed host's build string enters the host state verbatim, bounded in length
only (`crates/farhelm-helm/src/manager.rs:5153-5165`), and is projected unchanged
(`crates/farhelm-helm/src/hosts.rs:133-145`), so `peer_text` is not applied and right-to-left letters reach the window.
