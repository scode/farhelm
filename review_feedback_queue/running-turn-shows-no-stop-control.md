# Nothing on screen says how to interrupt a working chat agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent is doing the wrong thing and the user wants to interrupt it. The line that says 'Working' has no button. The
strip under the editor shows the model and permissions, not a key. The one visible Stop belongs to the session: it ends
the agent and closes the session's terminal tabs. Escape does stop the turn, but only the website says so.

A user who has begun typing a correction finds that Escape does nothing at all. Ctrl+C first clears what they typed, and
only a second press stops the agent. Taking back a queued prompt with Escape is not mentioned anywhere either.

## Details

Bucket: `high`. It is a moderate problem that every new user of these sessions meets, often under time pressure, and the
visible alternative costs much more.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

The turn is cancelled from three places: Escape and Ctrl+C in the editor
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4217-4248`, `:4294-4322`), and the Stop turn button, which
`dock_controls` draws only while a form waits (`direct_agent/view/question_dock.rs:1085-1112`). Escape is wired with
`on_escape_when_empty` (`view.rs:8738`), so with text in the editor it never reaches the turn. The editor's hover help
is 'Enter sends, Shift+Enter adds a new line' (`view.rs:8733`).

The hint 'Esc cancels the turn' is built only when the strip has no setting and no queued prompt
(`direct_agent/view/prompt_strip.rs:656-681`), so an agent that reports its model never shows it. The Keyboard shortcuts
dialog has no row for it (`crates/gui/farhelm-gui/src/shortcuts.rs:200-290`).

Verify by drawing a running turn with a model setting reported and looking for any control or text that names a way to
stop.

Fix: draw the existing Stop turn button on the activity line whenever a turn runs, with Escape named beside it or in its
help. Give queued rows a help text or a control for taking them back.

Confidence: confirmed from source for the controls and texts. That the shipped agent always reports a setting is likely,
not observed. Possible cover: `R-P8XKC` and `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) say when
the hint shows, and `R-DBDAA` and `R-ATSYP` what the keys do. None accepts that the way to stop a turn is hidden.
