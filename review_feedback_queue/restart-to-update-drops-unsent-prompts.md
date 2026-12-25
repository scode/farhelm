# Restart to update and Quit discard unsent prompts without asking or saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm asks the user to restart for an update and promises that sessions keep running. If they have a prompt half
written for an agent that uses Farhelm's own prompt box, in any session, it is gone when Farhelm reopens. So are answers
partly filled in for an agent's question. Nothing asks first and nothing says so. Quitting with Cmd+Q or closing the
window does the same.

## Details

The menu item's description is `Sessions keep running` and its hover ends in `Your sessions keep running.`
(`crates/gui/farhelm-gui/src/update_readout/view.rs:602-609`). `restart_with` quits as soon as the restart helper has
started (`crates/gui/farhelm-gui/src/desktop/updates.rs:151-161`). The other ways out,
`crates/gui/farhelm-gui/src/desktop/menu.rs:97` and `quit_when_closed` (`crates/gui/farhelm-gui/src/desktop.rs:85`),
also quit directly.

Prompt drafts and partly answered forms live in `PromptDrafts` (`crates/gui/farhelm-gui/src/drafts.rs:430-443`), which
is kept in memory only. Unsaved edits in Settings go the same way, although closing Settings itself asks
(`crates/gui/farhelm-gui/src/settings.rs:226`). Tunnels end with the app as well (R-C5RDQ). Text typed into an ordinary
terminal agent is safe, because that program keeps running, and prompts that were already sent or queued live on the
host.

The maintainer already declined one repair: `Keeping unfinished drafts after the app closes was not chosen` (plan
`keep-typed-messages`, and the outcome of `set-aside-draft-lost-on-session-switch.md`). What remains open is that the
app does not ask or say anything.

Fix within that decision: when any draft or partly filled form is not empty, ask before an update restart, a quit or
closing the window, and name the sessions. At the least, change the menu text so that it does not suggest that nothing
is lost.

Confidence: confirmed from source; not observed running.

Suggested bucket: `highest`, uncertain. A routine action that the app itself prompts for discards typed work behind a
reassuring label. The bucket rules leave out what the user can recreate in a moment, such as unsaved form input. Long
prompts half written in several sessions, with attached files and partly answered forms, are more than that, and the
queue keeps comparable losses in `highest` (`set-aside-draft-lost-on-session-switch.md`,
`dictation-lost-when-agent-exits.md`). If triage decides that unsent prompts do not count as user-owned work, this is
`high`. It affects only sessions with Farhelm's own prompt box.

Possible cover: R-R5MY8 specifies the menu and promises only that sessions keep running. R-WP6AH accepts that quitting
interrupts uploads and requests. `CONTRACT/direct-agents.md:536-537` says that a form's unsent answers are gone when the
app quits, without a reason. The recorded decision not to keep drafts after the app closes covers keeping them, not
asking first.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.

Files already attached to such a draft go with it. Drafts survive a switch between sessions, so users come to trust
them. The template editor already asks before it drops edits when its dialog closes. R-KD04V concerns only connection
resets.
