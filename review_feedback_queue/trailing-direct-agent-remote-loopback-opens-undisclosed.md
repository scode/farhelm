# Clicking a remote direct agent's localhost URL before tunnels load (or after failure) opens localhost without disclosure

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

On macOS, clicking a remote directly integrated agent's `localhost` or `127.0.0.1` URL right after opening the session
(before the background tunnels request returns) or whenever that request failed opens the local address on your Mac
immediately without showing the required warning that the port belongs to the remote host. Bucket uncertain between
`highest` and `high` because the printed link already reads `localhost` and a post-disclosure click still opens
`localhost`.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Clicking a remote loopback URL on Mac before GET /tunnels resolves (or after it fails) opens localhost without R-99F5K hover disclosure

Reviewer record `g20/l2` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/links.rs:245-248,633-637,658,712-721 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: highest (security/disclosure
safeguard bypass: clicking an untrusted remote agent's `http://localhost:...` link on macOS before the async tunnels GET
resolves or after it fails opens the local Mac service without the required `R-99F5K` "not on this Mac" disclosure; note
uncertainty vs `high` because the printed text already reads `localhost` and a post-disclosure click still opens
`localhost` on the Mac — recording `highest` per unattended review rules to surface the uncertainty) **Confidence**:
confirmed (revised from Turn 1 refuted candidate `l2` after Turn 2 synthesis with `g21`: while
`session::observe_current` does trigger the open-time `Tunnels::stale` -> `tunnels.refresh` read, that read is
asynchronous and fallible, leaving a fail-open window) **TLDR**: On macOS, clicking a remote direct agent's `localhost`
/ `127.0.0.1` URL right after opening the session (before the background tunnels request returns) or whenever that
request failed opens the local address on the user's Mac immediately without showing the required warning that the port
belongs to the remote host. **Details**: In `crates/gui/farhelm-gui/src/direct_agent/links.rs`:

- `hint()` (`links.rs:245-248`) calls `self.tunnels.read(cx).port_hint(url, self.platform)`, which returns `None`
  whenever `Tunnels::snapshot` is `None` (`terminal/tunnels.rs:388-391`) — i.e., before the async
  `GET /api/sessions/{id}/tunnels` completes, or indefinitely if that GET fails (and note `f8`: `DirectAgentView` does
  not even display `tunnels::notice_line` on read failure).
- `click_visibility()` (`links.rs:633-637`) returns `Ok(())` when `self.hint(url, cx).is_none()`.
- `pressed()` (`links.rs:658`) sets `hinted = matches!(&target, LinkTarget::Web(url) if self.hint(url, cx).is_some())`,
  so `hinted` becomes `false`.
- `released()` (`links.rs:712-721`) only gates `cx.open_url(&url)` on `press.visibility` when `press.hinted` is `true`,
  so it immediately calls `cx.open_url(&url)` with zero hover disclosure. Meanwhile, the GUI already knows synchronously
  from the pushed store whether the session's host is remote (`tunnels::session_is_remote(&self.target.session, cx)` in
  `view.rs:1773`, which `follow_store` already reads). `CONTRACT/direct-agents.md` R-Z6HX9 requires "a web link opening
  on click, subject to hover disclosure (R-99F5K)" and `direct_agent/CONTRACT.md` R-99F5K summary requires "In the Mac
  app, a loopback address in a remote session's transcript shows a hover naming its host and port and saying a click
  opens it on this Mac; a click, Cmd-click included, opens the address as printed, once that hover has been visible."
  Neither rule declares failing open before `GET /tunnels` answers or after a read failure as an accepted gap. **How to
  verify**: Inspect `links.rs:245-248,633-637,658,712-721` and `terminal/tunnels.rs:368-399`: with
  `platform == Platform::Mac` and `tunnels.snapshot == None` on a remote session, a click on `http://localhost:8080`
  immediately calls `cx.open_url`. **Fix**: On macOS, when `tunnel_port(url).is_some()` and
  `tunnels::session_is_remote(&session, cx)` is `true`, treat the link as requiring disclosure (`hinted = true` and
  `click_visibility` refusing with `Hidden::NotVisible` until the disclosure has actually painted, or build the
  host-and-port disclosure directly from the pushed host registry's display name rather than waiting on `GET /tunnels`).
  **possible_cover**: `direct_agent/CONTRACT.md` R-99F5K detail says "in the Mac app, the hover reads the session's
  tunnels and, once the helm says the session's host is remote, shows a destination display...", and
  `terminal/attached.rs:3130-3136` has the same `tunnel_hint.is_some()` check for printed URLs; however, R-99F5K does
  not explicitly accept failing open when the tunnels read is pending or failed, so this is not proposed as a drop.
  **proposed_drop**: none

### Plain click on a remote loopback URL before initial GET /tunnels snapshot completes opens without host-and-port disclosure

Reviewer record `g22/c4` (candidate (set-aside candidate merged with finding)); location:
crates/gui/farhelm-gui/src/terminal/tunnels.rs:185-200, 349-399;
crates/gui/farhelm-gui/src/terminal/attached.rs:3124-3136, 3897 (commit 25e286d63).

could_be_highest: no (remote loopback link opened on local Mac before tunnel snapshot arrives; no credential/data loss
or untrusted code execution beyond opening the printed localhost URL on the user's Mac). Reason: spec-accepted
(`R-99F5K`) and matches pre-existing `AttachedTerminal` behavior. Checked `terminal/attached.rs:3124-3136, 3897`,
`terminal/tunnels.rs:185-200, 349-399`, `direct_agent/links.rs:633-637, 658`, and
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:130-140` (R-99F5K: "in the Mac app, the hover reads the session's
tunnels and, once the helm says the session's host is remote, shows a destination display naming the host and port and
saying a click opens the address on this Mac... A click opens the address as printed, and only once that display was
visible to read"). Both `AttachedTerminal::click_visibility` (`attached.rs:3131`) and
`TranscriptLinks::click_visibility` (`links.rs:633-637`) gate the disclosure requirement on `Tunnels::hint` /
`Tunnels::port_hint` returning `Some`, which requires `snapshot.available == true` (`tunnels.rs:388-391`). Before the
open-time `GET /api/sessions/{id}/tunnels` read returns (or if it fails), both surfaces allow a plain click on a printed
loopback address rather than blocking localhost links on local or degraded sessions.

### Triage notes

Independent drop check `DR-07` returned `DISAGREE` on `g22/c4`'s spec-accepted set-aside: fail-open behavior is
confirmed in source when `Tunnels::snapshot` is `None`, neither R-99F5K nor any other spec rule accepts failing open
before `GET /tunnels` finishes or on failure, and parity with pre-existing `AttachedTerminal` behavior is not coverage.
Recorded in `highest` per unattended bucket-uncertainty rules.

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/l2` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 25
- `g22/c4` (candidate, duplicate), group `g22-gui-terminal-chrome-and-files`, findings log line 12

## Follow-up through f677bd92

Cmd-click can also open the Mac’s own port before the first tunnel list arrives.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### A Cmd-click before the first successful tunnel read opens this Mac’s port without disclosure

Reviewer `link/l1`, log line 66, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:665,757-774`

TLDR: In a remote ACP session, Cmd-clicking a loopback URL before the tunnel listing arrives or after the first read
fails can open a service on the Mac instead of the remote host. No destination warning or refusal is required by the
code on this path.

Details: crates/gui/farhelm-gui/src/terminal/tunnels.rs:231-255,259-276,328-359 starts with no snapshot and leaves it
absent on first error. direct_agent/view.rs:521-524,1775-1786 refreshes asynchronously for a pushed remote host
(terminal/tunnels.rs:663-671), with no gating on listing success. terminal/tunnels.rs:380-384 need snapshot.available
before returning any hint. In crates/gui/farhelm-gui/src/direct_agent/links.rs:315-319,351-353 the hover can still be
awaiting that read. Lines 640-644,665 collapse unknown into unhinted at mouse down. Lines 757-774 then skip both the
disclosure and tunnel gates even for Cmd alone, invoking cx.open_url locally. A later answer cannot change the stored
flag. The old plain open path existed already, the new Cmd route promises a different destination. R-99F5K,
crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:134-144, says “Either happens only once that display was visible to
read” and CONTRACT/direct-agents.md R-Z6HX9:102-106 specifies Cmd opens through the tunnel. “once the helm says” governs
when to show the hover, with no explicit acceptance or rationale for routing an unknown remote address locally. The
mapped page website/src/content/docs/docs/using/work-in-a-session.mdx:201-204 (211-214 at the pinned tip) also promises
“A click before that hover has shown is refused, with the reason.” Distinguish unknown from confirmed local, refuse both
clicks with an explanation until known for a Mac loopback, check a pending and a failed first read as well as a read
between press and release.

Bucket highest (crosses intended host boundary to a local browser destination, no further impact claimed), confirmed by
source, not runtime.

possible_cover: terminal parity and existing unhinted path, no explicit spec exception identified. proposed_drop: false.
Basis: the wrong-host open is direct, independent of a stale display misreading.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 direct_agent/view.rs:689-703,783,1012-1059 starts transcript delivery
independently of the deferred listing at 2356-2369. Neither startup phase nor the slash editor gates rendering the link
(3482-3507,2589-2609). direct_agent/links.rs:286-303 immediately underlines a web link. Helm
crates/farhelm-helm/src/tunnels.rs:494-525 awaits ownership, host registry and preference reads and computes available
from remote host kind. A pending answer alone suffices, even if the read ultimately succeeds. A failed first read
requires an address clear of the failure banner or its dismissal (terminal/tunnels.rs:835). No assumption of a routinely
failing helm. direct_agent/tests.rs:3311-3319,3659-3666,3955-3983 supply an affirmative or negative answer before the
click. A known-local negative answer legitimately opens here.

R-Z6HX9 (CONTRACT/direct-agents.md:186-190) and R-99F5K (direct_agent/CONTRACT.md:205-217) make remote opening
conditional on disclosure, not on the user guessing whether the read is finished. Confirmed conditional dispatch, no
timing observation.
