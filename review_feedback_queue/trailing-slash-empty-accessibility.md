# The slash menu’s no-match status is missing from the accessibility tree

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Screen readers miss the message that no command matches.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l36`, log line 90, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:726-730`

TLDR: If the agent withdraws the last matching choice, the menu shows “No matching command” visually but gives screen
readers only the list name.

Details: At the reviewed hash crates/gui/farhelm-gui/src/direct_agent/slash.rs:704-708,726-730 names the list Commands
and appends EMPTY_TEXT as a plain static string in an unnamed div. The installed source dependency is vendored
(Cargo.toml:262,294). vendor/gpui-pre/src/elements/text.rs:32-36,84-92,256-312 requires an ID for accessible text, and
the static string has no ID or accessibility role. The enclosing label does not include the message. The same branch is
present at tip slash.rs:72-76,703-707,725-729. Reachable when SessionMetaUpdated removes the last choice with the menu
still open, as in crates/gui/farhelm-gui/src/direct_agent/tests.rs:4362 at review and :5310-5335 at tip. That test
checks the separate note after Enter, not this status before Enter. CONTRACT/keyboard-focus.md:161-169 R-R6TZG requires
all displayed status text to be exposed. Use an identified accessible text/status node and check its label after
withdrawal and its removal when choices return. This is a missing status, not a claim about a particular speech engine
or an inaccessible warning on a populated row.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.
