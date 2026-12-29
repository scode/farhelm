# The remote Update test cannot tell whether the new binary replaced the old one

Reviewed commit: eab333594a3a924893cb8120c591995d5fd6f1df

## TLDR

A remote Update that reports installation but keeps running the old build could pass the test.

## Details

Review lifecycle-1/l6 at eab333594a3a924893cb8120c591995d5fd6f1df strengthened the test in provisioning.rs, since moved.

crates/farhelm/tests/provisioning_real.rs:1101–1103 only appends inert bytes. Lines 1141–1162 assert reported step
completion remotely and actual contents only locally. Lines 1165–1175 check a new connection and working session, which
the original executable can also serve. The step checks catch explicit skips but cannot show what landed as claimed.
Compare the installed file's digest independently on the remote fixture or use a distinguishable build. Check against
R-K532M and R-GK76R.

Suggested bucket: other, test coverage only. Confidence: confirmed from source, no production failure alleged.

Possible coverage: none.
