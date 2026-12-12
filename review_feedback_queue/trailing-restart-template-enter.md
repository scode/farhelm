# Narrowing Restart with can turn a template Enter into Stop and restart

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

Narrowing Restart with can turn Enter on a highlighted template into permission to stop a working agent.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The existing withdrawn-start-row item covers a swallowed first Enter in other modes. In Restart with, that first Enter
can itself authorize the stop.

### Narrowing Restart with can turn a template Enter into Stop and restart

Reviewer `badge/badge7`, log line 43, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/search.rs:326-344,693-715`

Reviewed commit 6332794c6ee38d27ce286970b8961bb945124be5, also pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61.
TLDR: With a valid edit in Restart with, pressing Enter to apply a highlighted template as the window narrows can
instead stop and restart a working agent. This is an existing interaction, not a regression introduced by badges.

Details at pinned tip under crates/gui/farhelm-gui/src: launcher/view.rs:809,2957-2959,3196-3202 includes the command
field and wide pane in Restart with. launcher/view/search.rs:298-307 and view/search/start.rs:92-106 put an empty-field
highlight on a template. view/search/start.rs:137-149 would only apply it. On narrowing, view/search.rs:693-715 clears
the highlight and skips the shown-key guard for Restart with. Even before redraw, :326-344 recomputes width and takes
press() with no row. view.rs:1376-1380,2574-2576 and prompt.rs:1241-1247 reuse the shown stop permission when source
activity is unchanged. view.rs:1416-1419,1468-1482,1524-1532 passes it to launcher/request.rs:809-830 as
stop_if_running. A changed valid setting with an unchanged stored launch clears request.rs:402-420.

R-V600X and R-6S5D7 (CONTRACT/sessions-lifecycle.md:364-375) require ordinary Enter semantics and “The ‘Stop and
restart’ action is the confirmation for a working agent.” R-DT3YT and R-TS3VJ (prompt/CONTRACT.md:154-169) require shown
controls. Include Restart with in both start_enter_frame checks, extend launcher/search_view_tests.rs:1306-1349 to this
mode. Highest for unintended process stop. Source-confirmed dispatch, no runtime observation.

possible_cover: base c077ca07355ee7dc386d6da49e49b9c09bb02aa8 view/search.rs:325-344,692-714 already has this logic.

R-5NHH8 CONTRACT/helm-connection.md:321-325 mentions early input with no reason covering the changed confirmation.

R-P2EH0 :350-353 permits taking the highlighted choice, not replacing it. proposed_drop false. Distinct from the
original refuted possibility of changing the actual setup key. Verified end-to-end in source for a connected, resumable
working direct agent with valid edited settings, no pending operation, no YOLO prompt and a stable source warning.
launcher/view.rs:1595-1634 and launcher/launch.rs:500-505,555-587 send the body.
crates/farhelm-helm/src/sessions.rs:3544-3557,3587-3613 forwards the stop permission.
crates/farhelm-supervisor/src/service/core/direct_agents.rs:1718-1735,1825-1832 and service/core.rs:3879-3892 admit that
permission and stop the old tree.

R-YT23K (CONTRACT/helm-connection.md:87-88) keeps explicit destructive preconditions even for early input.

R-WRWWN (CONTRACT/launcher-composer.md:389-392) concerns background results, not resize. The badge commit's
view/search.rs:326-344,693-715 matches tip. No observed execution.

R-X617Z (CONTRACT/launcher-composer.md:57-58,253-256) says “Enter applies a highlighted template”.

R-WHFSN (:419-423) says a disappeared highlighted choice launches nothing.

At tip launcher/view.rs:1999-2007 supplies stop consent when the source is Running. A same-agent template that makes
only allowed edits can be highlighted. The problem is switching actions before the narrow view is shown, even though the
earlier Stop and restart warning was visible. The screen need not show any changed source status. No separate issue with
matching a recent setup to another key. Incoming picker/p12 confirms this same route. Treat as one underlying issue.
This is separate from the template editor Delete routes. No proposed coverage drop.

**possible cover** — Picker p12 independently confirms this same pre-existing narrowing issue. Base
c077ca07355ee7dc386d6da49e49b9c09bb02aa8. R-5NHH8 early input is a possible overlap.

**proposed drop** — false

**potentially highest** — true

**basis** — Pre-existing, confirmed source path from Enter to unintended process stop. R-X617Z, R-V600X and R-6S5D7. No
explicit reason accepting a changed destructive action.

**bucket** — highest

**confidence** — confirmed

### Restart with accepts Stop and restart for a shown template Enter

Reviewer `picker/p12`, log line 37, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `crates/gui/farhelm-gui/src/launcher/view/search.rs:326-344,693-715`

Synthesis corroboration of badge7 at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, not an additional issue.
launcher/view/search.rs:298-307,326-344 computes the empty-field action from the current width and bypasses the shown
highlight guard for Restart with. Lines 693-715 clear the choice when narrowing and also exclude this mode from capture.
launcher/view.rs:1376-1380,1416-1419,1468-1482 sees the existing shown stop permission for a continuously Running source
(1983-2007). It checks no highlighted choice. Lines 1524-1533,1595-1634 dispatch the edited restart, with no independent
stop question. Apply the shown highlight check and capture to this mode as well.

Check a valid saved edit, highlighted compatible template, same working source, and narrow redraw before presentation.
Source check: launcher/view/search/start.rs:81-107,136-149 adds template choices and applies only.
launcher/view.rs:1438-1447,2574-2576 and prompt.rs:1238-1255 use the same shown source across the width change, with no
default-folder guard in this mode. launcher/request.rs:401-420,809-830 forwards stop_if_running when a prior valid
change exists. crates/farhelm-helm/src/sessions.rs:3544-3557,3587-3613 passes it through.
crates/farhelm-supervisor/src/service/core/direct_agents.rs:1716-1735,1825-1832 and service/core.rs:3879-3892 admit the
stop and sweep the working tree for a resumable direct agent. No second stop confirmation exists on this route.

**tldr** — When the window narrows, pressing Enter to apply a template can instead stop a working agent and restart it
with earlier edits.

**bucket** — highest

**confidence** — confirmed

**caveats** — Source only. Existing issue independent of Cursor, which cannot use Restart with. Requires a valid prior
edit and no other question. Stop warning itself can be visible throughout.

**possible cover** — Same issue as badge7. Use its record for reporting. Pre-existing at base. No coverage searches.

**proposed drop** — false

**basis** — CONTRACT/sessions-lifecycle.md:364-379 R-V600X ‘The launcher’s ordinary controls, templates, validation and
Enter rules apply in restart mode.’ R-6S5D7 ‘The “Stop and restart” action is the confirmation for a working agent.’
crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-169 R-DT3YT and R-TS3VJ distinguish drawn from shown.
CONTRACT/launcher-composer.md:57-58,253-256 R-X617Z ‘Enter applies a highlighted template’ and :419-423 R-WHFSN ‘That
Enter applies no choice and launches nothing.’ CONTRACT/helm-connection.md:87-90,350-355 R-YT23K and R-P2EH0 protect
explicit guards and allow taking an out-of-view choice, not a different destructive action.
