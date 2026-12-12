# A blank model or effort label hides the active value from the status line

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

If the agent supplies a blank label, the status line can hide the active model or effort.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l59`, log line 135, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:2757-2769`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
Farhelm can show “model” or “effort” with no value beside it, even though the active choice has an ID the menu shows.
The value is missing from the accessible name too.

Details: At the reviewed commit crates/gui/farhelm-gui/src/direct_agent/view.rs:2692-2707,2757-2769 uses the ID when a
choice is missing but always takes the name for a matching choice.

At tip :3086-3102,3152-3164 the same lookup remains. An advertised choice can have a normal ID and an explicitly empty
name. crates/farhelm-supervisor/src/direct_agent/acp.rs:2074-2079,2774-2807,2822-2832 defaults only a missing or
non-string name to the ID, and direct_agent/transcript.rs:63-77 keeps an empty label.
crates/farhelm-proto/src/direct_agent.rs:637-646,835-843 checks only the maximum label length. GUI
host_text.rs:97-101,491-494,601-612 puts the chosen text into the sentence and its accessible name without adding an ID.
The menu does include that ID (direct_agent/slash.rs:790-802).

R-QHC43 CONTRACT/direct-agents.md:48-51 says “the status line shows the active model and effort alongside the mode when
advertised”. An empty label fails to convey the active setting even with ample room. Use the escaped current ID for an
empty or space-only display label, keeping R-67S0N direct_agent/CONTRACT.md:144-149.

Check the status text and its accessible name alongside tip direct_agent/tests.rs:4891-4919 with a short ID and empty
choice name.

Bucket: other.

Confidence: confirmed by source for admitted agent metadata. No execution or claim about any particular vendor. No wrong
configuration change established.

possible_cover: l18 concerns truncation with long labels and retains the name for assistive technology. This loses the
value before layout. proposed_drop: false. Basis: cited source and R-QHC43.

Verification: R-QHC43 appears at CONTRACT/direct-agents.md:41-44 in the reviewed commit and :48-51 at tip. Supervisor
acp.rs:1186-1193 stores those options unchanged and crates/gui/farhelm-gui/src/direct_agent/transcript.rs:497 adopts the
metadata directly. crates/farhelm-proto/src/text.rs:149-155 escapes an empty string to an empty string.
host_text.rs:97-101,146-151,162-169,646-658 uses that spelling for both drawing and naming, with only invisible
direction isolates added for drawing. No blank placeholder is used here. Detect blank display values before choosing the
label, for example via text.rs:157-167, so a visible escaped control still displays normally.
