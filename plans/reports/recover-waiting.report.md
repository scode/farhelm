### What this was about

After a host reboot, Farhelm could show an interrupted chat without any sign of the messages that had been waiting. The
decision was to keep their text available while the app stays open, without saving it to disk or sending it again.

### Things you should know

The interrupted chat now shows how many messages Farhelm last saw waiting. Copy gets the full text of one message. The
card counts files to add again. Copy before restarting or replacing the session, since that closes the card. Quitting or
resetting the app's connection to the helm clears the in-memory copy.

Delivery is unknown. For example, while you were looking at other sessions, the agent might have received a message
after Farhelm stopped watching that chat. A complete update replaces the old list, even when the new list is empty.

### Open questions and possible follow-ups

A message the host already returned to you leaves this list. If the host then reboots, its own record of the return can
disappear too. Keeping returned messages separately would go beyond this decision to recover the waiting queue.

### PRs

- [#6951](https://github.com/scode/farhelm/pull/6951/changes) lets you copy waiting messages after a host reboot.

### Checks run, reused and skipped

- Recorded Linux runs used four slots and `cargo nextest run --locked -p farhelm-gui --lib -E 'FILTER'`.
  - `test(reboot_queue)` passed both original tests on `802ac5e1799f` (4377c07a-d7ce-4d13-a310-b4ba534bbdc2). After
    review, all three passed on `42a417669284` (cb6c85e0-011b-48b7-9195-61a900071d57). They cover switching sessions,
    reconnect, an empty queue, Copy, file counts, identical messages, UI reset and no resend on restart.
  - `test(direct_agent::) | test(terminal::set::tests::)` passed all 1,315 on `42a417669284`
    (012f4d45-e698-4b3f-9995-dd4104595a33). After wording changes all 1,315 passed again on `e547db6e0c41`
    (2fb78ddd-f5c4-46f2-bdab-cd05a59cb80d), identical in content to `23efe39f4612`. No earlier run was reused.
- Rust and Markdown formatting for the changed material, whitespace, test delay rationales, instruction links, changelog
  format and spec structure passed with 382 spec warnings.
- Skipped an actual host reboot and unrelated suites. The desktop tests drive the interrupted session and the
  replacement agent stream directly. The host and its protocol are unchanged.

### Review

Opus High prompted the warning before Restart, clearer wording about the last observation, file counts, simpler queue
updates and stronger tests. Applied the four Antigravity wording findings, including giving Copy and Restart
instructions only when those actions are available. Spec review deferred to landing (#6855).
