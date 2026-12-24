# A withdrawn credential can come back after a crash and stay in use

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the first attempt to remove a GitHub token or API credential from an SSH host fails late or is interrupted, the retry
reports success without making the removal permanent. If that machine then loses power or its OS crashes, the credential
file can return. Farhelm believes it is gone and does not remove it again, so new agent sessions on that host use it.

## Details

Bucket: `highest`. A revoked credential is used again by new sessions and nothing removes it. Both routes need two
faults, but they are shown in source, and rarity does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `common-teststate-1/l5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: `R-DCCV6` accepts losing durable state after a filesystem error, which
covers only the route through a failed directory sync, not the crash route. `R-XJFA6` excludes a supervisor crash at one
exact moment, but its list of accepted outcomes does not include a returned credential. `R-42X20` calls removal best
effort, but says the host reconciles at its next connection, which does not happen here.

Location: `crates/farhelm-supervisor/src/service/credential_files.rs:283`

This affects ordinary SSH hosts and the local host only. `credential_files.rs:283-287`: a successful `remove_file` is
followed by a directory `sync_all`, but NotFound returns Ok(()) at once. An unsynced unlink precedes NotFound when the
earlier `sync_all` returned an error, or when the supervisor died between unlink and sync. The helm clears the slot's
stamp before sending (`crates/farhelm-helm/src/provisioning/credential_delivery.rs:2114-2125`), so it resends; Done
makes it store a non-null stamp (`GithubStamp::Absent`, :2618, stored at :2210; endpoint stamps at :2315-2316), and
later passes skip a matching stamp (:2175, :2292-2295). No reconnect then repeats the removal; only a changed selection
or a take-over does. Verify by reading those lines. Fix: one line, fsync the directory on NotFound too.

Rule contradicted, `crates/farhelm-supervisor/src/service/CONTRACT.md:384-385`, exact text: 'A removal fsyncs the
directory, so a crash cannot bring back a credential the helm has recorded as withdrawn.'

Reviewer's suggested bucket: highest, a revoked credential in use again; both routes need two faults. Confidence:
confirmed from source; not observed in execution.

Possible cover: R-DCCV6, R-XJFA6, R-42X20.

Rule texts that could accept it:

- R-DCCV6 detail (`CONTRACT/global.md:256-268`): 'Do not add complexity to recover from or bound those problems solely
  to keep the affected host making progress; the outcomes are accepted, not defects. A full disk is included, and
  accepted outcomes include losing durable state, such as a Resume offer whose restoration after a failed Restart with
  also fails.' and 'The allowance concerns filesystem errors and hangs, not ordinary cancellation or disconnection while
  the filesystem is healthy, which keep their own requirements.'
- R-XJFA6 detail (`CONTRACT/durability-and-upgrades.md:307-328`): 'These cleanup and resume rules cover single ordinary
  failures. They do not extend to a supervisor crash that lands at one exact moment of an operation, or to two
  independent rare faults coinciding'.
- R-42X20 detail (`CONTRACT/environments-credentials.md:332-343`): 'Removing a credential from Farhelm is best effort at
  the next opportunity.'

Exact texts against dropping:

- R-XJFA6 goes on 'Under those conditions it is accepted that:' with four outcomes (an untracked, unexpectedly killed or
  lingering process; an unattachable main terminal; a wrong recorded conversation; a previous destination). A returned
  credential is not among them, and it says 'These are exceptions, for those conditions only'.
- R-42X20: 'a push that fails is reported, and the host reconciles at its next connection', which the stored stamp
  prevents here.
- The service contract sentence above promises crash safety for exactly this operation.

The crash route needs no filesystem error, so R-DCCV6 covers only the sync-error route. The reviewer leaned toward
keeping the finding.
