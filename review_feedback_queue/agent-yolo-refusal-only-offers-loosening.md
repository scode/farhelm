# When an agent's launch is refused as YOLO, the only advice is to loosen the host's safety setting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

By default a host asks before a session starts without permission checks (YOLO), and an agent may not start one there.
When it refuses, Farhelm lists three possible reasons without saying which applies, and names one remedy: turn on "Start
YOLO sessions without asking" for the host. After that every agent on the host can start such sessions.

Two ordinary requests end there although a safe way exists. Goose without a permission choice counts as YOLO, and one
more option would have been accepted. A Guarded session started before an update cannot be copied by an agent, because
the update changed the command Farhelm writes. Starting a new session with the same choices would work. The message
mentions neither, so the user is led to switch off a protection they did not need to touch.

## Details

`check_agent_wrapper` (`crates/farhelm-helm/src/yolo_guard.rs:108-156`) knows the cause and does not state it. A launch
passes only when it is not YOLO and `recompose` of its choices equals the stored command lines (113-122). A YOLO launch,
a command launch, an older composition and a custom agent all get the text at 145-155.

Goose's default is YOLO (`crates/farhelm-proto/src/launch.rs:623-640`), and it also offers approve, smart_approve and
chat (827). The older composition is pinned by `a_guarded_codex_copy_needs_current_start_and_resume_commands`
(`yolo_guard.rs:436-528`), with a Codex session whose choices are not YOLO. `farhelm agent clone` and
`farhelm spawn --inherit-agent` both reach it. The manual repeats the single remedy: "Nothing you pass changes that:
there is no override" (`crates/farhelm/src/agent_instructions.rs:288-293`), which is false for Goose and for an explicit
`--permissions yolo`.

The refusals themselves are deliberate. Fix the words, one per cause. YOLO by choice or default: name the permission
options this agent offers first, and the host setting last. Older composition: say that an older Farhelm started the
session, and suggest `farhelm agent create` with the same agent, model and permissions, or Clone in the app. Command
launches, and agents that have only YOLO: the host setting stays the only remedy. Change the manual and the guide
"Approve what agents do" the same way.

Suggested bucket: `highest`, uncertain. The case is ordinary, and the only advice makes users weaken a safety setting
for all agents on a host. The bucket rules put a documentation error in `highest` when it could lead a reader into a
security mistake, and the manual's "Nothing you pass changes that" together with this single remedy may be one: the user
lets every agent on the host start sessions without permission checks. What speaks for `high`: the refusal itself is
safe, the setting's name says what it does, and nothing starts without the user turning it on.

Confidence: confirmed from source and the pinned test.

Possible cover: R-KWDGS (`CONTRACT/agent-cli-approvals.md`) says that the refusal names the host and the setting,
R-6HYAQ explains why an older composition is not trusted, and R-8C1PK sets the refusal. None accepts the missing cause
or the missing safer way.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
