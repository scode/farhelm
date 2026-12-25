# OMP started through a script or wrapper keeps promising Restart although Farhelm refuses its reports

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm can follow an OMP conversation only when OMP is started in certain ways. If the user starts it through an npm
script, an unknown wrapper or a command such as `cd project && omp {farhelm_args}`, OMP works, but Farhelm refuses every
report about its conversation. The greyed Restart keeps saying that it becomes available after the first reply. No
notification appears, and nothing tells the user that the start command is the cause and that starting OMP directly
would help.

## Details

Whether a report is accepted depends on how the OMP process was started
(`crates/farhelm-supervisor/src/procs/omp.rs:296-312` and `agent_kind/omp.rs:58-91`). A refused report ends in
`service/core/vendor/omp.rs:206-226`, and only two causes, an outdated or changed helper file, raise a notification. The
general notification about a missing report leaves out Pi and OMP (`service/capture.rs:140-181`). The app therefore
shows the normal timing (`crates/gui/farhelm-gui/src/session_list/restart.rs:271-285`), with an invitation to send
feedback, and after the session ends it says the conversation was never captured.

A saved command with `{farhelm_args}` after `cd project &&` is accepted when it is saved
(`crates/farhelm-proto/src/session_launch.rs:204-256`), so the form gives no hint either. The OMP guide lists the
supported ways to start it (`website/src/content/docs/docs/agents/omp.md:48-54`).

To verify, start OMP through an npm script on a system whose `sh` is dash, wait for a reply and hover over Restart.

Fix: remember that this launch's reports were refused because of how OMP was started. Say so in Restart's explanation or
in one notification: OMP must be started directly, with a link to the guide's list.

Suggested bucket: other. The affected ways to start OMP are uncommon and the guide lists them. Confidence: confirmed
from source.

Possible cover: R-JJ44G accepts that such a command "can run without capturing a conversation and leave Restart
unavailable", and R-D3WQT and R-DZ8TK record the npm case as a known gap. They accept the lost Restart. None accepts an
explanation that promises it. R-EZETZ and R-C7QWK specify that no notification is raised, so a fix through a
notification changes them.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
