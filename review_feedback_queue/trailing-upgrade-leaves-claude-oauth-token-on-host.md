# An upgrade can leave the Claude subscription token on a host that Farhelm says it cleared

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The release that removed subscription logins promises that a host's next connection clears the Claude Code OAuth token
Farhelm had delivered there (R-VRQS8, and the Tensorlake docs and changelog say so). Two routes leave the token in
place. If the last subscription delivery reached the host but Farhelm never recorded it (a lost reply, a timeout or
cancellation after the remote write, a helm stop in between), the upgrade's migration does not mark that host for
rewriting, so the token stays in Farhelm's launch credentials file for good and every new Claude launch uses it, with no
warning. If an older Farhelm wrote the token into `~/.claude/settings.json` and the cleanup of that file keeps failing
(malformed or unreadable file), the token stays there; the host does show a cleanup-pending warning, but no rule accepts
the leftover.

## Details

Bucket: `highest`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### Schema 107 clears the Claude OAuth token only on hosts whose delivery record already holds a Subscription stamp.

Reviewer record `c14/f1` (finding); location: crates/farhelm-helm/src/store.rs:466.

Reviewed commit: df29491ef39263ceb53d2db1188623c050aec4de

Reviewer's TLDR: Upgrading is supposed to take the Claude Code subscription login that Farhelm put on a host out of
Farhelm's launch credentials file the next time the host connects (R-VRQS8; the Tensorlake sandboxes docs caution and
the changelog fragment say so). Sometimes the last subscription delivery reached the host but Farhelm never recorded the
success: the reply was lost, the delivery hit its SSH timeout or was cancelled after the remote write, or the helm
stopped in between. If such a host was in None mode before the user chose the subscription, and its Codex choice has not
changed, the upgrade leaves the token in that file for good. Every new Claude Code launch on the host keeps using the
OAuth token, and no warning appears, even though Farhelm now says it never leaves such credentials delivered (R-RCF9H).

REMOVE_SUBSCRIPTION_LOGINS (crates/farhelm-helm/src/store.rs:466-470) nulls `$.claude_environment` only WHERE
`json_type(..., '$.claude_environment.Subscription') IS NOT NULL`. apply_agent_environment installs the file first and
only then writes the stamp (crates/farhelm-helm/src/provisioning/credential_delivery.rs:1068-1084), so a remote install
that succeeded without a recorded stamp leaves the previous stamp in place while the host file already holds
CLAUDE_CODE_OAUTH_TOKEN. Routes to that state: a lost SSH reply; the push's shared deadline (timeout_at in push_one,
credential_delivery.rs:710) or lease cancellation (R-B4ZQZ) dropping the future after the remote write; a helm stop
between install_bytes and write_record. Before this commit, the next connection retried, because the recipe still
selected Subscription and the stamp differed. After the upgrade the recipe's Claude is None, resolve_endpoint(None)
yields EndpointStamp::Cleared (credential_delivery.rs:1254-1258), and the file is rewritten only when
`record.claude_environment != claude_stamp || record.codex_environment != codex_stamp` (credential_delivery.rs:1033).
With a previous Cleared stamp and an unchanged Codex stamp, nothing is written, and the supervisor injects the token at
every Claude spawn (crates/farhelm-supervisor/src/service/core/host_launch.rs:466). The underlying unknown-success gap
is older than this commit: switching an agent back to a previously stamped selection after an unrecorded delivery
likewise leaves stale values, which also breaks R-D20J7 for None. This commit adds that the upgrade performs that switch
for every Subscription recipe at once while promising removal of an OAuth credential. The new test
schema_107_upgrade_clears_subscription_delivery_on_next_connect plants a record that already holds the Subscription
stamp, so it cannot catch this. To verify, read the migration's WHERE clauses against the install-then-stamp order and
the equality skip. Fix: in the migration, null `$.claude_environment` for every host whose recipe selected
`claude_login_credential` (evaluate before step 2 strips the field), or for every delivery record with a non-null
claude_environment, which costs one idempotent rewrite per host on first connect. Optionally address the general gap by
clearing the stamp to unknown before the install.

Reviewer's suggested bucket: highest or other, unsure; recorded as highest per the unattended rule to take the higher
bucket. For highest: Farhelm tells the user that a vendor OAuth credential has been removed from the host and keeps
injecting it into launches, so a user relying on that statement is misled about where a credential lives, and the
behavior is exactly what R-RCF9H forbids. For other: nothing new is exposed (the token stays on the user's own host,
where Farhelm already put it), and the route needs a narrow window followed by an upgrade before any successful
reconnect.

Confidence: likely. Every code step is established from source; the unobserved premise is that a Subscription delivery's
remote install succeeded while its stamp write did not (lost reply, timeout or cancellation after the remote write, helm
stop).

proposed_drop: none

possible_cover: none known. For context, not cover: R-9VSKP (crates/farhelm-helm/src/credentials/CONTRACT.md) accepts an
unstamped Claude settings write for the legacy settings cleanup only, not for the launch credentials file.

### Legacy Claude settings.json OAuth key survives the upgrade when the one-time cleanup fails

Reviewer record `c14/c2` (candidate, set aside by its reviewer); location:
crates/farhelm-helm/src/provisioning/credential_delivery.rs:1092.

Considered: a host whose legacy `claude` stamp was Subscription (an older Farhelm wrote CLAUDE_CODE_OAUTH_TOKEN into
~/.claude/settings.json) becomes `Absent`, so the next connection runs clear_claude; if that merge fails (malformed
settings file, home not readable) the token stays in settings.json, contrary to the unqualified 'drop on next connect'
wording. Set aside: the failure path is the existing R-5QXB1 behavior (CONTRACT/environments-credentials... credentials
module CONTRACT R-5QXB1: 'A failed legacy cleanup keeps its stamp for retry and withholds that agent's entry; the other
agent and GitHub still proceed, and the warning names the agent'), the host shows an amber 'cleanup pending' warning
naming Claude, and the cleanup retries at every connection; the stamp transformation itself is correct (any non-Cleared
Claude stamp authorizes cleanup, same as before this commit, credential_delivery.rs:1107-1110). Also, a record whose
launch stamp is Subscription necessarily had its legacy stamp Cleared first (retire_legacy_settings runs before the
launch stamp is published), so the agent-credentials file path is not affected by this failure. Not highest.

### Commissioner lead: R-AHMF8 may undercut R-VRQS8's reason for keeping a delivered Codex auth.json

Raised by the independent drop check while it agreed that R-VRQS8 accepts keeping a Codex `auth.json` a host already
received (c14/c1, not queued). R-AHMF8 (CONTRACT/sessions-restart.md:107-109) lifts its limit on configuration edits
"where Farhelm owns the agent's setup, such as a host it bootstraps". R-VRQS8's stated reason for keeping the file
(CONTRACT/environments-credentials.md:310-311: "removing it is not among the configuration edits R-AHMF8 allows") may
therefore not hold for Tensorlake hosts Farhelm provisions. Nobody verified this beyond reading the two rules; the
reviewer of that scope had finished. Confidence: unverified; it is a question for the maintainer, not an established
defect.

### Triage notes

Bucket `highest`, uncertain. The c14 reviewer first suggested other and then recorded highest under the unattended rule:
for highest, Farhelm states a vendor OAuth credential was removed and keeps injecting it, which R-RCF9H forbids; for
other, nothing new is exposed (the token stays on the user's own host) and the first route needs a narrow window before
the upgrade. The second route (c14/c2) was set aside by its reviewer as specified by R-5QXB1; the independent drop check
disagreed (R-5QXB1 describes the retry path but never accepts the leftover, and R-VRQS8 promises clearing without
qualification), so it is recorded here. Moving it down would take a maintainer judgment that terms-of-service exposure
alone is not a security consequence.

Related, not covering: after the reviewed tip, ee22bb35fb added two TODO.md "Plan follow-ups" entries from
`remove-oauth-credential-shipping`. "Refine `R-RCF9H` and `R-VRQS8` wording and citations" notes that a failed helm
credential lookup defers removing the old token until the next successful connection, which is a third, temporary route
to the same leftover. "Test schema 107 migration on the combined upgraded Claude-login host record" tests the migration
this item's first route goes through, but for a host whose delivery was recorded, so it would not catch this one.
