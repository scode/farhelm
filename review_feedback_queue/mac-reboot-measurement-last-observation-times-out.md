# The real-Mac reboot measurement can fail because its last observation gets too little time

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The opt-in test that reboots a Mac to see whether Farhelm's job comes back can fail for a timing reason of its own,
after the reboot was already spent and before it checks recovery. The case it affects is the job not loading by itself,
which is what the product documents.

## Details

Bucket: `other`. It affects only an opt-in maintainer test.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/tests/macos_real_tests.rs:1171`

When the first post-boot query reports 'inactive', `remote_macos_reboot_job_measurement` watches for 30 seconds
(`macos_real_tests.rs:1162-1177`). Each round sleeps min(remaining, 2 s), leaves only if nothing remains, and otherwise
passes whatever is left as the whole budget to `mac_boot_observation` (1171). If a round starts with slightly more than
2 seconds left, the sleep leaves a fraction of a second. `mac_reboot_shell` gives `capture_child` that fraction as its
timeout; a timeout returns Err, which `.ok()` turns into None. `mac_boot_observation` then sleeps to its deadline and
its next loop hits the assert whose message is at 1044 ('the sandbox Mac did not complete its boot observation within
the declared budget'), so the window's normal end becomes a panic. The panic skips `launch_agent`, `mac_reboot_ready`
and the 'explicit-recovery-ready' note. Cleanup still runs, because it is outside `catch_unwind`.

How often this happens depends on how long one SSH observation takes; when it is a few tenths of a second, a minority of
runs would land there. That is an estimate from the code, not a measurement. The spec says reconnecting over SSH does
not load the job after a reboot (R-6CS4N, `CONTRACT/hosts-supported-setup.md`), so the block is the expected path.

Fix: end the window when less than one full observation budget remains, or give each observation its own fixed budget.

Confidence: confirmed from source for the path, likely for the frequency.
