# Linux uninstall can suggest removing a stale lock without checking who owns it

Reviewed commit: b4b4df8ccdc3d29c68b880e72025277ce953aaae

## TLDR

Someone trying to unblock Linux uninstall can be told to remove a folder belonging to another program after checking
only that a recorded process has stopped.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review lifecycle/l2 at `crates/farhelm/src/uninstall/locks.rs:104-125`.

Change b4b4df8ccdc3d29c68b880e72025277ce953aaae revised the manual deletion contract and advice. The no-journal refusal
predates the range at 6551db148c9fe44ad0125d55eba7a14b752ebafe.

Source inspection at 9fd2195358b3c2256cf3d5051a9393393a733b61. Under crates/farhelm/src/, main.rs:2119 routes to
uninstall.rs:110,182-213,458. After confirmation or --yes a valid flat installation attempts to take the lock.
uninstall/ownership.rs:112-179 verifies the receipt and program but establishes no ownership for the lock. Trace an
existing lock without a journal at uninstall/locks.rs:85-88,104-125. The normal message says “once the recorded process
is not running, remove the lock with `rm -f {pid} && rmdir {dir}`, then retry uninstall”. This removes the pid file and
can remove the directory only if empty. When the path cannot be printed as a command (uninstall/ownership.rs:537-540),
the fallback says “Once the recorded process is not running, remove that lock folder by hand, then retry uninstall.” A
stale pid in an unrelated folder can satisfy that condition. Neither instruction requires checking that the item belongs
to this installation or that no install or update is running. Nothing is automatically removed. Compare the journal
branch at uninstall/locks.rs:98-103 and receipt refusal at uninstall/ownership.rs:235-242. Both call
uninstall/ownership.rs:251-275, which says “Delete each item only if it belongs to this Farhelm installation and no
install or update is running. Leave unrelated files and folders alone” or “Delete it only if” for one item. See
uninstall/locks.rs:492-513. Apply the same conditions to both no-journal messages before suggesting cleanup. Extend
uninstall/locks.rs:415-445,452-482 beyond command quoting and manual fallback to require these conditions. Revision: The
independent drop check returned AMBIGUOUS. This supersedes the earlier drop proposal. I still distinguish advice ending
“then retry uninstall” from instructions to remove the installation manually. However,
CONTRACT/install-local.md:98-102,495-500 names the lock and applies the check to each neighbor without clearly excluding
manual cleanup before retry. Retain for triage. An explicit scope decision on retry cleanup would settle the
interpretation.

Reviewer priority — highest. Following the manual folder instruction can remove unrelated user-owned contents. The
ordinary command can remove an unrelated pid file but cannot remove a nonempty directory. Confidence: confirmed wording
and routing by source only. Contract scope remains uncertain. No execution or observed loss.

Possible overlap — CONTRACT/install-local.md:495-506 R-K6457 says “On Linux, manual removal advice tells the user to
delete only the invoked `farhelm` program outright.” R-4MCFN at :814-824 says “A lock already held, or a plan that
changed since confirmation (including a different app put at the same place), refuses with nothing removed.” The refusal
itself complies with this latter rule. Neither expressly accepts directing the user to remove unrelated items.
