# An accepted Grok gap is missing from the rules that list Restart's accepted gaps

Reviewed commit: 3c543c9d8cf879efc7266a0c6cee6e260714ee6d

## TLDR

No new problem in the app. If you start a new conversation in Grok and Grok exits before telling Farhelm about it,
Restart can bring back the earlier conversation. One rule accepts that. The rules that list every accepted case leave it
out, so by them it is still a bug, and someone could report it or try to fix it again.

## Details

Bucket: `other`. The behavior is already accepted; only the lists are incomplete.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Contract reading only;
not reproduced.

Coverage check when recorded: not covered.

- `plans/queue/rules-sessions-and-launching.md` (PR 5) adds another Grok gap, R-AZTQ6, to the same lists, and
  `plans/queue/agents-start-behind-wrappers.md` (PR 1) adds R-6HGQG. Neither adds R-YA6QK. An edit here has to keep both
  additions.
- `plans/queue/restart-finds-the-conversation.md` only honors R-YA6QK.
- No TODO.md or BUGS.md entry covers it.

Location: `CONTRACT/sessions-restart.md:17` and `:160` (R-75ND8), `:171` (R-3XDE5)

R-YA6QK (`CONTRACT/harness-grok.md:220`): "If Grok exits or crashes before the replacement `SessionStart` callback
arrives, the previous UUID can remain Farhelm's last known selection. This accepted delivery race does not weaken
validation of callbacks that do arrive."

R-75ND8's summary and detail name the accepted gaps by ID: R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW, R-T7RS3 and R-Q6EV7's
older launches. R-3XDE5 calls a Restart that silently loses the conversation "a bug, not a fallback, apart from the
accepted cases" and names the same ones. R-YA6QK is in neither.

R-Q6EV7 (`:76`) has a similar list, for conversations Farhelm never learns of, and also lacks R-YA6QK.

Fix: add R-YA6QK to the lists in R-75ND8 and R-3XDE5, and to R-Q6EV7's if the maintainer agrees that it belongs there.
R-YA6QK gives no reason for the acceptance, so ask for one rather than supply it. No code change.

Confidence: confirmed that the lists lack it. That Restart then resumes the earlier conversation follows from R-YA6QK's
text; the code was not traced.

Possible cover: R-YA6QK accepts the behavior itself, not the gap in the lists.
