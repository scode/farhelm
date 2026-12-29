# Ignoring a Codex echo can lose Restart eligibility, prompt receipt and a simultaneous model confirmation

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

Farhelm can say an echoed prompt may not have arrived, withhold Restart for a first conversation and lose a model choice
sent with it when the permission reply is lost.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l4 at `crates/farhelm-supervisor/src/direct_agent/codex/input.rs:688`.

Correcting the prior revision whose detail inadvertently contained the l5 lead. Merge model/l14 here. In
crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:3022-3028 (R-ACCKR) makes the matching root echo proof of a
start read. codex.rs:873-875 forwards it but codex/input.rs:688-699 skips the match when permissions are dispatched,
including :632-657. runtime.rs:2791-2794 receives no read. On a gap codex.rs:1313-1321 fails the run and
runtime.rs:2971-2975 immediately settles it. prompts.rs:79-80,184-192 and runtime.rs:1893-1898,1978-1981 classify the
sent prompt as uncertain. The first turn on a fresh root (codex/open.rs:200,308) misses confirmation, so
codex.rs:1581-1596 withholds capture and plain Restart (INTERNALS.md:331,656-674, CONTRACT/harness-codex.md:143-146).
CONTRACT.md:1860-1863 treats the echo as acceptance for model verification. Even a matching report needs acceptance at
codex/settings.rs:720-745, but :1004-1015 never runs on this echo. Failure discards the pair at codex.rs:631 and
codex/settings.rs:788-797. Compare codex/tests.rs:284-306 which only checks permission evidence and
codex/tests/switch.rs:10-35 which uses a normal reply. Separate validated prompt receipt and switch verification from
permission confirmation, retaining the RPC for permission and Stop, preserving correlation through adoption. Discovery
adds a fix constraint: codex/input.rs:1137-1143 currently requires an open record for the saved submission. Marking it
read alone would break adoption. Split the outstanding policy correlation from that submission or update adoption
consistently. Check first-turn capture, prompt settlement and model persistence after the echo and gap.

Reviewer priority — high, loss of the normal way to continue a conversation on rare reply loss. No established loss of
stored work. Confidence: confirmed by source only.

Possible overlap — model/l14 is the same cause. R-3CZP5 at CONTRACT.md:2305-2310 withholds permission confirmation
independently.

Review model/l14 at `crates/farhelm-supervisor/src/direct_agent/codex/input.rs:686–699`.

crates/farhelm-supervisor/src/direct_agent/codex/input.rs:686–699 The combined turn at 502–508 sets dispatched. The new
check skips the whole echo path, leaving model acceptance at 657 waiting for the RPC reply even when the root message
matches. codex/settings.rs:1004–1015 only starts verification on that path through accept_switch. Compare
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1860–1863 and 3022–3024 with 2305–2309. Waiting for the reply for
permission evidence is required, but the model still requires verification at first proof. The user can see Checking
longer and an intervening successor can turn a check into an unverified switch. codex/tests/switch.rs:10–36 supplies the
reply first. Cover the matching echo first, keeping the permission RPC outstanding while beginning model verification
once. If both are meant to wait, reconcile the two contracts. Revision: The root userMessage handler in
crates/farhelm-supervisor/src/direct_agent/codex.rs:873–875 reaches the guard after codex/policy.rs:503–507 sets
dispatched. Even an early settings report cannot settle this pair until sent.accepted (codex/settings.rs:720–744).
codex/tests.rs:280–306 checks an echo with only the permission change and leaves the combined model case uncovered.

Reviewer priority — other, delayed model confirmation on a combined turn Confidence: confirmed by source inspection
only. Revision: codex/l4 covers this exact guard and the same missing accept_switch at input.rs:632–657,686–699. Merge
the model contract and test citations into that broader prompt receipt and Restart record. Its latest detail in the
reviewed log is still a short investigation note despite the finding type.

Possible overlap — codex/l4. R-3CZP5 requires the permission reply, without explicitly making an exception to R-A6JEC
for the model.
