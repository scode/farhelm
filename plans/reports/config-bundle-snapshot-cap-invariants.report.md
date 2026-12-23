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
