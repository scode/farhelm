# A refused menu click can leave the withdrawn /clear warning attached to a different choice

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

A refused model or effort choice can leave the warning for a different, withdrawn command beside the menu.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q21`, log line 73, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1941-1953,1974-1979`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR After a withdrawn agent command prompts the user to choose
again, clicking an unavailable setting can leave the original “That command is no longer shown” beside a menu that still
lists the setting. Source only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. A draft consisting just of the slash lists
all built-ins and advertised commands (GUI direct_agent/slash.rs:248-270). With the agent’s clear picked, its withdrawal
leaves no highlight. Enter sets PICK_GONE_TEXT (view.rs:1465-1492). Clicking a listed model or effort with no
corresponding option takes slash.rs:437-443,823-826 to view.rs:1941-1953,1974-1979. Unlike arrow navigation at
:1781-1787, that path leaves both the withdrawn highlight identity and clear_refusal intact. With the old row still
absent :3667-3677 cannot retire it. INTERNALS.md:307-311 R-51AQN says the refusal ends when “the user edits, chooses
another row or dismisses the menu.” Align click selection and keyboard choice on refusal and check the visible reason
after an unavailable setting row click.

Bucket other.

Confidence confirmed by source for the stale note.

possible_cover interpreting a click on a listed but unavailable setting as no choice, but the row is enabled and has a
command handler. Distinct from slash:l19 visibility of the separate setting warning. No data loss inferred.
proposed_drop false. At reviewed commit view.rs:1909-1921,1942-1947. OptionRow defaults enabled (GUI
components/option_row.rs:97-109) and its in_popover only positions help (:113-117). Its click forwards to the handler
without dismissing (:202-216). GUI layers.rs:71-74 describes dismissal on outside press, Escape or loss of anchor. Thus
a click inside on this refused command leaves the withdrawn-pick guard and note active. Avoid resetting highlight to
None indiscriminately, which would select the destructive default on the slash draft.
