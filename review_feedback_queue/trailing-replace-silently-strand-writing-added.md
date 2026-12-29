# Replace can silently strand writing added to the live session after dispatch

Reviewed commit: 1c09beda5c7eedbb01c6675a2bd1525471982762

## TLDR

Start Replace on a live agent with an empty editor. While the new session starts, the old one still accepts writing. On
success that new draft becomes inaccessible without a warning.

## Details

Review composer-6/l3 at 1c09beda5c7eedbb01c6675a2bd1525471982762

Source trace resolves the post-dispatch case. crates/gui/farhelm-gui/src/session_list/replace.rs:382-403,446-450,559-575
checks loss only up to dispatch. R-5ET5A creates before removing. crates/gui/farhelm-gui/src/session_pane.rs:854-863
sets inert for unavailability, not Replace. crates/gui/farhelm-gui/src/direct_agent/view.rs:11068-11095,6223-6258 still
accepts and stores edits by source key. crates/gui/farhelm-gui/src/session_list/replace.rs:618-647 records removal and
selects a different key even if the user moved focus within the source.
crates/gui/farhelm-gui/src/drafts.rs:848-861,1091-1104 offers no access via the replacement. This is a hole in the new
R-0HQSX guarantee, though editing during Replace predates the patch. Preserve late edits in a separately reachable
recovery copy or prevent editing the affected source until settled, accounting for late success after timeout. Check a
paste during pending create followed by success. Synthesis confirms this for a wholly new, typed prompt after the final
dispatch with no draft or recovery text at the press. CONTRACT/destructive-consent.md:114-130 lists exceptions to
shown-state consent, none for new text. R-NJQ00 and R-DEXZZ permit navigation, not loss of later writing. The draft map
writes only by source key (crates/gui/farhelm-gui/src/drafts.rs:808-815). The only production restore and Copy readers
use the mounted session key (crates/gui/farhelm-gui/src/direct_agent/view.rs:11044,1280). Quit lists keys, not
recoverable contents (crates/gui/farhelm-gui/src/desktop/quit.rs:94), excluding gone sessions
(crates/gui/farhelm-gui/src/drafts.rs:1091-1096). Retaining an unreachable map entry provides no recovery. Failed create
leaves the source usable. Edits to an already warned draft are a weaker case and unnecessary to this conclusion. This is
a missed case of the new protection, not evidence that the old UI previously recovered late writing.

Suggested bucket: highest, a substantial original prompt can be lost. Confidence: confirmed from source, no runtime
observation.

Possible coverage: none

### Related report from messages-13/l4

While a replacement starts, the old chat still accepts writing. A successful replacement can remove it without warning
about that new work.

Review messages-13/l4 at d4c66c2ea7efafc078eec27413574674aba2314a extended the preexisting dispatch-only guard to
recovery copies.

Under crates/gui/farhelm-gui/src/, session_list/replace.rs:382-403,439-449,471-490 checks before dispatch. A running
direct agent remains open while the helm creates first (CONTRACT/sessions-lifecycle.md:586). The unavailable card alone
makes the mounted set inert (session_pane.rs:854-863), direct_agent/view.rs:3023-3030,6241-6257 permits and retains
edits under the source key. Success records removal and selects the replacement (session_list/replace.rs:619-648).
drafts.rs:1091-1105 excludes gone sessions. No host guard can see local input. In particular a paste of substantial
original text while awaiting the reply can be stranded, even from an initially empty editor. R-NJQ00 requires navigation
to stay possible. Guard the affected editor while removal is possible or preserve later input in reachable recovery.
Verify statically against the live-agent test session_list/lifecycle_tests.rs:568 and the pending operation path,
extending coverage past dispatch. Synthesis: independently corroborated by Composer-6 l3. R-S5F31 explicitly keeps
terminal work available during Replace with, and R-DEXZZ permits opening the source. Preserve that navigation and
provide recovery for input arriving after dispatch. l6 addresses a separate pre-retry consent problem.

Suggested bucket: highest, potentially substantial writing lost. Confidence: confirmed statically. Revision after
checking session_pane.rs:706-776,854-863. The current live set stays mounted and active until a card, selection change
or disconnection. Pending Replace is only a status line (session_pane/header.rs:740), with no operation gate on the
direct editor. session_list/lifecycle_tests.rs:568-585 confirms a live agent can be replaced with NoTabs. No runtime
observation.

Possible coverage: R-NJQ00 and R-2PHC8 discuss overlap and host preconditions, neither accepts losing later edits.
