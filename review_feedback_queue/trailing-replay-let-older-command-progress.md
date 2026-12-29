# Replay can let an older command’s progress suppress the warning for an unread prompt

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

After reconnecting, a background command can make Farhelm think the agent read a new message. If the agent then exits,
the user misses the delivery warning and the separate recoverable copy.

## Details

Review messages-5/l1 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

Under crates/farhelm-supervisor/src/direct_agent/, runtime.rs:6390–6418 reconciles writes before replay. At 2946–2963 a
checkpoint with a pending write and no known calls gets the host's write confirmation. acp.rs:6287–6303 freezes alone
using just those checkpoint calls. A background tool start journaled after the checkpoint but before the write can
replay at 5719–5759. Its line cannot count directly (1159–1160), but it installs a running call. A progress update for
that same call beyond the replay boundary passes 5743–5751 and 3833–3841, marking the new message read at
runtime.rs:2581. Exit only lists open entries (runtime.rs:1847,2092–2094). Compare runtime/tests.rs:1490 and 1512, which
separately cover a prior command and replay. Invalidate the alone inference when the pre-write tail reveals a running
command, including deferred output. Check both cases together.

Suggested bucket: high for misleading delivery and omitted recovery. The original echo can still be available.
Confidence: likely, requires a background command starting between checkpoint and write as allowed by the existing
earlier-work test, with a later update. Source analysis only.

Possible coverage: R-ACCKR accepts already produced live output. Here the qualifying update is produced later by a
command already present in the replay tail.

Revision: Confirmed the driver explicitly supports tool starts with no turn open (acp.rs:6133–6136). start_tool stores
the running flag at 5130–5141 and running_call consults it at 5044–5046 before update_tool can clear it at 5204–5209.
This narrows the unverified premise to the timing of actual agent output.
