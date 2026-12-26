# Every finished command says "exit unknown", and nothing in the app explains it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In your first session you open the agent's work and see `run git status --short exit unknown`,
`run cargo test 84 lines · exit unknown`, and the same on every other command. You wonder whether the commands failed or
Farhelm lost track of them, open several and find normal output. After a while you stop reading the words, so they no
longer warn you either. Pointing at a row says only "Show or hide details".

## Details

`tool_stat` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2499-2538`) gives the status to every completed
command. The agent's stream carries no exit status, so no completed command can show anything else. The help is the same
for every drawer (`view.rs:1180`). The one explanation is on the website
(`website/src/content/docs/docs/agents/antigravity.md:186`).

Saying nothing would let a failed command pass for a success, so the information is worth keeping. Fix: explain it where
it appears, with a hover text saying that Antigravity doesn't report whether a command succeeded, or use plainer words
such as `finished, result not reported`, or say it once instead of on every row.

Suggested bucket: `other`. The words are true and the website explains them. Confidence: confirmed from source; that
users read them as trouble is a judgement three reviewers made separately.

Possible cover: R-F20D9 says a completed command without a documented exit status "says `exit unknown` and never
suggests success", and `spec-lore/HISTORY.md` (2026-12-22, R-F20D9) records the maintainer's choice of these words. Both
explain why success isn't claimed. Neither mentions that the label is unexplained.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
