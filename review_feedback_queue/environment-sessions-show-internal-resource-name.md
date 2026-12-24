# The quick switcher, Rename and the restart wait line show a sandbox's internal resource name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the sidebar a session in its own sandbox reads 'dev sandbox'. The quick switcher, the Rename dialog and the
'Restarting on …' line show the machine-made name of that sandbox or container instead. Typing the words the sidebar
shows does not match the session's host in the switcher.

## Details

Bucket: `other`. Wrong labels and a missed search; the title and folder still identify the session.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-nav-3/f11`, `gui-list-actions-3/l5`, `gui-list-actions-3/f2`. Source
and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-3YMM2 keeps exact resource names 'wherever they identify the resource' (details,
diagnostics, Delete confirmation). A switcher row, a wait line and Rename identify a session. R-Q7T27 says Rename's line
comes from the store row but not which name to show. (CONTRACT/hosts-ui.md R-3YMM2)

### The quick switcher

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1587`

For a sandbox or container host without an alias, the helm's `host_name` is the resource's own name
(`crates/farhelm-helm/src/aggregate.rs:136`, `environment_name`). `result_row` draws that value
(`quick_switcher.rs:1587`, :1603) and ranked searches it (:347). The sidebar row replaces it with `Environment::label`
('An environment session's host goes by its environment's name ("dev sandbox"), not the registry's',
`session_list/row.rs:1003-1007`), as does the details bar (`session_pane/details.rs:284-289`). The switcher already
receives the collections that `Environment::of` needs, and uses them only for the host mark.

Rules: R-9V9W1 (`CONTRACT/environments-sandbox-sessions.md`) 'A sandbox session's host label is `<recipe> sandbox`';
R-G5AX6 (`CONTRACT/environments-containers.md`) 'Container session metadata reads "\<recipe> container on \<host>"'.

Reach: any session launched into its own sandbox or container, then Cmd+K. Session resources are named in the
farhelm-sess-\<helm tag>- namespace (`crates/farhelm-helm/src/tensorlake/orphans.rs:28`, `hosts.rs:334`), so the row
reads farhelm-sess-... at 40% width or less. I did not find what follows the tag, so a search for the recipe alone may
still match.

Tests: `tests.rs::an_environment_sessions_host_mark_names_its_provider` stages exactly this row, with `host_name`
'owned-environment', but asserts only the mark's name, so it passes with the wrong label.

Fix: draw and match the environment's label when `Environment::of` finds one, else the host's display name
(`identity::named`).

Reviewer's suggested bucket: other. Wrong label and missed search; the title and folder still identify the session.

Confidence: confirmed by source; not executed.

Possible cover: R-3YMM2 (`CONTRACT/hosts-ui.md`) lets surfaces 'keep exact resource names wherever they identify the
resource'; a switcher row identifies a session. The same line also misnames the local host, a separate finding with a
different rule and fix.

### The restart and replace wait line

Location: `crates/gui/farhelm-gui/src/session_list/outcome.rs:377`

`wait_line` draws `row.host_name` as sent (`outcome.rs:377-381`). For an environment session the helm sends the
environment's internal resource name there (`crates/farhelm-helm/src/aggregate.rs:121-138`). The row's own place line
replaces it on purpose: 'An environment session's host goes by its environment's name ("dev sandbox"), not the
registry's' (`session_list/row.rs`, `meta_line`, `Environment::of`(..).map(`Environment::label`)). R-9V9W1: 'A sandbox
session's host label is `<recipe> sandbox`'. R-3YMM2 allows exact resource names in details, diagnostics and Delete
confirmation, not in this line. The function's doc says 'the host as the helm names it', but gives no reason for
environments, and the tests use only an ordinary host ('buildbox': `lifecycle_tests.rs:638`, `bulk_start_tests.rs:563`,
`card_tests.rs`, `header_tests.rs:598`), so none covers this. This is a separate call site and needs its own change.

Verify: a wait-line test over a session whose row belongs to an environment.

Fix: take the name from `Environment::of`(row, collections).map(label), then the host's short name, as `meta_line` does.

Reviewer's suggested bucket: other. Wrong wording for a few seconds; nothing is acted on.

Confidence: confirmed from source; not run.

Possible cover: none known.

### The Rename dialog

Location: `crates/gui/farhelm-gui/src/session_list/rename.rs:708`

`session_context` (`rename.rs`, the `path` binding) formats `row.host_name` directly. The helm fills `host_name` with
`host_display_name` (`crates/farhelm-helm/src/aggregate.rs:121-138`): the environment's resource name for Podman and
Tensorlake, 'this machine' for the local host, and the raw SSH destination. The row's last line uses
`Environment::label` first and `host_label`/`short_name` otherwise (`session_list/row.rs:1003-1007`, 1048-1073), and the
details bar uses environment.label() (`session_pane/details.rs:279-289`). R-9V9W1 says a sandbox session's host label is
'\<recipe> sandbox'; R-G5AX6 says container session metadata reads '\<recipe> container on \<host>'; R-0380F defines the
short name. When `host_name` is empty the line also starts with a bare colon, which the row avoids.

Tests: `rename/tests.rs` checks only that rename-session-context is present or absent (lines 728 and 752), never its
text, although R-HT9A2 specifies agent, host, directory and status there.

Verify: open Rename on a session whose host is session-owned and compare the line with the row.

Fix: build the line from `Environment::of`(..).label() or `meta_parts`, as the row does, and assert the text in a test.

Reviewer's suggested bucket: other. It is a wrong label on a non-destructive dialog; the title, directory and status
still identify the session.

Confidence: confirmed from source; not executed.

Possible cover: R-Q7T27 says the line comes from the store row, which could be read as allowing `host_name`, but it does
not say which name to show.
