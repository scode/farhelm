# On Linux, a refused uninstall tells the user to run an installer that refuses Linux

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Linux machine with an old Farhelm install that was interrupted or lost its record, `farhelm uninstall` refuses and
says to run the installer again. The installer no longer runs on Linux, so the advice leads nowhere.

## Details

Bucket: `other`. The refusal is safe, only its advice cannot work, and it is not established that this version reaches
an affected Linux installation.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-VM2M8` accepts that "the current installer cannot supply that upgrade on Linux", but
that is about releases without uninstall, not about this advice. The filter "Harm whose route is not established in
shipped code" may fit, because no current way to get this version onto such a Linux installation was shown.

Location: `crates/farhelm/src/uninstall/locks.rs:91`

InstallLock is used only for the Linux layout (`crates/farhelm/src/uninstall.rs:368-371`). When the lock folder holds a
journal, its only advice is to re-run the installer, 'which restores the previous installation from the interrupted
run's journal' (`crates/farhelm/src/uninstall/locks.rs:91-95`). `repair_refusal`
(`crates/farhelm/src/uninstall/ownership.rs:190-195`) and the digest mismatch (`ownership.rs:342`) say the same for a
missing, malformed or outdated Linux record. `scripts/install.sh:715-724` exits with 'This installer only supports macOS
for now.' before any download or change, since commit 67fa2e454 (2026-10-03). R-K6457 asks for an actionable refusal;
R-T36TS wants the named command to finish or restore; R-0SAFR rules out states no documented command recovers from. Fix:
on Linux, give by-hand removal steps instead.

Route limit: this needs an installer-made Linux installation whose farhelm is this version. The current installer cannot
make one; only a saved copy of a Linux-capable installer could, and I did not establish that such a copy still finds
current releases. Without that, only already shipped binaries print this text.

Reviewer's suggested bucket: other. Confidence: confirmed for the text and the installer's refusal; the route is likely,
unverified as above.

Possible cover: R-VM2M8 accepts that 'the current installer cannot supply that upgrade on Linux'; that is about releases
without uninstall, not about this advice.
