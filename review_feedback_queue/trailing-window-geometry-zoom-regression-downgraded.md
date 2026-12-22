# require_frame_changes downgrades a non-enlarging zoom regression to NoGestureEffect when restore stays put

Reviewed commit: 472fca2e1117cfbcf338f6089f45200fec4db57b

## TLDR

In the macOS release brick-test window-geometry validator, if a title-bar zoom double-click shrinks or shifts the window
instead of enlarging it and the subsequent restore double-click leaves the window at that same wrong frame, the check
classifies the trace as a no-effect gesture instead of a zoom regression. Under Skydive, if the operator also marked
window drag blocked after a Finder delivery check, that product failure is downgraded to `could-not-run`.

## Details

Bucket: `other` (maintainer release-verification tooling only).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Zoom loop breaks on `same(zoomed, restored, rectangle)` before checking enlargement

Reviewer record `skydive-tooling/f1` (finding, log line 5); location: `releasing/mac-vm-test/window_geometry.py:200-207`
(commit `472fca2e1117cfbcf338f6089f45200fec4db57b`, still present at tip `f7c380967876199507cee652fc7ab56e9749c3ba`).

- Reviewed commit: `472fca2e1117cfbcf338f6089f45200fec4db57b` (still present at
  `f7c380967876199507cee652fc7ab56e9749c3ba`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis only; not executed in tests.

In `releasing/mac-vm-test/window_geometry.py:200-207`, `require_frame_changes()` runs:

```python
for before, zoomed, restored in ((states[2], states[3], states[4]), (states[4], states[5], states[6])):
    if same(before, zoomed, rectangle) or same(zoomed, restored, rectangle):
        unchanged = True
        break
    if zoomed['width'] * zoomed['height'] <= before['width'] * before['height'] or not same(before, restored, rectangle):
        raise RuntimeError('title-bar zoom did not enlarge and restore the prior frame')
```

This breaks the function's own stated invariant (`window_geometry.py:193-194` and `skydive.py:156-157`) that an
unchanged gesture must not mask independent regression evidence such as a bad resize or move (unlike the drag loop at
lines 196-199, which checks width/height preservation even when one drag was unchanged). When `before != zoomed`,
`zoomed` fails to enlarge (for example shrinks or only translates the window), and `restored == zoomed`,
`same(zoomed, restored, rectangle)` triggers `unchanged = True; break` and skips the area check, raising
`NoGestureEffect` instead of `RuntimeError`. In `releasing/mac-vm-test/skydive.py:155-161`, `reconcile()` treats
`NoGestureEffect` with `visual.get('status') == 'blocked'` as `could-not-run` rather than recording
`failures['frame19']`.

How to verify: Call `require_frame_changes()` with a valid drag followed by `states[3]` shrunk or shifted relative to
`states[2]` and `states[4] == states[3]`, and observe `NoGestureEffect` instead of `RuntimeError`.

Fix: Split the zoom loop check so `if same(before, zoomed, rectangle): unchanged = True; break` runs first, then
`if zoomed['width'] * zoomed['height'] <= before['width'] * before['height']: raise RuntimeError(...)`, then
`if same(zoomed, restored, rectangle): unchanged = True; break`, and finally
`if not same(before, restored, rectangle): raise RuntimeError(...)`.

### Additional uncovered scope from `ee83080a` review (`skydive-brick-test-tooling/l1`, `DR1` narrow `AGREE`)

Even after splitting the enlargement check from `same(zoomed, restored, rectangle)`, breaking out of the zoom loop on
the first unchanged toggle (`(states[2], states[3], states[4])`) leaves `states[4..6]` unchecked for independent
regression evidence (such as shrinking below the unzoomed `states[2]` frame or resizing to a bogus frame while
`states[6:]` stay stationary). The comment at `window_geometry.py:202-203` ("Losing just one toggle reverses the meaning
of every subsequent double-click. Stationary controls still count.") explains why `(states[4], states[5], states[6])`
cannot assert normal enlarge-then-restore polarity once toggle parity flips, but it does not cover skipping area/frame
sanity checks on `states[4..6]` entirely. Retained per independent drop check `DR1`
(`306867f4-53f2-47f0-8f66-e0ff8de0bfba`: narrow `AGREE` on primary duplication only, `DISAGREE` on dropping this
remainder).

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `skydive-tooling/f1` (finding), group `skydive-tooling`, findings log line 5

Extended by trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a`
(run `029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `skydive-brick-test-tooling/l1` (finding, closed from lead), group `skydive-brick-test-tooling`, findings log line 7;
  independent drop check `DR1` (`306867f4-53f2-47f0-8f66-e0ff8de0bfba`, narrow `AGREE`)
