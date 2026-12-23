### What this was about

Settings can import a configuration file made on another machine. The app gets everything in a configuration from its
helm in one message each time it connects, and it disconnects if that message is over 64 MiB. A file well within the
import's own limits could hold more than that. After importing such a file, the app could not connect again, not even
after a restart, until someone edited the database by hand. It took a very large file, a deliberately crafted one, or
one with hundreds of container recipes and hundreds of SSH hosts.

The import also skipped rules that every release has applied to saved launch templates, and it accepted a host with an
ID that Farhelm never assigns, which a crafted file could use to be handed templates whose own host was missing.

You decided to fix all of this: at most 32 MiB for what a configuration sends to the app, limits on a few long values,
the skipped template rules, and the host ID refusal, with the size limits applying to export too. All of it is built.

### Things you should know

- **The 32 MiB limit** covers hosts, launch templates, recipes, custom agents and preferences, counted the way the app
  receives them. Ordinary configurations are far below it. A large number of container recipes combined with a large
  number of SSH hosts gets there first, because every recipe is sent once for every host. As an example, 80 recipes with
  80 hosts are accepted, and 300 with 300 are not. The limit is checked only on import and export, as the plan says.
  Nothing stops someone from adding more than that by hand. Their export is then refused, and far enough past it the app
  could still fail to connect.
- **New limits on ordinary saves.** An SSH host's address, Farhelm path and state folder can each be at most 4096 bytes.
  A wrapper prefix can be at most 16 KiB and 256 words. A longer value is refused with a message naming the limit.
- **What happens to longer values you already have.** Sessions with a longer wrapper keep restarting. Plain Replace
  works, and so does an agent copying such a session. Clone, Replace with and Restart with open the launch form, where
  the wrapper has to be shortened first. A saved launch template with one must be shortened before it can be used. An
  export is refused until every such value is shortened, and the message says which kind of value it is, though not
  which host or template holds it.
- **Export refuses more than size.** This goes further than the plan, which asked only for the size limits. I did it
  because an export is meant to be a file the same version can import. Export now runs all of the import's checks on its
  own file. If a helm holds something no import would accept, the export is refused and says why, instead of making a
  file that fails on the other machine.
- **Older launch templates still import**, including those for agents Farhelm no longer offers and those holding
  characters that are no longer allowed. Apart from the new wrapper limits, only rules that every release enforced are
  applied.
- **A file exported before this change can be refused** if it holds a value over the new limits, or more than 32 MiB in
  total. It has to be exported again after shortening the value on the machine it came from.
- **Rule wording.** The rule texts written out in the plan went in unchanged. A few others had to be updated to match
  and you haven't seen their new words. They say that export refuses whatever the import would refuse (R-YDKKK,
  R-TV26A), and that the check on an agent copying a session ignores the new wrapper limits (R-P9FQE, R-GYDYA). Your
  approved wording also took the security rules file just past its size budget. I recorded an exception for it instead
  of trimming your words.
- **There is a changelog entry**, although the plan expected no release note, because the new limits also apply to
  ordinary saves.

### Open questions and possible follow-ups

None of these held up the work.

- **"Replace as guarded instead" is still offered for a session whose wrapper is over the new limit, and is then
  refused.** The refusal names the limit, and plain Replace works. I left it because it only affects sessions made
  before this change with a very long wrapper, and hiding the action is a separate change to the app.
- **An accepted import is not an absolute guarantee that the app can connect.** The 32 MiB doesn't count sessions,
  notices, or text that a running helm adds, such as why a host could not connect. The other half of the app's 64 MiB is
  left for those. If they ever filled it, the app could not connect, as before this fix. The text that adds up fastest
  is the reason a container host cannot be used, because it is sent once for every recipe at that host. For that one the
  limit sets room aside, enough for an ordinary failure text on every recipe at every host. I left it there because the
  plan chose this split, and I know of no realistic configuration that fills the other half.

### PRs

- [#6007](https://github.com/scode/farhelm/pull/6007/changes): the size limits on import, export and ordinary saves, the
  template rules, the host ID refusal, and the removal of both review findings behind them.

### Checks

- Run on the final code, after moving the PR onto a newer main:
  - the helm's library tests: 2353 passed, 2 skipped, run bb048e89-bdb8-47a0-ac7d-2d1b80a8f482. The two skipped ones
    need a real remote Mac. The one that sets up a host over ssh to the same machine did run.
  - the supervisor's core service tests: 481 passed, run 139c20c8-bf0d-497c-afc1-5142c25399e8.
  - the app's template and import/export tests: 471 passed, run f2c4b3e1-1c84-4dd5-a5cb-1129b1b4b855.
  - Clippy for those crates, formatting, the test-sleep check, the changelog check and the spec checks passed.
- Reused: the protocol library tests (395 passed, 1 skipped, run cc421372-6d32-4b19-9d92-050dab6dd1ea, at commit
  `8992632fd552`, before the PR moved to the newer main). Neither main nor the later wording changes touched that code.
- Skipped: the browser and desktop suites. The app's own code didn't change, only shared checks that it uses for
  wrappers and templates, and the app tests above and the protocol tests cover those. The helm's tests cover import and
  export.

### Review gate

- Code review (opus, high): no serious findings, two medium and four small ones, all fixed. The most important was that
  agents could no longer copy a session with an over-long wrapper on a host that asks before YOLO launches. A test now
  covers that.
- Spec-compliance review: reviewed, then verified via delta review. The full review and two of the three delta reviews
  asked for small fixes, all made. The last delta review was clean.
- User-facing text review: this plan was blocked for a while because the required reviewer (Gemini 4 Neon, high) could
  not run where the plan was being built. The landing monitor ran it elsewhere, over all of #6007 at commit
  `3ddaf12d22b5`, and asked for five changes. All are made, and nothing else that users see changed after it, so it did
  not run again:
  - An export refused for a reason other than size now says "Farhelm could not import the resulting file because",
    followed by the reason. Every reason that can follow already read correctly there.
  - The 32 MiB refusal now reads "the configuration exceeds Farhelm's 32 MiB limit for hosts, launch templates, recipes,
    and other settings".
  - The two refusals about a wrapper, for one that isn't valid and one over its limits, now say "wrapper prefix", which
    is what the app calls the setting. The changelog entry does too.
  - The refusals for an overlong host value now say "SSH destination" and "remote Farhelm path".
- After those changes: the spec-compliance review did not need to run again. Only wording and the tests that check it
  changed, no rule quotes the old texts, and I verified that locally.

### Landing

#### What else landed

This plan landed alone. The seven plans of the previous landing (#5993, #5995, #6001 to #6006, #6008 to #6010) reached
main after it was built. Five of their PRs changed code files that this plan also changes: the fix that keeps Farhelm's
own options ahead of `--` in Custom flags (#6005), an internal cleanup of the checks on whether a host can be set up or
updated (#5995), the fix that stops listing refused direct agents as ended (#6008), the bulk replace fix (#6004), and
the cleanup after a failed restart (#6010). None of them changes what a configuration file holds or how its size is
counted. One conflict was in a code file, and only in the explanatory comments: #6005 and this plan both reworded the
description of how a launch command is put together. I combined the two by hand.

#### The landing's review

Four reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Three more
checked how it works together with what main gained: one for the desktop app, one for the helm, and one for the
supervisor and the protocol. They found one thing to fix. When Farhelm works out how much a configuration's recipes add
to what the app is sent, it goes through the kinds of sandbox it knows (Tensorlake and Podman). That list was written
out by hand in a shared part of the code, so a kind added later could have been forgotten there and counted as nothing.
The limit would then have let too much through. I moved the choice to where Farhelm keeps such per-provider decisions,
and the list is now generated from the same place as the kinds themselves, so it can't miss one. The sizes counted today
are the same. Two more reviewers checked my first version of this fix. Both saw that its test could still pass with a
kind missing, and both proposed generating the list instead. I made exactly that change and verified it myself, without
another review.

The rule texts that the report says you haven't seen (that export refuses whatever import would refuse, and that the
check on an agent copying a session ignores the new wrapper limits) follow from what you approved, so I let them stand.

The executor's report still stands, except for its test runs. The report says they ran on the final code, but main moved
again afterwards and I had to move the plan onto it once more. Main's new changes touch the protocol, the helm and the
supervisor, so neither those runs nor the earlier protocol run that the report reuses covers the landed code. The suites
under Checks ran on the rebased code.

#### Leftover

The first two are open points in the executor's report.

- **"Replace as guarded instead" is still offered for a session whose wrapper is over the new limit, and is then
  refused.** I left it for the executor's reason: it only affects sessions made before this change with a very long
  wrapper, and hiding the action is a separate change to the app.
- **An accepted import isn't an absolute guarantee that the app can connect.** Sessions, notices and what a running helm
  adds, such as error texts and the state of open tunnels, use the other half of the app's 64 MiB. If they filled it,
  the app could not connect, as before this fix. I left it because the plan chose this split. The closest case the
  landing's reviewers found, estimated from the code, needs about two thousand connected SSH hosts, each with as many
  tunnels as Farhelm allows.
- **The user docs page on settings doesn't say that an export can be refused, or that a configuration has a size
  limit.** The landing's review found this. I left it because code changes may not edit that page. The product rules
  state both, and a docs refresh works from them.

#### Checks

Checks run now, on Linux, on commit a884b833, which is the rebased plan with the landing's fix.

- The library suites of the helm, the protocol, the helm's client and the supervisor,
  `cargo nextest run -p farhelm-helm -p farhelm-proto -p farhelm-helm-client -p farhelm-supervisor --lib`; 5065 passed,
  and the 15 others are ignored by design (run c5e661fd-b4c9-4609-afe1-5bc848750acf).
- The whole desktop app library suite, `cargo nextest run -p farhelm-gui --lib`; 5008 passed, and the 4 others are
  ignored by design (run 9915f72c-ec28-41bb-85ed-088f0ee135c0).
- End-to-end tests with real helm and supervisor processes,
  `cargo nextest run -p farhelm --test e2e -E 'test(/^(MODULES)::/)'` with the modules `structured_launches`,
  `restart_with_resume`, `direct_agents`, `agent_relay`, `session_lifecycle`, `merged_hosts` and `host_connection`; 172
  passed (run f2f3254d-519f-46be-887d-818e4f5592f3). One of them printed `SKIPPED`: this machine has no zsh, so the
  connection to a remote host whose login shell is zsh was not checked.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture; all match
  (run 0b7e6c5b-4094-4858-b0cd-828a540de576).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed.

Not a clean pass: `dprint check`, the formatting check, on the changed Markdown files reports only entries that earlier
plans wrote in the archive of triage decisions. Existing records there are not edited, so I left them alone.

Reused: none. The executor's test runs covered the code before the rebase.

Skipped:

- The other end-to-end tests, the smoke test that drives the real app, and the installer and provisioning tests. The
  suites above cover the code this plan changes.
- A Mac and live agents. The plan changes nothing specific to either.
- On-demand CI. Landing does not require it.
