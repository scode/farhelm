# What should failed test alerts and host checks show?

- Outcome: confident
- Reserved: yes, a shared error could disclose an encoded token
- Asked by: landed-plan review of settings-and-ntfy-ux
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-30

## The question

Should Send test hide unusual server replies? Do the remaining instructions for container hosts point to the right
place?

## As the user

I need my proxy’s explanation when an ntfy test fails, but I might paste the error into a support request. Separately,
when Containers tells me to retry in Hosts, I find no Retry on the Hosts page in Settings.

## Decision

ntfy errors (confident). Leave as landed — no follow-up. Send test still shows shortened server errors and masks literal
secrets. A server could echo an encoded token, so check the text before sharing. Hiding all server text would remove
that rare risk at the expense of useful explanations.

Container host checks (confident). Change — Two identity errors point to “Hosts”, which can mean Settings → Hosts. Name
the main window’s Hosts panel for Retry and Adopt. You still leave Settings to get there.

## Why

Dropping only unexpected replies loses useful diagnostics and still allows encoded text in ordinary replies. Naming the
right panel avoids a detour without introducing navigation that must handle unsaved edits.

## Where the members differed

B initially preferred dropping malformed replies. The same exposure in standard replies persuaded B. A initially
preferred deferring the Hosts wording but agreed the two destinations are confusing.

## Members' answers

### Q3: A, first answer

#### As the user

I set up phone alerts and press **Send test**. It fails. I want to know why: wrong token, wrong address, or something in
front of my server. If a proxy replies in its own words, those words may be the only clue. I might paste the error into
a chat for help, and I wouldn't want my token in it.

#### Decision

Leave it. Keep showing the server's reply with the topic and token masked.

#### Why

- **The text is useful exactly when it's unusual.** Standard ntfy errors show only their message, and web pages are
  skipped. What remains is mostly proxies and custom servers, where the user has the least to go on.
- **The leak needs an odd server.** It would have to echo my token back in a changed form. Topics contain only letters,
  numbers, dashes and underscores, which common web encodings leave alone.
- **Exposure is narrow.** The text appears only to the person who pressed **Send test**, comes from a server they chose,
  and is capped at 512 characters. Background alerts log no reply text.
- **It matches the existing rule.** The product contract requires masking secrets, but says not to discard ordinary
  error evidence over a hypothetical echo.

#### What the user would still run into

An unusual server could show an encoded token on my own screen, which I might then share. Farhelm can't recognize every
possible encoding, so some limit is necessary if the text is shown at all. Hiding the text would remove it, at the cost
of the clue. A typical user wouldn't meet it.

#### Doubts

A debugging proxy that echoes request headers could show an encoded credential. I know of no common ntfy setup that
does.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

**Send test** fails through my reverse proxy. The page says "Not Found" and to check the server URL. The words "404 page
not found" or "no available server" tell me more: my request never reached ntfy. I want those words. I'd rather not
share a token by pasting them, but I would expect that risk to be tiny.

#### Decision

Leave it. Keep showing nonstandard replies, shortened and with the topic and token masked.

#### Why

- **Omitting only malformed replies buys little.** A properly formed ntfy error can also contain an encoded secret, and
  that text would still be shown. The guarantee stays incomplete, while the clue for unusual setups is lost.
- **Plain text is an ordinary proxy reply.** Web pages are already skipped, so what remains is mostly short text from
  proxies and gateways. That is where the user has the least other help.
- **The risk needs several unlikely things.** The server must echo the token, change its form first, and the user must
  share the result without noticing. Topics use only characters that common web encodings leave alone.
- **Exposure is already limited.** The text appears only after I press **Send test**. Background alerts log no reply
  text, and an interrupted reply is dropped so that part of a token can't show.
- **The product contract supports this.** It requires masking secrets, but says not to discard ordinary error evidence
  over a hypothetical echo.

#### What the user would still run into

An encoded token could appear on my screen, and I might share it. Farhelm can't recognize every encoding, so only hiding
all server-written text would remove this. A typical user wouldn't meet it.

#### Doubts

A debugging proxy that echoes request headers in encoded form would be the realistic exception.

#### What changed

Nothing. B's strongest point is that users won't recognize an encoded secret. That is true, but B's own answer accepts
the same risk in standard replies.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm setting up alerts through my own ntfy server. Send test fails, so I copy the error into a support request. I'd
expect to see why the request failed and what to check. I wouldn't expect the error to contain a recoverable version of
a token Farhelm normally hides.

A strange reply is precisely when I'm most likely to need help interpreting it.

#### Decision

Omit malformed, truncated and nonstandard response bodies. Keep the HTTP status, Farhelm's troubleshooting advice,
sanitized connection errors and the masked error message from a properly formed ntfy reply.

#### Why

The current fallback displays arbitrary response text whenever it cannot extract the expected error string. That
includes valid JSON containing entirely different fields. Checking for literal secrets doesn't establish that the rest
is suitable to share.

Removing that fallback is simple. It avoids trying to recognize every encoding and preserves the useful diagnostics for
ordinary failures.

There's a real tradeoff for self-hosted servers. A reverse proxy's plain-text explanation can be the most informative
part of a failure. I'd still favor dropping it because users have little reason to recognize an encoded secret.

#### What the user would still run into

An unusual server may give only a generic HTTP failure where its own text would explain the problem. Recovering that
detail safely would require recognizing additional response formats.

Even a valid error string could contain a differently encoded secret. Eliminating that possibility would require
omitting server-written explanations altogether. It takes an unusual echo and subsequent sharing to expose it.

#### Doubts

A sensible alternative is to omit all server-written text. I would preserve standard ntfy errors for their
troubleshooting value.

Option: B Confidence: unsure Limits: small

### Q3: B, final answer

#### As the user

I'm setting up ntfy behind a reverse proxy. Send test fails, and the proxy explains that it couldn't reach the upstream
service. That explanation could save me considerable time checking the wrong settings.

I might also paste the error into a support request. I'd be concerned if it contained a recoverable version of my token.

#### Decision

Keep the bounded, masked reply excerpt for explicit Send test failures, including nonstandard replies. Keep background
alert responses out of diagnostics.

#### Why

Omitting only malformed replies removes useful explanations from ordinary proxies while providing incomplete protection
against encoded echoes. A server can put an encoded credential inside a perfectly valid error message too.

The current implementation skips redirects and HTML, extracts the error field from standard replies, masks literal
secrets before shortening the displayed text, and limits the excerpt to 512 characters. The topic's permitted characters
also survive ordinary URL encoding unchanged.

The remaining exposure requires a server to echo a transformed secret and the user to share the resulting diagnostic.
The user explicitly requested this test and chose that server. I found no evidence that ordinary ntfy installations
routinely return such echoes.

#### What the user would still run into

An unusual server could return an encoded token that remains visible and gets shared inadvertently. Eliminating that
risk from server-written text would require dropping all reply excerpts. The combination of an unusual echo and
subsequent sharing makes this a small residual risk.

#### Doubts

None.

#### What changed

A and C persuaded me that my earlier distinction between standard and malformed replies was weak. It discarded
particularly useful troubleshooting information without establishing that the remaining text was safe to share.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm setting up push notifications to my self-hosted ntfy server behind a reverse proxy. I click Send test and it fails.
If the proxy or server returns a plain-text or non-standard error explaining what went wrong—an auth proxy rejection, a
gateway error, or a custom message—I want to see that detail so I can fix my setup instead of staring at a bare status
code.

#### Decision

Keep the bounded, masked error text for malformed or non-standard Send test replies as landed.

#### Why

Dropping non-standard reply bodies would strip away the main clue users have when troubleshooting self-hosted ntfy
servers and reverse proxies, leaving only generic status codes.

The security exposure is already well contained in `crates/farhelm-helm/src/ntfy.rs`: background alerts never read
response bodies (`R-PX0ES`, `R-C4SMG`); Send test runs only on an explicit click in Settings and displays only on screen
(never logged); redirects and HTML bodies are skipped unread; standard JSON replies extract only `"error"`; and the
fallback caps reads at 6 KiB, masks literal tokens and topics over the first 512 scalars with full-buffer lookahead
before collapsing whitespace, and escapes once in the GUI. Topics are restricted to `[A-Za-z0-9_-]`, which standard
encodings don't alter. An encoded leak requires an unusual server echoing the `Authorization: Bearer` header in encoded
form into a malformed body, plus the user sharing that error uninspected—a rare setup that doesn't justify blinding
ordinary troubleshooting.

#### What the user would still run into

An unusual server or proxy that echoes an access token in an encoded form (such as percent-encoded or JSON-escaped)
inside a non-standard Send test failure could show that encoded token on screen. Nothing fundamental requires
this—omitting non-standard bodies or attempting extra encoding variants would avoid it—but servers rarely echo
`Authorization` headers in error bodies, and it appears only on the user's own screen during an explicit test.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I'm configuring my self-hosted ntfy server behind a reverse proxy and click **Send test**. It fails. The proxy replies
in plain text or its own JSON shape explaining why—such as an auth-proxy rejection or upstream timeout. I need that
message to diagnose my setup rather than seeing only a bare HTTP status code.

#### Decision

Keep the bounded, masked reply text for malformed and non-standard Send test errors as landed.

#### Why

Omitting only malformed and non-standard replies buys very little security while costing real troubleshooting value:

- **What omitting it buys is narrow:** background alerts never read response bodies (`R-PX0ES`, `R-C4SMG`); redirects
  and HTML are already skipped unread; topics use `[A-Za-z0-9_-]`, which common encodings don't change; and tokens
  travel in the `Authorization: Bearer` header, which ordinary servers and proxies don't echo in error bodies. Even an
  unusual debugging server that did echo an encoded token could just as easily put it inside a valid JSON `"error"`
  field—so omitting only malformed replies doesn't even close the encoded-token risk.
- **What it costs is immediate:** reverse proxies (nginx, Caddy, auth gateways) routinely return plain-text or non-ntfy
  JSON errors. **Send test** is an explicit manual press shown only on the user's screen (never logged, capped at 512
  characters, literal secrets masked). Hiding those bodies forces users to debug outside Farhelm whenever something sits
  in front of ntfy.

#### What the user would still run into

An unusual server or proxy that echoes an access token in an encoded form inside a Send test failure could show that
encoded text on screen, which the user could then paste into a chat or bug report. Avoidable only by hiding all
server-written text (at the cost of losing diagnostics), and small given how rarely servers echo `Authorization` headers
in encoded form.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point—that a non-standard reply can dump unexpected fields a user might copy into a
support request—didn't persuade me because the same encoded-echo risk exists in valid JSON `"error"` strings, while
dropping non-standard replies directly hurts ordinary reverse-proxy troubleshooting on an explicit manual test.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I press **Save** without a topic and the page scrolls to the reason. I check for updates and see the result under
Version, where I was looking. I send a test and get advice that fits the failure. These are the things I would expect.

#### Decision

No other work.

#### Why

- **The one follow-up the report recommended is done.** It worried that closing Settings after a failed save could
  scroll past the error. The next plan fixed that in PR 7390.
- **Not taking focus on a failed save is right.** The error comes into view, and if I have moved on, my page and edits
  are left alone while the section is marked **!**.
- **The remaining wording is minor.** Some container messages still say "in Hosts" without explaining that this is the
  panel in the main window. This can be corrected when those messages are next touched.

#### What the user would still run into

- If I have moved on, I must select the section marked **!** to read the error. That follows from not pulling me off the
  page I'm using, and the mark tells me where to go.
- To restart after an update I leave Settings and use the version in the sidebar. Nothing fundamental requires that, but
  the steps are explained and updates are occasional. A restart button in Settings would remove it.
- "In Hosts" could briefly send someone to the Hosts page in Settings. That page now explains where the panel is.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

Settings → Containers says a machine's identity couldn't be verified and to "press Retry in Hosts". Hosts is right there
in the Settings sidebar, so I click it. There is no Retry. The page tells me the Hosts panel is somewhere else, so I
have been sent on a detour during a problem that already worries me.

#### Decision

Yes, edit both messages now so they name the Hosts panel in the main window. Nothing else needs doing.

#### Why

- **The words mislead where they are read.** Settings has its own Hosts page without Retry or Adopt.
- **It finishes a standard already chosen.** This plan changed similar messages inside Settings to say "the Hosts
  panel". These two were left only because container checks were outside its scope.
- **The cost is two strings** and any test that quotes them. Behavior doesn't change.
- **Keep it to these two.** Many other messages say "in Hosts", but those I checked belong to the main window's screens,
  where Hosts means the panel. A wider sweep isn't justified.
- **The report's main follow-up is already done.** PR 7390 fixed closing Settings scrolling past a failed save.

#### What the user would still run into

I still have to close Settings and open the Hosts panel myself. Nothing fundamental requires that. A direct link would
remove it, but would have to handle unsaved edits. Identity problems are uncommon and the steps are short, so few would
be bothered.

#### Doubts

None.

#### What changed

I had said these could be fixed when next touched. C reports that nothing tracks them, so that would probably mean
never. The Settings page called Hosts also makes the wording actively misleading, and the fix is trivial.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

Settings → Containers tells me to check my SSH destination and press Retry in Hosts. I choose Hosts in the Settings
sidebar, because it's right there. I find general host preferences and instructions to go somewhere else.

I'd prefer the error to tell me where the actual remedy is, especially when Farhelm says a machine's identity has
changed.

#### Decision

Change both remaining container identity messages to name the main window's Hosts panel. Keep the landed save-error and
update-result behavior.

#### Why

The later Settings navigation work already addresses the reported problem where closing Settings could scroll past a
refused save. The update result also survives dismissal or expiry of the sidebar indication.

The two container messages remain ambiguous at this revision. One directs users to Retry and the other to Adopt. Those
actions have different consequences, and the destination matters. Naming the panel takes two wording changes and
corresponding expectation updates. No new navigation, automatic adoption or handling of unsaved changes is needed.

#### What the user would still run into

Users still have to close Settings and open the Hosts panel themselves. A direct shortcut would save a few steps but
would need to handle outstanding edits and the closing flow. This is small for an identity problem that arises when
verification fails or a destination changes.

Also, a failed save that retains edits can have an unsaved-change dot rather than an exclamation mark. The draft remains
protected by the close question. Avoid describing the exclamation mark as universal.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

Settings → Containers tells me to press Retry in Hosts. There's a Hosts section directly in front of me, so I select it.
The Retry action isn't there. Instead, I find instructions explaining how to get to the main window's Hosts panel.

I'd prefer the original error to direct me there immediately, particularly when I'm deciding whether to accept a changed
host identity.

#### Decision

Change the two remaining container identity messages to say “the Hosts panel.” No additional navigation or update-check
changes are needed.

#### Why

The two messages still say “from Hosts” and “Retry in Hosts.” The surrounding Settings work already established clearer
wording for the same distinction.

The later container changes left these messages untouched. They come from a shared diagnostic used outside Settings too,
where naming the panel remains accurate.

This is a small direct wording correction. It preserves the existing distinction between checking a destination,
retrying verification and adopting a different installation.

The subsequent Settings navigation work already addressed the reported problem with focus recovery scrolling past a
refused save.

#### What the user would still run into

Users still have to leave Settings and open the Hosts panel. A direct shortcut could remove those steps, but would need
to respect unsaved edits and the closing flow. The occasional identity problem doesn't justify that additional
interaction.

#### Doubts

None.

#### What changed

A is right that the Hosts settings page now provides a way out of the confusion. That reduces the harm, but the two
direct corrections are cheap enough to make now. I agree with C on scope.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I open Settings → Containers and see a problem with one of my container hosts: its identity changed or couldn't be
verified. The error tells me to adopt the installation "from Hosts" or press Retry "in Hosts." Because I'm already
inside Settings, which has a "Hosts" section right there in its sidebar, I click Settings → Hosts and don't find either
action.

#### Decision

Update the two remaining container-host identity error messages to explicitly say "the Hosts panel" so they match the
rest of Settings, as a small direct fix now.

#### Why

PR #7330 set out to stop in-Settings messages from pointing to "Hosts" ambiguously (updating recipe users,
import/export, and `config_routes.rs` and deleting `settings-hosts-page-misdirects.md`). Only the two strings in
`crates/farhelm-helm/src/environment/podman_probe.rs` (`ordinary_identity_refusal`, lines 2248 and 2251: `"from Hosts"`
and `"in Hosts"`) were deferred to keep the helm environment module untouched during that stack, and nothing in
`TODO.md`, `efforts/`, or the feedback queue tracks them now. Changing those two strings to `"from the Hosts panel"` and
`"in the Hosts panel"` is a two-line edit with zero behavioral risk and makes them clearer in both Settings → Containers
and the launcher.

Everything else from `settings-and-ntfy-ux` (#7330, #7340, #7351) is in good shape: the focus-recovery scroll bug noted
in its report was already fixed in #7390, the 2048-byte encoded URL limit was closed at landing, and malformed ntfy
replies are covered in Q3.

#### What the user would still run into

- Malformed ntfy Send test replies retain the encoded-token limit from Q3 (avoidable, small).
- A trailing Unicode line separator in a shared error message still renders with a visible escape spelling (`R-07RYQ`),
  which is intentional and small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I open Settings → Containers and see a container host error telling me its installation changed or couldn't be verified,
directing me to adopt it "from Hosts" or press Retry "in Hosts." Because Settings' own sidebar has a "Hosts" section
right in front of me, I click there first and find host preferences instead of the Adopt or Retry controls.

#### Decision

Update both remaining container-host identity error messages to say "the Hosts panel" in a small direct fix now, and do
no other work for this plan.

#### Why

Those two references in `crates/farhelm-helm/src/environment/podman_probe.rs` (`ordinary_identity_refusal`, lines 2248
and 2251: `"from Hosts"` and `"in Hosts"`) warrant an edit:

- PR #7330 updated every other in-Settings `"in Hosts"` string and then deleted
  `efforts/user-experience-tweaks/settings-hosts-page-misdirects.md`, deferring only these two to avoid touching the
  helm environment module in that stack. Nothing in `TODO.md`, `efforts/`, or `review_feedback_queue/` tracks them now,
  so leaving them for "when next touched" means they will likely stay stale.
- Both messages guide security-relevant host-identity recovery (Adopt vs Retry), where sending the user to the wrong
  place adds friction.
- The fix is literally two string literals (`"from the Hosts panel"` / `"in the Hosts panel"`), adds zero state or risk,
  and reads clearly in both Settings → Containers and the launcher.

#### What the user would still run into

- Users still close Settings to reach the Hosts panel rather than jumping there from a button; avoiding that would
  require coordinating Settings' unsaved-changes close flow, which isn't worth it for an occasional host-identity error
  (small).
- The malformed ntfy reply limit from Q3 remains (small).

#### Doubts

None.

#### What changed

Held Option B. Member A is right that Settings → Hosts now points people back to the Hosts panel, making the detour
mild—but because PR #7330 already deleted the tracking report and nothing else tracks these two untracked literals, a
trivial two-string fix now is cleaner than letting them be forgotten.

Option: B Confidence: confident Limits: small

## Maintainer review

Agreed without giving a reason.
