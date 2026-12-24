# Prerelease versions of Grok 2 are refused although the rule accepts any 2.x version

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone who runs a prerelease of Grok 2, such as 2.1.0-beta.1, cannot start or restart Grok sessions in Farhelm. The
error says Farhelm could not verify Grok 2.x and explains how to upgrade from 1.x, although `grok --version` shows a 2.x
version.

## Details

Bucket: `other`. Refuses safely, affects one agent, and only users of a prerelease. That such releases exist is not
established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-launch-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md, 'Harm whose route is not established in shipped code', matches the user-visible
harm if nobody shows that Grok 2 ships such versions, but the mismatch between code and rule is confirmed. 'Rare edge
cases in harnesses without first-class support' does not cover sessions that fail to launch.

Location: `crates/farhelm-supervisor/src/launch.rs:2227`

R-XQKAZ (crates/farhelm-supervisor/src/launch/CONTRACT.md:61-63) says 'Refuse unless the version starts with `2.`'.
is_grok_build_2 (launch.rs:2227-2248) requires exactly three dot-separated parts, first '2', the other two all ASCII
digits, and no fourth part. '2.1.0-beta.1' splits into 2,1,0-beta,1 and is refused; '2.1.0-rc1', '2.1.0+build5' and
'2.1' are refused too. All of them start with '2.'. Reached by every unwrapped structured Grok launch through
shim_grok_version_ok (launch.rs:2305, called at 1582) and before Restart through grok_restart_version_ok (2273, called
from service/core/host_launch.rs:439). The unit test grok_version_uses_the_active_release_only (launch.rs:5907-5925)
pins refusal of '2.1.1unknown' and '2.1.' but has no prerelease case, so nothing records that refusing prereleases is
intended; code and rule text disagree either way. The refusal happens before anything is stopped on Restart, so no work
is lost. A wrapper prefix or a declared command skips the check and is a workaround. Verify: call is_grok_build_2 with
b"grok 2.1.0-beta.1\n". Fix: accept a semver prerelease/build suffix after three numeric parts, or change R-XQKAZ to say
only plain x.y.z releases are accepted.

Confidence: likely; the mismatch between rule and code is confirmed from source, the unverified premise is that the
unified Grok CLI ships builds whose version carries such a suffix.

possible_cover: none known. R-RW2D3 (CONTRACT/agent-integration.md) calls partial Grok integration 'not worth raising in
code review', but its Exceptions paragraph says the allowance 'does not cover ... a session that fails to launch or
run', so it does not cover this. R-J5SR4 (support window) has no detail text about it.
