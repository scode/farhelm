# An initial prompt is lost when the session is created but its agent never starts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user writes a detailed first message in the launcher's Initial prompt box and launches. The host accepts the
session, so the launcher closes for good. Then the agent turns out not to be installed, the repository cannot be cloned,
or a line in the shell's startup file ends the shell. The session shows an error, and no agent ever received the
message. After fixing the cause, Replace starts the agent with an empty prompt, and Clone and Replace with open with the
box empty. Nothing says that the message was not sent or that it is gone. When a launch is refused a moment earlier, for
example because the folder is missing, the launcher comes back with everything in it, so users expect the text to be
safe.

## Details

A create is answered as soon as its terminal exists. The supervisor's comment says that "whether the agent itself then
starts is a separate question this create never answers" (`crates/farhelm-supervisor/src/service/core.rs:12779-12783`).
On that answer `settle` drops the held launcher with its draft (`crates/gui/farhelm-gui/src/launcher/launch.rs`, the
`Outcome::Done` arm, about line 818). Only a refusal brings the draft back. A missing program then shows as the
session's Error (R-158VX, R-0WZW2; `missing_opencode_only_exits_once_the_model_guard_runs` in
`crates/farhelm/tests/e2e/structured_launches.rs`), and so do a failed clone, a failed post-clone command and a login
shell that exits early.

No way of trying again brings the text back. `LaunchDraft::seeded` starts Clone and Replace with from an empty prompt
(`launcher/draft.rs:640-647`). A plain Replace sends none (`crates/farhelm-helm/src/sessions.rs:5157-5163`), and its
question promises "a fresh session with the same settings" (`session_list/replace.rs:71`). New starts blank, and recent
setups never carry a prompt. No screen that still shows the text was found in the app or the helm. The box's help says
"Restart, Clone and Replace do not send it again" (`launcher/view.rs:2275`), which reads as protection against sending
it twice.

Agents in the Farhelm interface lose the prompt too when their start fails. One branch there does say "and the initial
prompt was not sent", with the comment that it "would otherwise vanish unremarked" (`direct_agent/acp.rs:2101-2108`),
but it does not give the text back.

Fix: keep the prompt with the session until its agent has started. When the launch ends before that, let Clone and
Replace with come up with it, and show it on the failed session with a way to copy it. The supervisor can tell the cases
apart, because the launch step writes a marker just before it starts the agent
(`crates/farhelm-supervisor/src/launch.rs:1657`). At the least, the error and Replace's question should say that the
first message was not sent. A prompt that was delivered must still never be sent twice.

To verify, launch with a prompt on a host without the agent, then open Clone and Replace with.

Confidence: confirmed from source that these paths drop the text and that Clone and Replace leave it out. That no other
place shows it rests on a search.

Suggested bucket: `highest`, with the uncertainty stated here. The bucket rules exclude form input the user can recreate
in a moment. A short prompt is that; several paragraphs of instructions are not, and other lost prompts are queued in
`highest`, such as `trailing-closed-run-discards-later-in-flight-prompts.md`. If the maintainer regards an initial
prompt as ordinary form input, `high` fits, because the triggers are common on a new host.

Possible cover: R-P62NG, R-EA1D2, R-VR614, R-W7G0Z and R-EY9J7 specify that the prompt is sent once and never stored or
repeated. They give no reason, and none mentions a prompt that no agent received. R-1ZYR9 says that a failed launch
restores the draft, which the code does only when the create itself is refused. The plan `keep-typed-messages` lets Up
recall prompts that an agent in the Farhelm interface never got, "a launch's own first prompt included". It leaves open
a session whose first start failed, which has no prompt editor and cannot be restarted, and it does not cover terminal
agents.

Found by the whole-product user-experience review. Source reading only; nothing was run.

A directly integrated agent has the same loss by a route of its own. `fail`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:1827-1846`) clears the steps of the start, the launch prompt
included. The messages for a refused handshake or session (3628-3646) and the end of the agent (`on_end`, 5515-5540) do
not mention the prompt. An agent that is not signed in yet is an ordinary cause.

The failed session draws no prompt editor, so Up cannot recall anything, and Restart is unavailable without a recorded
conversation (R-S249S, R-3XDE5). Prompts that the user queued while the agent was starting are lost with it. The plan
`plans/queue/keep-typed-messages.md` and the `TODO.md` entry about prompts that an Antigravity (Farhelm) agent never got
cover recall after a Restart, not this case.

The fix should show the whole text with a Copy control on the failed session, or carry it into the editor of the session
that Replace starts, and should never send it by itself. To verify, use a test agent that refuses `session/new`.
