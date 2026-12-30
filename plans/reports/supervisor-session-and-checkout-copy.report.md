### What this was about

When a checkout disappeared, Restart could leave you guessing which folder to restore. Delete could say a checkout
stayed in place even when a move to the trash might already have succeeded. Shell errors called the shell an agent, and
a failed Grok check or missing conversation history gave little indication of what to fix.

### Things you should know

- Checkout errors name the path and the settings that can supply it. After an interrupted move, check both the original
  location and the trash. When another session could be using the folder, the notice warns you to check before deleting
  anything.
- A failed cleanup distinguishes what Farhelm confirmed from what may still be running. Old sessions stopped during
  startup keep their stopped icon.
- As agreed in planning, Farhelm leaves modified Pi and OMP tracking files alone and names the file to remove for
  reinstallation. It never guesses an agent from the command line. Choosing no agent type means Farhelm cannot resume
  that command's conversations.

### Open questions and possible follow-ups

I recommend moving on to the scheduled rail and Checkout Trash work. The checkout tests showed why a failed move and a
failed retry need separate explanations. The next step is to show retry progress and explain why Retry is unavailable.
The completed diagnostics TODO is gone.

An older supervisor can still echo the literal phrase “a directory with that checkout name already exists” from a path
in an unrelated refusal. That can make the app try another name. Updated supervisors protect those replies. I kept the
app's existing matching rule so shipped versions still advance past genuine name collisions. Planning also left how to
report a killed program's exit status for a separate decision because it needs storage and protocol changes.

### PRs

- [#7448](https://github.com/scode/farhelm/pull/7448/changes) explains checkout failures and where to look after Delete.
- [#7457](https://github.com/scode/farhelm/pull/7457/changes) identifies shell failures and explains when to retry
  cleanup.
- [#7462](https://github.com/scode/farhelm/pull/7462/changes) explains conversation tracking and Grok version checks.

### Checks run, reused and skipped

The checkout, shell and tracking selections passed 479, 708 and 1,356 tests respectively on b060b598, 2e776146 and
e223bc90. I reused those results for unchanged paths. After review, 241 preview and recovery checks passed on 835fcedb.
The wording run on 95881e95 passed 618 of 620. The two tests still expected old wording. I updated only their assertions
and both passed on 4e74361e. I inspected and published eight changed launcher images. Later edits affected no captured
scene, so I skipped another render.

On Linux x86_64 with a running systemd user manager, the recorder ran
`cargo nextest run --locked -p … --lib --test e2e -E <selection>` with four slots and no retries. The narrow rerun used
`cargo nextest run --locked -p farhelm-supervisor --lib -E <two checkout tests>`.

| Selection             | Recorder run                         |
| --------------------- | ------------------------------------ |
| Checkout              | b03a346e-8f78-416f-8fbf-8eb37d89b781 |
| Shell and cleanup     | 19201a60-e9d2-49b5-b991-89ca1100eabe |
| Tracking and Grok     | e7b494db-2636-46da-b1de-7601b3c08839 |
| Preview and recovery  | b70a9e65-aca6-4ba4-a9d1-4cbd59dab5df |
| Wording, two failures | a643929c-7ef4-43fb-8dac-665a5bae5de0 |
| Corrected assertions  | 9e5a03eb-5afd-4293-bcdc-be73b8efb061 |

Formatting, spec, test delay, agent instruction, changelog, TODO and diff checks passed. Strict Clippy failed on the
same large enum in the protocol crate on the clean base and the drafts. Ordinary Clippy showed the same warnings as the
base at 637c4992. I left that unrelated type alone and skipped another lint run for the final message and assertion
edits.

### Review gate

Each PR had an independent review. The whole stack was reviewed, then verified via delta review after corrections to
checkout compatibility and the written rules. I checked the final rule references, wording and test corrections locally.
The holistic text review led to 17 wording fixes. No approval question remains.

### Landing

This was the only plan in the round. Since work started, main gained new launcher, session status and sandbox messages.
The launcher still advances past a taken name. Session details still recognize both versions of the stopped message. I
kept both sets of changes to the effort index and launcher screenshots, and joined wrapped lines in the three release
drafts.

A failed sandbox launch can remove its temporary host before you see the error. The checkout message now points to
Settings → Checkouts first and explains when a host setting takes precedence.

Farhelm can miss a program running as another user. It now says what it could verify instead of saying the program
stopped. Once the last session's sandbox or container is committed to deletion, another Delete won't repeat cleanup. I
removed advice to retry from that supervisor reply, including from the underlying errors. The helm already ignores this
notice and proceeds with deletion. Ordinary Delete still explains when to retry.

I ran a full independent spec review across four shards and checked the repairs through independent delta reviews. The
landing wording review led to six corrections, including keeping both possible locations clear after an interrupted move
and giving one retry instruction when several cleanup checks fail. I kept the exact occupied-name phrase older apps
need.

The docs refresh on main overstates two Restart guarantees. For a custom command without Resume, Restart explains the
missing resume command even if tracking was also skipped. For Grok, an installed reporting hook alone cannot guarantee
Restart. Farhelm also needs to verify the saved conversation files. I left both qualifications for the next docs refresh
because code plans leave those pages alone.

I ran the recorded tests on Linux x86-64 boats with a running systemd user manager because the SSH worker was
unavailable. Nextest used four slots and no retries.

- On b58df64c, `python3 scripts/check-gui-goldens.py --jobs 16` matched the full reference set
  (87eb8c55-c802-4f82-80e9-987781fec8b0). On e86b0726,
  `cargo nextest run --locked -p farhelm-gui --lib -E <launcher, template dispatch and session list>` passed all 2,400
  tests (f4c5a1b8-5d2d-4087-b8cc-50db5385a4cf). Subsequent changes affect no GUI code or captured scene.
- On b58df64c,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib -E <checkout, lifecycle, cleanup and tracking>`
  passed 791 of 792 tests (04c61cb5-9ac3-4808-ad8e-a45cd6c909dd). Checkout dispatch hit the known timing issue recorded
  on December 26. The test program can exit before Farhelm reads its process information. The same command selecting
  just that test passed on 99091a12 (458f1d12-d6d2-43cf-b448-7e5433bc2b8a). I left the fixture to its existing deflake
  task because this plan changes neither its timing nor the process lookup.
- On 99091a12, the same two crates with `-E <checkout settings, seal and scope cleanup>` passed all 41 tests
  (749dd98b-5bbe-4d40-a09c-2777e613651d).

I reused the delivery report's recorded end-to-end selections on b060b598, 2e776146, e223bc90 and 835fcedb. The landing
edits leave the checkout, launch and teardown sequences those runs exercised intact. I checked the revised diagnostics
separately. I skipped another strict Clippy run because the unrelated large enum still fails on the base. CI runs on
request.

On 6144ac64 the two-crate selection with `-E <sweep, seal, teardown, cleanup and foreign survivors>` passed 214 of 215
tests (92721d7e-d763-470a-9a5b-68e164b74ae2). The new test for a process running as another user skipped the probe that
tells its fake manager a scope is still loaded. I made the test assert that premise. The same command selecting just
that test passed on 259cb165 (00ba6acc-48c2-4594-93cc-2b46e54785a4).

After the wording review, all 463 selected tests passed on 95858da4 with the same two crates and
`-E <cleanup, checkout and tracking diagnostics>` (f5be44ef-a545-4c85-9442-c2b49b8401da). The later docs refresh changed
no tested code or fixtures.

`git diff --check`, `cargo fmt --all -- --check`, `dprint check <changed Markdown>`,
`python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format` and
`python3 -B scripts/spec-for check` passed. The instruction check warned about headings in two unrelated plans.
