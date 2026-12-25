# A busy Codex reads idle when its title spinner is turned off or moved

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Codex lets users choose what its terminal title shows. Farhelm recognizes a working Codex mainly by the spinner at the
start of that title. A user who turned the title off, dropped the spinner or put the project name first therefore sees a
busy Codex as Idle whenever it is writing a reply. They take a half-written answer for finished work, the finished sound
may come early, and Restart stops the agent without asking. Users who only turned off Codex's animations are affected in
the same way. Nothing says that a Codex setting is the cause.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `high`. Few users change this setting, but for them the status is wrong on every turn of a first-class
agent. The reviewer also named the skipped Restart question, which could be read as losing a running process. It is kept
out of `highest` because the user chose Restart, which stops the agent in any case, and the conversation continues.
Triage may see that differently. A false Idle can also let a sandbox that is billed for its time suspend itself early
while the agent works (R-AM9XZ). R-0AT2H accepts that risk, and the processes are frozen and not lost.

`CodexReader::read` (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`, about 1141-1190) answers Working only
for a title that starts with a Braille character or for the on-screen `Working (…)` widget. R-H5DBS
(`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) says that this widget "appears only during tool runs, never
while prose streams". Otherwise a visible composer is read as definite Idle, so change counting never gets a say
although text is arriving.

OpenAI's configuration reference lists `tui.terminal_title` as an ordered list that defaults to
`["spinner", "project"]`, and says that `null` disables title updates. Codex's `/title` command edits it.

Turning off animations has the same effect without any change to the title. With `tui.animations = false`, or
`tui.effects.progress = false`, Codex draws no spinner in the title at all. That comes from a reading of Codex's own
source (`tui/src/chatwidget/status_surfaces.rs`) and was not observed on a screen. Approvals still read Waiting then,
because the fixed "[ ! ] Action Required" title is recognized.

The "Action Required" title goes with the same setting, but Codex's approvals and questions are also recognized by their
footers.

Verify by capturing a streaming turn with the title set to `["project"]` and feeding it to the reader.

Fix: have the per-session Codex profile that Farhelm writes set the title items it needs, or, when the title shows no
sign of a spinner, let change counting decide while the composer is visible. Setting the title items alone does not help
users who turned animations off; for them the second way is needed. At the least, say on the Codex page that status
needs the spinner first and animations on.

Confidence: likely. The reader and the vendor setting are confirmed; no screen with the changed setting was seen.
Possible cover: R-HSP22 accepts in general that status may be wrong. R-X67KB says that a clear, definite gap for Claude
Code or Codex is a defect.
