# Connection screens and fixed window notices are invisible to screen readers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the app loses its helm, is taken over by another window or is refused, the whole window becomes one line of status
text. A screen reader is told nothing: it finds an empty window, or a lone Take back / Retry button with no reason. The
same holds for the red notices across the top of the window: a screen reader reaches Dismiss and Open launcher inside a
region named only 'Notices', but not the words saying that the connection was lost and recent actions may not have gone
through, that a session did not start, or that a timed-out launch may still come up.

## Details

Bucket: `high`. For screen reader users the window's only content, and the notices that stop them from repeating an
action that may already have taken effect, are missing entirely.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-shell-2/f1`, `gui-components-1/f2`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-R42A3's known gaps name only some approval text.
`trailing-voice-notice-banner-static-label.md` is about the voice notice, which is readable but not announced; it
mentions these siblings only in passing. The queue file trailing-voice-notice-banner-static-label.md is about the voice
notice not being announced on arrival. It mentions in passing that the other banners pass bare strings, but only as
context, not as a finding. R-R42A3's gap covers approval text only.

Location: `crates/gui/farhelm-gui/src/main_view.rs:501`.

inert() puts the message in the tree as `.child(message)` with a SharedString inside a plain div with no id or role
(`crates/gui/farhelm-gui/src/main_view.rs:496-502`). banner() passes `notice.text()` (SharedString) to `Banner::new` for
ConnectionLost and UpgradeHighlightsOptOutFailed (`main_view.rs:588-592`), and `open_launcher_banner` does the same for
LaunchNotStarted, LaunchMayStillStart and EnvironmentLaunchUnknown (`main_view.rs:563-564`). Banner wraps the content in
an id-less, role-less div (`crates/gui/farhelm-gui/src/components/banner.rs:69-80`). In the vendored GPUI only
`gpui::Text` built with an id reports an accessibility role and value (`vendor/gpui/src/elements/text.rs:183-193`); the
SharedString and &str elements implement no `a11y_role` (`text.rs:248`, 314), and nodes are created only for elements
that return one (`vendor/gpui/src/element.rs:461-475`). The surrounding region has only the label 'Notices'
(`main_view.rs:544-545`). The voice notice in the same function uses `gpui::Text::new` exactly for this reason
(`main_view.rs:594-601`), which shows the omission in its siblings is not intended. R-R6TZG: 'All consent, warning and
status text shown in the desktop app is exposed to assistive technology'; the known-gap list in R-R42A3 names only some
approval text. How to verify: with the accessibility tree on, look for a node whose value is the message on each
connection screen and for each fixed notice. Fix: draw them with `gpui::Text::new` under stable ids (status role for the
connection screens), and assert it in a test; `main_view_tests.rs` and `actions_tests.rs` contain no test of either
surface's text.

Confidence: confirmed from source; not executed.

Possible cover: R-R42A3's known gaps name only some approval text. `trailing-voice-notice-banner-static-label.md` is
about the voice notice, which is readable but not announced; it mentions these siblings only in passing.

Second route, merged when recorded: Five of the seven window notices never expose their message to screen readers

Location: `crates/gui/farhelm-gui/src/components/banner.rs:80`

Banner draws its content in a plain div with no role or name (components/banner.rs:80,
`.child(div().min_w_0().child(self.content))`), and its module docs say it takes no role because the text is its
content. crates/gui/farhelm-gui/src/main_view.rs builds these banners with `Banner::new(notice.text())`:
`open_launcher_banner` (line 567) for LaunchNotStarted, LaunchMayStillStart and EnvironmentLaunchUnknown, and `banner`
(line 593) for ConnectionLost and UpgradeHighlightsOptOutFailed. `Notice::text` (notices.rs:64) returns a SharedString,
which GPUI draws with no id and no accessibility role (vendor/gpui/src/elements/text.rs,
`impl Element for SharedString`). The surrounding region is named only "Notices", and the buttons' names and help do not
carry the message (Dismiss: "Dismiss this notice"). The same function gives VoiceInputFailed a gpui::Text with an id,
with a comment saying this is to give the explanation "a screen-reader node of its own", and an interrupted upload uses
a HostSentence, which is a labelled node; so two of the seven banner kinds are exposed and five are not. The terminal's
status banner (terminal/chrome.rs status_banner) uses a HostSentence and is not affected. LateAnswer is drawn in the
approval region with a name (approvals/region.rs:595). Why it is wrong: R-R6TZG (CONTRACT/keyboard-focus.md): all
warning and status text shown in the desktop app is exposed to assistive technology. How to verify: post
Notice::ConnectionLost in a window test and look for a driver node whose label or value is its text; there is none. Fix:
wrap the text as VoiceInputFailed does, with a stable id per notice kind, or have Banner take a Line and name it. Basis:
source reading only.

Reviewer's bucket suggestion: high. The connection-lost and launch-may-still-start notices exist to stop the user from
repeating an action that may already have taken effect, and a screen reader user is not told. Confidence: confirmed by
source. Possible cover: R-R42A3's named gap covers approval text only. The confirmation questions have the same root
cause (app wording drawn as a bare string), but are a different surface and fix site.
