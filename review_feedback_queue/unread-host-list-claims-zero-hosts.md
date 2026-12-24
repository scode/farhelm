# The Hosts heading says '0 hosts' when the host list could not be read

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If Farhelm cannot read its host list at startup, Hosts shows the error but its heading says 'Hosts 0' (read out as '0
hosts'), as if the user had none, when the number is unknown.

## Details

Bucket: `other`. A wrong number with the correct error directly below it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-7M61P (`CONTRACT/hosts-ui.md`) says a failed first read invents no hosts; it does not
mention the count.

Location: `crates/gui/farhelm-gui/src/hosts.rs:552`.

`HostsPanel::render` sets count = Some(hosts.len()) as soon as the hosts collection has any metadata
(`hosts.rs:550-552`), before looking at availability. A failed first read arrives as `Availability::Unavailable` with no
entries: diff (`crates/farhelm-helm/src/ui_channel.rs:485-505`) changes only the availability and keeps the previous,
empty entries. `count_heading`(Some(0)) then draws 'Hosts' and '0', named '0 hosts' (`hosts.rs:1106-1132`). The code's
own comment says the count is None while 'the count is not known yet' (`hosts.rs:546`), and R-7M61P says a failed first
read invents no hosts; a zero is likewise a claim nobody read. `tests.rs`
`a_failed_read_keeps_the_rows_it_had_and_says_so` exercises this state but checks only the error line and missing rows,
never the heading. The helm always registers its own machine, so a true zero does not occur. Verify: in that test's
second half, assert host-count. Fix: leave count None when the collection is unavailable and has no hosts.

Confidence: confirmed from source for the drawing; how often a first registry read fails in practice is not established.

Possible cover: R-7M61P (`CONTRACT/hosts-ui.md`) says a failed first read invents no hosts; it does not mention the
count.
