+++
kind = "area"
scope = "Opening URLs from remote sessions: agent open-url and BROWSER forwarding, public vs local-network link permissions, Mac loopback tunnels with consent, helm-only relay"
+++

# Opening links and localhost tunnels

How a link from a session reaches the user's browser: `farhelm agent open-url` and the BROWSER forwarding that feeds it,
the two link permissions and the link card, and the Mac app's localhost tunnels that carry a remote session's loopback
service to the Mac. The approval card's shared behavior is in the agent-cli-approvals part; clicking links in the
terminal is in the terminal-links part.

## Summary

**Agents opening links**

- R-VNDSJ: `farhelm agent open-url` accepts only an absolute HTTP or HTTPS URL with a host, at most 4096 bytes.
- R-5Q2Z8: open-url refuses raw whitespace and control characters before parsing, as terminal links do; the card shows
  the full original URL as data.
- R-WD0ER: open-url exits zero once the desktop's native opener accepts the request; denial, dismissal, refusal, timeout
  or an opener failure exit nonzero with a short message.
- R-S89FH: On remote hosts only, Farhelm supplies a BROWSER that forwards to open-url, to agents at their next launch
  and to new terminal tabs at once; existing agents and tabs keep their environments.
- R-PN7QM: That BROWSER is a conditional convenience, not guaranteed: any BROWSER the inherited environment or shell
  startup supplies wins, even an empty one.
- R-EEXD3: The helm's own machine and checkout preparation get no BROWSER from Farhelm.
- R-BYMTZ: BROWSER is omitted, with a diagnostic, when the session's `farhelm` path has whitespace, colon, percent,
  quotes, backslash or glob characters.
- R-B3YMF: Callers that run BROWSER in the background (Rust's webbrowser crate, Codex's browser login) see success
  before the user answers and miss a refusal (known gap).

**Link permissions and the link card**

- R-V3N05: Only an admitted HTTP(S) URL may reach the user's browser, and only after an Allow or Open click or under the
  requesting host's matching link permission; neither permission authorizes anything else.
- R-X8BGV: "Open links without asking" covers public addresses; "Open local-network links without asking" covers local
  ones (list in detail).
- R-QMB3S: Links are classified by the parsed host without resolving DNS, so a public-looking name may still reach a
  private address (known gap).
- R-FHWR1: A local-network link always asks unless its own permission is on, whatever the public permission; its card
  explains that.
- R-70868: With "Open local-network links without asking" on, a remote host can make the user's browser load addresses
  on the user's machine or network without a click (accepted).
- R-SFYZQ: Always allow on a link card grants only that link's category, and only while the host keeps the installation
  identity that asked.
- R-HEH9R: Without the matching permission, Allow and Always allow open the link after the card's ordinary pause. On
  Linux, when a remote session requests a loopback URL, the card instead names the remote host and port, explains that
  opening directly reaches this computer and offers only Open and Deny. Open waits for the same pause and grants no
  continuing permission. This Linux exception applies only to R-RN9SB addresses with a nonzero effective port.
- R-CQK03: With the matching permission on, the link opens at once without a card.
- R-3WMPV: Dismiss on a link card refuses the request.
- R-6D18Q: Link approval cards and tunneled loopback clicks never open a link from the window; the embedded helm opens
  it through the desktop's native opener (plain clicks open directly from the app in transcripts, and in terminals when
  the terminal link-handling choice lets Farhelm open them, R-VSRPH; subject to R-47Y29 for Mac loopback links).

**Tunnels: the offer and consent**

- R-EAST9: In the Mac app, a tunnelable loopback link in a remote session's directly integrated agent transcript, or in
  a terminal when Farhelm handles terminal link clicks (R-VSRPH), offers Cmd-click to tunnel and open it; the hover
  names host and port, says a plain click opens on the Mac, and keeps any mismatch warning (non-tunnelable loopback
  links: R-47Y29).
- R-47Y29: In the Mac app, for every actionable link whose parsed host is loopback (R-RN9SB) in a terminal or directly
  integrated agent's transcript, clicks and Cmd-clicks cannot open the link and must explain why until Farhelm knows
  whether the session runs on this Mac, even when an early click on a qualifying transcript label also reveals its
  address (R-Z6HX9). In a remote session either click also needs the remote-host hover presented fully visible and
  uncovered on screen at mouse down and unchanged at release, and Cmd-click on a loopback link that cannot be tunneled
  is refused with an explanation rather than opening on this Mac. A transcript label menu can supply the same full,
  uncovered disclosure itself. Opening still requires known locality and unchanged disclosure. A separate press needs it
  at press through activation, and ordered Enter can act once on first presentation (R-G9FHQ). A menu opened before
  locality is known stays copy-only. Off a Mac, a remote session's loopback link opens on the user's own computer
  without a warning (accepted gap, detail).
- R-RN9SB: The tunnel offer covers `localhost` and its subdomains, `127.0.0.0/8`, `::1`, `0.0.0.0` and `::`, not LAN
  addresses or other single-label names; sessions on the local host get no offer.
- R-34JY5: In the Mac app, a link card for a remote session's loopback URL offers Tunnel and open first, naming host and
  port, beside the raw-link answer.
- R-Q7TQ3: Tunnel and open uses the Cmd-click's consent and tunnel lifetime, opens only the tunnel URL, and grants no
  host-wide link or command permission.
- R-MDZQ8: A tunnel answer on a card that does not offer it, or without recorded consent, is refused and leaves the
  request pending.
- R-QPRBB: Link permissions that open without a card open the raw URL; they never create tunnels.
- R-NM54E: Before tunnels are enabled, a prominent warning explains that a tunneled page is served from the Mac's
  `127.0.0.1` (shared cookies, no private-network checks).
- R-Z0J91: The first tunnel needs the warning accepted; consent is a shared helm preference, off until accepted, and
  turning it off in Settings closes existing tunnels.
- R-6D9A7: Only the Mac app's Terminal settings section has tunnel consent; desktop apps that open no tunnels leave it
  out.
- R-4BWD2: A tunnel's listener has no authentication and accepts connections from any program on the Mac; the user
  accepts this with the warning (accepted).

**Tunnels: how they carry traffic**

- R-QHW81: A tunnel listens on the Mac's `127.0.0.1` at a port the operating system picks, never the remote port number.
- R-CBPTF: The opened URL uses `127.0.0.1` and the tunnel's actual local port, keeping the rest of the URL.
- R-RNSFG: Tunnel bytes travel as raw TCP over the helm-to-supervisor connection to the supervisor's loopback, with no
  HTTP rewriting (address order in detail).
- R-0FQEB: A tunnel is not an arbitrary dialer: only the helm may open a relay, and the supervisor independently
  confines its destination to loopback.
- R-C5RDQ: A tunnel lives only in helm memory until the session is deleted, its host's complete session list no longer
  holds it, its host is removed or uninstalled, Farhelm quits or the user closes it; agent stop and restart keep it, and
  reopening the same session and target reuses it.
- R-PSNSB: A host disconnect fails new tunnel connections until the host returns; an existing TCP stream is never
  replayed.

**The tunnel pill**

- R-AJBAY: A distinct pill beside the terminal tabs shows local port → host port for one listener or a count for
  several; both ports stay visible and a long host name ellipsizes.
- R-SGXW9: The pill's list offers a close per listener and Close all, which tries each listener shown, in order, and
  keeps failures with their reasons; it works while the host is disconnected.
- R-14Z7Z: Tunnel read, close, and desktop-initiated open failures show in a dismissible notice below the top row, even
  with no pill; refreshing the list does not dismiss an open or close failure (approval-card post-approval failures go
  to the requesting `open-url` caller, R-WD0ER).
- R-Z7T07: Escape closes the tunnel list and returns focus as R-DK175 says (the pill if it held focus); Tab moves
  through its controls, and leaving the list closes it without reclaiming focus.

**Login callbacks**

- R-P137J: A login redirect to localhost on the remote host is not forwarded automatically: opening a link does not
  itself connect it to the user's browser, and the tunnel feature does not forward login callbacks automatically
  (accepted).

## Rules

### R-VNDSJ: What open-url accepts

The command is `farhelm agent open-url -- <url>`.

enforced_by: test:crates/farhelm-helm/src/browser.rs::browser_url_rule_preserves_the_terminal_link_boundary,
test:crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb_bounds_a_link

### R-5Q2Z8: Raw characters are refused before parsing

The full original URL is shown as labelled data on the approval card.

enforced_by: test:crates/farhelm-helm/src/browser.rs::browser_url_rule_preserves_the_terminal_link_boundary,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_link_card_names_the_site_it_opens

### R-WD0ER: open-url's exit status

The command waits, and exits zero after the desktop's native browser opener accepts the request, not after the
destination loads.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::browser_link_cli_waits_without_fencing_and_reports_each_answer,
test:crates/farhelm-helm/src/approvals.rs::browser_native_failure_is_reported_and_invalid_urls_never_reach_the_opener

### R-S89FH: BROWSER forwarding on remote hosts

The value is `BROWSER=<absolute-session-farhelm> agent open-url -- %s`.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::browser_forwarding_is_remote_only_and_preserves_tab_environment,
test:crates/farhelm-helm/src/manager.rs::browser_forwarding_is_explicitly_disabled_on_local_connections

### R-PN7QM: BROWSER is a convenience, not guaranteed

It is not part of the guaranteed injected environment (R-XX7N9).

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::browser_forwarding_preserves_agent_environment_and_excludes_preparation

### R-EEXD3: Where Farhelm supplies no BROWSER

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::browser_forwarding_preserves_agent_environment_and_excludes_preparation,
test:crates/farhelm-helm/src/manager.rs::browser_forwarding_is_explicitly_disabled_on_local_connections

### R-BYMTZ: Paths BROWSER cannot carry

Why: common BROWSER readers cannot agree on a quoting convention.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::browser_forwarding_uses_a_literal_absolute_executable_or_omits_it

### R-B3YMF: Callers that do not wait

Callers that wait for the BROWSER command, such as Python's webbrowser (its command-template controller) and xdg-open,
see its exit result. Rust's webbrowser crate runs non-text browsers in the background and reports success before the
user answers; Codex's browser-login path uses that crate and cannot report a later refusal.

enforced_by: review

### R-V3N05: Opening a link is a bounded effect

Opening a link is a bounded effect across the host boundary. Neither link permission authorizes other commands, file
access or clipboard reads.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::browser_native_opening_uses_only_the_matching_host_permission,
test:crates/farhelm-helm/src/store.rs::browser_permissions_are_independent_and_default_off

### R-X8BGV: The two link permissions

**Open links without asking** covers public addresses. **Open local-network links without asking** covers literal
loopback, private and link-local IPv4 and IPv6, IPv4 0/8, CGNAT and the multicast and reserved high ranges, unspecified
and multicast IPv6, mapped local IPv4, IPv6 that embeds a local IPv4 address (IPv4-compatible, the NAT64 well-known
prefix and 6to4), the local-use NAT64 prefix and site-local IPv6, single-label names, and `localhost`, `.localhost`,
`.local`, `.internal`, `.lan`, `.home` and `.home.arpa` names (including a trailing dot).

enforced_by: test:crates/farhelm-helm/src/browser.rs::browser_local_network_links_never_use_the_public_grant

### R-QMB3S: No DNS resolution

Known gap: a public-looking name may still resolve to a private address on the user's network.

enforced_by: review

### R-FHWR1: Local-network links ask on their own terms

enforced_by: test:crates/farhelm-helm/src/browser.rs::browser_local_network_links_never_use_the_public_grant,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::link_cards_offer_the_answers_their_kind_and_platform_allow

### R-70868: What the local-network permission allows

This is the accepted consequence of turning that permission on, recorded among the maintainer-confirmed decisions on
trust between hosts (R-X8BGV lists what it covers).

enforced_by: review

### R-SFYZQ: Always allow is scoped

The category is public or local-network.

enforced_by:
test:crates/farhelm-helm/src/approvals.rs::browser_always_allow_refuses_a_changed_identity_for_either_category,
test:crates/farhelm-helm/src/approvals.rs::browser_web_cards_keep_category_grants_independent_and_wait_for_a_click

### R-HEH9R: Allow opens after the pause

The pause is the approval cards' (R-6DGH0). For this card, loopback means the addresses in R-RN9SB with a nonzero
effective port. Port zero keeps the ordinary local-network card. For the Mac offer see R-34JY5.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::link_cards_offer_the_answers_their_kind_and_platform_allow,
review

### R-CQK03: A permitted link opens without a card

enforced_by: test:crates/farhelm-helm/src/approvals.rs::browser_native_opening_uses_only_the_matching_host_permission

### R-3WMPV: Dismiss refuses

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::browser_link_cli_waits_without_fencing_and_reports_each_answer

### R-6D18Q: The helm opens links

An approval card's Open or Tunnel answer and a Cmd-click tunnel in a terminal or directly integrated agent's transcript
never open the link from the window: the request goes to the embedded helm, which opens the link (or the rewritten
tunnel URL) through the desktop's native opener. Plain clicks on links open directly from the desktop app through the
native opener without going through the helm: always in a directly integrated agent's transcript (R-Z6HX9, R-99F5K), and
in a terminal when the terminal link-handling choice lets Farhelm open clicks rather than passing them only to the
program (R-VSRPH).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:crates/farhelm-helm/src/tunnels.rs::a_tunnel_click_opens_only_the_rewritten_url_once, review

### R-EAST9: The Cmd-click tunnel offer

A loopback link is tunnelable when its raw URL is one the helm accepts for a tunnel: a strictly written http or https
address of at most 4096 bytes whose port isn't 0. The hover explains that a plain click still opens the link on the Mac,
and preserves any OSC hyperlink mismatch warning. In a terminal, the offer follows the terminal link-handling choice
(R-VSRPH), so passing clicks only to the program disables it; a directly integrated agent's transcript always handles
link clicks directly (R-Z6HX9, R-99F5K).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_loopback_address_in_a_remote_session_offers_a_tunnel_on_a_mac,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_lookalike_loopback_hyperlink_keeps_its_warning_and_adds_the_hint,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::no_tunnel_is_offered_when_the_program_owns_clicks,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_remote_loopback_address_offers_a_tunnel_and_a_plain_click_opens_it_here,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm

### R-47Y29: Loopback clicks require a known destination

A loopback URL (`localhost`, `127.0.0.1`, and the rest of R-RN9SB's set) printed inside a session is local only when the
session itself runs on this Mac, not merely because the URL is a loopback address from a remote host's perspective. The
rule covers every link a click would open whose parsed destination host is in R-RN9SB's set, including one whose raw URL
cannot be tunneled (R-EAST9): over 4096 bytes, on port 0, or a program's hyperlink written in a way a browser accepts
but the tunnel check does not (`http:localhost:5173`, or with a space in front).

An early click on a qualifying transcript label under R-Z6HX9 only reveals its address. Keep the refusal explanation
even then, including while locality is unknown. In the Mac app, until Farhelm knows whether a session runs on this Mac,
both plain clicks and Cmd-clicks on such links in a terminal (when Farhelm handles its link clicks, R-VSRPH) or directly
integrated agent's transcript are refused with an explanation, and an answer that arrives after mouse down cannot
authorize that press. In a remote session, either click also requires the remote-host hover to have been presented on
screen, fully visible and uncovered, at mouse down and to be unchanged at release (module mechanics in R-SZ05K). The
hover names the host and port and says a plain click opens the link on this Mac. It also carries the tunnel offer
(R-EAST9), or, for a link that cannot be tunneled, says that no tunnel can open it and Cmd-click won't. Cmd-click on
such a link is then refused with an explanation: it opens nothing on this Mac and sends the helm nothing.

For a qualifying transcript label, the menu may present the same disclosure without prior hover. Its navigation choices
require locality known when the menu opens. A pointer choice needs a new press on a shown command and unchanged
disclosure through release. An early Enter selects in input order and acts once when the menu first presents the
required information fully visible and uncovered. Never wait for a locality reply to make a choice available. Dismissal,
replacement or invalidation cancels pending activation.

Accepted gap: the Linux desktop app has none of this protection. A click on a loopback link of a remote session opens
that address on the user's own computer, the wrong machine, and nothing says so. It is accepted until tunnels from
remote sessions come to Linux (`TODO.md`, "Linux support"), because on Linux the app has no installer and is run from a
build (R-8QWNH).

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_loopback_click_needs_a_successful_tunnel_read,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_loopback_click_needs_a_successful_tunnel_read,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::web_label_pending_locality_reveals_only_the_pressed_occurrence,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::early_enter_opens_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::menu_tunnel_asks_for_consent,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_tunnel_offer_arriving_mid_click_does_not_turn_it_into_a_tunnel,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_tunnel_reply_after_a_transcript_press_cannot_authorize_the_click,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_loopback_link_no_tunnel_can_carry_warns_and_refuses_a_cmd_click,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_loosely_spelled_loopback_link_opens_directly_where_loopback_is_right,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_shorter_serialization_cannot_qualify_an_overlong_link_for_a_tunnel,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_tunnel_offer_needs_its_hint_in_the_painted_osc_panel,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_changed_tunnel_hint_invalidates_a_transcript_press

### R-RN9SB: Which addresses get the offer

enforced_by:
test:crates/gui/farhelm-grid-model/tests/links.rs::tunnel_ports_are_offered_only_for_normalized_loopback_and_wildcard_hosts,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_local_sessions_loopback_address_gets_no_offer,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_local_sessions_loopback_address_gets_no_hover_and_no_tunnel

### R-34JY5: Tunnel and open on a link card

The card also explains that opening directly reaches the Mac instead.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/tunnel_tests.rs::tunnel_and_open_is_offered_in_the_mac_app_only,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::link_cards_offer_the_answers_their_kind_and_platform_allow

### R-Q7TQ3: What Tunnel and open does

The consent warning and lifetime are those of R-Z0J91 and R-C5RDQ. The helm opens only the rewritten tunnel URL.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::tunnel_and_raw_approval_open_exactly_the_chosen_target_once,
review

### R-MDZQ8: A refused tunnel answer keeps the request

The user can still answer the card another way.

enforced_by: test:crates/farhelm-helm/src/approvals.rs::tunnel_answers_leave_ineligible_and_unconsented_cards_pending

### R-QPRBB: Permissions never tunnel

enforced_by: review

### R-NM54E: The tunnel warning

Localhost tunnels deliberately extend the browser boundary. The warning must explain that a tunneled page is served from
`127.0.0.1` on the Mac: cookies are not isolated by port, so the page can read cookies from other services on that
address, and the browser treats it as a local page and skips private-network checks.

enforced_by: review

### R-Z0J91: Tunnel consent

Before the first tunnel opens, the user must accept R-NM54E's warning. Settings shows the choice and can turn it off,
which closes existing tunnels; a later tunnel request then needs the warning again.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_tunnel_switch_turns_on_only_through_the_warning,
test:crates/farhelm-helm/src/tunnels.rs::close_revoke_and_shutdown_cancel_active_relays

### R-6D9A7: Where tunnel consent is shown

Tunnels open only in the Mac app.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::the_tunnel_switch_is_drawn_only_on_the_mac

### R-4BWD2: The listener is unauthenticated

As with SSH port forwarding. The user accepted this, and the consequences in R-NM54E's warning, for this feature.

enforced_by: review

### R-QHW81: The tunnel's local address

Why: so a remote service cannot take an address a Mac program uses.

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::tunnel_takes_a_kernel_chosen_port_never_the_remote_one

### R-CBPTF: The URL the browser opens

enforced_by: test:crates/farhelm-helm/src/approvals.rs::tunnel_and_raw_approval_open_exactly_the_chosen_target_once

### R-RNSFG: Raw TCP to the supervisor's loopback

The bytes use Farhelm's existing helm-to-supervisor connection, WebSockets included. Named localhost and wildcard
addresses try IPv4 loopback, then IPv6; an explicit loopback IP is used as given.

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::websocket_round_trip_uses_ipv6_loopback_fallback

### R-0FQEB: Only the helm opens relays, only to loopback

A tunnel does not give a supervisor an arbitrary network dialer.

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::supervisor_refuses_non_loopback_zero_port_and_missing_session,
review

### R-C5RDQ: Tunnel lifetime

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::failed_delete_preserves_and_successful_delete_closes_active_relay,
test:crates/farhelm-helm/src/tunnels.rs::close_revoke_and_shutdown_cancel_active_relays,
test:crates/farhelm-helm/src/provisioning.rs::a_confirmed_uninstall_closes_the_hosts_tunnels,
test:crates/farhelm-helm/src/tunnels.rs::identical_suffixes_keep_tunnel_reuse_lists_and_cleanup_entry_scoped,
test:crates/farhelm-helm/src/tunnels.rs::a_lost_delete_answer_closes_the_tunnel_at_the_next_complete_list, review

### R-PSNSB: Disconnects fail new connections

enforced_by: test:crates/farhelm-helm/src/client/tcp_relays.rs::host_disconnect_ends_an_idle_tcp_relay, review

### R-AJBAY: The tunnel pill

The pill is distinctively colored. The full mapping is in its tooltip and accessible name.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_pill_names_one_mapping_or_a_count_and_follows_consent_changes

### R-SGXW9: The pill's list and Close all

Close all attempts the listeners shown when it was activated, in order, continuing after failures. No pill appears when
no listeners remain.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::close_all_closes_in_order_and_keeps_failures_with_their_reasons,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_rows_close_button_closes_only_its_tunnel, review

### R-14Z7Z: Tunnel failures

The notice covers tunnel list reads, closes, and tunnel opens started from the desktop app (a terminal or a directly
integrated agent's transcript), and adds no permanent row. An approval card's Tunnel and open reports post-approval
tunnel or browser-opener failures back to the requesting `farhelm agent open-url` caller per R-WD0ER rather than in the
desktop session notice.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_failed_read_after_close_all_keeps_the_close_failure_inside_the_open_list,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::a_failed_tunnel_read_shows_why_and_is_tried_again_on_the_next_hover,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::with_consent_a_cmd_click_opens_at_once_and_a_refusal_shows_until_dismissed

### R-Z7T07: The list's keyboard

Escape returns focus to where it was before the list opened (R-DK175): to the pill only if the pill held focus then.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::the_pill_opens_its_list_and_escape_returns_focus_where_it_was,
review

### R-P137J: Login callbacks are not forwarded

For example an OAuth redirect to the remote host's loopback. Forwarding login callbacks is outside the localhost-tunnel
feature.

enforced_by: review
