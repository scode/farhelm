### What this was about

You could turn Resume off, apply a template that answered No to the YOLO question for a new start command, then turn
Resume back on. Farhelm could take that No as an answer for the old resume command too, even if you had previously
answered Yes or left the question open.

Now the launcher keeps both commands and asks again before it will send them. While Resume is off you can still launch
the start command alone.

### Things you should know

If you had already answered No for both commands, turning Resume off and back on keeps that answer. A manual answer
counts even while Resume is off. A template that replaces both commands can still answer for both. Choosing Custom still
supplies Yes only while Custom is selected.

### Open questions and possible follow-ups

No decision needed.

### PRs

- [#7104 Recheck the YOLO answer when restoring Resume](https://github.com/scode/farhelm/pull/7104/changes)

### Checks run, reused and skipped

All 1,567 selected tests passed at dfda01d8 (run 8e6e9f25-7ae8-40ca-a01f-d561da72a86a). The selection excluded 5,703
tests. No runtime skips. Ran
`env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Launcher and template replay' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(templates::) | test(launcher::)'`.
The new tests applied templates to the launcher, checked what a saved template would include and exercised the same
request builder as Launch.

Formatting, diff, instruction, TODO and changelog checks passed. The test delay audit timed out twice, then verified all
335 delays. The spec checker reported 370 warnings and no errors. The warning mentioning TODO.md concerns an unrelated
rule. No earlier runtime results reused. Skipped screenshot checks because no layout or text changed.

### Review gate

Opus found two gaps in the tests. They now exercise a manual answer by changing the selected option and show that the
hidden command needed a new answer before testing replacement. The full spec review found the delivered revision clean.
No in-app wording changed, so the text review did not apply.
