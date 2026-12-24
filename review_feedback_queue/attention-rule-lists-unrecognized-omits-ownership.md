# The rule listing the attention list's problem rows names a state that is gone and omits another Farhelm's hosts

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The app behaves sensibly here. The rule that says which host troubles get a Details row lists 'Unrecognized', which
cannot occur, and leaves out a host managed by another Farhelm, which does get such a row. The test cited for the rule
misses that state too.

## Details

Bucket: `other`. Spec and test drift; no wrong behavior was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-bulk-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `CONTRACT/hosts-ui.md:673`

R-JPHQX says 'The problem conditions are:' (`CONTRACT/hosts-ui.md:673`) followed by a list with Unrecognized and without
the owned-by-another-helm state. In code `phase_problem` (`session_list/attention.rs:326-331`) makes
`HostStateView::OwnedElsewhere` a problem row worded 'Managed by another Farhelm' (`hosts/identity/phase.rs:62`) with
the amber identity cue, and there is no unrecognized phase: `phase.rs:5-7` says it is not ported and that an undecodable
state breaks the channel. R-XJVWX does mention an 'identity or ownership problem', so the two rules disagree about
whether ownership has a row. The test cited for R-JPHQX, `each_problem_has_its_words_and_healthy_hosts_have_none`
(`attention/tests.rs:433`), says it specifies 'the words for each phase that waits for someone' but has no
OwnedElsewhere case, and OwnedElsewhere appears nowhere in `attention/tests.rs`, so dropping that row would fail no test
there. The only golden scene naming OwnedElsewhere (`goldens/hosts.rs:431`) draws the Hosts panel alone
(`hosts_panel_scene_with`, `goldens/hosts.rs:326`), so no golden scene that names that state covers the attention row.

Verify: compare the R-JPHQX detail with the match in `phase_problem`.

Fix: replace Unrecognized with the ownership state in R-JPHQX and add an OwnedElsewhere case to the test.

Reviewer's suggested bucket: other. Spec and test drift with no user-visible defect established.

Confidence: confirmed by source.

Possible cover: none known.
