# Changing the agent or the permission erases typed flags, wrapper and conversation ID without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user can open More options and type a wrapper prefix before choosing an agent. Clicking the agent then replaces the
prefix with the one last used for that agent, or with nothing, and the launcher does not say so. If More options is
folded, only a small label there changes. The agent runs without the wrapper, which may have been the thing that set its
proxy, credentials or sandbox.

The same silent loss happens to a pasted conversation ID and to Custom permission flags when the user clicks another
agent and clicks back, for example after a misclick. The launch then starts a new conversation instead of continuing the
old one, or runs Guarded instead of with the flags. Custom flags also disappear when the user clicks Guarded or YOLO to
compare and returns to Custom, on the same agent.

## Details

Bucket: `high`, for the same reason `typed-model-dropped-by-launch-press.md` is: ordinary clicks lead to a launch that
is not what the user filled in, and the form does not say so. The text itself can be typed again and the result is
visible to someone who looks, which argues for `other`.

`switch_agent` (`crates/gui/farhelm-gui/src/launcher/draft.rs:871-902`) treats "no agent" to "first agent" as a switch.
On any switch it clears the conversation, calls `load_remembered_wrapper` (907-910), which overwrites the prefix without
looking at `wrapper_explicit`, and empties `permission_flags`. More options is drawn, with the wrapper field, before an
agent is chosen (`launcher/view/more_options.rs`). `reconcile_harness_selection`
(`crates/farhelm-proto/src/launcher.rs:169-174`) drops Custom and its flags on any agent change.

The notice comes from `reconciliation_notice` (`draft.rs:1646-1698`), which compares model, effort and permission only.
For the permission it speaks only if the new agent does not offer the old mode, so Claude with Custom to Codex, which
also offers Custom, says nothing while the mode becomes Guarded. The red banner with Undo appears only when the switch
makes the permission more dangerous. A dropped effort is announced, which makes the silence about the others more
misleading.

On the same agent, `choose_permissions` (`draft.rs:968-974`) empties the flags for every mode but Custom, and
`launcher/view/choices.rs:173-193` sets the notice to none. The flags are not sent unless the mode is Custom, so keeping
the text would be harmless; the Command tab already keeps its resume command's text while Resume is off. In a Clone,
Reset choices does not bring the source's flags back.

Verify: in draft tests, type a wrapper with no agent chosen, choose Claude, and read the wrapper and the edit's notice;
choose Codex from a Claude draft with Custom flags and read the notice.

Fix: keep a hand-typed prefix when there was no agent before. Otherwise keep each agent's typed values in the open draft
so that switching back restores them, keep the Custom flags' text while the agent stays the same, and name every typed
value a switch cleared in the notice, for example "Cleared the conversation ID and Custom permission flags, which were
for Claude."

Possible cover: R-KQFHG loads the new agent's prefix "over the old one, typed or not", with no reason, and speaks of
switching between agents. R-ZHT0B clears the conversation selector on a type change. R-P2C21 clears Custom words on an
agent change because they "would be easy to launch by mistake" on another agent; it does not mention a click on another
permission. None of them accepts that the user is not told. `restart-with-omits-changed-marks.md` is about the Changed
marks only.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
