# Clicking a slash choice from the transcript leaves the editor unfocused

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Choosing a command from the transcript can leave keyboard focus outside the editor.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l12`, log line 63, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1667-1680`

TLDR: After Shift+Tab moves to the transcript, clicking a command that asks for a value leaves typing and arrow keys in
the transcript.

Details: In the reviewed direct_agent/tests.rs:3650-3700
(tab_completes_the_open_menus_row_and_shift_tab_still_reaches_the_transcript), Shift+Tab leaves the menu open with the
transcript focused. slash.rs:810-827 uses a never-focus option. layers/CONTRACT.md:330-334 R-RWZ0K says “a press on it
leaves focus where it was”. view.rs:1667-1701 fills the field without restoring its focus and 1746-1752 refuses
completion away from it. Tip view.rs:2338-2353,2967,3437 forwards only on surface focus or creation.

R-51AQN direct_agent/INTERNALS.md:285-286 says “a click on a row leaves focus in the editor”. Route focus through the
coordinator on an explicit click or reconcile the contract if focus should stay in the transcript. Check Shift+Tab
followed by a model row click and typing.

Bucket: other.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: R-RWZ0K prescribes generic popover behavior, R-1A6DV components/CONTRACT.md:238-242 prevents row focus,
neither explicitly resolves a click after Shift+Tab. proposed_drop: false. Basis: cited source and contract above.
Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: The test at tip direct_agent/tests.rs:4282-4311 establishes the
intended Shift+Tab focus transition and open menu, not a runtime observation. To reach Run::Fill use Shift+Tab while the
draft still contains just the command prefix, before Tab drills down, with a model advertised (slash.rs:440-443).
Clicking the builtin runs view.rs:1941-1952,1982-1988. components/option_row.rs:202-216 prevents default press focus and
components/text_input.rs:437-453 updates selection only. The generic popover's R-RWZ0K accounts for the retained focus,
while the specific R-51AQN promises editor focus. This is a mismatch of contracts on that path, not evidence the generic
popover alone is wrong. Retain other.
