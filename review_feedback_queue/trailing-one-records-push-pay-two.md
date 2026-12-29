# One records push can pay for two host lookups and lose its machine attribution on retry

Reviewed commit: 898326a6fe487101fd8163479bc446f3a873c01b

## TLDR

A delayed push can lose the machine name it already found, leaving status tooling without the location of that executor.
A hung lookup also costs up to six seconds instead of three.

## Details

Review agent-4/l7 at 898326a6fe487101fd8163479bc446f3a873c01b

xtask/src/records/mod.rs:159-162 wraps push_command in second_try. retry.rs:111-135 calls that command twice on
temporary failure, so mod.rs:250-259 runs host::detect twice despite its explicit once-per-push guarantee. For example a
stalled initial branch listing after a successful host lookup, followed by a lookup timeout on the second attempt and a
successful push, yields no Host trailer at clone.rs:1221-1230. host.rs:3-18,30-32 explains how status uses it and why
the timeout matters. xtask/tests/records.rs:1047-1094 covers only quick retries. Cache the optional lookup result across
both attempts, lazily after slot checks. This applies even with unchanged files and no prior commit sent. Static
analysis only.

Suggested bucket: other, maintainer tooling. Confidence: confirmed by source.

Possible coverage: host.rs:11-15 allows missing attribution on a failed lookup, but mod.rs:250-251 explicitly requires
one lookup per push.
