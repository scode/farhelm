## What this was about

After you switched Tensorlake projects, deleting a recipe could remove its paid build before Farhelm asked whether to
forget a machine in the old project. Cancel left you with the recipe but you had to pay to build it again. You chose to
keep usable snapshots through the question and restore surviving snapshots if deletion fails.

## Things you should know

Farhelm checks the built and prepared snapshots before deleting either. **Delete recipe anyway?** names only the
resources the saved key can't confirm. If you agree, Farhelm checks again and asks again if a different resource is now
in doubt. A missing container image can need its own answer. Neither question puts the current snapshots at risk. The
initial Delete can still cancel work and remove old machines, obsolete snapshots and container images.

Farhelm deletes the prepared copy first. If deleting the build then fails, you can reuse a surviving build, but the next
launch may have to prepare it again. If Tensorlake loses a reply, Farhelm checks what happened. If the check fails too,
Farhelm warns that starting a sandbox may fail and keeps the last known snapshot details across restarts. Another Delete
checks again. A crash during deletion or a failed local write can still leave cleanup pending.

## Open questions and possible follow-ups

No new decision. The existing exception for recipe bases remains. If you save a snapshot as another recipe's base before
Farhelm finishes recording who built it, deleting the original recipe can still remove it. The plan kept the existing
base protections and left that timing gap outside this fix.

## PRs

- [#6940](https://github.com/scode/farhelm/pull/6940/changes) keeps usable Tensorlake snapshots when recipe deletion
  stops.

## Checks run, reused and skipped

- The Linux recorder ran `cargo nextest run --locked -p farhelm-helm --lib` filtered to Tensorlake and environments. The
  first invocation rejected a concurrency flag before testing. In `77bfe10f-f2cc-46e8-be2a-41989eaf2591` one
  cancellation test expected cleanup to succeed during a continuing lookup outage. It now checks cancellation, retention
  and successful retry. It passed alone in `f09f8b31-de99-462a-96f8-b7c66eaf7726`.
- All 423 passed in `1e4f2682-b39a-4664-9d05-dd9f3517c80b`. After review, all 424 passed in
  `fd7ed118-3782-4d37-9977-c14b57151649` at `819c68b1`, including a fresh helm after a lost reply, a failed Rebuild,
  replacement keys and both orders of the container and Tensorlake questions.
- After the wording fixes, all 41 affected tests passed in `ea2c5c26-723e-4b2a-8f19-d87507ca5532`. Reused the rest from
  `819c68b1` because only error messages and the description of consent changed.
- Rust and Markdown formatting, delay checks, agent instructions, changelog validation, spec checks (384 warnings, no
  errors) and `git diff --check` passed. Skipped the full suite and live paid resources. The fake providers let the
  tests lose replies both before and after deletion and verify billing requests directly.

## Review gate

Opus High caught key replacement, delayed Build replies and orphaned preparations. Full spec review caught a recovered
machine missing from consent, a missing provider name and loss of recovery details on restart. All addressed and
verified by delta review. I then clarified locally when a second question keeps the first answer and applied both Gemini
4 Neon High wording fixes to the final error messages.
