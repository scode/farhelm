# Restart discards the last screenful of an agent that prints into the ordinary terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent that prints into the ordinary terminal, without taking over the screen, finishes a long answer or dies with an
error. The user reads the end, presses Restart, and scrolls up to reread or copy it. The older output is there, but it
stops one screen short: everything that was visible at the moment of the restart is gone for good. That is the newest
page, often 40 to 60 lines, and often the error that made them restart. If the agent never filled a screen, everything
is gone. Nothing warns beforehand or says so afterwards.

## Details

Confidence: the loss is confirmed from source and from a test that pins it. The unverified premise is how common it is:
nothing in the repository says which built-in agents print into the ordinary screen, or how much each one reprints when
it resumes. Claude Code is full-screen and hardly affected. Restart is offered only for conversations that can be
resumed, so Bash and Zsh sessions are not affected, and a custom agent that supports resuming is.

Suggested bucket: `highest`, uncertain. One ordinary click loses the newest output for good, including text that is in
no conversation, such as a crash message. An earlier finding about losing only Farhelm's retained terminal history,
`resize-journal-exhaustion-does-not-trigger-checkpoint.md`, was queued in `highest` (since closed: the maintainer
accepted that extreme case, see the filter for extreme cumulative resizes in `review_feedback_queue/FILTER.md`). Two
things are uncertain: whether terminal output counts as user data, since it is not the user's files, and how many
built-in agents print this way. If triage decides that it does not count, this is `high`.

`Emulator::history_seed` (`crates/farhelm-terminal-emulator/src/snapshot/mod.rs:512-575`) encodes only rows that have
scrolled into the primary screen's history, above a blank screen. Rows still on the primary screen are not in the
history, so they are left out even when no full-screen program was running. They are not counted as dropped either, so
"Some earlier output could not be recovered" does not appear. Restart uses this seed (`restart_seed`,
`crates/farhelm-supervisor/src/service/core/host_restart.rs:464`) and then ends the old terminal.

`crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen`
(`:536-564`) asserts that `history line 60` is in neither the new history nor the new screen.

Fix: when the old terminal shows its primary screen, append that screen's nonblank rows to the seed's history, above the
blank live screen. Keep dropping a full-screen program's frame. Nothing is painted into the live screen, so the reason
behind R-YHMHC still holds. The smaller fix is a line at that point saying that the last screen was not kept.

Possible cover: R-YHMHC (`CONTRACT/sessions-restart.md`). Its summary says that the previous run's last visible frame is
lost. Its detail accepts this for "a full-screen program's final frame", which "was never in scrollback to begin with".
Printed lines would have entered the scrollback, so neither the reason nor the acceptance fits them. R-TK73X says that
the scrollback's text is carried over. The docs page on Restart says that the last visible frame is not repainted, and
not that its lines are lost.

This came from the whole-product user-experience review, by source reading only.
