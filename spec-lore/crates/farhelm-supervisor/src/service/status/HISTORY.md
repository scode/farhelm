# History: crates/farhelm-supervisor/src/service/status

Read before changing or removing a cited rule; nothing here is a current rule.

## Last activity

- undated (R-XK4BD, R-3YG7J): before activity advances were held for the once-per-quantum flush, the reloaded stamp
  could trail the last observed activity by up to about one quantum; holding added one more; source: I0436.12.

## Session notifications

- undated (R-JP0N2, R-9Q1JR): the old-terminal kind (`old_terminal`) was recorded by earlier releases while something in
  the session ran in an old terminal; source: I0558.11.
- undated (R-X3CFR, R-JPCEW, R-JZAHN): supervisor schema 28 added `resolved_at` on the forward ladder, preserving old
  unresolved history; older supervisors refuse the upgraded database on downgrade, as accepted for this change; source:
  I0558.22.

## Direct agents

- 2026-12-11 (R-BDDCN): a directly integrated agent's conversation clear was added; a run that fails because the new
  conversation cannot be guarded had opened its session, so its failure report ranks as usual rather than yielding to a
  Stop as the never-opened one does, and the runtime reads idle while a clear runs; source: plan acp-slash-commands,
  PR 2.
