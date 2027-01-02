+++
kind = "spanning"
scope = "Full session IDs (host-entry UUID plus supervisor ID) on every route and reply; bare-ID limits; nothing a host reports can choose or reuse another entry's prefix; references in waiting cards survive re-adds"
+++

# Session identity

This part is the promise that a session reference names exactly one session on exactly one host entry. It spans the
helm's routes and replies, the agent CLI, approval cards and the GUI's confirmations: any of them can break it. How
agents discover and target sessions in general is in the agent CLI parts.

## Summary

**The full session ID**

- R-VQKYV: Session references given to clients and agents are full IDs: the host entry's UUID in canonical 36-character
  lowercase form, a colon, then the supervisor's opaque session ID.
- R-MBYYR: Create, clone, replace and spawn print full IDs, and list, detail and mutation replies use them for the
  session and its checkout's origin session.
- R-K8HYX: Agent discovery uses the host entry's UUID as its host ID; its JSON envelope is schema version 8 with a full
  `caller.session_id`.
- R-BTSG5: In discovery listings, the own-session `*` marker compares entry and session together; the own-host marker
  compares the entry.
- R-4A9TZ: Acting host selectors still use display names, not entry UUIDs.
- R-CDXWB: The per-session credential and the helm-to-supervisor protocol stay bare; older supervisors need no update
  for full IDs.

**Bare IDs**

- R-RZCKS: Every session route requires the full ID (terminal attachment, files, tunnels and viewer metadata included);
  a bare ID is refused.
- R-JTDPH: Agents must use full targets, except their own exact bare `$FARHELM_SESSION_ID` on their requesting entry;
  every other bare target is refused.
- R-XY671: Agent session IDs remembered from before entry-bound identity (bare IDs) are refused, except the exact
  own-bare case, with `farhelm agent sessions` as the remedy; the identity migration keeps existing sessions running and
  older supervisors stay compatible through their normal update path (accepted gaps in detail).
- R-DSG87: Full-ID self-Delete, self-Replace and self-Prompt are refused by comparing both entry and session, like their
  bare self spellings.
- R-2ZTGW: The helm accepts bare session IDs of at most 40 UTF-8 bytes; a full ID is at most 77 bytes.
- R-H2AN6: Empty, control-containing and dot-segment bare IDs are refused, also for checkout-origin IDs and for cached
  rows before display.

**Isolation between host entries**

- R-CD77R: A session reference binds the host entry's UUID and the session ID; nothing a host reports can choose or
  reuse another entry's prefix, and a reference never reaches another entry.
- R-DHK74: The helm always prefixes a reported session ID with the reporting entry's UUID, so a host cannot claim
  another entry's prefix.
- R-15NM7: The helm resolves a reference's host entry first and checks session membership only on that entry,
  identity-less entries included.
- R-B37QE: Two host entries reporting the same bare session ID are two distinct sessions, each in listings and counts
  with its own viewer state and approval authority.
- R-YKTKW: Create, clone, replace and interrupted-create replies can name only a session on the entry that made them,
  even if cache publication fails or the connection ends.

**References that wait**

- R-6P0SX: Waiting cards' session targets and the GUI's questions about a session's agent (Stop, Delete, Restart and
  Replace, including their variants) keep the full reference they showed. Actions about an agent also keep the agent
  they described (Stop card exception in R-5PPQY).
- R-KNJ10: Removing and re-adding a host creates a new entry UUID, so old confirmations cannot reach it; retargeting or
  adopting keeps the UUID.

## Rules

### R-VQKYV: The full ID format

The entry UUID is the one the helm assigned to the host entry. The separator is at that fixed position; the suffix may
itself contain colons.

enforced_by: test:crates/farhelm-proto/src/session_ref.rs::a_reference_round_trips_its_exact_entry_and_opaque_suffix,
test:crates/farhelm-proto/src/session_ref.rs::malformed_and_noncanonical_prefixes_are_refused

### R-MBYYR: Full IDs in output and replies

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::mutation_replies_qualify_all_session_reference_fields,
test:crates/farhelm-helm/src/sessions_tests.rs::session_views_qualify_prefix_looking_suffixes_and_related_references

### R-K8HYX: Discovery's identity fields

enforced_by: test:crates/farhelm/tests/agent_cli.rs::sessions_json_has_the_exact_entry_bound_discovery_envelope,
test:crates/farhelm/tests/agent_cli.rs::hosts_json_has_the_exact_discovery_envelope

### R-BTSG5: Discovery's own-row markers

enforced_by: test:crates/farhelm/tests/agent_cli.rs::sessions_table_keeps_full_selectors_and_the_callers_marker

### R-4A9TZ: Host selectors are display names

Host selectors are R-93YW1's display names; agent create and clone name their host this way (R-7K4D5).

enforced_by: review

### R-CDXWB: What stays bare

The credential and the helm-to-supervisor protocol carry supervisor session IDs without the entry prefix, so supervisors
from older releases keep working without an update for this.

enforced_by: review

### R-RZCKS: Every route takes the full ID

A bare ID, such as one from an out-of-date client, is refused.

enforced_by: test:crates/farhelm-helm/src/uploads.rs::bare_upload_target_is_refused_before_supervisor_dispatch,
test:crates/farhelm-helm/src/downloads.rs::bare_file_targets_are_refused_before_supervisor_dispatch, review

### R-JTDPH: Agents use full targets

Exact equality with the agent's authenticated own bare `$FARHELM_SESSION_ID` is accepted on its requesting entry, and
that equality wins even when the bare string resembles a full ID. Every other bare target is refused with a pointer to
`farhelm agent sessions`.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::target_references_bind_the_entry_and_own_bare_equality_wins_first

### R-XY671: Bare IDs from before entry-bound identity

Beyond R-JTDPH: agent IDs remembered from before the entry-bound identity update are bare session IDs, and they are
refused like any other bare target, except the agent's own bare ID on its requesting entry. Existing sessions keep
running through the identity migration, and supervisors from older releases remain compatible through their normal
update path.

Accepted gap: an approval card waiting during the update may get no answer.

Accepted: the entry-bound identity migration is one-way. Pins, seen state, notification marks and the shared last
selection survive only where the migration can attribute their old bare ID to one cached entry; unattributable state
starts fresh.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::target_references_bind_the_entry_and_own_bare_equality_wins_first,
review

### R-DSG87: Self targets in full spelling

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::full_self_targets_cannot_enter_delete_or_prompt_request_fences

### R-2ZTGW: Length limits

The 40-byte bare limit allows the supervisor's 36-byte UUID and a small margin. Supervisors mint ordinary UUIDs; longer
values can only come from a foreign or hand-edited database.

enforced_by: test:crates/farhelm-proto/src/session_ref.rs::the_small_bare_and_full_limits_are_inclusive

### R-H2AN6: Malformed bare IDs

enforced_by: test:crates/farhelm-proto/src/session_ref.rs::empty_control_and_dot_suffixes_are_refused,
test:crates/farhelm-helm/src/store.rs::cache_admission_and_reads_require_representable_session_references

### R-CD77R: A reference is bound to its entry

The format is R-VQKYV's; the entry UUID is the one the helm assigned.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::identityless_create_cannot_select_another_entry_with_its_reply_id,
test:crates/farhelm-helm/src/sessions_tests.rs::a_create_with_another_entries_suffix_returns_its_own_prefix

### R-DHK74: The helm adds the prefix

Reporting a full-looking suffix does not let a host choose another entry's prefix.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_create_with_another_entries_suffix_returns_its_own_prefix

### R-15NM7: Entry first, then membership

An identity-less entry's live membership is likewise checked only on that entry.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::identityless_create_cannot_select_another_entry_with_its_reply_id,
review

### R-B37QE: Same bare ID on two entries

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::same_suffix_cached_entries_have_distinct_ids_and_one_current_row, review

### R-YKTKW: Create replies stay on their entry

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::removed_entry_mutation_replies_keep_the_claims_prefix_without_metadata,
review

### R-6P0SX: Waiting references keep what they showed

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::session_references_stay_raw_copyable_identities,
review

### R-KNJ10: Re-adding a host makes a new entry

An old confirmation cannot reach the new entry even if it reports the same bare session ID. Retargeting or adopting
behind the same entry keeps its UUID and the existing same-entry rules.

enforced_by: test:crates/farhelm-helm/src/store.rs::host_entry_uuids_follow_the_entry_lifetime
