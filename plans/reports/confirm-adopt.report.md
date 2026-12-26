## What this was about

An SSH address can start pointing to a different machine. One click on Adopt used to remove the old sessions from
Farhelm's list and reset the host's settings even if the sessions were still running elsewhere. The maintainer chose to
ask first wherever a user accepts a changed host identity.

## Things you should know

The Hosts row and the host avatar now open the same confirmation. It shows the previous and new IDs and starts on
Cancel. It explains that sessions disappear from the list and may keep running on the old host. All five permissions
reset to asking. For SSH hosts, the warning also covers lost credential choices and outbound tunnels. You can open Host
settings instead to correct the SSH destination. Accepting a new ID doesn't erase files on an unreachable machine.

If the ID changes again, Farhelm still checks the ID you saw. A refusal stays in the question. Cancel and reopen the
menu to see the current ID.

## Open questions and possible follow-ups

None for adoption. The website's host guide still omits the lost listings. Website pages are reserved for a docs
refresh.

## PRs

- [#6906](https://github.com/scode/farhelm/pull/6906/changes) asks before adopting a changed host identity.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run --locked -p farhelm-gui --lib -E <hosts and unavailable sessions>`. All 494 passed
  on the final wording (a2963588-c09f-4fcb-8c6d-d286bddf8ab7). An earlier test expected focus to move after intervening
  Escape (78cb0afb-4d4b-41a8-9905-4686c99c9b81). Separating the pending Escape and refusal focus checks passed the
  focused retest (69a18f73-542f-4080-bb4e-364457d4d911) and affected suite (a18957c6-23c3-485e-adca-0edb8a56d360).
- Full `python3 scripts/check-gui-goldens.py --jobs 16 --update` runs before and after wording review
  (3c042e3c-75b3-4568-92d2-03f8b2c04931, 54db93c6-015a-443e-8044-91843f915c73). Inspected both changed
  unavailable-session pictures. The warning fits.
- Rust formatting, test delay checks, spec structure and instruction checks passed. Markdown formatting passed for
  changed text. The full triage archive still fails on unrelated frozen entries. Reused GUI all-target Clippy from
  17b53025 and changelog validation from 1525d4f5. Subsequent edits only changed wording, expected strings, pictures and
  the archive link. Skipped broader runtime suites because the helm's adoption operation is unchanged.

## Review gate

Opus High found no blocking bug. Addressed notice handling, refusal guidance, test gaps, stale comments and screenshots.
Neon High reviewed wording. Revised the warning, ID labels and failures, keeping the explicit count of five permissions.
Spec review deferred to landing (#6855). The work follows the approved plan, so the maintainer chose one full review
after rebase for this batch.
