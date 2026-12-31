# Should moving my Mac home folder block an update?

- Outcome: tentative
- Reserved: yes, ownership checks affect which app gets replaced
- Asked by: landed-plan review of uninstall-and-updater-diagnostics
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should a valid Farhelm app at the usual location still update if the recorded Terminal command path changed? Should the
backup message or other recovery instructions change?

## As the user

After I rename my home folder, the command may be broken. Running the installer updates the recognized app and records
the new command location. An exact match would force me to reinstall manually.

## Decision

Mac home moves (confident). Follow-up — Correct the installer rule and installation guide for current Mac installations.
The app stays the same. A recognized bundle at the usual location can update despite an old command path, even if copied
from another account. Keep the older layout checks.

Backup message (tentative). Leave as landed — no follow-up. An update can save an old command link and wrongly say this
installer didn’t create it. More neutral wording would help in rare home moves, but the link is preserved.

Other recovery work (confident). Leave as landed — no follow-up. Copying reinstall steps from Settings remains awkward
and is already tracked. Uninstall names the spare folder without finding every copy. A damaged app may be impossible to
verify.

## Why

A stale path says little about ownership. Tests already cover these moves. The installer must leave arbitrary old paths
alone, even if that leaves an obsolete link behind.

## Where the members differed

Everyone supported the existing behavior and correcting both documents. B alone wanted neutral backup wording. B
withdrew a separate Copy request because the usability effort already tracks it.

## Members' answers

### Q5: A, first answer

#### As the user

I rename my Mac's home folder, or move the folder that holds my command-line tools. Farhelm is still in my Applications
folder. Later I update it and expect that to work. If the installer said this wasn't its app because of an old path in a
hidden file, I'd be baffled. I'd probably delete and reinstall a perfectly good app.

#### Decision

Keep supporting the move, and make that the one written rule: Farhelm updates its own app at the usual location even if
the recorded command path is old, then records the current path. Don't require an exact match.

#### Why

This is option B's second form: codify the current check. The behavior is deliberate. The installer tests cover a
renamed home and a moved command folder, and note that refusing once left people able to recover only by deleting the
app. The uninstall spec explains it too.

The path adds little proof of ownership. The app sits at a fixed place in the user's own home folder and must still
carry Farhelm's record. An unrelated app is still refused.

The outdated rule is in the installer's internal notes (R-79F3Y). `docs/install_uninstall.md` also says an app recorded
for another directory is left untouched, which is wrong for current installations. Correct both. No code changes.

#### What the user would still run into

- After a home rename, the `farhelm` Terminal command stays broken until the installer next runs, because it points to
  the old location. The app could repair it at startup. Few people rename their home folder, and updating fixes it.
- That update keeps the old link under a `farhelm.replaced-…` name and says the installer didn't create it. Recognizing
  its own old link would avoid this. It's harmless clutter.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I rename my home folder, or move my command-line tools and link them back. Farhelm is still in my Applications folder. I
expect the next update to work and the `farhelm` command to point to the right place. I don't expect to be told that my
own app isn't mine.

#### Decision

Keep supporting the move, and write that down as the rule. Farhelm updates its recognized app at the usual location even
if the recorded command path is old, then records the current one.

#### Why

The old path says little about whether this app is mine, and an exact match would block legitimate updates. The behavior
is deliberate and tested.

I recommend correcting **both** documents:

- R-79F3Y, which says the recorded path must match. Keep its separate checks for older layouts.
- `docs/install_uninstall.md`, which says an app recorded for another directory is left untouched.

**I don't recommend changing the backup message now.** This should stay a documentation correction with no code change.

#### What the user would still run into

- After a home rename, the `farhelm` command is broken until the installer next runs. Repairing it at startup would
  avoid that. Few people rename their home folder, and an update fixes it.
- That update keeps the old link as a backup and wrongly says this installer didn't create it. Neutral wording would fix
  that. It's uncommon, nothing is lost, and an automatic update doesn't stop to show it.

#### Doubts

None.

#### What changed

My decision is the same, with the scope made explicit. B's neutral wording would be more accurate, so I'd accept it if
someone is already editing that message. I wouldn't schedule work for it.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I’ve renamed my Mac home folder or moved the folder containing my Terminal commands. Farhelm is still in Applications in
my home folder. I expect it to update and make the command work again. I don’t want it changing files at my old location
or forcing me to uninstall first.

#### Decision

Explicitly support the existing behavior. A recognized Farhelm installation in its usual location can update after the
command path changes. Record the current path and leave the old location alone.

#### Why

The old command location is poor evidence about whether the app in front of me is mine. Requiring an exact match would
turn a legitimate move into a failed update without establishing much more about the app.

The installer already checks the current layout and ownership record, and an update initiated by the app checks that the
installation still matches the one it selected. The recorded command path doesn’t direct the update to another folder.

The installer rule R-79F3Y conflicts with uninstall rule R-DEFSN and explicit installer tests for renamed homes and
moved command folders. Correct the former for current installations, preserving the separate checks for older layouts.

#### What the user would still run into

A stale command link can be saved under a renamed backup before the new link is installed. That’s a reasonable
precaution. The current message can incorrectly say Farhelm didn’t install that link. Use neutral wording explaining
that the existing entry was preserved. Automatically identifying and discarding every stale link would require stronger
evidence of ownership.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I’ve renamed my home folder. Farhelm is still in Applications, and I expect the next update to work and repair its
Terminal command. If the installer preserves the old command, I want to know where it went without being told
incorrectly that somebody else installed it.

#### Decision

Keep supporting home folder and command folder moves. Correct both written descriptions of what the installer accepts,
and change the backup message to say where the existing command was preserved without guessing who installed it.

#### Why

The installer recognizes a current installation at its fixed location from its ownership record. It records the current
command path during the update without using the old path as permission to modify files there.

R-DEFSN and the installer tests explicitly support this behavior. Correct R-79F3Y and the stale claim in
`docs/install_uninstall.md` that a different recorded installation directory necessarily prevents an update. Preserve
the separate checks for legacy layouts.

The backup message is a small additional wording correction. An absolute link can still point into the former home
folder after a move. Preserving it is sensible, but the installer cannot conclude from its target that it never created
it. The exact-output tests would need updating.

#### What the user would still run into

The Terminal command can stay broken until the next installation or update. Repairing it at startup would add filesystem
changes to ordinary launches. A preserved stale link may need manual cleanup. Automatically discarding it would require
stronger ownership evidence. Neither warrants more machinery for an occasional home move.

#### Doubts

None.

#### What changed

A and C identified the second incorrect written description. I agree both documents need correction. I still favor
neutral backup wording because it removes a false claim without changing any ownership or deletion decision.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I rename my macOS user account and home folder during a migration, or I move `~/.local/bin` into my dotfiles folder and
symlink it back. Later, Farhelm runs an update on `~/Applications/Farhelm.app`. I expect my Farhelm installation to
update normally and record the current Terminal command path—not refuse as an unrelated app and force me to delete and
reinstall by hand.

#### Decision

Keep supporting home folder moves and moved command directories on Mac updates, and explicitly codify the current check
in the installer rules and documentation.

#### Why

On macOS, `~/Applications/Farhelm.app` is fixed (`R-5M9VZ`), so a valid `farhelm-app-v2` ownership record inside it
already proves the Farhelm installer built that bundle. Requiring the recorded command path to match the current home
directory would break updates after a home folder rename or a symlinked `~/.local/bin`, forcing manual recovery for no
real safety gain—an unrelated app has no `farhelm-app-v2` record, and updates never delete files at the old recorded
path (they only touch the current `~/.local/bin/farhelm`, preserving any foreign file there).

The code, `R-DEFSN` in `crates/farhelm/src/uninstall/CONTRACT.md`, and three test suites (`scripts/test-install-sh.sh`,
`install/tests.rs`, `installation/mod.rs`) already enforce this. Only `R-79F3Y` in `packaging/installer/INTERNALS.md`
and one stale parenthetical in `docs/install_uninstall.md` still reflect the older custom-directory layout. Updating
those two documents resolves the conflict with zero code or behavioral churn.

#### What the user would still run into

- If someone manually copies an installer-built `Farhelm.app` from another account into `~/Applications/Farhelm.app`,
  the installer treats it as this account's installation and updates it rather than refusing. Requiring an exact path
  match would avoid this, but a typical user would not expect `~/Applications/Farhelm.app` to stay un-updatable (small).
- If the user moved `~/.local/bin` without symlinking it back, any old `farhelm` symlink at the previous location stays
  behind. That is necessary: the installer must not delete arbitrary paths named in a record outside `~/.local/bin`.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I rename my Mac's home folder or move `~/.local/bin` into my dotfiles and symlink it back. Farhelm is still in
`~/Applications/Farhelm.app`. When I update, I expect it to work and record the current command path rather than refuse
as an unrelated app and force me to delete and reinstall.

#### Decision

Keep supporting home folder moves and moved command directories, and codify that check by correcting both the outdated
installer rule and the install guide. Leave the preserved-command backup message unchanged.

#### Why

`~/Applications/Farhelm.app` is fixed (`R-5M9VZ`), so a valid `farhelm-app-v2` record already proves the installer built
it. Requiring an exact command-path match would break updates after a home rename or symlinked `~/.local/bin` for no
real safety gain. The code, `R-DEFSN`, and three test suites already enforce this; only `R-79F3Y` in
`packaging/installer/INTERNALS.md` (for current v2 layouts, keeping the legacy `farhelm-app` exception) and the matching
parenthetical in `docs/install_uninstall.md` contradict it. Correcting both is a clean doc-and-spec-only fix.

I would not change the `place_link` backup message (`~/.local/bin/farhelm was not installed by this installer...`). That
phrase is accurate in the ordinary case where a user has their own wrapper script, and changing it turns a zero-code
spec cleanup into code, test, and wording churn for a harmless, rare home-rename message.

#### What the user would still run into

- After a home rename, `~/.local/bin/farhelm` stays broken until the next update runs, and that update preserves the
  stale symlink as `farhelm.replaced-…` with a message saying it wasn't installed by this installer. Recognizing stale
  old-home links or softening the message would avoid this, but home renames are rare and the preserved file is harmless
  (small).
- An installer-built `Farhelm.app` manually copied from another account into `~/Applications` is updated rather than
  refused (small).
- If `~/.local/bin` was moved without a symlink, the old link at the previous path stays behind. That is necessary
  because the installer must not delete arbitrary paths outside `~/.local/bin`.

#### Doubts

None.

#### What changed

Same option (B, codify the current check), refined by Members A and B. I adopted their catch about the stale symlink
after a home rename being preserved as `farhelm.replaced-…` with slightly imprecise wording, and answered the chair's
questions explicitly: update both `R-79F3Y` and `docs/install_uninstall.md`, and leave the backup message alone to avoid
code/test churn for a rare, harmless message.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

After uninstalling, I want to know what still takes up space, and I'm now told about the hidden spare copies. If a Mac
update fails, I want to know whether Farhelm still opens. It tells me when it can be sure and otherwise doesn't pretend.
If an update check fails, I can see whether to look at my connection or just try later.

#### Decision

No other work beyond correcting the written rule in Q5. The messages now answer the questions people would have.

#### Why

All four reported problems are fixed and tested. The Q5 correction changes documents only, and doesn't alter what these
messages say.

The executor also suggested making the manual reinstall steps copyable, since they appear only on hover and vanish when
Farhelm quits. That's a real annoyance, but it was there before this work and needs a different kind of change. It's
already recorded in the user experience effort, so it should be weighed there and not added here.

#### What the user would still run into

- Uninstall says spare copies may be inside my checkout folders but doesn't list them or their size. It could read the
  app's settings and look. People who used managed checkouts may need to search for hidden folders, but they're told the
  exact name and that they can delete them.
- When the installer can't verify the old app, it doesn't say whether Farhelm still opens. That is necessary, because
  claiming it would be a guess. Opening the app answers it.

#### Doubts

Spare copies of large repositories could use a lot of disk space. If people report trouble finding them, listing the
folders would be worth reconsidering.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

After uninstalling, I know that hidden spare copies may remain. If an update fails, I'm told whether Farhelm still opens
when that's known, and what to try next. In the rarer case where Farhelm can't update itself at all, Settings shows the
reinstall steps. I'd like to copy them before quitting, but that's a separate wish.

#### Decision

No additional work from this report beyond Q5's corrections. Leave copyable recovery steps to the existing usability
effort.

#### Why

The four problems this work set out to fix are fixed. The copying problem is real, but it was there before and is
already recorded with a proposed fix. Planning it again here would duplicate that entry without making it happen sooner.

It's also less pressing than the entry suggests. Settings now shows the warning and command, so they no longer appear
only on hover. Whoever picks it up should account for that.

#### What the user would still run into

- I can't easily copy the reinstall steps, and they disappear when I quit. A Copy button and a guide link would fix
  that. It matters only when Farhelm can't update itself, and the website has the command.
- Uninstall doesn't list where the spare copies are. It could look through my checkout folders. I'm told the exact
  folder name, so this is a small chore.
- Sometimes the installer can't say whether the old app still opens. That is necessary when it couldn't verify the app.

#### Doubts

The minimum supported version rose recently, so more people than usual may need the reinstall steps. That could raise
the existing entry's priority.

#### What changed

B corrected a fact I had wrong: Settings now shows the instructions too. That makes a new plan less urgent. C and I
agree that the effort already covers the rest.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

An update fails and Farhelm tells me to quit, uninstall and run a command in Terminal. I can now find the instructions
in Settings, but quitting closes them. I’d like to take the steps and exact command with me before I close the app.

#### Decision

Plan a separate, focused improvement to make recovery instructions copyable in Settings → App, with a way to open the
relevant guide in my browser before quitting. Keep the version’s existing check-for-updates action.

#### Why

The earlier finding that the command appears only on hover is outdated. Settings now shows the warning and command
alongside the update result. But the displayed text still has no selection or Copy action, and the old-version warning
specifically asks the user to quit before reinstalling.

A keyboard-accessible Copy action for the ordered instructions, with the command separately copyable, would solve the
practical problem. A browser link provides a durable reference. Reuse the existing warning content and clipboard
controls. This costs some layout, focus and interaction coverage, without introducing another recovery dialog or storing
instructions.

The landed spare-checkout advice and installer failure messages otherwise look sound. The latter correctly makes
continued operation conditional on the app having worked beforehand.

#### What the user would still run into

I still have to perform the recovery steps myself. That preserves my choice about stopping sessions and removing the
app. If I quit without copying anything or opening the guide, I can still find the instructions on the website. Keeping
them automatically outside the app would add machinery for an uncommon recovery.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

When an update check fails, I can now see the reason in Settings. If recovery requires reinstalling, I can read the
command there too. I still have to take the instructions with me somehow before quitting Farhelm. That’s inconvenient,
particularly when uninstalling must come first.

#### Decision

Add no work from this report beyond Q5. Leave copyable recovery instructions for consideration in the existing usability
effort.

#### Why

The landed changes address the four reported problems. They explain retained spare checkouts, distinguish a reinstall
from an update, qualify assurances about whether the app still opens, and explain failed update checks.

The existing usability finding already covers copying recovery instructions and keeping them available after quitting.
Its description has fallen behind the product because Settings now displays the warning and command. That narrows the
remaining problem and makes a separate new work item unnecessary.

When the existing finding is considered, I’d favor a Copy action and a guide link in Settings while preserving the
version button’s current behavior.

#### What the user would still run into

Recovery commands remain inconvenient to transfer, but ordinary connection failures don’t require them. The existing
effort can address this without duplicating work.

Someone cleaning up spare checkouts still has to locate the hidden folders. Listing them would require discovering
checkout locations. The exact folder name and deletion guidance are sufficient for occasional uninstall work.

#### Doubts

None.

#### What changed

A and C correctly distinguish a worthwhile interaction improvement from a reason to commission more work now. My earlier
recommendation would duplicate an existing finding. I still favor the improvement when that finding comes up for
consideration.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

When I uninstall Farhelm, it tells me that hidden `.farhelm-spares` folders inside my checkout folders stay behind and
can be deleted by hand. When I re-run the Mac installer on the same version, it tells me it refreshed the files instead
of calling it an update, and if an update fails, it only tells me the old app still opens when it actually knows that.
When a desktop update check fails, hover text and Settings tell me why (such as a timeout or proxy block) and what to
check next. Aside from the spec conflict in Q5, everything works as expected.

#### Decision

Do no other work on this change beyond Q5.

#### Why

All three PRs (`#7401`, `#7404`, `#7413`) landed cleanly with thorough unit, shell, and screenshot coverage, and the
subsequent docs refresh (`#7480`) already updated the website's uninstall page and consumed the `.farhelm-spares` docs
note. The executor's suggested follow-up—adding a Copy control for manual reinstall commands—is an interaction feature
already tracked separately in `efforts/user-experience-tweaks/reinstall-command-only-in-hover.md` rather than a defect
in this diagnostics work.

#### What the user would still run into

- Uninstall mentions `.farhelm-spares` generically without listing each checkout folder's path. Reading settings or
  scanning checkout roots would avoid this, but it is intentionally skipped and small because uninstall is rare and
  users know their checkout folders.
- When an update fails over a previously interrupted install or damaged copy, the installer cannot confirm whether
  Farhelm still opens. This is necessary because it cannot verify a damaged copy without launching it.
- Update failure and reinstall messages in hover text and Settings → App still have no Copy button. This is avoidable
  (and already tracked in the usability effort), and small for these diagnostics since ordinary check failures like
  timeouts or proxy errors do not require copying a command.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

Uninstall tells me hidden `.farhelm-spares` folders stay in checkout folders. Re-running the Mac installer on the same
version says it refreshed files instead of calling it an update, failed updates don't claim the app still opens unless
verified, and failed desktop update checks explain why in hover text and Settings. If an old or broken installation
tells me to quit and reinstall, the steps now stay visible in Settings → App while Farhelm is open, though I still can't
click Copy before quitting. That annoyance belongs with the rest of Farhelm's copy-and-usability backlog, not as urgent
repair work on these diagnostics.

#### Decision

Do no other work on this change beyond Q5. Leave copyable reinstall instructions in the existing usability effort rather
than scheduling a new follow-up now.

#### Why

All four targeted diagnostics findings landed cleanly and passed review, and the subsequent docs refresh (`#7480`)
already updated the website's uninstall page and consumed the `.farhelm-spares` note.

Member B rightly notes that `efforts/user-experience-tweaks/reinstall-command-only-in-hover.md` predates `#7340` adding
the warning line to Settings → App, and that the command there still lacks a Copy button before quitting. However, that
gap predates this diagnostics plan, affects rare broken-updater states rather than the ordinary check failures
(timeouts, proxy errors) addressed here, and is already tracked in
`efforts/user-experience-tweaks/reinstall-command-only-in-hover.md` alongside other copyability findings. Scheduling a
dedicated plan now from a landed-plan review bypasses effort prioritization without a new regression or urgent harm.

#### What the user would still run into

- Uninstall mentions `.farhelm-spares` generically without finding each checkout folder (avoidable by reading settings,
  intentionally skipped and small since uninstall is rare).
- When an update fails over a previously interrupted run or damaged copy, the installer cannot say whether Farhelm still
  opens (necessary, since it cannot verify launchability).
- Reinstall commands in Settings → App still lack a Copy control or guide link before quitting (avoidable, already
  tracked in `efforts/user-experience-tweaks/reinstall-command-only-in-hover.md`, and small here since ordinary
  update-check failures do not require copying a command).

#### Doubts

None.

#### What changed

Nothing changed my choice. Member B's strongest point is that Settings → App now displays the warning persistently yet
still forces users to quit without copying the reinstall command. That didn't persuade me to schedule a new plan now
because the problem predates this change, affects only uncommon broken-updater states, and is already tracked in
`efforts/user-experience-tweaks/reinstall-command-only-in-hover.md` where it can be prioritized against everyday
usability work.

Option: A Confidence: confident Limits: small
