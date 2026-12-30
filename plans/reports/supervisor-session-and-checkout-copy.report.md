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
