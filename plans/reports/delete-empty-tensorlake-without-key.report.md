## What this was about

When Tensorlake refused to create a sandbox, clearing the API key could leave you unable to delete the failed host or
its recipe. You approved removing the entry without a key when Farhelm has neither a sandbox ID nor an outstanding
creation request.

## Things you should know

In that case, **Delete sandbox** removes only the host entry, with or without a key. It releases the recipe reference
and makes no Tensorlake request. Other hosts and billed resources can still prevent recipe deletion.

The confirmation warns you to check Tensorlake for leftovers. A crash or an older version may have lost both records. A
sandbox with the same name could belong to someone else. Farhelm leaves it and its snapshots alone, so you may still be
billed. With either record, even an old pending request, deletion still requires a key. Forget remains a separate choice
when available.

## Open questions and possible follow-ups

No decision remains. The Hosts and Tensorlake guides still describe deletion without this exception. I left a note for
the next docs refresh because code PRs leave those pages to that flow.

## PRs

- [#6943](https://github.com/scode/farhelm/pull/6943/changes) lets you remove a failed Tensorlake entry after clearing
  the key.

## Checks run, reused and skipped

I ran `cargo nextest run --locked` through `python3 scripts/record-test-run.py` on Linux x86-64 with four slots and no
retries.

- All 457 Hosts GUI tests passed at `56218daf` (`36bbeb39-32ff-40c9-a875-ecc40dcdf626`), including the warning,
  screen-reader text, Cancel focus and confirmation. I reused them because only comments and a docs note changed.
- All 95 selected helm tests passed at `a02a8849` (`20e274bf-b05b-4dd1-955e-130bd7b1bd5e`), the same files as the PR.
  These covered Tensorlake Hosts, recipe protections, failed launches and retry after an interrupted deletion.

Rust and Markdown formatting, test delay, agent instructions, changelog and spec checks passed. The three warnings on
touched paths concern unchanged rules. I skipped the rest of the workspace and screenshot tests because only the
Tensorlake removal decision and confirmation text changed. Tests used stand-ins and never contacted Tensorlake.

## Review gate

Opus High found outdated comments and a missing docs note, both corrected. It also flagged a test gap. The launch
fixture pauses after creation, so I tested clearing the key through the shared removal path and launch failures
separately. I did not simulate clearing it mid-launch. Both spec reviewers found the full change clean at `e86e1483`.
The wording review suggested “no record of a sandbox”. I kept the two conditions explicit because a pending request
still counts even when Farhelm has no sandbox ID, and the dialog already shows a name.
