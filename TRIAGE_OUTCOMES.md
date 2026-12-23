# Triage outcomes

## trailing-acp-permission-ignores-raw-input-meta.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `AcpDriver` deliberately ignores `rawInput` and
  `_meta` in permission requests (`acp.rs:1088-1096, 5301-5303`), matching `R-2G0T3`'s statement ("Only the display
  fields ACP defines count (the title, content and locations); `rawInput` and `_meta` never do"), but `R-2G0T3` omits
  the rationale and explicit accepted-gap statement explaining why.
- Decision: Maintainer chose "Fail closed on Guarded `/clear` gaps (#16) & record `rawInput`/`_meta` rationale in spec
  (#24)" on Q7 (`fix spec` for this item): document the rationale and accepted gap directly in `R-2G0T3`.
- Completion criteria: Update `R-2G0T3` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` to explain why
  `rawInput` (agent-private schema that cannot be rendered faithfully) and `_meta` (vendor metadata routinely sent
  alongside standard display fields) are ignored, explicitly stating as an accepted gap that parameters placed solely in
  `rawInput` or `_meta` are not shown before Allow.
- Execution: planned in `plans/queue/acp-raw-input-meta-spec-rationale.md`
