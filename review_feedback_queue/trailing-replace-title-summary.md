# Lifecycle summary promises the old title even when an agent sets a new one

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The lifecycle rule tells callers to expect the same session name. A copied launch can have a different name, which
matters when identifying a replacement after a lost answer.

## Details

R-FHFW5 (“same host, directory and title”, detail at CONTRACT/sessions-lifecycle.md:620-625) sits beside R-QK6P5
expressly including agent copies. Compare CONTRACT/agent-cli-launch.md:93-99 and
crates/farhelm-helm/src/agent_requests.rs:3374-3393,3452. Even a title alone preserves copy mode and changes the title.
Qualify the lifecycle summary for --title and templates, referring to R-NSDWM for agent behavior and R-FEC0R for the
directory qualification.

Suggested bucket: other, incorrect specification only. Confidence: confirmed by source.

Possible cover: R-VXX1F separately allows the app's edited Replace.

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review request/f3.
