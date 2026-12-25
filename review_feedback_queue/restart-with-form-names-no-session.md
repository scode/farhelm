# The Restart with form does not say which session it is about

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user changes the model of one session through Restart with and goes on working in another. The restart is refused,
and a notice offers to open the form again. The form is titled "Restart session" and shows the agent, the host and the
folder. Two sessions with the same agent in the same folder look alike there, so the user cannot tell which one the
button will restart.

## Details

The titles are fixed words (`command_title`, `crates/gui/farhelm-gui/src/launcher/view/search.rs:85-92`). The main
action's name gives the agent, host and folder (`crates/gui/farhelm-gui/src/launcher/view.rs:2085-2108` and
`:2188-2191`). Replace with at least shows the session's title in its Name field. Restart with keeps the name, so that
field is not drawn (`crates/gui/farhelm-gui/src/launcher/view.rs:2789`).

Fix: put the session's title into the dialog's title or beside it, for Restart with and for Replace with. Verify by
opening both forms from two sessions that share an agent and a folder.

Suggested bucket: `other`. The form acts on the session it was opened for, and a working agent changes the button to
"Stop and restart". What is missing is a way to check. The serious case, a form for one session that opened when another
was chosen, was fixed in pull request 6178.

Confidence: confirmed from source.

Possible cover: the finding behind that fix, `replace-with-opens-other-sessions-launch.md`, suggested naming the session
in the title as one of two ways. The fix took the other way, so the title is unchanged. Since then several forms can
wait at once, and a notice opens the newest one behind it, so knowing which session a form is about matters more.
`launch-notice-calls-question-a-failure.md` records that the notice does not name the session either.

This came from the whole-product user-experience review at the reviewed commit. It was read from source, and nothing was
run.
