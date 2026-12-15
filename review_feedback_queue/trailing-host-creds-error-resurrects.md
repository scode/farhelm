# Host credentials refusal error is only hidden by filter and resurrects on edit-back or later store push

Reviewed commit: 0cf5d5161784af7b541c92608363b00f4c75f8cc

## TLDR

After a failed credential save in an SSH host's Host settings, a refusal message that disappeared because the user
edited their choices or because another client saved the same choices can unexpectedly reappear without pressing Save.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Host credentials refusal error is only hidden by filter and resurrects on edit-back or later store push

Reviewer record `host-creds-and-regression-tests/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:651`.

Reviewed commit: 0cf5d5161784af7b541c92608363b00f4c75f8cc Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: After a failed credential save in an SSH host's Host settings, a refusal message that
disappeared because the user edited their choices or because another client saved the same choices can unexpectedly
reappear without pressing Save. Details: In `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs` (at
`eb65f30ac97ace103892d916d4adaabb1ef9858b`), commit `0cf5d5161784af7b541c92608363b00f4c75f8cc` changed
`HostCredentialsSection::error` to `Option<(HostText, HostCredentialsView)>` (line 228) and hides stale errors only at
read/render time in `HostCredentialsSection::error` (lines 651-658) by filtering
`|(_, about)| *about == drafted && stored.as_ref() != Some(&drafted)`, without clearing `self.error` when it stops
applying.

Two concrete routes cause a dismissed error to resurrect:

1. **Edit away, then edit back**: User clicks Save on an invalid or rejected selection `D1` (for example, switching
   Claude Code to API endpoint with a blank URL -> "Claude Code API endpoint needs a base URL", or choosing a token name
   that gets a transient helm 500/409). `self.error` becomes `Some((reason, D1))`. User edits the form to `D2` (via
   `pick` at lines 624-635, `choose_mode` at lines 638-645, or URL typing via `DraftInput::edited`); `self.error` is
   never set to `None`, only hidden because `drafted != D1`. If the user later switches back to `D1` (e.g. toggling API
   endpoint back on to enter a URL, or re-selecting a token after creating/fixing it to retry), `error(cx)` immediately
   matches `*about == drafted` and displays the old refusal alert before Save is pressed.
2. **Store catches up, then moves away**: After a refusal on `D1`, a push stores `D1` (`stored == Some(&D1)`). In
   `pushed` (lines 392-408), `showing` is `false` so `self.error` is left intact as `Some((reason, D1))` while
   `error(cx)` hides it. If a subsequent push from another client changes stored credentials to `D2 != D1` while the
   user's touched drafts remain `D1`, `error(cx)` sees `*about == drafted && stored != Some(&drafted)` and resurrects
   the previously dismissed error.

Why it is wrong: The module docs (lines 35-38) and test `a_reason_for_not_saving_lasts_only_while_it_applies` intend for
edits and a matching store push to clear the failure reason; silently retaining `self.error` violates that expectation
and shows stale or premature error alerts.

How to verify: In `crates/gui/farhelm-gui/src/hosts/settings/tests.rs`, extend
`a_reason_for_not_saving_lasts_only_while_it_applies` by toggling Claude Code back to API endpoint after switching it to
None (or extend `a_refused_save_lets_untouched_choices_catch_up` by pushing a different stored credential after the
matching push) and asserting `!drawn(cx, "host-credentials-error")`.

What a fix looks like: Explicitly clear `self.error = None` whenever a user edit changes the drafts (or in `pick`,
`choose_mode`, and URL edits / when `self.error` no longer matches `drafted`) and in `pushed` when
`stored == self.drafted()` (or after `follow` when `stored == self.drafted()`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-creds-and-regression-tests/f1` (finding), group `host-creds-and-regression-tests`, findings log line 1
