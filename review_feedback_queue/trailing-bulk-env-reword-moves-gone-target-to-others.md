# Rewording an open bulk environment question moves a deleted or host-changed target into 'Other sessions that freeze until Resume'

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81

## TLDR

While a bulk Suspend or Stop and suspend confirmation dialog is open, if one of the selected sessions on a host is
deleted or changes hosts, the reworded dialog stops listing it as a Stop/Suspend target and instead lists that deleted
or moved session under "Other sessions that freeze until Resume" on the old host (and, if it had been Running when
activity was fetched, adds an active-work warning for the deleted session).

## Details

Bucket: `other` (strictly over-warns on deleted or host-changed targets). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Rewording an open bulk environment question moves a deleted or host-changed target into 'Other sessions that freeze until Resume'

Reviewer record `bulk-env-gui/l3` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:635-657`.

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: R-G7ACS ("For environments retain fetched activity" explains not re-fetching activity, but does not
accept promoting an authoritatively deleted or host-changed session from selected targets into 'Other sessions that
freeze until Resume')

TLDR: While a bulk Suspend or Stop and suspend confirmation dialog is open, if one of the selected sessions on a host is
deleted or changes hosts, the reworded dialog stops listing it as a Stop/Suspend target and instead lists that deleted
or moved session under "Other sessions that freeze until Resume" on the old host (and, if it had been Running when
activity was fetched, adds an active-work warning for the deleted session).

Details:

- In `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:672-678`, `AskedEnv::current` calls
  `self.value.action.checked(collections, Stage::Question, cx)` and passes the result together with the frozen
  `self.activity` into `Disclosure::new`.
- When a selected session `b` on host `H` is authoritatively deleted
  (`session::listing_proves_gone(collections, &row.key)` at line 240), `checked` removes `b` from `action.rows`. When
  `b` changes hosts (`live.host != original` at line 249), `checked` marks
  `b.eligibility = Err("This session changed hosts. Select it again.")` so `b` leaves `group.rows` and enters the
  "Skipped sessions stay marked" section.
- In `Disclosure::new` (`lines 635-657`), `selected` contains only `group.rows` (remaining eligible targets). `others`
  is computed from the frozen `read.sessions` as
  `.filter(|row| row.host == group.id && !selected.contains(&row.info.id))`, and `warning` calls
  `read.asks(&group.exclusions(action.verb), cx)`.
- Because `read.sessions` still contains `b` with `row.host == group.id`, `b` is now added to `effect.others` ("Other
  sessions that freeze until Resume") — even though `checked` just proved `b` gone or on another host — and for
  `StopAndSuspend`, dropping `b` from `exclusions` causes `read.asks` to treat the deleted/moved session's stale Running
  status as live interrupting work.
- Note on the first part of the original lead: retaining `self.activity` without re-fetching when an unmarked session
  changes status is explicitly specified by `R-G7ACS` ("For environments retain fetched activity") and `R-0AT2H`.
- Verification: Open a bulk Stop and suspend confirmation with marked Running sessions `a` (1 tab) and `b` (0 tabs) on
  Host 2. Push a complete listing proving `b` gone (only `a` present). Observe the reworded dialog lists `b` under
  `bulk-env-other-b` ("Other sessions that freeze until Resume") and shows `ACTIVE_WORK` (`bulk-env-warning-2`).
- Fix: Filter `read.sessions` in `Disclosure::new` (and when checking `read.asks`) against `collections` to exclude any
  session proven gone by `session::listing_proves_gone(collections, &row.info.id)` or currently listed on a different
  host (`collections.get::<SessionRow>(&row.info.id).is_some_and(|live| live.host != group.id)`).

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-env-gui/l3` (finding), group `bulk-env-gui`, findings log line 9
