# A checkout launch with over a megabyte of permission flags can drop the host connection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If someone launches an agent into a new GitHub checkout with well over a megabyte of text in the custom permission
flags, Farhelm can drop its connection to that host, and every open terminal on it, instead of saying that the launch is
too large. Ordinary launches are not affected.

## Details

Bucket: `other`. A clear refusal becomes a dropped connection that reconnects, and only for a launch with more than a
megabyte of flags. Sessions keep running.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/client.rs:3058`

Premise 1, does anything limit the field: no size limit was found. In the app, the shared text input has no text cap
(its caps in crates/gui/farhelm-gui/src/components/text_input.rs are row counts), the edit is stored as typed
(launcher/view.rs:1100, launcher/draft.rs:963), and the launcher's refusal checks only that the flags parse
(launcher/request.rs:365). In the helm, check_permission_flags (crates/farhelm-proto/src/launch.rs:1344) and
validate_custom_options (crates/farhelm-helm/src/launches.rs:782) have no size check, and
do_create_session_with_environment has none before it sends (crates/farhelm-helm/src/sessions.rs, about 2085-2180). Only
the 2 MiB request body limit applies.

Premise 2, does the lookup sent first end the attempt: not for the app, because the lookup is not sent.
create_fresh_session_resolved calls reconcile_github_checkout only when the request has an intent_key (sessions.rs,
about 2609-2621), and the app sends none (a search of crates/gui finds only a doc comment saying so; R-B403W,
crates/gui/farhelm-gui/src/store/CONTRACT.md:222). A direct API caller that does send a key gets the lookup refused by
the supervisor once client_identity is over 512 KiB (crates/farhelm-supervisor/src/service/core.rs:9192-9208), so that
caller's attempt ends there without reaching the create.

request_with_receiver (crates/farhelm-helm/src/client.rs, ending at 3058) queues a request without
Frame::exceeds_max_len. The writer task (client.rs, about 1930-1955) treats any write error, an oversized frame
included, as a dead connection: it calls fail_all('supervisor connection lost') and ends. The reply direction has the
guard (client.rs:1558). A managed-checkout create carries the flags in selection, start and resume
(crates/farhelm-proto/src/session_launch.rs:87-111) and again inside client_identity, a JSON string holding the
submitted launch (fresh_create_request_identity, sessions.rs:1399-1420), so its quotes and backslashes are escaped a
second time, and a third time when the create has a prompt. Calculated thresholds for the flags' size in the body: about
1.9 MiB for ordinary short words, about 1.75 MiB with a prompt, and down to about 1.15 MiB for text that is nearly all
quotes or backslashes with a prompt. An ordinary create or Restart with carries three copies and stays under 8 MiB. The
supervisor would refuse the same create at 64 KiB (R-34SJ0) if the frame arrived.

Verify: from source, as above; the sizes are calculated, not observed. A YOLO confirmation comes first where the host
asks for one, and does not check size. Fix: check Frame::exceeds_max_len before registering the request and return
InvalidRequest, or run the shared CreateFields check for every create.

Confidence: confirmed from source for the missing checks and the route; the sizes are arithmetic.
