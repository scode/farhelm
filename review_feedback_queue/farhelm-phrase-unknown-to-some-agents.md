# The README and guide present `$farhelm …` as working in any agent, but several are never told what it means

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The README, the docs overview and the page "Approve what agents do" tell users to type requests such as `$farhelm help`
to their agent. That works because Farhelm adds a line to the agent's instructions at launch. OpenCode, Antigravity in
the terminal and custom agents do not get that line, and neither does a Grok conversation that began before Farhelm gave
Grok the line. In those the phrase means nothing, so the user gets an odd answer and may conclude that the feature is
broken. The pages do not name the exceptions or the way round, which is to ask the agent to run
`farhelm agent instructions` first.

## Details

`AgentKind::supports_instruction_injection` (`crates/farhelm-proto/src/lib.rs`) is false for Antigravity, custom and
generic agents, and OpenCode counts as generic. Grok Build 2.x now gets the line in new conversations only (R-ANJE2,
R-ZWYMS). The unqualified text is in `website/src/content/docs/docs/using/approve-agent-requests.md:7-17`,
`README.md:73-76` and `website/src/content/docs/docs/index.mdx:56`. The limit is written down only elsewhere: the agent
table's tooltips (`docs/agents/index.mdx`), `antigravity.md:103-106` and `agent-hook-injection.md:42`. `opencode.md`
does not mention it.

This was missing from the pages from the start. It is not text that a later code change left stale.

Fix: in the approvals guide, name the agents that know the phrase and give the way round for the others, and add the
same line to `opencode.md`. A short qualifier or link in the README would do; the overview page mirrors the README and
changes with it. Editing these pages belongs to a docs task.

Suggested bucket: `other`, because the way round is simple and nothing is lost.

Confidence: confirmed from source and the pages for the missing line. How each of these agents answers the phrase was
not observed.

Possible cover: R-V10HW and R-B7TTN specify which launches carry no such line. Neither accepts the unqualified claim.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
