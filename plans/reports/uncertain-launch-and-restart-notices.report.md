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

### Landing

The independent cross-plan review and all four parts of the spec review found no conflict. A lost launch reply and a
dropped terminal stream now give different advice. The first asks you to check for a running session before trying
again. The second can warn you to check what input arrived. Neither retries the action for you. The new Tab shortcut and
confirmation for deleting interrupted sessions don't change either outcome.

I kept the first-message recovery work in the launcher alongside this plan's changes, preserved both sets of contract
references and combined the adjacent removals of completed work. No launch behavior needed changing at landing.

On the combined tree at `aefe2c75`, the aarch64 test worker passed all 6,460 selected tests in
`bda3966a-18d3-420f-886d-3db6c3c42e1e` with no runtime skips. The recorder ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-helm-client -p farhelm-proto -p farhelm-supervisor --lib -E 'test(/direct_agent|focus::|session_list|session_pane|launcher|terminal|paste|grid_stream|notices|restart|launch|protocol_version|tensorlake_add|input_warning/)'`.
That covers the shared chat, terminal and launcher paths. I skipped live agents and the full workspace because the
fixtures exercise focus and failure orderings directly.

`cargo fmt --all -- --check`, `git diff --check`, `dprint check` on changed Markdown outside the historical archive, a
separate comparison of its new entry with dprint output, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` and
`python3 -B scripts/spec-for check` passed. The archive has unrelated historical formatting differences. The spec
checker reported 384 warnings on the first two plans and 382 on the combined tree.

The x86_64 boat passed the full desktop comparison (`python3 scripts/check-gui-goldens.py --jobs 16`, recorder
`d77fbaad-4fa6-4cc1-abb1-a6546bdfe7e3`) at the same combined revision. I reused the results for unchanged paths and
scenes. Later changes corrected a comment and a test reference in chat and handled terminal write failures and multiple
concurrent warnings, which the screenshots don't exercise.

The executor's final 483 helm and protocol cases ran under `5e70106f-bd6f-456e-9101-074c59403e92` and its 497 GUI cases
under `e97fcef5-91b6-4c14-a31c-e8b4ce3cadd2` at `7c9f291e`. The execution record lacks the exact commands. I used the
combined run above for landing.
