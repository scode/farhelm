# New terminal can still send while a Hosts-panel Suspend is pending

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A user can ask for a new shell while Hosts already says the container is suspending, before the change reaches the
session list.

## Details

### Source from `tabs/l7`

Change under review: d74795326f870b838338dfee05a024dd7981dbaf (new R-M0DN7 obligation incompletely implemented)

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:3008`

CONTRACT/terminal-tabs.md:479-481 requires no new-tab action while an environment change is pending. Under
crates/gui/farhelm-gui/src/ hosts/lifecycle.rs:129-143,276-284 sends Suspend on the host key, as
hosts/environment_tests.rs:1341-1362 demonstrates. The connected session remains in main_view.rs:350-361 and the
shortcut is available after the question and menu close (395-398). The button and shortcut check
terminal/set.rs:2391-2416,3008-3030, session_list/menu.rs:835-841 and session_list/environment.rs:391-399. They see no
session work, session activity read or changed phase. In crates/farhelm-helm/src/environment/podman.rs:951-958
inspection and ownership checks precede perform publishing the changing phase (environment/lifecycle.rs:157-197). Check
a connected idle session on that container during inspection. Include host-key lifecycle work in the New terminal guard,
as session_list/environment.rs:350-378 already looks up host Suspend for reconnect handling.

Suggested bucket: other, a competing request, no successful shell creation or loss assumed.

Confidence: confirmed by source through GUI dispatch only.

Possible cover: hosts/lifecycle.rs:29-36 describes independent Suspend/Resume requests, not a contract exception for
opening tabs.

Proposed drop: none

### Related evidence from `bulk-actions/l13`

Change under review: d74795326f870b838338dfee05a024dd7981dbaf (R-M0DN7 interface, existing dispatch behavior retained by
f3e61d9672b95e4df698bacce3b78860d760eee3)

Location: `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:687-717`

Extension for tabs/l7. Under crates/gui/farhelm-gui/src/ take session_list/bulk_environment_tests.rs:1310-1356 with b
open on a connected container and its group collapsed while a stays displayed. session_list/bulk_environment.rs:687-717
and bulk_environment/dispatch.rs:39-66 track the request on a, with b among the covered rows without a hold. Even
consulting the host key would find no request. During crates/farhelm-helm/src/environment/podman.rs:951-958 before
environment/lifecycle.rs:157-197 changes the phase, terminal/set.rs:2391-2416,3008-3030 sees no veto from
session_list/menu.rs:835-841 or environment.rs:391-399. Check the chord after Confirm during inspection. Include
outstanding suspensions on sibling session keys in the host check for New terminal (CONTRACT/terminal-tabs.md:479-481).
Reachability refinement: no second window is needed. Use a running-status filter with a and b running when the question
opens. b goes idle, staying open and live. crates/farhelm-helm/src/ui_channel/CONTRACT.md:278-289 and
crates/gui/farhelm-gui/src/store/CONTRACT.md:322-327 carry b outside the order. session_list/bulk.rs:1227-1240 drops it
from shown, while session_pane.rs:741-750 leaves the connected terminal active.

Suggested bucket: other, concurrent dispatch only. Confidence: confirmed through GUI dispatch, no shell creation
asserted.

Possible cover: tabs/l7, combine the guard work there. The existing host-key lookup alone would miss this path.

Proposed drop: none
