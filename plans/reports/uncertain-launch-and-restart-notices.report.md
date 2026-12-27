### What this was about

If the host lost its connection after receiving Restart, Farhelm could report an error even though the agent had already
restarted. A launch in a new sandbox or container could also say “Not launched” when the session might be running and
cleanup had failed. Trying again could start a second agent. Deleting the machine could stop the first.

### Things you should know

As agreed, Restart and Restart with… now warn that the agent may already have restarted if the host’s reply is lost or
unusable before the usual 20-second wait ends. Check the session once the host reconnects. Restart with… keeps that
advice in the notice if you switch away. A definite refusal still reads as an error.

For a new sandbox or container, the launcher and the notice now say the session may have started, explain what cleanup
failed and why, and direct you to check Hosts before deleting anything or launching again. The machine can already be
gone, with only a snapshot left. As requested, an agent waiting for an approved launch gets a timeout with the same
explanation and advice. Farhelm makes no automatic retry.

### Open questions and possible follow-ups

None. The agreed scope leaves successful cleanup unchanged. It can still end a session that started before the reply was
lost. The existing reporting of operations still waiting at 20 seconds is unchanged too.

### PRs

- [#6970](https://github.com/scode/farhelm/pull/6970/changes) warns when Restart may already have taken effect.
- [#6971](https://github.com/scode/farhelm/pull/6971/changes) keeps the launch warning and cleanup explanation together.

### Checks

All 483 selected helm and protocol tests and 497 GUI tests passed on the final stack. They exercise lost and unusable
replies, definite refusals, both providers, agent answers, switching sessions and accessible announcements. Earlier test
fixtures tried to read private progress data and omitted the warning in a sample announcement. Both were corrected
before the final runs. No earlier runtime results were needed. Formatting, changelog, instructions, test delays and spec
checks passed with 382 existing spec warnings. I skipped the full suite and live agents because the focused fixtures
control when the connection drops and which cleanup step fails.

### Review gate

Both PRs received independent Opus reviews. The whole stack was reviewed against the spec, then corrected locally. I
aligned four summaries with the detailed rules and corrected a reference for notifications. The wording review led to
clearer advice when only a snapshot survives and a more specific fallback notice. I kept the cleanup warning ahead of
the technical cause so the risk is visible even when the host sends a long error.
