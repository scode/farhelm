# The agent's own /clear, picked with the arrows and recalled after Ctrl+C, runs Farhelm's /clear

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a session whose agent offers its own clear command, you type /clear and move the highlight from Farhelm's clear to
the agent's. You press Ctrl+C, which empties the line, Up to bring it back, then Enter. Farhelm's clear runs: if the
agent is idle, a new conversation starts.

## Details

The finding also said that waiting prompts are deleted. That part is fixed: `/clear` now refuses while the agent is busy
or prompts wait, and changes nothing then (`R-BWGME`). Where the text below speaks of discarded prompts, it describes
the reviewed commit.

Bucket: `other`, as triage judged it. It was `highest` for the waiting prompts. The editor reads /clear, and the user
presses Enter on it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f7`, `gui-direct-tests-2/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: Possible cover: R-F8PMQ keeps the draft "without attachment chips, recordings or a lost
slash-menu pick", and R-51AQN says such a draft "was never submitted and comes back as the text it was, so a `/clear`
the user typed still runs Farhelm's `/clear`". That covers a typed /clear. Neither mentions that the user had picked the
agent's own row over it, or that waiting prompts are discarded, and R-P8XKC promises the opposite for a pick lost by a
closure.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:1972`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

- Route: type `/clear` exactly; Down onto the agent's row; Ctrl+C; Up until `/clear` shows (prompts in flight and
  waiting at the host come first in the history, view.rs:4595 on); Enter.
- `interrupt` (view.rs:4084 on) empties the editor and calls `end_history_walk(HistoryExit::Interrupt(text))` (4094).
  `HistoryExit::apply` (1972-1974) saves the text with `slash.completed`, which only Tab, or a prompt that came back,
  sets. An arrow pick lives in `slash.highlighted` and is not saved. `follow_slash(false)` then closes the menu, and
  `Slash::close` (slash.rs:1453) drops the highlight.
- `history_entries` (view.rs:4600) reads the entry through `slash::put_back_draft` (slash.rs:1025), which gives plain
  `/clear` no record. `browse` (view.rs:4662 on) closes the menu.
- `submit` (view.rs:3758) then has no selected row, no completed record and no lost pick, so `slash::typed`
  (slash.rs:749) returns NewConversation and `run_slash` (view.rs:5061) sends it.
- That Ctrl+C reaches `interrupt` with the menu open over an arrow pick is shown by
  `ctrl_c_leaves_no_pick_over_the_draft_it_empties` (crates/gui/farhelm-gui/src/direct_agent/tests.rs:26086). It types
  `/cl` and stops before Up and Enter, so no test found covers this route.
- Host side: R-BWGME discards all prompts queued there, 'including prompts from other agents', reports only counts, and
  'No discarded prompt is restored'. While a turn runs, the discard stands although the conversation remains.
- Limits: a `/clear` that was sent is not affected. `slash::put_back` (slash.rs:871) gives it a record, so it goes out
  as a prompt again. A fragment such as `/cl` comes back as `/cl` and goes out as a prompt, not as Farhelm's command. A
  pick completed with Tab keeps its record and is not affected.
- Why it is wrong: an arrow pick is the user's explicit choice between two commands of the same name, and it decides
  what Enter does over that draft. A close the user did not ask for keeps it (`check_lost_clear`, tests.rs:25861, pins a
  refusal), and so does Up and Down (tests.rs:26337). Clearing and recalling the same draft instead substitutes the
  destructive command without saying so.
- Other routes to the same outcome: the pick is lost when the host link drops, and the draft then goes to the history by
  sending an older prompt from a walk (pinned as intended by `a_set_aside_draft_keeps_no_lost_pick_in_the_history`,
  tests.rs:8546) or by Ctrl+C after the refusal; or the walk starts while the menu is hidden for lack of room. In these
  the pick was lost by a closure, and R-P8XKC says such a loss 'never lets the draft run Farhelm's `/clear` in its
  place', which contradicts the outcome. That sentence does not cover the Ctrl+C route, where the user cleared the
  draft.
- How to verify: extend the test at 26086 with `/clear` as the typed text, then Up and Enter, and look at what is sent.
- Fix: save the menu's pick with the kept entry, as the completed-command record already is, and bring it back on recall
  as a lost pick, so the existing refusal ('That command is no longer shown. Choose again.') applies. Change the test at
  8546 and the sentences in R-F8PMQ and R-51AQN with it.

Confidence: confirmed from source for the client's request and from the rule text for the host's discard; not observed
in a run.

Possible cover: R-F8PMQ and R-51AQN; the comment on `put_back_draft` (slash.rs:1017-1024): 'a `/clear` the user typed
and cleared still runs Farhelm's `/clear` when recalled (R-51AQN)';
spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md, 2026-12-18.

Reasons against reading the rules as cover: the reason R-51AQN gives (the user typed it) fits a typed `/clear` with no
other pick. Neither rule mentions that the user had picked the agent's row over that text, or that waiting prompts are
discarded. For a pick lost by a closure, R-P8XKC says that its 'loss never lets the draft run Farhelm's `/clear` in its
place'. The rules read in full are R-51AQN and R-F8PMQ in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` and
R-P8XKC in the `CONTRACT.md` beside it.
