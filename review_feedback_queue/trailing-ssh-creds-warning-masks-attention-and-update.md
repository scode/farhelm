# SSH host credential warnings downgrade red host-attention phases to amber and hide 'Needs update'

Reviewed commit: 6e9144dd037522f4da26912fff4900e2eba269d3

## TLDR

When an ordinary SSH host has both a credential delivery warning and a more serious connection problem (such as an
identity mismatch, ownership conflict, or version skew), Farhelm downgrades the host rail dot and Hosts status words
from red to amber, and the Hosts attention list drops the 'Needs update' wording and required Update button when a
version-skewed SSH host also has a credential warning.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### phase::host_tone downgrades red Tone::Attention phases (IdentityMismatch, OwnedElsewhere, VersionSkew, etc.) to amber on rail dot and Hosts panel status words when an SSH host has a credential warning

Reviewer record `g06/f6` (finding); location: crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-189;
crates/gui/farhelm-gui/src/hosts.rs:1241-1259,1304-1320 (commit 6e9144dd0).

**Reviewed commit**: 6e9144dd037522f4da26912fff4900e2eba269d3 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When an ordinary SSH host has both an undelivered-credentials warning and a blocking red status (such as
Identity mismatch, Owned by another helm, Duplicate, Retired, or Needs update), its connection dot on the host rail AND
both the dot and status text on its Hosts panel row turn amber instead of red. **Details**:

- `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:161-166`:
  ```rust
  pub(crate) fn host_tone(host: &HostView) -> Tone {
      if credential_warning(host).is_some() || tunnels_failed(host) {
          return Tone::Advisory;
      }
      tone(&host.state)
  }
  ```
- Unlike `tunnels_failed(host)` (line 208), which checks `matches!(host.state, HostStateView::Connected { .. })` and
  therefore never overrides `Tone::Attention`, `credential_warning(host)` is checked unconditionally before
  `tone(&host.state)`.
- Commit `6e9144dd0` extended `credential_warning(host)` (lines 176-189) to read top-level
  `HostView::credential_warning`, which is now populated on ordinary SSH hosts. Unlike environment hosts, ordinary SSH
  hosts are shown on the host rail and routinely enter `Tone::Attention` (red, `--danger-strong`, "Stays as it is until
  someone acts") states such as `IdentityMismatch` (which keeps the old `credential_warning` until Adopt clears it per
  `R-NQMYN`), `IdentityUnverified`, `OwnedElsewhere`, `Duplicate`, `Retired`, and `VersionSkew`.
- In any of those states with a `credential_warning` present, `host_tone(host)` downgrades `Tone::Attention` (red) to
  `Tone::Advisory` (amber) on the rail avatar dot (`crates/gui/farhelm-gui/src/session_list/host_rail/status.rs:192`)
  AND on the Hosts panel row's `phase_status` (`crates/gui/farhelm-gui/src/hosts.rs:1241-1259,1304-1320`), where
  `phase_dot_and_words` applies `tone_ink(tone, palette)` to both the dot and the entire phase words
  (`"Identity mismatch"`, `"Owned by another helm"`, `"Needs update"`, etc.), contradicting `Tone::Attention`'s
  documented severity (`phase.rs:119-121`) and `R-X5SGW` ("A connection dot keeps the phase's meaning").
- Turn 2 cross-check of other states with `credential_warning`: `Connecting` turning amber is intentional and explicitly
  tested (`phase/tests.rs:762-764`); `Unreachable` and `SignInNeeded` are already `Tone::Advisory` (and sign-in uses
  `sign_in_status` in Hosts and `Kind::SignIn` in attention); `Updating` uses `progress::status_mark` in Hosts and
  `Kind::Working` in attention; `HostSettingsDialog` header (`hosts/settings.rs:1404`) uses `phase::tone(&view.state)`
  directly.
- Note: the attention list still classifies it as a Problem row and shows the phase words (except for required
  `VersionSkew`, see `f7`) + `Credentials not delivered`, and the amber edge/cue (`CueReason::Identity`) still applies,
  so the problem is not hidden—only the dot and Hosts panel status ink are downgraded from red to amber.
- **How to verify**: In `crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs`, construct an SSH host in
  `HostStateView::IdentityMismatch { .. }` (or `VersionSkew`) with
  `credential_warning = Some("delivery timed out".into())` and observe `host_tone(&ssh)` returns `Tone::Advisory`
  instead of `Tone::Attention`.
- **Fix**: Preserve `Tone::Attention` in `host_tone`: compute
  `let base = tone(&host.state); if base == Tone::Attention { return base; }` before checking
  `credential_warning(host).is_some() || tunnels_failed(host)`. **possible_cover**: none **proposed_drop**: none

### Attention list drops 'Needs update' and the required Update action when a VersionSkew SSH host also has a credential_warning

Reviewer record `g06/f7` (finding); location:
crates/gui/farhelm-gui/src/session_list/attention.rs:233-246,275-289,316-325 (commit 6e9144dd0).

**Reviewed commit**: 6e9144dd037522f4da26912fff4900e2eba269d3 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: If an ordinary SSH host needs a required supervisor update (`VersionSkew` with an Update on offer) and also
has an active `credential_warning`, the attention list labels the host only as `Credentials not delivered` with a
`Details` button—hiding that the host needs a required update, hiding the warning that sessions stay unreachable until
updated, and removing it from `Update`, `Update all`, and `Always update`. **Details**:

- In `crates/gui/farhelm-gui/src/session_list/attention.rs:233-246`, `classify` checks `problem(host, status)` before
  the `Kind::Update` branch.
- Inside `problem(host, status)` (lines 275-289), `phase_problem(host, status)` (lines 319-325) deliberately returns
  `(None, None)` for `HostStateView::VersionSkew { .. }` when `status.update == Some(Urgency::Required)`, relying on the
  assumption stated in its doc comment (line 273): `"a skew whose required Update is on offer (an update row says it)"`
  (per `R-JPHQX`: "A protocol skew whose required Update is on offer is an Update row (R-X9NQB), not a problem").
- Commit `6e9144dd0` extends `phase::credential_warning(host)` (called at line 279) to read top-level
  `HostView::credential_warning` for ordinary SSH hosts (the same interaction also occurs when `status.warned` is true
  on a `VersionSkew` host).
- In `crates/farhelm-helm/src/hosts.rs:358-361` and `crates/farhelm-helm/src/credential_delivery.rs:664,1088`, an SSH
  host's `credential_warning` is held in memory until cleared by a successful delivery, clearing/removing the host's
  credentials, host removal, or Adopt. If an ordinary SSH host fails credential delivery and subsequently enters
  `VersionSkew` with `status.update == Some(Urgency::Required)` (for example, an older supervisor binary is restarted or
  downgraded on the host), `phase_problem` returns `(None, None)` while `credentials` returns
  `Some("Credentials not delivered")`.
- `problem()` therefore returns `Some(("Credentials not delivered", None))`, turning the row into `Kind::Problem` with
  only `Credentials not delivered` and a `Details` button. Because the `Kind::Update` branch is bypassed, the attention
  row:
  1. omits both `Needs update` and `Update required`,
  2. omits `R-X9NQB`'s warning that sessions stay unreachable until updated,
  3. omits the `Update` button and excludes the host from `Update all` / `Always update` (`R-KNYCP`, `R-4NQ49`).
- Worse, because the host is blocked in `VersionSkew`, Farhelm cannot reconnect to deliver credentials and clear
  `credential_warning` until the host is updated; the user sees only `Credentials not delivered` in the attention list
  unless they click `Details` to inspect the Hosts panel (where `Needs update` and `↑ Update` still appear).
- **How to verify**: In `crates/gui/farhelm-gui/src/session_list/attention/tests.rs`, construct an ordinary SSH host in
  `HostStateView::VersionSkew { .. }` (with an older remote protocol and `update_available: true` so
  `status.update == Some(Urgency::Required)`) plus `credential_warning: Some("delivery timed out".into())`, call
  `classify(...)`, and observe `Row { kind: Kind::Problem, words: "Credentials not delivered", .. }` with neither
  `Needs update` nor `Kind::Update { required: true }`.
- **Fix**: When `problem()` collects any non-phase condition (`credentials`, `tunnels`, or `warning`) on a
  `HostStateView::VersionSkew` host whose required Update is on offer, either prepend `phase::words(&host.state)`
  (`"Needs update"`) so the blocking protocol skew is never silently dropped (and clarify the `R-JPHQX` / `R-X9NQB`
  precedence), or let a required `VersionSkew` keep its `Kind::Update { required: true }` row / action while also
  surfacing the warning. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g06/f6` (finding, verified), group `g06-ssh-creds-gui`, findings log line 13
- `g06/f7` (finding, verified), group `g06-ssh-creds-gui`, findings log line 14
