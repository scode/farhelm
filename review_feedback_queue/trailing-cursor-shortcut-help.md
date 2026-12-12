# Agent help omits the retirement exception for shortcut-only edits

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

Agent help promises shortcut-only edits that fail for saved Cursor templates.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `retire/r13`, log line 36, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/farhelm/src/agent_instructions.rs:193-211`

TLDR: The agent manual says an agent can clear just a template shortcut. If the saved template names Cursor, even
removing an existing binding through that command fails until the template is repaired.

Details: at f677bd92fbe8e8a2e05117c293808c31e9ce5f61 the new caveat at :193-194 discusses use and overriding during
application. The same help at :205-211 still says “--key DIGIT assigns any template a number key” and “You can edit only
these shortcuts without changing a template field.” crates/farhelm-helm/src/agent_requests.rs:3503-3513,3518-3539
refuses a merged retired choice before it considers a shortcut, including a removal. Test source :11610-11662 requires
the refusal before any approval and retention of the old binding. CONTRACT/agent-cli-launch.md:486-489 R-2AB7P “Edit
accepts `--no-quick-launch` and `--no-key`, including as its only change” likewise lacks a pointer to R-WQSFF. Explain
that even shortcut-only edits must leave a savable template, and mention the Templates dialog for clearing the shortcut
without repairing the agent.

Check help against the existing refusal test.

Bucket other, confidence confirmed by source only. Caveats: the refusal itself is intended and gives a remedy. Only a
pre-upgrade template is affected, no lost binding or unsafe launch.

possible_cover: CONTRACT/harness-cursor.md:14-17 R-WQSFF “cannot be saved or applied until the choice is changed or
removed” and SHARED/running-sessions.md:175-182 R-6W088 cover refusing writes, not inaccurate help on shortcut-only
commands. proposed_drop: no. Basis: CONTRACT/agent-cli-core.md:635-640 R-TFNEP requires the manual to explain “what each
refusal means”. CONTRACT/templates-quick-launch.md:161-175 R-W7W3F/R-6Q7WN distinguish the visible mark and agent
writes. Separate from picker/p9 stale concurrent editor warning. Verified against the more specific governing detail,
crates/farhelm-helm/src/launches/CONTRACT.md:180-182,502-509 R-QWZHF: “Even a shortcut-only edit must pass the save
check on the merged template before approval.” The reason is that edit “saves the template and its bindings together”
and “Omitting `--agent` keeps the saved choice”. The GUI uses a separate preference write
(crates/gui/farhelm-gui/src/templates/shortcuts.rs:163-185), so this distinction matters for the remedy.

R-2AB7P is accurate as syntax. The inaccurate or incomplete operational advice in the manual is the issue. Its “needs
editing before use” could be read broadly, but does not explain why attempting that edit with only shortcut flags fails.
No change to refusal or launch policy needed.
