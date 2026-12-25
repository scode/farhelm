# The disabled Restart/Replace gives the wrong advice

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Linux host has rebooted, so the containers the user's sessions ran in are stopped. The user marks those sessions and
points at the greyed Restart/Replace. The help says that they either still have something running or their host isn't
ready. Nothing is running, and "isn't ready" sounds like waiting. What the user has to do is press Resume, and the help
doesn't say so.

A second text of the same button is wrong in another way. With a mixed selection it says that older or retired sessions
need "Replace with…". The rows the app labels "Retired container" have no such command. They can only be deleted.

## Details

Both texts are chosen in `DrawnStart::unavailable` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:641-657`).

`NONE_CAN_START` (about line 565) is used for every refusal that comes from a sandbox or container. The code already
holds a precise reason for each such session: `ENVIRONMENT_FROZEN` (about line 584), which ends with "Resume it, then
try again", or the help for an environment being deleted (`start_refusal`, about line 597). The button is disabled, so
the lines that carry the precise reason never reach the rows. The function does show a specific reason when every
session shares it, but only for sessions whose launch must be edited.

`MIXED_REFUSALS` (line 570) uses "retired" for a session whose agent Farhelm no longer supports. Rows titled "Retired
container" (`crates/gui/farhelm-gui/src/session_list/retired.rs:43`) are left out of this offer (`DrawnStart::capture`,
about line 622), and their own help says that they can only be deleted
(`crates/gui/farhelm-gui/src/session_list/availability.rs:139`).

How to verify: read the function beside the constants. For the first case, mark two interrupted sessions of a stopped
container and hover the button.

Fix: when all marked sessions share one reason, show that reason, as is already done for launches that need editing. In
the mixed text, say "Sessions from older versions of Farhelm, or with an agent it no longer supports, need Replace
with…".

Possible cover: R-T6SEX requires a reason while no marked session can start. It does not give the wording, and R-CH7N8
fixes only the enabled button's help.

Suggested bucket: other. Resume is in the same bar, and the wrong advice costs a short detour. Confidence: confirmed
from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
