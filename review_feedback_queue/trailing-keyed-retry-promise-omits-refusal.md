# The keyed retry promise omits the new refusal when a host adds a Codex endpoint

Reviewed commit: 83efc2ce913b0283eae164c7c8781acdf04b24eb

## TLDR

If the original reply is lost and a host gains a Codex API endpoint, retrying an ordinary Codex (Farhelm) create with
the same key reports an endpoint refusal even though the original session exists.

## Details

Review codex-2/l2 at 83efc2ce913b0283eae164c7c8781acdf04b24eb

Revised to a spec inconsistency after checking ordinary approval rules. For Guarded, no wrapper, same connected SSH host
and folder, no template edits, crates/farhelm-helm/src/agent_requests.rs:2173-2187 resolves the keyed request. At
:2317-2342 approval precedes dispatch. :2862 checks the saved choice
(crates/farhelm-helm/src/provisioning/credential_delivery.rs:2669-2674), refusing before the supervisor sees the key.
crates/farhelm-helm/src/sessions.rs:2243 also checks before :2321. Compare managed checkout settled results at
agent_requests.rs:2465-2480. CONTRACT/agent-cli-launch.md:332-351 R-9XRNS promises replay for still-resolvable requests
with explicit YOLO and inheritance exceptions. This request resolves and compiles but fails admission.
CONTRACT/agent-cli-approvals.md:174-176 R-MPB3Y treats ordinary retries as new approval requests and
crates/farhelm-helm/src/launches/INTERNALS.md:426-431 R-ZH1FF requires endpoint refusal before approval. Clarify R-9XRNS
and retry guidance that a changed endpoint can prevent retrieval even after success. Preserve refusal of new starts.

Suggested bucket: other, misleading retry semantics, session remains discoverable. Confidence: confirmed from source, no
runtime observations.

Possible coverage: R-58387 says a retry can be refused on recompilation. R-WAKXR covers failures of resolution. Neither
names this post-resolution check.
