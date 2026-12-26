# Agent template commands save a relative folder that no session can start in

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent uses `--cwd .` as it would with `farhelm spawn`. The user approves the template, but every launch fails.

## Details

`write_template_for_agent` in `crates/farhelm-helm/src/agent_requests.rs` checks the template's shape before approval.
It also needs the editor's save-time value check. Resolving `.` in the command would be wrong because the folder belongs
to whichever host launches the template.

Bucket: `other`. Confirmed from source. The user can correct the folder once they know what went wrong.
