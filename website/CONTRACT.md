+++
summary = "The docs site and release-notes publishing (farhelm.io: pages, release-notes JSON, whats-new.json, the README) and the feedback endpoint (Vercel function: JSON-only, shared caps, fenced issue body, secrets in env)."
implements = ["feedback-announcements-help","app-updates"]

[[owns]]
path = "docs/feedback-endpoint.md"
tag = "permanent"
reason = "operator notes for the endpoint (deployment, secrets, firewall); stays in docs/"

[[owns]]
path = "README.md"
tag = "permanent"
reason = "repo README mirrors the docs Overview; website/AGENTS.md governs it"

[[docs]]
page = "website/src/content/docs/docs/agents/agent-wrappers.md"
parts = ["launch-agent-options","session-creation","process-cleanup","harness-grok","harness-codex","agent-integration","harness-antigravity","direct-agents"]

[[docs]]
page = "website/src/content/docs/docs/agents/antigravity.md"
parts = ["harness-antigravity","harness-grok","agent-integration","direct-agents","attachments","launch-agent-options","sessions-restart","sessions-lifecycle","checkouts"]

[[docs]]
page = "website/src/content/docs/docs/agents/claude.md"
parts = ["harness-claude","launch-agent-options","sessions-restart","direct-agents","settings-and-preferences"]

[[docs]]
page = "website/src/content/docs/docs/agents/codex.md"
parts = ["harness-codex","direct-agents","launch-agent-options","sessions-restart","sessions-lifecycle","session-status-row","agent-integration"]

[[docs]]
page = "website/src/content/docs/docs/agents/containerized-sessions.md"
parts = ["environments-recipes","environments-containers","agent-cli-environments"]

[[docs]]
page = "website/src/content/docs/docs/agents/cursor.md"
parts = ["harness-cursor","session-status-row","session-creation","sessions-lifecycle","session-view","durability-and-upgrades","environments-containers","agent-cli-core","agent-cli-launch","harness-custom"]

[[docs]]
page = "website/src/content/docs/docs/agents/custom-agent-contract.md"
parts = ["harness-custom"]

[[docs]]
page = "website/src/content/docs/docs/agents/custom-agents.md"
parts = ["harness-custom","harness-grok"]

[[docs]]
page = "website/src/content/docs/docs/agents/custom-commands.md"
parts = ["session-creation","open-url-and-tunnels","harness-opencode","process-cleanup","harness-cursor","harness-grok","harness-codex","harness-claude","agent-integration","harness-antigravity","direct-agents"]

[[docs]]
page = "website/src/content/docs/docs/agents/goose.md"
parts = ["harness-goose"]

[[docs]]
page = "website/src/content/docs/docs/agents/grok.md"
parts = ["harness-grok","agent-integration","launch-agent-options","session-creation","sessions-lifecycle","sessions-restart","session-view","harness-custom","agent-cli-launch"]

[[docs]]
page = "website/src/content/docs/docs/agents/index.mdx"
parts = ["launch-agent-options","sessions-restart","session-status-row","agent-integration","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-opencode","harness-custom","harness-shells","direct-agents"]

[[docs]]
page = "website/src/content/docs/docs/agents/muse.md"
parts = ["harness-muse","launch-agent-options"]

[[docs]]
page = "website/src/content/docs/docs/agents/omp.md"
parts = ["harness-omp","launch-agent-options"]

[[docs]]
page = "website/src/content/docs/docs/agents/opencode.md"
parts = ["harness-opencode","process-cleanup","session-creation","sessions-lifecycle","sessions-restart","launch-agent-options","agent-integration","agent-cli-core","agent-cli-launch"]

[[docs]]
page = "website/src/content/docs/docs/agents/pi.md"
parts = ["harness-pi","launch-agent-options"]

[[docs]]
page = "website/src/content/docs/docs/agents/shells.md"
parts = ["harness-shells"]

[[docs]]
page = "website/src/content/docs/docs/get-started/add-a-remote-host.mdx"
parts = ["global","hosts-connection","hosts-provisioning","hosts-supported-setup"]

[[docs]]
page = "website/src/content/docs/docs/get-started/first-session.mdx"
parts = ["durability-and-upgrades","session-view","launcher-composer","sessions-restart"]

[[docs]]
page = "website/src/content/docs/docs/get-started/install.md"
parts = ["global","install-local","app-updates"]

[[docs]]
page = "website/src/content/docs/docs/get-started/uninstall.md"
parts = ["hosts-provisioning","install-local"]

[[docs]]
page = "website/src/content/docs/docs/how-it-works/agent-hook-injection.md"
parts = ["sessions-restart","agent-integration","agent-cli-core","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-opencode","harness-custom","harness-shells","direct-agents"]

[[docs]]
page = "website/src/content/docs/docs/how-it-works/security-model.md"
parts = ["global","security","direct-agents","open-url-and-tunnels","environments-credentials","durability-and-upgrades","voice-dictation"]

[[docs]]
page = "website/src/content/docs/docs/how-it-works/the-pieces.md"
parts = ["global","hosts-supported-setup","helm-connection","direct-agents"]

[[docs]]
page = "website/src/content/docs/docs/how-it-works/what-survives-what.md"
parts = ["global","durability-and-upgrades","host-operation-waits","direct-agents","environments-containers","voice-dictation"]

[[docs]]
page = "website/src/content/docs/docs/index.mdx"
parts = ["global","feedback-announcements-help"]

[[docs]]
page = "website/src/content/docs/docs/using/approve-agent-requests.md"
parts = ["launch-agent-options","open-url-and-tunnels","agent-cli-core","agent-cli-approvals","agent-cli-launch","agent-cli-environments","harness-cursor","harness-grok","harness-custom","keyboard-focus"]

[[docs]]
page = "website/src/content/docs/docs/using/keyboard-shortcuts.mdx"
parts = ["launcher-composer","templates-quick-launch","terminal-core","terminal-links","terminal-tabs","keyboard-focus","desktop-chrome-and-ui","sessions-delete","destructive-consent","attachments","direct-agents","voice-dictation"]

[[docs]]
page = "website/src/content/docs/docs/using/launch-templates.mdx"
parts = ["templates","templates-quick-launch","launcher-flow","agent-cli-launch","environments-sandbox-sessions","harness-cursor","harness-grok"]

[[docs]]
page = "website/src/content/docs/docs/using/manage-hosts.mdx"
parts = ["hosts-connection","hosts-provisioning","hosts-ui","tensorlake-hosts","destructive-consent","environments-credentials","environments-sandbox-sessions","environments-containers","harness-claude"]

[[docs]]
page = "website/src/content/docs/docs/using/send-feedback.md"
parts = ["feedback-announcements-help"]

[[docs]]
page = "website/src/content/docs/docs/using/session-list.mdx"
parts = ["hosts-ui","sessions-lifecycle","sessions-delete","destructive-consent","checkouts-trash","session-list","session-status-row","notifications-alerts","notifications-notices","terminal-links","desktop-chrome-and-ui","templates-quick-launch","direct-agents","harness-codex","harness-antigravity","harness-cursor","harness-grok","agent-integration"]

[[docs]]
page = "website/src/content/docs/docs/using/settings.md"
parts = ["hosts-provisioning","tensorlake-hosts","environments-recipes","environments-credentials","environments-containers","app-updates","destructive-consent","sessions-delete","checkouts","notifications-alerts","terminal-links","file-links","desktop-chrome-and-ui","settings-and-preferences","direct-agents","harness-claude","harness-codex","harness-antigravity","harness-grok","agent-integration","open-url-and-tunnels","durability-and-upgrades","security","keyboard-focus","launcher-flow","launch-agent-options","voice-dictation"]

[[docs]]
page = "website/src/content/docs/docs/using/start-a-session.mdx"
parts = ["launcher-composer","launcher-flow","launch-agent-options","session-creation","checkouts","direct-agents","harness-claude","harness-antigravity","harness-cursor","harness-grok","harness-codex","hosts-connection","environments-sandbox-sessions","environments-containers"]

[[docs]]
page = "website/src/content/docs/docs/using/stop-restart-resume.mdx"
parts = ["environments-sandbox-sessions","durability-and-upgrades","sessions-lifecycle","session-list","sessions-restart","sessions-delete","destructive-consent","process-cleanup","environments-containers","terminal-tabs","direct-agents","harness-codex","session-view","harness-cursor","harness-grok"]

[[docs]]
page = "website/src/content/docs/docs/using/tensorlake-sandboxes.md"
parts = ["tensorlake-hosts","environments-recipes","environments-credentials","environments-sandbox-sessions","agent-cli-environments","durability-and-upgrades","harness-codex","harness-claude"]

[[docs]]
page = "website/src/content/docs/docs/using/update-and-uninstall.md"
parts = ["install-local","app-updates"]

[[docs]]
page = "website/src/content/docs/docs/using/work-in-a-session.mdx"
parts = ["session-view","terminal-core","terminal-tabs","keyboard-focus","terminal-links","file-links","open-url-and-tunnels","attachments","helm-connection","sessions-delete","destructive-consent","direct-agents","harness-codex","harness-antigravity","checkouts","voice-dictation"]

[[bookkeeping]]
path = "website/docs-notes.d/"
reason = "optional gotcha and context notes left by code or spec PRs for the next dedicated docs refresh; their content is no rule and not site prose, and the code change they describe routes on its own"

[[bookkeeping]]
path = "website/src/release-notes/"
reason = "per-release lists of which highlighted entry shows which screenshot on the Release notes page and in the app's What's new dialog: an editorial choice the release-notes procedure (website/.agents/release-notes.md) governs and R-T9XA9 freezes once published; no dependency, product part or shared contract limits which entries get one, and the generator that reads them routes on its own"
+++

# Website: the feedback endpoint and the highlights feed

The website module is the docs site, the release-notes pages and the feedback endpoint, the Vercel function at
`https://farhelm.io/api/feedback` that turns the app's feedback into GitHub issues. Its consumers are the helm, which
forwards the app's feedback there, every released app that may still send to it, and the installed Mac app, which reads
its upgrade highlights from `https://farhelm.io/whats-new.json`. The docs pages are mapped to the product parts they
document in the front matter above. `docs/feedback-endpoint.md` is the maintainer's setup and operations procedure for
the endpoint.

## Summary

**The request**

- R-SESW6: Feedback caps are shared by UI and helm: message at most 4,000 characters and not empty or whitespace-only,
  contact at most 200, version and OS not empty and free of control characters (at most 64 and 128 characters), surface
  exactly `desktop` or `web`.
- R-XSTT3: Feedback limits count the text as sent; nothing is trimmed in transit.
- R-MAB00: Feedback characters are Unicode code points, counted alike by the UI, the helm and the endpoint.
- R-G4DBH: Feedback "whitespace" means the Unicode `White_Space` property in Rust and JavaScript alike, not either
  language's trim.
- R-Z0JSQ: The endpoint keeps accepting these fields while any released app sends them, and ignores unknown fields.

**The endpoint's answers**

- R-VW1AE: The feedback endpoint accepts only an `application/json` body.
- R-FAPWT: The endpoint caps the raw body at 64 KiB (above any submission the app accepts) and enforces the field caps
  again as the public boundary.
- R-SAEF0: Each accepted feedback becomes one private GitHub issue titled `Feedback:` plus the message's first non-blank
  line, trimmed and shortened; each field in its body sits in a fence no backtick run in that field can close.
- R-76EWW: The helm posts feedback to `https://farhelm.io/api/feedback` with a 15 s timeout; the endpoint bounds its
  GitHub call at 10 s so it answers first.
- R-37910: A feedback send that times out at the helm after GitHub created the issue can be retried into a duplicate
  issue (accepted).

**The highlights feed**

- R-8TCMX: The website generates version 1 of the whats-new.json feed from finalized changelog sections.

## Rules

### R-SESW6: Shared caps

The request type and its caps live in `farhelm-proto` (`crates/farhelm-proto/src/feedback.rs`), shared by the UI and the
helm, so both enforce the same numbers: a message of at most 4,000 characters that is not empty or whitespace-only; a
contact of at most 200 characters; machine-written version and operating-system strings that are not empty, hold no
control characters, and are at most 64 and 128 characters respectively; and a surface of exactly `desktop` or `web`. The
endpoint enforces the same caps (R-FAPWT).

enforced_by: test:crates/farhelm-proto/src/feedback.rs::enforces_each_cap_in_code_points,
test:website/feedback-tests/handler.test.js::each field's contract is enforced

### R-XSTT3: Limits count what is sent

enforced_by: review

### R-MAB00: Characters are code points

Rust counts with `chars().count()`, JavaScript with `[...text].length`.

enforced_by: test:crates/farhelm-proto/src/feedback.rs::enforces_each_cap_in_code_points,
test:website/feedback-tests/handler.test.js::counting characters as code points

### R-G4DBH: Whitespace is White_Space

Rust's `char::is_whitespace` and JavaScript's `/^\p{White_Space}*$/u` both test the Unicode `White_Space` property.

Why: Rust's `str::trim` and JavaScript's `String.prototype.trim` disagree on what whitespace is.

enforced_by: test:crates/farhelm-proto/src/feedback.rs::blank_means_unicode_white_space_only,
test:website/feedback-tests/handler.test.js::whitespace is the Unicode White_Space property

### R-Z0JSQ: Old fields stay, new fields are ignored

The endpoint accepts these fields for as long as any released app sends them and ignores fields it does not know, so
later releases can add fields without breaking older ones.

enforced_by: test:website/feedback-tests/handler.test.js::and unknown fields are ignored, review

### R-VW1AE: JSON only

Why: a browser posts a "simple" content type such as text/plain cross-origin without a preflight, which would let any
web page make its visitors send feedback from as many IP addresses as it has visitors.

enforced_by: test:website/feedback-tests/handler.test.js::only application/json is accepted

### R-FAPWT: The body cap

The 64 KiB cap is above the largest submission the field caps allow even fully JSON-escaped (about 52 KiB), so a
submission the app accepts is never refused for size. The endpoint enforces the same field caps again because it is the
public boundary.

enforced_by: test:website/feedback-tests/handler.test.js::the body cap admits the largest submission the field caps
allow, test:website/feedback-tests/handler.test.js::each field's contract is enforced

### R-SAEF0: One fenced issue per submission

The endpoint creates one issue per accepted submission in a private GitHub repository. The title is `Feedback:` and the
message's first non-blank line, trimmed and shortened, as plain text. The body holds the message, the contact and the
version, surface and operating system, each inside a code fence longer than any run of backticks in its text, so no
field can close its fence early and none of them renders as Markdown or pings anyone with an `@` mention.

enforced_by: test:website/feedback-tests/handler.test.js::a valid submission files exactly one issue,
test:website/feedback-tests/handler.test.js::user text cannot close its fence,
test:website/feedback-tests/handler.test.js::the title is the first non-blank line

### R-76EWW: Timeouts

enforced_by: test:crates/farhelm-helm/src/feedback.rs::a_stalled_endpoint_times_out_as_a_502,
test:website/feedback-tests/handler.test.js::the real GitHub client posts the issue with the token, review

### R-37910: A retry can duplicate an issue

enforced_by: review

### R-8TCMX: The highlights feed

The feed is a boundary between the website and the app: the desktop app's reader accepts only `formatVersion` 1.

enforced_by: test:website/scripts/release-notes.test.mjs::exports finalized highlights and counts every change in
releases whose fold omits the highlights
