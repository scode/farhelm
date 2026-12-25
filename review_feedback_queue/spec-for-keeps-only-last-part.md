# `scripts/spec-for` silently keeps only the last of several `--part` options

Reviewed commit: 938d65a9637a02e21af0f13df8500d18aa3c87ba

## TLDR

Nobody using Farhelm sees this. Someone who asks the project's rule lookup about several product parts in one command
gets the rules of the last part only, with no error. They can plan or review a change without the rules of the others.

## Details

Bucket: `other`. Maintainer tooling only. A missed rule could let a mistake through, but the output names the one part
it covers, so an attentive reader can notice.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24.

Coverage check when recorded: not covered. The queue's other findings about `scripts/spec-for` concern `--since`, the
`check` subcommand and its warnings. The plan `tools-spec-lookup` fixes eight of them and says that the command-line
parsing stays as it is. No rule, TODO.md entry or BUGS.md entry covers it.

Location: `scripts/spec-for:5525`

`--part` is declared as an ordinary single-value option, so argparse overwrites the earlier value. It is in a mutually
exclusive group, but that refuses only different options of the group, not the same one twice. The check in `dispatch`
(line 5703) sees one `--part` and goes on. `--old` behaves the same way when repeated. `--diff` and the other
single-value options are declared alike; I did not run those.

Run at the reviewed commit:

- `scripts/spec-for --part templates --part keyboard-focus` exits 0, prints nothing about `templates` being ignored, and
  its output is byte for byte that of `scripts/spec-for --part keyboard-focus`.
- `scripts/spec-for --old R-VJ0SC --old R-B4A43` exits 0 and answers only for R-B4A43.

Why someone would write it: `.agents/spec-compliance-review.md` and `plans/.agents/planning.md` tell agents to run
`--part <part>` for every product part a change affects, and naming paths takes several in one command.

Verify: the two commands above.

Fix: refuse a repeated option with exit 2 and a message to run one command per part. A small argparse action can do it
for every single-value option. Accepting several parts and merging their lists would be handier but is larger. Add a
case to `scripts/test-spec-for.py`.

Confidence: confirmed by running it.

Possible cover: none found.
