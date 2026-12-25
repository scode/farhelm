# The introduction to the supervisor's terminal host rules lists subjects that moved elsewhere

Reviewed commit: 3c543c9d8cf879efc7266a0c6cee6e260714ee6d

## TLDR

Nobody using the app sees this. The file with the supervisor's rules for terminal hosts opens by promising two subjects
that now live in another file. A reader looking for them starts in the wrong place.

## Details

Bucket: `other`. A reader is sent to the wrong file, nothing more.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Contract reading only;
not reproduced.

Coverage check when recorded: not covered.

- `trailing-hosts-terminal-split-leaves-stale-path-citations.md` covers six citations left behind by the same move. Its
  plan, `plans/queue/rules-reach-their-code.md`, corrects those six (PR 5) and adds a dependency to the header of
  `hosts/CONTRACT.md` (PR 1). It leaves both introductions below as they are.
- `plans/queue/rules-terminal-and-agents.md` changes one rule in `hosts/CONTRACT.md`, R-HQRVS, not the introduction.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/farhelm-supervisor/src/hosts/CONTRACT.md:65-68`

The introduction ends its list with "a host terminal's runtime, and how the supervisor's verbs read a host". Both are
now sections of `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` (`:46` and `:79`), and no section of
`hosts/CONTRACT.md` covers them. They moved in #5461 (2026-12-13).

`crates/farhelm-supervisor/src/hosts/INTERNALS.md:3-5` has the same fault. It still names "how a host terminal's runtime
reads its host, the replay policy, checkpoints and encodes, the paste-closing marker", which are now in
`hosts/terminal/INTERNALS.md`.

Fix: drop the moved subjects from both introductions and point to `hosts/terminal/` for them. No rule or code changes.

Confidence: confirmed by comparing the introductions with the sections of the four files.

Possible cover: none found.
