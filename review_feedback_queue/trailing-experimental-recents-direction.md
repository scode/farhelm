# Recent setup summaries mix the warning and saved values in one direction isolate

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

Recent setups and saved Cursor summaries can mix the experimental warning with right-to-left text from saved settings.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Recent setup summaries mix the warning and saved values in one direction isolate

Reviewer `badge/badge12`, log line 57, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/recents.rs:377-403`

TLDR: In recent-setup hover text the Experimental warning and the saved model and wrapper share one text-direction
boundary. The app loses the required separation between its labels and user-supplied text.

Details under crates/gui/farhelm-gui/src: launcher/recents.rs:380-383 adds the warning to the string joined to a raw
model, flags and wrapper at :328-355,395-403. launcher/view/search/start.rs:300-314 and
launcher/search.rs:374-385,472-481 convert the whole summary to one HostText. launcher/view/recents.rs:155-158 draws it
as one paragraph. host_text.rs:634-658 gives one isolate to each host part, so the model and wrapper have none of their
own. components/CONTRACT.md:192-203 R-V21EK requires “each host value inside a left-to-right isolate” and R-N9C6S says
“Host text is never concatenated with the app's words in any other way than a host sentence.” Build the summary as a
HostSentence with .text for app words and .host or .mono for each value and check each drawn boundary. Existing summary
already flattened other labels, this change adds warning text to it. Hidden controls are still escaped, the separate
badge and hint remain, and no spoofed authorization or security impact was established.

Bucket other, confirmed contract gap from source only. A demonstrated effect on consent would warrant highest.

possible_cover none. proposed_drop false, basis the combined value still violates the per-part rule. Tip
launcher/recents.rs:352-357,380-405 still flattens the values. The established ACP input here is a saved model ID or
wrapper. The generic flags append is not needed and no ACP Custom mode is assumed
(CONTRACT/launch-agent-options.md:53-55 R-QTED7). The later slash-command exception in components/CONTRACT.md:167-170
R-3K9DF only concerns completion and recall in the direct-agent editor. It does not change R-N9C6S or R-V21EK for
launcher tooltips. Incoming picker/p19 shares the underlying formatter. b6913e8adcae70703f332af438f55d705cdc6c78 and tip
crates/gui/farhelm-gui/src/launcher/view.rs:2101-2117 call the same summary_without_wrapper and wrap its returned String
once in HostText for the saved retired agent.

At tip launcher/recents.rs:331-341,373-407 flattens model and any flags there. The later retirement message is a
separate .text part. The affected ACP recent tooltip calls selection_summary at :352-358, extending that same string
with the wrapper. Treat as a shared formatting defect with two distinct callers. A common structured summary builder
should preserve the nested parts through the optional wrapper at both sinks.

Check saved Cursor model and flags separately from recent ACP model and wrapper.

R-V21EK and R-N9C6S apply to both. Neither path establishes authorization or a launch change. No proposed drop.

**possible cover** — Picker p19 shares summary_without_wrapper in the later saved Cursor status. Shared cause, different
display surfaces.

**proposed drop** — false

**bucket** — other

**confidence** — confirmed

**potentially highest** — false

**basis** — Per-value direction boundary omitted, no demonstrated security consequence. The later editor exception does
not apply. Shared formatter at launcher/recents.rs:352-358,373-407.

### The saved Cursor summary joins model and flags with application labels in one direction isolate

Reviewer `picker/p19`, log line 56, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/launcher/view.rs:2104-2114`

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 the newly added launcher/view.rs:2104-2114 displays
recents::summary_without_wrapper as a single host value. launcher/recents.rs:331-341,398-405 inserts raw model and
joined flag words into application text first. launcher/view/choices.rs:715-727 draws that sentence.
host_text.rs:491-499,634-658 isolates once per host part. crates/farhelm-proto/src/launch.rs:1192-1228 accepts non-ASCII
literal words, and launcher/request_tests.rs:445-469 shows saved Cursor Custom values are retained on both paths.
Construct the visible summary with distinct HostSentence host or mono parts and check each boundary. The final
retirement instruction is separately appended and outside the combined isolate.

**tldr** — The read-only summary of a saved Cursor session can mix right-to-left model or approval text with the
surrounding labels in Clone and Replace with.

**basis** — crates/gui/farhelm-gui/src/components/CONTRACT.md:192-203 R-V21EK requires “each host value inside a
left-to-right isolate”. R-N9C6S forbids concatenating host and application text outside a host sentence.

**confidence** — confirmed

**bucket** — other

**possible cover** — Extend badge12 with this additional user-visible surface introduced in #5297. Same formatter, but a
visible saved Cursor summary outside the recent tooltip and an agent supporting Custom. No separate duplicate report
intended.

**proposed drop** — false

**caveats** — Source-only contract violation. No rendering or security consequence observed. Host controls still escape
and Cursor submission is blocked. No evidence of spoofed consent.

## Triage note (Grok (old))

The `grok-build` plan (#5306) routed retired Grok (old) sessions through the same saved retired-agent summary path as
Cursor. During triage, check whether the saved Grok (old) summary hits the same isolate bug and widen the outcome if so.
