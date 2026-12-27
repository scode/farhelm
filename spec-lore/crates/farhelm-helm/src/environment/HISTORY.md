# History: crates/farhelm-helm/src/environment

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-26 (R-0NTQR, R-74FT7, R-4WPC7): The launch task knows both whether the create went unanswered and whether
  cleanup failed. Keeping both in its result lets the form, its notice and the waiting agent give the same advice. The
  maintainer confirmed Timeout for that agent in `uncertain-launch-and-restart-notices`.

- 2026-12-26 (R-TDZ5G) The maintainer's decision in `delete-empty-tensorlake-without-key` (R-SQ526, R-7X291) narrows the
  2026-12-24 refusal. With neither a sandbox ID nor an outstanding create, the ordinary Delete confirmation suffices for
  local removal. With either record, deletion without a key still gets 409. Hosts can offer Forget separately only when
  eligible (R-V61JM).

- 2026-12-26 (R-A7P8K) A confirmed Forget that outlasts the reply now reports late failure on the host row. The separate
  check that offers Forget still makes no change and can be repeated. The maintainer adopted Q2 and Q3 in
  `product-council/decisions/2026-12-26-host-commands-do-not-wait-review.md`.

- 2026-12-26 (R-3575J, R-A7P8K, R-MGMZY) A whole-environment Delete that fails after its 20-second reply now puts the
  reason in the notices bell. Before, only the helm's log kept the failure unless the helm already knew the host's seal
  and could show it with Retry. This closes the gap in R-AJ1SR for both routes. The request was the TODO entry on late
  failures of deleting a whole sandbox or container, plan `delete-trash-and-bell-notices`.

- 2026-12-26 (R-1PB86) The maintainer authorized binding the button to the displayed warning with the
  `host-setup-update-and-uninstall-follow-ups` plan. A fresh check alone could claim a replacement machine and turn
  lingering on there when the address behind an unused entry changed.

- 2026-12-26 (R-Q0BDK): the maintainer approved showing a short excerpt of shell startup output when it prevents a
  container host check, so the user can identify what printed it. Only the app gets that excerpt. Both streams from
  user-manager environment reads stay private. Source: plan `ignore-remote-shell-startup-banners`.
- 2026-12-26 (R-96VWX, R-B42MP) The maintainer approved disabling container templates and clearing recent setups on both
  replacement and settled release of an unused claim for an SSH host without a recorded Farhelm identity. An entry that
  has lost its claim to another host has nothing to compare on its next check. The maintainer accepted that gap in plan
  `container-host-and-lifecycle-follow-ups`.

- 2026-12-26 (R-JXX48, R-865W8) The maintainer approved refusing lifecycle changes for a known seal in
  `container-host-and-lifecycle-follow-ups` (#6774). This includes an automatic start already scheduled when the seal
  arrives. The 2026-12-24 decision to refuse Resume on a suspending sandbox at once still stands.
- 2026-12-26 (R-Y8CT1) The maintainer approved reporting unfinished container builds even after a base change. An
  interrupted Rebuild keeps a usable image. Once preparation is stale, a preparation start alone no longer tells us
  whether Rebuild or renewal stopped, so the stale reason and pending cleanup show. Source:
  `container-host-and-lifecycle-follow-ups`, defaults 4, 5 and 10.
- 2026-12-26 (R-XAA0M, R-Y8CT1) Removing a helper used to clear the only evidence of a build before its successor or the
  new pair was recorded. The handoff now keeps the removed helper's ID with its start until that write. Retired images
  alone also occur after Delete or a successful Rebuild, so older records without a start cannot identify an
  interruption.
- 2026-12-24 (R-JXX48): a Stopped answer alone now permits the automatic start, and Resume. Until then both also waited
  until the container host's own Farhelm was connected, although the start never went through it. No reason for that
  wait was on record. The maintainer's decision is in the root history (R-3B3G0); source: triage outcome
  `stopped-container-waits-for-host-farhelm.md`.
- 2026-12-24 (R-JXX48): an automatic start refused because the container's host was busy no longer uses up the one
  attempt. Before, the container then stayed stopped until the user pressed Resume. The maintainer's decision is in the
  root history (R-3B3G0); source: triage outcome `container-auto-start-spent-on-busy-host.md`.
- 2026-12-24 (R-V1376): the maintainer decided that every ordinary SSH supervisor connection has the watchdog, which
  supersedes the choice of 2026-12-19 to use it there only with outbound tunnels. The rule no longer lists the covered
  connections; R-6E396 does. Source: the triage outcome of `agent-command-hangs-on-dead-link.md`, plan
  `hosts-reconnect-with-reasons`.
- 2026-12-24 (R-6MRBP, R-HMJBJ, R-5TAAM, R-A7P8K): forgetting a gone container host was added as the one way to drop a
  container's row without proof that the container is gone. It was kept out of host removal's own path, which still
  demands that proof, rather than passing it a made-up one. The maintainer approved the wording of the first three;
  source: the `containers-leave-nothing-behind` plan.
- 2026-12-24 (R-TDZ5G, R-HMJBJ, R-K6QAM, R-3RFY3, R-25N6W): the maintainer decided that a Tensorlake "not found" proves
  a deletion only under a key known to reach the sandbox, and that the user may forget what no saved key can confirm.
  Before, a missing resource always counted as destroyed, and a removal without a key had no way out. The maintainer
  approved the wording of these rules (R-SMCM7). Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md` ("Close them all, and remember which key each sandbox belongs
  to"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-S8BCN, R-KHSX4): the wording follows from the decision above and was not submitted for approval.
  Tensorlake used to be cleaned before Podman. Source: triage outcome
  `replaced-tensorlake-key-forgets-live-sandboxes.md`, plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-865W8, R-A4G88): the maintainer decided that Resume on a suspending sandbox is refused at once. That
  takes one status read, and the refusal has no busy header although waiting clears it: a launch retries by itself on
  that header, which the decision rules out. Source: triage outcome
  `trailing-tensorlake-resume-on-suspending-stalls-120s.md` (the council decision of 2026-12-23, "refuse at once and say
  why"), plan `replaced-key-keeps-sandboxes`.
- 2026-12-24 (R-Q0BDK): the maintainer decided that a proxy password with a special character is hidden too ("Hide
  everything before the @"). Until then the login was looked for only in the URL's host part, so a password containing
  `/`, `?` or `#` was shown. This adds to the 2026-12-19 confirmation and keeps its accepted gap for transformed
  credentials. It narrows that confirmation in one case: the proxy host can be hidden when its URL has an `@` in the
  path, which the `paste-flags-and-proxy-secrets` plan accepts. Source: triage outcome
  `proxy-password-special-character-unmasked.md`.
- 2026-12-24 (R-HMJBJ): the maintainer decided that deleting a Tensorlake sandbox keeps a snapshot that a recipe uses as
  its base; destruction used to remove every snapshot of the sandbox. Source: triage outcome
  `sandbox-delete-removes-recipe-base-snapshot.md` ("Keep snapshots a recipe uses"), plan `deletes-spare-what-you-use`.
- 2026-12-21 (R-GR406, R-KHSX4, R-G6YCY) The `recipe-place-readiness` plan calls for identifying every provider with
  cleanup left. The shared catalog could report a Podman image as a Tensorlake resource, even when Tensorlake had
  nothing to clean up.

- 2026-12-20 (R-JKZVP) The maintainer confirmed that Missing, including a terminated sandbox, counts as `NotRunning`.
  The host still needs Delete. An unanswered status check leaves the resource's state uncertain.

- 2026-12-20 (R-43KJ4): The lifecycle phase moved here from the Tensorlake contract because it also covers Podman,
  including starting a stopped container. The maintainer approved changing `tensorlake-changing` to
  `environment-changing` on the UI channel, in diagnostics and in `farhelm agent hosts`.
- 2026-12-19 (R-V1376, R-PNGPJ, R-6AJ10): The maintainer approved the supervisor connection's watchdog for ordinary SSH
  hosts with outbound tunnels in the `ssh-host-outbound-tunnels` plan. The claim lifetime stays the same for both
  sources of mappings. An SSH host edit can revoke access immediately by retiring that connection.
- 2026-12-19 (R-Q0BDK): the maintainer confirmed that Podman failures should show the command's diagnosis and the proxy
  host it tried. Keep raw manager output private and mask proxy credentials, accepting that exact-string masking misses
  credentials a tool transforms.
- 2026-11-18 (R-ZSD2A): the maintainer decided that the helm accepts a seal reported by a session-owned environment's
  supervisor as authority to destroy that environment, including after a restart, although a process inside the
  environment can cause its supervisor to report one; source: I0622.2.
- undated (R-G3FTE): earlier releases captured the boot `environment.d` proxy file, credentials included, in Podman
  software images; the maintainer chose not to force rebuilding those images, so they keep the file until a Rebuild;
  source: I0613.3.

- 2026-12-21 (R-623VR, R-HGDWZ) In `environment-create-consent`, the maintainer approved binding admission and execution
  to the work and resource limits offered. A provider's estimate may change. A change outside those limits needs a fresh
  answer. The provider decides whether the user can skip the question at admission.

- 2026-12-21 (R-623VR) In `sandbox-create-flows`, the maintainer chose to share the summary of proposed work while
  keeping distinct host and session creation controls. A setup rerun takes its lifetime from the recorded ownership.

## Retired designs

- undated (R-CEJ97): the checkout-confinement browser adapter and supervisor checks belonged to the retired
  supervisor-outside container model and were removed with its terminal access; source: I0375.2.
- undated (R-VV5QV, R-9WQ9W, R-V1376): recipe tunnels used to be separate SSH forwards, which could leave a local SSH
  forwarded channel open after the gateway's sandbox session ended; carrying the bytes inside the existing supervisor
  protocol avoids that extra channel lifetime; source: I0682.4.
- undated (R-JXS9S): the provider trait replaced a Tensorlake-only status source; source: I0593.1.

## Schema

- 2026-12-20 (R-5KNES) Schema 113 moved suspension time and cause onto the host row for all providers. A migrated
  Tensorlake timestamp carries no cause.

- undated (R-9C2HG): helm schema 71 added the `tensorlake_recipes` table; source: I0646.1.
- undated (R-TKV17): helm schema 89 added `hosts.environment_sealed_at`; source: I0623.1.
- undated (R-1JPG5, R-GVT14): bindings began recording the Podman place's machine ID and UID; bindings already sent
  before that keep a null place identity; source: I0590.5.
