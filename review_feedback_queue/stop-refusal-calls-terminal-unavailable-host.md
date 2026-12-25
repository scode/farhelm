# Stop and Restart of a session with an unreadable terminal answer "the terminal host is unavailable"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a heavily loaded machine Farhelm loses its connection to one session's terminal while the agent keeps working. The
user presses Stop and reads "Stop: the terminal host is unavailable: the terminal host stayed busy". In Farhelm a host
is a machine, so this sounds as if the machine were down. The message does not say that nothing was stopped and that the
agent may still be running. Sometimes another try in a minute works, and sometimes no try ever will. The text is the
same.

## Details

Bucket: `other`. The state is rare and nothing is lost. One reviewer suggested `high`, because the user cannot end an
agent and is not told how.

`HostStatus::probe` (`crates/farhelm-supervisor/src/hosts/terminal.rs:855`) builds the sentence from the
`Unavailability` reasons at 563 to 617. Stop sends it as it is (`service/handlers.rs:871`). Restart puts "rechecking
whether this session's agent is still running" in front (`service/core.rs:13771`). For a chat agent in the same state,
the same Stop handler calls `unreadable_direct_stop_refusal` (`handlers.rs:898`), which says that nothing was stopped
and whether to try again.

Fix: word the terminal's refusal in the same way, by `Unavailability::may_pass` (`hosts/terminal.rs:633`). When the
cause can pass: "Farhelm cannot read this session's terminal right now, so nothing was stopped, and the agent may still
be running. Try again shortly." For a lasting cause, name a way out that works. Delete works in many of these states but
is refused in some after a restart of the host's Farhelm (R-1P2ZG), so do not promise it in every case. Put the
technical reason last.

Rules: R-NNGTQ (`hosts/terminal/CONTRACT.md`) requires the refusal. R-0GZCQ asks for an actionable error.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
