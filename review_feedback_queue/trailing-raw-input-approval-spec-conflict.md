# The product rule still promises the exact action for approvals that leave out rawInput and _meta

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

An agent can put the real command of an action only in a private field. Farhelm then asks for approval without showing
it, which one rule accepts. The product rule that governs still promises that the exact command is always shown, and the
question itself does not say that anything was left out.

## Details

Bucket: `other`. What is recorded here is the remainder: `R-N40W8` promises the exact action without exception while
`R-2G0T3` accepts one, and the ask bar gives no sign that something was left out. Offering Allow while such parameters
are not shown is itself accepted, with a reason, by `R-2G0T3`, and is not raised again.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `acp-approvals/f5`

Requests whose real parameters are only in rawInput or _meta are offered with Allow and no sign anything was left out;
the module spec accepts it but the governing product rule still promises the exact action

Location: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1092` (findings log line 11).

Commit: 047c75fd8f3d60179c0ea37e31f28dde2151e670.

Details: ToolCallFields::read (acp.rs, about 1219) never looks at rawInput or _meta, so their presence is not noticed;
on_request falls back to the generic title when none is given. The product rule R-N40W8 (CONTRACT/direct-agents.md:291)
promises without exception: 'The ask bar shows the exact command, path or diff the agent asks about, untruncated'.
INTERNALS.md R-STXSN: 'Where a module spec and a product part disagree about observable behavior, the product part
governs, and the conflict is surfaced, not silently resolved.' The commit changed only the module spec and did not amend
or mention R-N40W8. Fix: name the exception in R-N40W8, or have the ask bar say when a request with rawInput gives no
display details of its own or its call's.

Suggested bucket: highest by consequence (approval of an unshown action). If the maintainer's acceptance stands, what
remains is the spec contradiction, other. Confidence: confirmed.

possible_cover: R-2G0T3.

proposed_drop: spec-accepted, with a reason, in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md, R-2G0T3:
'`rawInput` has an agent-private schema that Farhelm cannot render faithfully (R-K9N6P), and `_meta` carries vendor
metadata routinely sent alongside standard display fields, so a request that carries either is not cancelled for it.
Accepted gap: action parameters placed solely in `rawInput` or `_meta` (without appearing in the title, content or
locations) are not shown before Allow.' Against the drop: R-STXSN, quoted above.
