# Always update can still race automatic admission after the plan reply

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

**Unverified after investigation.** The user could see a busy refusal for a host being updated automatically by the same
click.

## Details

Independent check. FILTER.md:255–268 distinguishes an unestablished route from rare scheduling. ui_channel.rs:1080–1095
permits concurrent execution. provisioning/service.rs:2320–2355,2394–2437 places manual admission on independent work
without priority. automatic.rs:213–299 supplies the competing scan. Delaying manual work until automatic admission
establishes the interleaving by source. Typical timing remains unknown.

### Source from `host-check/l2`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/gui/farhelm-gui/src/hosts/status.rs:567`

Under crates/gui/farhelm-gui/src/, hosts/setup_sign_in.rs:246-251 sends the confirmation before counting the first
reply, hosts/update.rs:106-112 and operations.rs:299 make it unordered, hosts/status.rs:564-617 can immediately send the
preference. In crates/farhelm-helm/src/ui_channel.rs:1063-1096 these can run together. provisioning/service.rs:2324-2355
and 2394-2437 have competing claims. Lines 146-159 reserve only failed uninstall and SSH handoff. Waiting for successful
plans' confirmation replies would order admission. The test hosts/status/tests.rs:735-768 checks send order only.
Missing premise is the automatic scan actually completing its extra probe before a sent manual confirmation gets its
short local claim. Source permits delayed scheduling but I have no evidence for typical timings.

Suggested bucket: other, possible spurious busy refusal

Confidence: likely only under unusual scheduling, unobserved

Possible cover: R-WG0C4 requires the first reply, which is met, but its rationale is avoiding this race.

Proposed drop: none

Synthesis revision: checked the automatic caller at
crates/farhelm-helm/src/provisioning/automatic.rs:213-260,270-299,384-401. With automatic payloads, a connected eligible
host and free slot it must still re-read preferences, check busy and plan again. provisioning/http.rs:260-274 and
provisioning/service.rs:2320-2325 put manual admission on separate owned work with no policy ordering. A demonstrated
scheduling path delaying that local task past this entire scan would settle the remaining timing question. The SSH
priority exception is separate. The code satisfies R-WG0C4's literal first-answer requirement.
