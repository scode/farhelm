# What is left to do after wiring Git to a host's chosen GitHub token?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of git-credentials-ssh-hosts
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

New sessions (both terminal and Antigravity Farhelm conversations), terminal tabs, and checkouts on updated SSH hosts,
sandboxes, and containers with a chosen GitHub token now configure Git over HTTPS via environment variables to use that
token instead of the user's own Git credential helpers, without requiring the GitHub CLI or editing Git config files.
Three questions came out of reviewing what landed:

1. **Untested macOS Keychain and real GitHub auth.** Automated tests ran only on Linux with user-level stand-in helpers
   and never contacted real GitHub or tested Apple Git's system-wide Keychain helper. Do a quick manual private clone on
   a real Mac before release, leave it unverified, or plan extra automated tests?
2. **Pre-existing withdrawn-token bug on sandboxes and containers.** A pre-existing high-severity bug can leave a
   withdrawn GitHub token silently active on a sandbox or container after a failed GitHub CLI setup—and Git now uses
   that leftover token too. Leave it in the backlog for normal triage, promote it for immediate fixing now, or leave it
   unfixed?
3. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. On my Mac, where my personal GitHub login lives in macOS Keychain, I assign a narrower token to a host and clone a
   private repository. I expect Git to use that token without falling back to Keychain or saving my scoped token into
   Keychain.
2. I choose a GitHub token for a sandbox, setup fails, and I switch back to None. The warning disappears, so I assume
   the token is gone—yet every new agent and Git command there silently keeps using and pushing with the withdrawn
   token.
3. Months ago I chose a narrow GitHub token on an SSH host just for the GitHub CLI while Git kept using my personal
   login. After updating Farhelm, a private repository I pull every day suddenly fails with "repository not found", and
   I never reopened host settings to see the new explanation.

## Decision

1. **Real Mac Keychain and GitHub check (confident): run one quick manual private clone on a real Mac host with a real
   token before the next release**, with Keychain unlocked and holding a different login and a repository only the
   chosen token can read, confirming it uses the chosen token and saves nothing to Keychain. No separate plan is needed.
   Extra Linux automation was turned down because it still cannot verify real Apple Git plus Keychain or real GitHub. A
   tool invoking Git with its own command-line credential helper can still save the token (necessary without controlling
   arbitrary user tools), and no automated test separately checks machine-wide Git config files or Antigravity Farhelm
   conversations (avoidable, small because they share the same token-setup path as terminal sessions).
2. **Withdrawn-token bug on sandboxes and containers (confident): promote it for immediate work now** so Farhelm
   reliably remembers when a token may have been written to a sandbox or container (fixing both failed GitHub CLI setups
   and interrupted token updates whose confirmation was lost) and cleans up tokens left behind by older builds. Leaving
   it in the general review backlog was turned down because a silently retained withdrawn credential is a broken
   security boundary that Git now also consumes. Already-running sessions keep a token they received and offline hosts
   wait until reconnect (both necessary).
3. **Anything else (confident): add one caveat sentence to the unreleased changelog draft now** warning upgraders that
   an existing narrow GitHub token on an SSH host can make previously working Git repositories fail, and that choosing a
   broader token or None restores them. Leave the three outdated docs pages to the queued docs refresh and leave recipe
   editor help text as-is. Users who skip release notes can still hit GitHub's "repository not found" error with a
   narrow token (necessary once the token replaces personal helpers), and a custom sandbox image with a baked-in
   credential helper is not warned in the recipe editor (avoidable, small).

## Why

- On Q1, the feature relies on `GIT_CONFIG_PARAMETERS` to clear Apple Git's system-wide `osxkeychain` helper, and Linux
  tests explicitly disable system config. A two-minute real Mac check directly tests the real credential boundary.
- On Q2, `forgets_before_send` returns false on provisioning transports (`credential_delivery.rs`), leaving the stored
  stamp at `Absent` after a failed setup or lost reply (`lost-delivery-reply-keeps-withdrawn-credential.md`). Fixing
  that root pattern once—matching ordinary SSH hosts—and invalidating stale `Absent` stamps on upgrade closes the whole
  class cleanly.
- On Q3, `releasing/changelog.d/github-token-for-git.md` says the token takes the place of user helpers without warning
  upgraders who already configured a narrow token that working repos can stop working, even though
  `website/docs-notes.d/github-token-for-git.md` notes it. Also, `start_with_default_spares` in `github_checkouts.rs`
  already strips `GIT_*` variables, refuting the landing note's test-isolation worry.

## Where the members differed

- **Q4 and Q5:** All three members agreed from the start on the pre-release Mac private-clone check and on promoting the
  withdrawn-token bug to an immediate TODO.
- **Q6:** In round 1, Member A wanted one caveat sentence added to the changelog draft, Member B wanted recipe-editor
  help aligned and the three docs pages refreshed, and Member C said nothing else was needed. In round 2, B and C both
  converged on A's targeted fix: adding the one caveat sentence to the changelog draft and leaving docs to the queued
  refresh.

## Members' answers

### Q4: A, first answer

#### As the user

I add a Mac as a host and choose a GitHub token for it, perhaps a narrow one meant for agents. I expect Git there to use
that token and my own login to stay untouched. If the token ended up in my Keychain, I wouldn't notice. My Git outside
Farhelm might start using it, and it would stay after I withdrew it.

#### Decision

Before the next release, do one private clone on a real Mac host with a real token. Confirm that the clone uses that
token and that nothing new appears in the Keychain.

#### Why

This handles someone's credentials, and a failure would be invisible, so it deserves a look before shipping. The check
takes minutes. It would also be the first time this feature talks to the real GitHub.

I expect it to pass. The way Farhelm clears the helper list should apply to system-wide helpers as well as the user's
own, and the tests run real Git.

To make the check mean something:

- Use an ordinary Mac host reached over SSH.
- Have the Keychain unlocked and already holding a different GitHub login. A locked Keychain could hide a failure.
- Choose a repository that only the new token can read.

More automated tests wouldn't answer the Keychain question. Antigravity (Farhelm) sessions get these settings from the
same code as terminals, so they don't need a plan of their own.

#### What the user would still run into

None from this decision, provided the check is done before the release.

#### Doubts

If no Mac host is at hand, this could slip. I would hold the release for it, since the check is so short.

Option: A Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I choose a restricted work token for a Mac host where Git already knows my personal account. I want a private checkout
to use the work account and my ordinary Git login to remain untouched when I leave Farhelm. A successful clone alone
wouldn't tell me whether both happened.

#### Decision

Do a focused private clone on a real Mac host before release. Verify that only the chosen token can access the test
repository and that the Mac's saved GitHub login remains unchanged afterward.

#### Why

The Linux tests already ask real Git which credentials it would use and whether it passes them to a recording helper for
storage. That's useful evidence. They explicitly disable system configuration, however, so they don't exercise the
actual Apple Git and Keychain combination.

Use an isolated test account with a distinguishable existing login and a narrowly scoped, temporary token. Check the
saved credentials before and after, and confirm ordinary Git outside Farhelm still behaves as before. A private
repository accessible to both accounts would weaken this check considerably.

The other untested paths share the credential injection code, and the helper itself doesn't require `gh`. I wouldn't
make a larger automation project a release prerequisite.

#### What the user would still run into

A tool supplying its own additional Git helper can still cause the token to be saved. Logins supplied directly outside
the helper system can also take precedence. Preventing those cases would require taking substantially more control of
users' Git commands and configuration. They are outside the normal setup this check verifies.

#### Doubts

None.

Option: A\
Confidence: confident\
Limits: small

### Q4: C, first answer

#### As the user

I'm on a Mac with my personal GitHub login saved in macOS Keychain. I assign a separate, scoped GitHub token to a host
in Farhelm and clone or push a private GitHub repository in a session there. I expect Git to authenticate with the token
I chose—never silently fall back to my personal Keychain account, and never save my scoped Farhelm token into my Mac's
Keychain where it would outlive the host setting and affect Git outside Farhelm.

#### Decision

Before the next release, run a quick manual private clone on a real Mac host with a real GitHub token—checking both that
the clone authenticates with the chosen token and that macOS Keychain neither overrides nor saves it—with no extra plan.

#### Why

This is a credential boundary built on an undocumented Git environment variable (`GIT_CONFIG_PARAMETERS`) intended to
override Apple Git's system-wide `osxkeychain` helper, and it has never been run against real GitHub or on macOS.
Shipping it completely unverified (Option B) risks leaking a scoped token into Keychain or authenticating with the wrong
account on the maintainer's primary platform.

A two-minute manual test on a real Mac directly checks the two things Linux tests cannot prove: real Apple Git plus
`osxkeychain` (lookup and non-storage) and real GitHub HTTPS auth. Planning automated tests (Option C) wouldn't verify
real GitHub or real Keychain anyway, while the untested paths it names are low-risk (`direct_agents.rs` calls the exact
same `inject` helper as tested paths, and the missing-`gh` skip is one shell line).

#### What the user would still run into

No automated test checks Git inside Antigravity chat sessions, sandboxes without `gh`, or system-wide Git config
precedence, and a future Git update could break the undocumented environment variable. The first three are avoidable
with extra tests (Option C), though regressions there are unlikely to hit a typical user because the core code is shared
and tested; future Git changes are outside Farhelm's control.

#### Doubts

Adding a small Linux unit test using `GIT_CONFIG_SYSTEM` would be cheap if anyone wanted system-config precedence pinned
in CI, though it wouldn't replace the Mac check.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I choose a GitHub token for a sandbox, and Farhelm warns that the GitHub setup failed. I give up and switch back to
None, and the warning disappears. I now believe the sandbox has no token. In fact every new agent there still gets it,
and can push with it if the token allows. I'd be upset to learn that, and nothing on screen would tell me.

#### Decision

Plan this soon. After I choose None, Farhelm should remove the token at the next connection, whatever went wrong
earlier. If it can't, it should keep warning me. The fix should also clean up tokens that older versions left behind.

#### Why

I confirmed the bug in the code. The two steps aren't independent bad luck, because a failed setup is a natural reason
to go back to None. It is a credential the user withdrew, it fails silently, and Git now uses it too.

The queue holds over a thousand findings, about 76 of them in the top group. Normal triage could take a long time.

Fix the cause, not only this path. A second queued finding, `lost-delivery-reply-keeps-withdrawn-credential`, has the
same root: Farhelm still believes "nothing is there" after an attempt that may have written the file. It also covers API
endpoint tokens. Its proposed fix, which SSH hosts already use, solves both.

Older versions left a token on any sandbox or container without `gh` after a switch back to None, with no failure
needed. The latest stable release, 0.47.0, has that code. A one-time cleanup at the next connection would remove those.

#### What the user would still run into

- **Until the fix ships, a withdrawn token can stay.** Nothing fundamental requires it, and planning the fix now is how
  it goes away.
- **After the fix, running sessions keep a token they already received.** That is necessary, because Farhelm can't take
  it back from a running program.

#### Doubts

I don't know how often the GitHub setup fails in practice.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I give a sandbox access to a private repository, see that setup failed, and switch the token back to None. After
reconnecting, the warning disappears. I'd reasonably assume new agents can't use that token anymore. Discovering later
that one could still push changes would seriously undermine my trust in Farhelm.

#### Decision

Promote this to immediate work and fix it before releasing the expanded Git authentication behavior. Include hosts left
with withdrawn tokens by older versions and the related cases where Farhelm never received confirmation of a credential
change.

#### Why

Backing out a choice after a failed setup is ordinary behavior. The failure can leave a usable credential behind
indefinitely, while the apparent success of removing it gives the user no reason to investigate.

The underlying problem is that Farhelm treats the previous successful delivery as proof of what's still on the host.
That becomes unreliable as soon as another delivery might have changed the file. The related queued finding shows the
same problem with lost replies and agent endpoint credentials.

Make uncertain deliveries require reconciliation, preserve helper setup progress separately, and reconcile older
potentially inaccurate records. Test withdrawal after failure, timeout, restart and upgrade. A failed cleanup must
remain visible and retryable.

#### What the user would still run into

Farhelm cannot remove a file from an unreachable host or recall a token already given to a running process. It should
distinguish pending removal from successful removal. Immediate invalidation of previously distributed copies requires
revoking the token at GitHub.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: necessary

### Q5: C, first answer

#### As the user

I have a sandbox or container that started with no GitHub token. Later I pick a GitHub token for it, setup hits an error
or timeout while configuring the GitHub CLI, and I decide to switch the token back to None. Farhelm reconnects, clears
the warning, and shows the host as clean with no GitHub token—yet my withdrawn token is still sitting on the sandbox,
and now every new session, agent, and Git command (including push) silently keeps using it. I would have no way to know
my revocation failed.

#### Decision

Promote this to an immediate TODO so it gets planned and fixed right away, fixing the underlying delivery tracking on
sandboxes and containers so failed or interrupted updates can never strand a withdrawn token, and cleaning up any tokens
older builds already left behind.

#### Why

A withdrawn credential staying active with no warning—and with the UI actively clearing its warning—is a broken security
boundary and a silent failure. Landing `git-credentials-ssh-hosts` makes it worse because Git now automatically uses
that stranded token too, not just `gh`.

Leaving it in the review feedback queue (Option A) lets a confirmed security bug sit behind dozens of other items. The
root cause is clear and already solved on ordinary SSH hosts: `forgets_before_send` returns false on provisioning
transports (`credential_delivery.rs`), leaving the stamp at `Absent` after the token file is written. Fixing that
pattern once closes both this bug and its sibling `lost-delivery-reply-keeps-withdrawn-credential.md` (which affects API
endpoint tokens too), and invalidating stale `Absent` GitHub stamps on upgrade—as schema 109 did for Claude—cleans up
tokens older builds left on hosts without `gh`.

#### What the user would still run into

Even after the fix, a disconnected sandbox or container cannot have a withdrawn token removed until it next connects,
and already-running sessions keep their environment until restarted. Both are fundamental: Farhelm cannot edit an
unreachable host or rewrite another running process's environment.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I chose a narrow GitHub token for my SSH host months ago, for the `gh` tool. Git there has always used my own login.
After the update, a private repository I pull every day says "repository not found". I haven't changed anything, so I
suspect GitHub or my login. I'd want the release notes to have told me.

#### Decision

Add one sentence to the release-note draft now. It should say that if the chosen token can't read a repository your own
login could, Git there will start failing, and that you can choose a broader token or None. Nothing else needs a
follow-up.

#### Why

The maintainer decided that the token replaces the user's own login, and I wouldn't reopen that. But the update changes
this for people who chose a token earlier and won't reopen its settings. The draft says the token "takes the place of"
your helpers, but never says that something working may stop. The note for the docs refresh does say it. The fix is one
sentence, with no plan needed.

The rest can stay as it is:

- The docs pages already have a note waiting for the next refresh.
- The weak test and the inherited settings only affect people developing Farhelm from inside Farhelm.
- Relying on an undocumented Git variable was a considered choice, and the documented one fails worse today.

#### What the user would still run into

A narrow token still makes some repositories fail, with GitHub's unhelpful message. This is necessary once the token
replaces the login: Git doesn't try a second login after a refused one, and keeping the user's helpers in the list would
let them save the token. The settings help text explains the replacement, and None undoes it for new sessions.

#### Doubts

People skip release notes. If this confuses users, a hint when a checkout's clone fails would be the next step.

Option: B Confidence: confident Limits: necessary

### Q6: A, final answer

#### As the user

Months ago I chose a narrow GitHub token for my SSH host so that `gh` would work. Git there has always used my own
login. After an update, a private repository I pull every day says "repository not found". I changed nothing, so I
suspect GitHub or my login. I'd want the release notes to have told me.

#### Decision

Add one sentence to the release-note draft now: if the chosen token can't read a repository that your own login could,
Git in new sessions on that host can no longer reach it, and choosing a broader token or None fixes that. Nothing else
needs a follow-up.

#### Why

C says normal release curation covers this. But the curator works from the draft, and the draft never says that
something working can stop. The warning is in the plan report and in the note for the docs refresh, which serve other
purposes. The project's rules say to include caveats in drafts, and the maintainer's editorial guidance keeps a caveat
when a user would otherwise be caught out. This one fits, and it costs one sentence.

I wouldn't take up B's two items as separate work:

- **Recipe help text.** On sandboxes with `gh`, Farhelm already replaced the GitHub login helper before this change.
  Sandboxes also rarely hold a personal login, so few people would be surprised. Adding the phrase is harmless if
  someone is editing that text anyway.
- **Docs pages.** The note for the next refresh already names all three pages and includes this warning.

B is right that the checkout test seems to clear inherited Git settings, so the "passes for the wrong reason" worry
needs no work either.

#### What the user would still run into

- **A narrow token still makes some repositories fail, with GitHub's unhelpful message.** This is necessary once the
  token replaces the login. Git doesn't try a second login after a refusal, and keeping the user's helpers in the list
  would let them save the token.
- **Three docs pages stay out of date until the refresh.** This is avoidable by refreshing them now. The settings help
  on SSH hosts, where it matters most, is already correct.

#### Doubts

The curator might find this caveat without help. The sentence is cheap insurance against missing it.

#### What changed

I still choose B, limited to the one sentence. C is right about the docs pages and mostly right about sandboxes, so I
don't support B's wider list. C's point about curation didn't change my mind, because the missing fact isn't in the
draft the curator reads.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I choose a GitHub token in a recipe and suddenly a repository I could previously fetch becomes inaccessible. I check the
documentation and find different explanations depending on whether I'm reading about SSH hosts, starting sessions or
sandboxes. I might unnecessarily change my Git configuration trying to fix it.

#### Decision

Bring the three affected guides up to date for release and give the recipe token picker the same explanation about
replacing existing Git credential helpers that SSH host settings already provide. No further change to authentication
behavior is needed beyond Q4–Q5.

#### Why

The important surprise is that choosing a narrower token can remove access Git previously had. The recipe editor says
Git uses the token, but omits what happens to the user's other helpers. The existing documentation refresh note
identifies the affected pages accurately. Use that process and make the small wording change alongside it.

One concern in the landing notes appears mistaken. The checkout test enumerates inherited `GIT_` variables and removes
them from the supervisor it starts. That includes `GIT_CONFIG_PARAMETERS`. The fixture also checks that its own helper
answers without Farhelm's settings. I wouldn't commission a fix for the claimed false pass.

#### What the user would still run into

A developer manually starting another supervisor inside a managed session can carry the outer session's Git settings and
token into it. Preventing that would require distinguishing inherited Farhelm settings from intentional user settings.
Ordinary host setup doesn't involve starting nested supervisors, so I wouldn't change inheritance for this.

#### Doubts

The existing documentation refresh may already happen before release. If so, only the recipe wording needs additional
attention.

Option: B\
Confidence: confident\
Limits: small

### Q6: B, final answer

#### As the user

I chose a restricted GitHub token for an SSH host months ago. Git continued using my ordinary login. After updating
Farhelm, a repository I work on every day suddenly appears inaccessible. I haven't changed my settings, so I have little
reason to suspect the token I chose months earlier.

#### Decision

Add one sentence to the unreleased changelog draft explaining that an existing token with narrower access can make
previously working repositories fail, and that choosing None restores ordinary Git authentication for new processes once
the change reaches the host. Leave the documentation to the queued refresh.

#### Why

The existing draft describes helper replacement accurately, but the consequence for existing users deserves explicit
mention. Someone upgrading has no reason to revisit the token picker, and a repository access error gives them little
useful guidance.

The draft is already intended for release-time curation. Recording this consequence there is inexpensive and gives the
curator the information needed to explain the change.

The checkout test already removes inherited Git configuration variables from its supervisor's environment, contrary to
the landing concern. I see no additional testing work arising from that finding.

#### What the user would still run into

Someone using an image with their own Git helper might miss that the recipe token replaces it. A phrase in the recipe
editor would clarify this, but disposable hosts already received Git helper setup when `gh` was present. The
documentation refresh should cover the distinction.

#### Doubts

None.

#### What changed

A identified the more important audience for the warning, existing users whose behavior changes without another settings
interaction. C persuaded me that the recipe editor omission has considerably less impact and that the existing
documentation note is sufficient. I'd redirect the wording follow-up to the changelog alone.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

With a GitHub token chosen for an SSH host, sandbox, or container, Git in my new sessions, terminal tabs, and checkouts
uses that token for `https://github.com` without touching my Git config files. The SSH host settings explain that it
replaces my own credential helpers. Outside of verifying it on a real Mac (Q4) and fixing the withdrawn-token bug (Q5),
I wouldn't run into anything broken in normal use.

#### Decision

Nothing else needs to happen for `git-credentials-ssh-hosts` beyond Q4 and Q5.

#### Why

The remaining items in the report and landing notes don't warrant separate work:

- Three user-guide pages are out of date, which is handled by the repository's normal docs-refresh flow via the note
  already queued in `website/docs-notes.d/github-token-for-git.md`.
- The recipe editor's help text for sandboxes and containers says Git uses the token without adding "instead of your own
  credential helpers", which is reasonable because disposable sandboxes already had Farhelm running
  `gh auth setup-git --force` and rarely carry personal helpers.
- The two landing leftovers—an end-to-end test passing for the wrong reason if a developer runs it from inside a
  token-bearing Farhelm session, and a developer-started nested supervisor inheriting the outer session's Git settings
  alongside `GH_TOKEN`—affect only unusual development setups, not users.
- The spec file's size allowance is internal housekeeping, and the landing review already verified the final tests.

#### What the user would still run into

Three documentation pages remain slightly stale until the next docs refresh, and a user with a custom credential helper
baked into a sandbox image isn't told in the recipe editor that the chosen token replaces it. Both are avoidable
(editing the docs now and adding a phrase to the recipe help), but neither is likely to bother a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I picked a narrow GitHub token for my SSH host months ago so `gh` could use it, while Git kept using my personal login.
After updating Farhelm, I never reopen host settings—and suddenly a private repo I pull every day fails with "repository
not found." I check the release notes to understand what changed and how to get my previous behavior back.

#### Decision

Fix now (no separate plan): add one caveat sentence to the unreleased changelog draft saying that if a host's chosen
GitHub token has narrower access than your usual login, Git repositories that worked before may start failing, and
choosing a broader token or None restores them. Do nothing else beyond Q4 and Q5.

#### Why

Member A caught a real user-facing gap. Upgraders who already assigned a narrow token to an SSH host won't see the
updated host settings text. `releasing/changelog.d/github-token-for-git.md` notes that the token "takes the place of"
user helpers, but omits the surprising breakage and its remedy—even though
`website/docs-notes.d/github-token-for-git.md` already flags it. Because release-time curation rewrites notes from the
changelog fragments, adding one sentence now ensures the caveat reaches users at near-zero cost.

I wouldn't add Member B's other changes:

- The three docs pages are already queued in `website/docs-notes.d/github-token-for-git.md` for the normal docs refresh.
- The recipe editor's help text is for disposable sandboxes and containers, which rarely carry personal credential
  helpers and already had Farhelm running `gh auth setup-git --force` before this plan—so there is no new surprise
  override there, unlike ordinary SSH hosts.
- As Member B confirmed in `github_checkouts.rs`, `start_with_default_spares` already strips all `GIT_*` variables, so
  the landing note's test worry is unfounded.

#### What the user would still run into

Users who skip release notes can still hit GitHub's "repository not found" error with a narrow token (necessary once the
token replaces personal helpers). Three docs pages remain slightly stale until the next docs refresh, and a custom
sandbox image with a baked-in credential helper isn't warned in the recipe editor (both avoidable, small).

#### Doubts

None.

#### What changed

I switched from Option A to Option B on the strength of Member A's point: existing SSH-host users with narrow tokens
won't see the settings help after upgrading, and adding one caveat sentence to the changelog fragment is trivial and
ensures curation preserves it. Member B's strongest argument—aligning recipe editor help and refreshing docs—didn't
persuade me because docs refresh is already queued and sandboxes already overrode github.com helpers via `gh`.

Option: B Confidence: confident Limits: small
