# Update on a host with a frozen or duplicate identity shows Farhelm's own remedy as host output

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Choosing Update on a host that needs an identity decision gives an error saying the host printed the message, in escaped
quotes, when it is Farhelm's own explanation of what to do. It reads like a remote failure and hides the remedy.

## Details

Bucket: `other`. Misleading diagnostics, no harm to data.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/service.rs:3727`

`require_update_trusted` builds BackendFailure::new(context, details) for `HostState::IdentityMismatch` and
`HostState::Duplicate` with the helm's own text as the second argument. That argument is the host's stderr:
`BackendFailure::rendered` (`crates/farhelm-helm/src/provisioning/backend.rs`, impl `BackendFailure`) prints '{context}:
host stderr {peer_text(stderr)}'. The user reads: UPDATE is refused while the host identity is frozen: host stderr
"recorded \"a\", reported \"b\"; adopt the identity or fix the destination first". `plan_update_owned` returns it
through anyhow, and `provisioning_error` (`crates/farhelm-helm/src/provisioning/http.rs`) maps every `BackendFailure` to
502, while the helm's other local refusals are Refused/409; `crates/farhelm-helm/src/provisioning/plan.rs`'s comment on
`plan()` says such refusals must never be a `BackendFailure` because a client may treat 502 as transient. No host was
contacted. The revalidation paths have the same mistake: `require_registration_unchanged` passes "discard this plan and
plan again" as stderr (`service.rs` \~3605), and `register()` errors at confirmation ("registering the supervisor found
at confirmation", "recording the confirmed UPDATE target") pass helm database errors as host stderr. Neighbouring code
states the rule: "This is the helm's own refusal; the second half of `BackendFailure` is reserved for host stderr"
(`service.rs`, Update revalidation).

Route: `crates/gui/farhelm-gui/src/hosts/offers.rs` `offers()` offers Update in every state except owned elsewhere,
lifecycle, deleting, newer or missing local supervisor, so `IdentityMismatch` and Duplicate hosts have it.

Tests: `update_refuses_identity_freeze_states` (`crates/farhelm-helm/src/provisioning.rs:5146`) checks only a fragment
of the context, so it passes; sibling tests (4024, 4182, 4864) do assert no 'host stderr'.

Fix: return `ProvisioningRequestError::Refused` with one sentence at planning, and put the whole sentence in the context
with empty stderr at confirmation, as `attach_refusal` does. Extend the test with !contains("host stderr") and a
downcast to Refused.

Confidence: confirmed.
