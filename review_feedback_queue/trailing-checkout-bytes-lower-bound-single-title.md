# checkout_bytes_lower_bound omits mirroring single-sided title/github_checkout.title that create_in_session_sandbox copies before computing client_identity

Reviewed commit: c042a519e7595c27c395da38dee9edcc96143195

## TLDR

A managed-checkout environment launch sent to POST /api/environment-sessions with a large title in only one of
`request.title` or `request.github_checkout.title` passes the helm's pre-launch 64 KiB budget check, provisions/bills
the new environment, and is then refused by the new host's supervisor because the helm copies that title into both
fields before serializing the checkout identity.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### checkout_bytes_lower_bound omits mirroring single-sided title/github_checkout.title that create_in_session_sandbox copies before computing client_identity

Reviewer record `host-provisioning-core/f3` (finding, log line 8); location:
`crates/farhelm-helm/src/sessions.rs:1348-1371`.

Reviewed commit: c042a519e7595c27c395da38dee9edcc96143195 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: A managed-checkout environment launch sent to POST /api/environment-sessions with a
large title in only one of `request.title` or `request.github_checkout.title` passes the helm's pre-launch 64 KiB budget
check, provisions/bills the new environment, and is then refused by the new host's supervisor because the helm copies
that title into both fields before serializing the checkout identity. Details: At
eb65f30ac97ace103892d916d4adaabb1ef9858b, `CreateReq::prepare_sandbox_launch`
(`crates/farhelm-helm/src/sessions.rs:1237-1250`) and `CreateReq::check_environment_create_budget`
(`sessions.rs:1314-1317`) explicitly accept a managed-checkout request whose title appears in only one of `self.title`
or `self.github_checkout.title`. When the new environment connects, `create_in_session_sandbox`
(`sessions.rs:1826,1841-1842`) copies that single title into BOTH `req.title` and `checkout.title` before
`create_session_request` computes `fresh_create_request_identity(&req)` (`sessions.rs:1891`), which serializes both
`&req.title` and `&req.github_checkout` (`sessions.rs:1389,1392`). However, `checkout_bytes_lower_bound`
(`sessions.rs:1348-1371`) only clears `identity_source.cwd` and leaves the unset title field as `None`. For a 25 KiB
title in only one field (and a small command), `check_environment_create_budget` counts ~50 KiB (once in
`client_identity`, once in `CreateFields.title`) <= 65,536 bytes and admits the launch; after provisioning/billing,
`create_in_session_sandbox` embeds the 25 KiB title twice in `client_identity` plus once in `CreateFields.title` (~75
KiB > 65,536), so the new host's supervisor refuses the create. Caveat: both the shipped GPUI launcher
(`crates/gui/farhelm-gui/src/launcher/request.rs:747-753`, for any non-blank title that passes `checkout_basename`) and
`CreateReq::for_agent_environment` (`crates/farhelm-helm/src/sessions.rs:1165,1173`) populate both title fields
together, so today this only affects direct callers of `POST /api/environment-sessions` (note R-T9M0P: the GUI is the
only product HTTP client). Fix: in `checkout_bytes_lower_bound` (`crates/farhelm-helm/src/sessions.rs:1352-1355`),
mirror `title` onto both `identity_source.title` and `identity_source.github_checkout.title` (matching
`create_in_session_sandbox` lines 1826 and 1841-1842) before calling `fresh_create_request_identity(&identity_source)`;
this stays a strict lower bound because `create_in_session_sandbox` always sets both fields.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-provisioning-core/f3` (finding), group `host-provisioning-core`, findings log line 8
