# Approval cards call the user's own computer "this machine" where the rest of the app says "Local (this machine)"

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

When an agent on the user's own computer asks for approval, the card says that the request comes from "this machine".
New, the session details and the host's own tooltip call that computer "Local (this machine)". The user has to work out
that both are the same host while deciding whether to allow something.

## Details

Bucket: `other`. The name is understandable and no request is shown for the wrong host.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `local-host-named-two-ways.md` (`fix code`) is the same fault in Restart with, the waiting line, Rename, the
  unavailable session's card and the quick switcher. It lists approval cards as not checked.
- Its plan, `launcher-environments-explain`, names approval cards under "Not built" in PR 9.
- The queued plan `approval-cards-tell-everything` doesn't change how hosts are named.
- `trash-names-local-host-differently.md`, recorded together with this one, covers the Trash dialog.
- No accepted gap, TODO.md entry or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/approvals/model.rs:180` (`Card::of`) and
`crates/gui/farhelm-gui/src/approvals/region.rs:549` (`waiting_header`)

The helm names an unaliased local host "this machine" (`crates/farhelm-helm/src/aggregate.rs`, `host_display_name`) and
sends that name with the request. `identity::named` (`hosts/identity.rs`) turns it into "Local (this machine)", but
nothing under `approvals/` calls it. The raw name is drawn in:

- the From line (`Requester::of`) and the header of a waiting request;
- the answers "Always allow from …" and "Always allow on … only" (`model.rs:1352`), and the second one's help;
- the rows for the target: "new session on host", "session's host", "copied session's host" and "host" (`model.rs:513`,
  `:726`, `:834`, `:998`).

The host edit card also has fixed words of the app's own: its destination row says "this machine" for the local host
(`model.rs:730`). `approvals/model_tests.rs:1482` and `:2156` pin that. It is a different thing from the name, and may
be fine as it is.

What the rules say: R-FAE6X has a card name the requesting session and its host. R-TNNA4 gives the local display name as
"Local (this machine)" unless aliased, but in a rule about the host rail. R-Y12FT says that other surfaces, dialogs
among them, keep the display name. That these reach approval cards is my reading.

Verify: a card for a request from the local host without an alias; its From line and its "Always allow from" button
should say "Local (this machine)".

Fix: pass the names through `identity::named`. For the requesting host this is direct: the request carries `host_id`, so
the registry can say whether it is local. The hosts inside the requested action and a named session come only as text,
without an ID (`crates/farhelm-proto/src/approvals.rs`). Comparing the text alone isn't safe, because a remote host can
be called "this machine" once the local one has an alias. Either the helm says which one is local, or those rows compare
with the name the registry gives the local host; names are unique (R-SD8RV). Agents keep seeing the helm's name.

Confidence: confirmed from source; not executed.

Possible cover: none found.

## Follow-up

Use actual host identity on every card surface. Carry identity where only text is available. A remote host called “this
machine” must keep that name even if the local host has an alias. Leave the agent-facing list and instructions separate.
