# Replace in the app starts a new session before finding out that the old one cannot be removed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent has ended and Farhelm can no longer read its terminal. The session reads as exited, and Delete is refused. The
user tries Replace. A new agent starts, and then the old session shows that the original could not be removed and that
both sessions still exist. A user who takes this for a failed Replace presses it again and gets a third session. Marking
several such sessions and pressing Restart/Replace does it for each of them that cannot resume. Farhelm could have known
before it started anything that the old session cannot be removed.

## Details

`replace_session_inner` (`crates/farhelm-helm/src/sessions.rs:5004` on) checks the source's listed state for a failed
run or, for marked sessions, with `bulk_replace_refusal`, and then creates. `finish_replacement` (5275-5385) sends the
guarded delete afterwards. On the host, `still_alive_for_delete` (`crates/farhelm-supervisor/src/service/core.rs:14965`
on) probes the main terminal at about 15056-15063 and returns the error "checking whether this session's agent is still
running" when it cannot be read.

For marked sessions the host does have a check before the creation, `check_bulk_replace` (14807-14927). For the chat
view's agents it refuses when the runtime cannot say whether the agent runs. For a terminal agent it never asks whether
the terminal can be read. A recorded exit is listed as exited (`service/status.rs:334-337`) and passes.

The app's Replace carries no retry key (`crates/gui/farhelm-gui/src/session_list/replace.rs` module docs), so each press
is a new creation.

This remains open for the app's single and marked replacements. The supervisor now checks whether a guarded delete could
go ahead before starting a replacement requested by an agent. The app needs that check too, while keeping its own
consent rules. The delete afterwards still has to check again, since the answer can change in between.

Confidence: confirmed from source, not observed running. Suggested bucket: other, because an unreadable terminal is
uncommon and the extra session can be deleted.

R-5ET5A requires the new session to be created first, so that a failed creation leaves the source untouched, and accepts
that the source may be left over after a failed removal. A check before the creation is compatible with both. The plan
`deletes-finish-or-say-why.md` keeps refusing a Delete over an unreadable main terminal, so this stays after it lands.
The app can offer a separate confirmation for a single Delete. Replace has no such offer. This came from the
whole-product user-experience review.
