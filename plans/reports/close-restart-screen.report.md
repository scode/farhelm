## What this was about

Restart carries older terminal scrollback into the new run. The last screenful can disappear. The test that demonstrated
this used a stand-in agent. It did not show that a real agent failed to redisplay a resumed conversation.

## Things you should know

I closed the report as you decided. The agent remains responsible for showing its conversation again. A one-off error on
the last screen can still disappear. Restart and its specification are unchanged.

## Open questions and possible follow-ups

No decision remains here. The two reports about losing history or the last screen when resizing stay open under their
separate plans, as requested.

## PRs

- [#6909](https://github.com/scode/farhelm/pull/6909/changes) closes the Restart report and archives the decision.

## Checks run, reused and skipped

I compared the queue index and active decisions with the originals. Only this item was removed. The archive gained the
decision with its execution details. `python3 scripts/check-agents-md.py` passed and `python3 -B scripts/spec-for check`
passed with 386 warnings. `dprint check` passed for the feedback index and active ledger. Comparing the new entry with
`dprint fmt --stdin md` found no differences. `dprint check` on the entire archive flagged older line wrapping, which I
left alone to preserve past records. I reused no runtime results and ran no product tests because only review records
changed.

## Review gate

Opus High found no issues and matched all 782 remaining reports to the index. I then added the draft link and repeated
the checks. Spec review deferred to landing (#6855). No in-app wording changed, so the wording review did not apply.
