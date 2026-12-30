# History: crates/farhelm-proto/src/launch

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol changelog

- 2026-12-30 (R-0HJQN) In the `claude-conversation` plan the maintainer required current folder trust on every Claude
  (Farhelm) start or resume, including retries. A saved trusted selection alone cannot authorize it.

- undated (R-CDEEH): version 16 introduced the durable optional structured launch snapshot carried with a create and
  `SessionInfo`; source: I0344.5
- undated (R-05AM3, R-4W7XQ, R-50PZM, R-B94ZK, R-BFYED, R-EQTSB, R-MH24P, R-MWNX1, R-Q190K, R-S9TBB): protocol 48 added
  the closed `Guarded` permission variant; source: I0498.5
- undated (R-2NW45, R-63DTB, R-98DHP, R-9C8NF, R-EC7RJ, R-JY8JV, R-KXF2K, R-XT5P6, R-XTVNJ): protocol 49 added the
  closed `Custom` permission and `LaunchSelection::permission_flags`; source: I0502.1

## Retired designs

- undated (R-5XAQR, R-J31KR, R-SKATX, R-TWC9W): the earlier rootless Podman model, with the supervisor outside the
  container, is retired; stored `ContainerConfig` keeps decoding so what it left behind stays readable; source: I0827.1

## Port provenance

- undated (R-MWNX1): the old browser app kept a local mirror of the remembered permission that applied the same discard;
  the desktop app keeps no mirror; source: I0498.8
- undated (R-53JY9): `reconcile_harness_selection` moved into the protocol crate from the UI, together with the
  model-catalog row type; source: I0866.2

## Decisions

- 2026-12-24 (R-HX6HR): the maintainer decided that launcher search treats a chosen shell, or a chosen agent that
  Farhelm no longer offers, as no agent for agent and model words, and approved the wording in R-5N5HH. The exception
  for an exact agent name now points there for which chosen agents count as none, so such a name does not wait for the
  catalog over them either. Source: triage outcomes `trailing-retired-grok-launcher-search-hides-grok-build.md` and
  `shell-chosen-search-cannot-switch-to-grok.md`, plan `launcher-finds-agents-and-models`.
- 2026-12-09 (R-7K330, R-8TTK1, R-4R0NA): when `antigravity-acp` became a built-in agent type's word, the custom agent
  ID reservation was confined to creating a registration and to the agent CLI's `--agent`, and stored launches,
  templates and saved registrations kept a shape-only check, so a registration saved under such an ID keeps loading,
  launching and being editable; that `--agent` with the word names the built-in type, and that the agents listing can
  show both, was accepted as the narrow exception to R-8TTK1 and R-4R0NA rather than a change to either; source: PR 2 of
  the `directly-integrated-harnesses-acp` plan, settled in its review
- 2026-12-10 (R-7K330, R-8TTK1): the exception R-7K330 described moved into the product rule R-8TTK1, which the
  maintainer's answer approved; R-7K330 now cites it rather than making it; source: answered on the maintainer's behalf
  2026-12-10 by the plans landing monitor, on a block of the `directly-integrated-harnesses-acp` plan
- 2026-12-12 (R-M72RW): the summary now says a retired agent choice or declaration fails the eligibility fold on either
  kind, even in a stack whose later template overrides it, which the `remove-cursor` plan made true without editing the
  rule; source: the landing spec-compliance review of that plan, fixed by the landing monitor
- 2026-12-11 (R-NQHRB, R-ERPMS): the `opencode-model-choice` plan corrected the description of the raw wrapper prefix.
  The compiler puts Goose's `env` words after that prefix. The stored prefix did not change.
- 2026-12-12 (R-Q9RWS, R-M72RW): the `grok-build` plan retired the `grok` choice for new launches. The same fold that
  refused Cursor on either tab now covers old Grok too.
- 2026-12-12 (R-EC7RJ): the `grok-build` plan clarified where Custom words go. Antigravity (TUI) already kept its
  conversation selector before a bare `--` (R-72T7N). Grok Build 2.x needed the same treatment.
- 2026-12-13 (R-D11RG): added by the `host-provisioning-and-creds-ui` plan, which moved the supervisor's 64 KiB
  create-field accounting into farhelm-proto so the helm checks an environment launch against it before anything is
  registered, billed or put on an approval card; source: the plan's planning spec-compliance review and the triage
  outcome `trailing-recipe-launch-combined-budget-checked-after-billing.md`
- 2026-12-13 (R-EC7RJ, R-CDEEH): the `codex-profile-launches` plan moved Codex's trust off the command line into its
  per-session profile, so the summary now says custom words go before any trust flags, and both texts name the
  harness-reserved options R-QTED7 refuses. R-CDEEH now says that the supervisor reads the stored selection wherever its
  own work needs it, which from then on includes Codex's effort and trust; the supervisor already read it before
  (wrapper prefix, direct-agent mode and model, permission normalization), so no obligation changed.
- 2026-12-22 (R-EC7RJ): the `helm-hosts-and-launch-gaps` plan made a bare `--` in Custom flags end the options on every
  harness, not only Antigravity (TUI) and Grok Build 2.x, and put `{farhelm_args}` before it (R-72T7N).
- 2026-12-22 (R-NQHRB): the maintainer confirmed limits of 16 KiB and 256 words on a wrapper prefix for everything newly
  composed, saved or imported. The supervisor keeps checking shape only when it prepares a launch. Sessions stored
  before the limits must keep restarting, and a helm of the same protocol without the limits must keep working; source:
  triage outcome `trailing-config-bundle-unbounded-snapshot-brick.md` and the maintainer's answers while planning
  `config-bundle-snapshot-cap-invariants`
- 2026-12-26 (R-5EZHH, R-A2R2Q): a model-only template may get its agent type from another template, but even then a
  blank model ID or one with whitespace cannot work. The `template-validation-and-stacking` plan gave saves their own
  check so the app can catch that without preventing a stored template from moving with the user's configuration or
  coming back through Undo.
- 2026-12-26 (R-5EZHH, R-A2R2Q): the `template-validation-and-stacking` plan put agent writes through the same value
  check. Returning every issue lets the editor mark individual rows and the helm name every remedy in one reply, even
  when the template leaves the agent type open.
- 2026-12-26 (R-4WMR6, R-YMH1Y): the maintainer approved combining YOLO answers in `apply_template` in the
  `template-validation-and-stacking` plan. The shared fold knows which earlier commands a template left in place.
  Declaring a custom agent still supplies YOLO without changing the explicit answer. Giving a command without an answer
  drops an earlier "not YOLO" even under that declaration, so switching back to a built-in agent cannot bring it back.
- 2026-12-27 (R-0HJQN, R-CDEEH, R-50PZM, R-TZYXB, R-NW17G): the `direct-agent-codex` plan reserved a separate identity
  for Codex (Farhelm) so existing Codex launches keep their terminal. The two share models and the folder trust switch.
  The maintainer accepted that with the switch off, Codex itself can save trust for a previously undecided project when
  it starts a writable thread. Forcing an untrusted override would also suppress settings in projects the user had
  already trusted.
