### What this was about

A template sequence could switch hosts or environments and back before the launcher redrew. If a folder check was still
running, its reply could then pick a checkout folder, add an unnecessary number or show an error for a choice the user
had already left.

### Things you should know

Switching away now retires the check immediately, even if the final destination looks identical. The launcher checks
again on return. A launch waiting on the old check stops, so the user can review the fresh folder and launch again.
Reapplying the same numbered base on the same host and repository without a detour keeps the number.

### Open questions and possible follow-ups

None.

### PRs

[Discard stale checkout previews after destination changes (#7102)](https://github.com/scode/farhelm/pull/7102/changes)

### Checks run, reused and skipped

- The initial checkout selection passed 194 tests (`60ef1bef-fe2e-4df9-b89d-8c0dd4253138`). With the regressions in
  place, all 1,568 launcher and template tests passed (`c291d11c-0580-43de-b21b-ad65275e231a`). They cover free, taken
  and failed replies before and after redraw, including a waiting launch. I reused the run at `dc713f5a` for `75bc2769`
  because only the spec routing changed.
- Initial worker command was
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection checkout1 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::checkout_tests::|templates::apply_tests::|launcher::draft::/)'`.
- Final worker command was
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection checkout2 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/launcher::|templates::/)'`.
- Diff whitespace, rustfmt, dprint, instruction links, changelog format and spec checks passed for the code and its rule
  references. The spec checker reported 370 warnings, seven naming touched paths. None concerned the new trigger or
  regression tests. The test-delay check timed out once and passed on retry.
- The failure depends on reply ordering in the launcher. Deterministic tests exercise both orders, so I skipped manual
  platform checks, live remote sessions and unrelated suites.

### Review outcome

Code review found no behavioral issue. I clarified the preview comment and changelog, labeled regression cases and
linked them to the existing rules. No in-app wording changed, so the wording review was skipped.

The whole change was reviewed, then verified via delta review. The spec checker now includes the rule about template
edits when checkout preview invalidation changes.
