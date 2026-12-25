# Farhelm lets the user dictate a whole reply to a waiting agent and only then says it cannot be delivered

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A terminal agent stops on a question and its row says Waiting. The user opens the session, holds the dictation key, sees
`Listening` and speaks an answer. Farhelm already knows that it will not type anything into an agent that is waiting,
because the text could answer the wrong thing. It says nothing until the user has finished speaking and the recording
has uploaded.

The moment an agent asks something is a natural moment to talk back, so this happens every time such a user tries it.
They speak for nothing, or have to answer by keyboard first and send the recording afterwards.

## Details

`AttachedTerminal::voice_ready` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1743-1748`) refuses only when
`voice_destination_status` is `None`. It never looks at the status value. `press_shortcut`
(`voice/controller.rs:428-447`) adds only the suspended and stale checks. At delivery `upload_input` returns `None` for
`SessionStatus::Waiting` (`attached.rs:1877`), and `not_typed` (`terminal/attachments.rs:1038-1049`) shows the path with
"the terminal wasn't ready for input".

Not typing into a question must stay (R-D30DP).

Fix: when the row already reads Waiting, say so before opening the microphone or in the recording pill, for example "The
agent is waiting for an answer. Your recording won't be sent until you answer it." Whether to refuse to record or only
to warn is a product choice. The agent may stop waiting while the user talks, and the status is a guess (R-4MQ7F), which
speaks for a warning.

Confidence: confirmed from source. That users want to dictate at a question is a judgment. Suggested bucket: `other`,
given what the plan below already repairs. Without that plan the speech would in practice be lost and the bucket would
be `high`.

Possible cover: the plan `keep-dictated-speech` covers the rest of what was reported. It keeps the recording at its
session with the reason "Not sent to the agent, because it was waiting for an answer." and lets a later Send insert it.
It adds nothing before the recording starts. R-D30DP specifies typing nothing for Waiting and does not address letting
the user record first.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
