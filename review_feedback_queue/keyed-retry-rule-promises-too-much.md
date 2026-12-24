# The rule on keyed create retries promises two things the code does not do

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The spec rule about retrying a session create with the same key says changed settings can never refuse such a retry. For
most creates they can, and a product rule says so. It also says a retried Replace is tied to the session it replaces,
and nothing does that. The risk is that a later fix or review trusts the wrong rule.

## Details

Bucket: `other`. A spec contradiction and a stale code comment; no harm to a user of the shipped app was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-sessions-5/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/sessions/CONTRACT.md:349`

(1) Scope. R-58387 (`crates/farhelm-helm/src/sessions/CONTRACT.md:349`, 'Retries reconcile their original snapshot')
reads: 'a known key is looked up before anything that could have changed since the first attempt, so current settings
can neither refuse nor reshape a retry of an accepted create.' Title and body say 'an accepted create', not a managed
checkout; the only hint of a narrower scope is 'Beyond R-M0BRM', a rule that lives in `CONTRACT/checkouts.md`. In code
only the user managed-checkout path looks the key up first (`crates/farhelm-helm/src/sessions.rs:2614-2621`). An
ordinary keyed create compiles its launch first (`create_session_request`, `sessions.rs:1909-1913`) and applies current
workspace trust and the YOLO check before the supervisor sees the key. The agent relay resolves templates again on every
attempt and refuses a retry that no longer resolves (`crates/farhelm-helm/src/agent_requests.rs:2066-2230`).
`CONTRACT/agent-cli-launch.md` R-9XRNS allows both: the match holds 'for as long as the request still names something
the helm can resolve', and 'the agent YOLO rule still checks what the retry resolves to now and can refuse it'. R-WS66A
in the same file is plainer still: other keyed creates are 'judged afresh', and a retry whose templates changed into a
launch the YOLO rule refuses 'is refused even where a replay would have been harmless'. R-WAKXR refuses a retry that no
longer resolves, and R-ND66R keeps reconcile-first for managed checkouts only. By R-STXSN the product part governs and
the conflict is to be surfaced. (2) Replace. The rule continues: 'A replacement's identity additionally names the
session it replaces'. The doc of `fresh_create_request_identity` (`sessions.rs:1389-1392`) says the same: 'Replacement
wraps this encoding with its source id so the same key cannot accidentally reconcile another replacement operation.'
That function has two callers in the helm, the size bound at `sessions.rs:1371` and the user create at
`sessions.rs:1907`; neither is Replace and nothing wraps the result with a source id. Replace refuses to start in a new
managed checkout (R-P845M) and sends its create without a checkout or its identity, also when the source sits in one. So
one key reused for Replace of two different sources with equal launch fields has no source binding on the helm side;
only a reply naming the source itself is vetoed. The test R-58387 cites for this,
`a_create_reply_that_replays_the_source_id_is_refused_before_any_delete` (`sessions_tests.rs:5485`), checks that veto
only. No shipped sender reaches (2): the GUI sends no key (R-2DHS2, R-B403W), so only a hand-written API client could;
the consequence, traced through the supervisor, is that the second Replace gets the first one's replacement and deletes
its own source without a new session.

Verify by reading the two rules side by side and by searching for callers of `fresh_create_request_identity`.

Fix: scope R-58387's title, summary and body to managed-checkout creates, pointing to R-9XRNS and R-WS66A for other
keyed creates, and either delete the replacement-identity sentence and the stale comment or implement the binding.

Confidence: confirmed by reading the rules and code.
