# A quick launch from a sandbox session starts the agent on the user's own machine without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps an agent in a sandbox so that it cannot touch their files. With that session open they press the
quick-launch shortcut for a template that sets only an agent and its permissions. The new agent starts on their own
machine, in the last folder used there. The New button beside the same session would have offered a fresh sandbox. The
dialog that follows asks only for a name. If the template uses YOLO and the user turned off that machine's YOLO
question, nothing asks at all. They may notice only from the host shown on the session, after the agent has started.

## Details

New uses `new_beside_open_session` (`crates/gui/farhelm-gui/src/launcher/entry.rs:116-127`), which takes over the open
session's sandbox or container. A quick launch uses `new_prefill` alone (`:179`, `:590-613`), which falls back to the
user's own machine for a session whose host exists only for it. The module docs give the reason: taking over the
environment would send a template that names no place into a fresh container and drop its folder. The website mentions
the fallback under "What a direct launch fills in". The help of the quick-launch mark, the Quick launch row and the
template list does not.

Fix: when the open session is in a sandbox or container and the templates name no place, open New with the choice
instead of launching, or name the machine where the user sees it before the start. Verify with a sandbox session
selected and a marked template that sets only an agent.

Confidence: confirmed from source, not run. Suggested bucket: high; an agent runs outside the isolation the user was
working in. The report suggested other, because the behavior is documented and visible afterwards. It is not highest,
because the start itself harms nothing: the agent runs in the documented default place, with the permissions the
template states and under that machine's own YOLO setting, and no agent in a sandbox gains access. A mode or wrapper
that the template does not set and that comes from the last launch is a separate finding,
`quick-launch-inherits-last-approvals.md`.

Possible cover: R-JAC03 says "otherwise to this machine, including beside a sandbox or container session", and R-9Y3T0
applies the same rule to the Quick launch row. Both specify it. Neither says why, or that the difference from New is
accepted. A maintainer may decide that it is intended; then only the missing message remains.

Source: the whole-product user-experience review of the commit above; source analysis only.
