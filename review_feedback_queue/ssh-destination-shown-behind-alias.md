# A host's real SSH destination shows on the unavailable card and in replies to agents despite its alias

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You give an SSH host an alias that is meant to replace its address everywhere except host details. When the host runs
another Farhelm version or cannot be reached, the card over its session can still show the real address, or that of the
machine a container runs on. The refusal an agent gets when it acts on such a session can contain it too.

## Details

Bucket: `other`. The user's own address appears against the alias rule. It also reaches agents that act on the host's
sessions; no rule was found that treats the destination as secret from agents, and calling it one would move this to
highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-3/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-9AFPY and R-H3RQE let SSH's own error text appear in the app, but neither mentions
aliases or this card. No rule accepts it.

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:240`.

Version mismatch: skew_remediation (crates/farhelm-helm/src/manager.rs:7891) writes 'update the farhelm binary on
\<destination>' or '\<destination> runs a newer farhelm than this helm' from row.destination and never looks at
row.alias. phase::remedy returns that sentence verbatim (crates/gui/farhelm-gui/src/hosts/identity/phase.rs:700-702),
and notice() makes it the card's main explanation. So every aliased SSH host in a version mismatch shows its raw
destination on the session's card, in words Farhelm wrote itself; no SSH output is involved. Fix for this route: use the
row's display name.

Dial errors: for Unreachable and Connecting, notice() prints HostState.last_error unchanged through phase::evidence
(hosts/identity/phase.rs:473-518). The helm composes that text in ssh_failure_detail
(crates/farhelm-helm/src/manager.rs, after remote_supervisor_remedy): for a container on an SSH place it writes 'SSH
could not connect or log in to container host \<destination>', 'container execution through container host
\<destination> failed', or crates/farhelm-helm/src/transport.rs:671 ssh_session_limit_detail(\<destination>);
append_process_detail then adds SSH's stderr lines, which for an ordinary connect failure normally name the host.
failure() escapes and bounds the text but removes no destination. R-SD8RV (CONTRACT/hosts-connection.md): an alias
'replaces its destination everywhere except host details'. The same function already avoids this for SignInNeeded, with
a comment citing R-SD8RV (crates/gui/farhelm-gui/src/session_pane/unavailable.rs, the evidence closure), and
crates/farhelm-helm/src/diagnostic.rs into_sign_in_view removes the invocation for the same reason.

Verify by source: follow NestedSsh.destination from transport.rs ProcessRoute::for_route into last_error and the card.

Fix: carry a card-safe text beside last_error, as sign_in does, naming the place by its display name.

Refusals: refusal_text (crates/farhelm-helm/src/sessions.rs:893) copies last_error (Connecting, Unreachable) and the
version remedy into the Conflict refusal that route_session (:826) and host_client (:1588) return.
crates/farhelm-helm/src/agent_requests.rs calls both (for example :2286, :3088, :3279), and outcome_of (:1026) sends the
text to the agent as format!("{error:#}"), unfiltered. So an agent that acts on a session of an aliased host in a
version mismatch is told the destination, although agent replies otherwise name an aliased host only by its alias (tests
at agent_requests.rs:10182 and :10248). Fixing skew_remediation in the helm covers the card and this route; the
dial-error text needs the same treatment as above. SSH text printed after a sign-in question was checked only in part: a
question that ends the attempt gives SignInNeeded, whose refusal is a fixed phrase, so no R-9AFPY breach is claimed. How
the app draws the refusal was not traced.

Confidence: confirmed from source, not observed running. Every process-backed dial failure goes through attempt_failure
(crates/farhelm-helm/src/manager.rs:5873, :6371, :6552) or timeout_detail (:4582) into Unreachable.last_error. The helm
test nested_container_channel_refusal_names_the_place_host pins the raw destination in the text.
crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs uses a hostname-bearing SSH error as its fixture and has no
aliased case. Precedent that error text is covered by the rule: hosts.rs,
a_failed_replacement_names_an_ssh_host_by_the_alias_it_was_just_given. The part Farhelm writes itself (the container
host's destination) is the firm violation; for SSH's own stderr, whether the rule applies is the maintainer's call.
Other surfaces that print last_error were not checked.

Possible cover: R-9AFPY lets SSH's error text appear in the local GUI, but its subject is echoed sign-in answers, not
aliases; R-H3RQE puts full command errors in Hosts. Neither mentions this card. into_sign_in_view's comment 'Keep SSH's
own words' may accept the stderr part, not the destination Farhelm writes itself.
