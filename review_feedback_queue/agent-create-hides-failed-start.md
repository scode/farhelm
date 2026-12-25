# An agent is told "created" when the new session failed at once, and can never learn why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to start Codex on another host, or to start a session on a repository. The command prints the new
session's ID and "created". The program is not installed there, or the clone fails moments later. The agent reports that
the work is under way. If it lists the sessions afterwards it sees one word, "error" or "exited". The app shows the
reason, but no command does, so the agent cannot say what went wrong or correct a mistyped repository name.

## Details

Success means only that the session exists (R-H9FC0), and a missing program or a failed clone shows up after that. The
confirmation (`crates/farhelm/src/main.rs:2866-2905`) prints ID, title, host and folder, and not the status, even when
the reply already says exited or error. For `--gh` it is printed before the clone has begun. `status_word`
(`crates/farhelm-helm/src/agent_requests.rs:5353-5363`) drops the exit code and the error's detail, and `AgentSession`
(`crates/farhelm-proto/src/lib.rs:3285`) has no field for them. The manual does not say that "created" is no proof that
the agent started.

Fix, without changing the exit code or stdout that scripts rely on: say in the manual that a create can succeed while
its program or clone fails, and to check the list shortly after. Print the status on stderr when it is already exited or
error, and for `--gh` say that the checkout is still being cloned. Add a short reason to the listing, from a fixed set
(program not found, clone failed, …), since the full detail can hold paths and command output that rules about secrets
keep away from agents.

Suggested bucket: `other`, because the app shows the failed session and its reason, and nothing is lost.

Confidence: confirmed from source for the output, the dropped reason and the manual. That agents then misreport is
likely.

Possible cover: R-H9FC0 (`CONTRACT/agent-cli-core.md`) specifies the zero exit "even if its agent then fails to launch"
because "agents will script against it". That covers the exit code, not the silence. R-0WZW2 is about the app.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
