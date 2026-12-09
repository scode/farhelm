# R-RCF9H's "no subscription credentials" rule is not reconciled with inherited base logins or the endpoint-token field

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The product spec now says Farhelm never accepts, stores or ships vendor OAuth or consumer subscription logins onto hosts
for the user, and that bringing such support back needs the maintainer's approval. Two places do not fit. If a recipe's
custom base image already contains a signed-in Claude Code or Codex, Farhelm keeps that login in the snapshot it builds
and every host made from it starts signed in (R-DADGY, R-GWV9V). And the API endpoint token field accepts any bounded
token, so a user who just lost their subscription login could paste an OAuth token there and Farhelm would deliver it.
The consequence is terms-of-service exposure rather than a security or data-loss problem.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### Inherited custom-base authentication is an unstated exception to R-RCF9H

Reviewer record `p04/f4` (finding); location: CONTRACT/environments-credentials.md R-DADGY (summary line ~92, rule near
end); crates/farhelm-helm/src/provisioning/CONTRACT.md R-GWV9V; CONTRACT/global.md R-RCF9H.

Reviewer's TLDR: The product spec now says Farhelm never stores or ships vendor OAuth or consumer subscription logins
onto hosts for the user, and that bringing any such support back needs the maintainer's explicit approval. The same spec
also accepts that if a recipe's custom base image already contains a signed-in Claude Code or Codex, Farhelm keeps that
login in the snapshot it builds and stores, and every sandbox or container made from it starts signed in. A reader
cannot tell which rule wins: one agent may strip inherited logins as R-RCF9H seems to require, another may cite R-DADGY
as precedent for delivering subscription logins through a base image.

CONTRACT/global.md R-RCF9H: "Farhelm does not accept, store, or deliver vendor OAuth tokens, refresh tokens, or consumer
subscription login files onto any host (ordinary SSH hosts, Tensorlake sandboxes, or containers) on the user's behalf,
for any harness." CONTRACT/environments-credentials.md R-DADGY: "A custom base's existing authentication is preserved in
the prepared snapshot and may be inherited by hosts created from it, for agents whose recipe choice is None. This is
accepted because the base's author is responsible for that content; prepared snapshots are not promised to be free of
inherited credentials." crates/farhelm-helm/src/provisioning/CONTRACT.md R-GWV9V says the same. Farhelm itself takes the
snapshot (R-ZK4YA step 6, R-E4J94), records and keeps it in the user's Tensorlake account or Podman storage, and creates
each host from it, so for a base that holds a subscription login, Farhelm is the component that stores and replicates it
onto hosts. The 2026-12-08 entries in spec-lore/HISTORY.md (R-RCF9H, R-VRQS8 and others) list the rules reconciled for
the decision; R-DADGY, R-T0N58 and R-GWV9V are not among them, so there is no recorded decision that the base-image path
is outside R-RCF9H. This may well be the intended reading (the user, not Farhelm, put the login there, so it is not 'on
the user's behalf'), but the text should say so: add to R-DADGY (and R-GWV9V) that inherited authentication is the base
author's own content and not a Farhelm delivery under R-RCF9H, or narrow R-DADGY, as the maintainer decides. Because
R-RCF9H requires a human decision for any such support, this needs the maintainer, not an agent's reading. Checked: spec
text in the three files and spec-lore/HISTORY.md; code behavior per R-JABXZ/R-GWV9V (snapshot_preparer.rs line 69:
"Inherited authentication is left alone").

Reviewer's suggested bucket: other (spec contradiction on a terms-of-service policy; no security or data-loss
consequence for the user). Could be argued high if the maintainer treats terms-of-service exposure as material; not
highest.

Confidence: confirmed (text-level contradiction).

proposed_drop: none

possible_cover: none

### Endpoint-token kind still accepts any bounded token, so a user could paste an OAuth token as an API endpoint bearer

Reviewer record `c14/c5` (candidate, set aside by its reviewer); location: crates/farhelm-proto/src/credentials.rs:77.

Considered: check_secret accepts any 1-4096 visible-ASCII value for EndpointToken
(crates/farhelm-proto/src/credentials.rs, check_secret), so a user could save a Claude setup-token or a Codex access
token as an endpoint token, and delivery would ship it as ANTHROPIC_AUTH_TOKEN or FARHELM_CODEX_ENDPOINT_TOKEN. Set
aside: R-RCF9H (CONTRACT/global.md) forbids Farhelm storing or shipping such credentials 'on the user's behalf' as a
product feature; a user deliberately pasting a vendor OAuth token into a field labelled for API endpoint tokens is a
deliberate setup under R-569FE ('Conditions the user ... deliberately set up outside Farhelm count as the user's
intent'), and the Tensorlake sandboxes docs page states the user is responsible for keeping endpoint use within the
provider's terms. Detecting token formats would be heuristic and is not asked for by any rule. Not highest.

### Triage notes

c14/c5 was set aside by its reviewer as the user's deliberate setup under R-569FE; the independent drop check disagreed
(R-569FE covers setups outside Farhelm, not pasting into Farhelm's own field, and R-RCF9H says Farhelm "does not accept"
such tokens), so it is recorded here. Both parts need a maintainer decision, which R-RCF9H itself requires.

Related, not covering: after the reviewed tip, ee22bb35fb added the TODO.md "Plan follow-ups" entry "Refine `R-RCF9H`
and `R-VRQS8` wording and citations", which rewords R-RCF9H to name agent vendor OAuth tokens. It does not address
inherited base logins or the endpoint-token field, but whoever does it could settle both here at the same time.
