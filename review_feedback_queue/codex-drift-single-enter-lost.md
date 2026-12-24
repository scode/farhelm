# Some Codex drift checks press Enter once although Codex can drop it at startup

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Codex can show its input box and accept typed text before it is ready to accept Enter. The drift suite's screen check
works around this by pressing Enter again. The basic start-and-Restart check, and other Codex checks that use the same
helper, press it once. When the key is lost, the check waits three minutes and reports a failure that looks like broken
conversation capture or Restart, though nothing changed.

## Details

Bucket: `other`. Harm is confined to opt-in maintainer test tooling. The missing retry is confirmed; that the window is
still open when these cases press Enter is not.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-1/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `FILTER.md`, "Harm whose route is not established in shipped code", was considered. It
does not clearly match, because the repository records the dropped Enter as observed behavior of Codex 0.175.0.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1065`.

`screen_status.rs:599-600` records that Codex 0.175.0 'draws its composer and echoes typing before its startup
completes, but drops an Enter sent in that window', and the comment on ENTER_WAIT (`screen_status.rs`, near line 40)
says the window 'has lasted a few seconds'. That case waits for the same readiness cues as the others (profile.composer)
and then for a recognized Idle before it types, and still needed up to six Enters. So the footer cue ' · context ',
which `drift/mod.rs` near line 215 describes as drawn only once the composer is live (0.172.0), does not show that the
window has passed. `send_prompt` (`drift/mod.rs:1048-1068`) types, waits for the echo and sends one Enter.
`check_tracked_restart` calls it directly after ready, both on Start and on Restart, with an empty `after_ready` step in
the base case; `wrapper_prefix` and `declared_command` share that function. `named_conversation` also uses `send_prompt`
right after ready. `capture_timing_hooks.rs` submit (line 111) sends one Enter too, but for Codex the hooks-on and
hooks-off halves first spend three seconds in `early_capture`, which makes a hit less likely. A lost Enter leaves the
prompt in the composer; `wait_for_turn` then ends at TURN_LIMIT (180 s) with 'no response to the drift prompt' or, on
Restart, 'the restarted agent did not recall the original code word', and the verdict is FAILED.

How to verify: compare Session::submit in `screen_status.rs` with `send_prompt`.

Fix: share the resend, sending Enter again only while the composer still holds the prompt.

Checked and not affected: the product's own typed delivery (`Supervisor::prompt_session`) also submits once, but it uses
Tab for Codex and `farhelm agent prompt` is turned off (R-JWP00, `CONTRACT/agent-cli-core.md`), so no shipped control
reaches it.

Reviewer's suggested bucket: other. A false failure in opt-in test tooling.

Confidence: likely. The missing retry is confirmed from source; the unverified premise is that the window is still open
when these cases press Enter. The repository's comments record these cases working with 0.175.0, and nothing was run
here.

Possible cover: none known.
