# pre_exec closure in host_process test allocates via io::Error::other, violating async-signal-safety

Reviewed commit: 00f9bc41dd9344fc5f9d163b9bce70b02a40f435

## TLDR

In an agent-host process test, the guard that rejects an already-open file descriptor before exec allocates memory
inside a post-fork pre_exec hook, which violates Unix async-signal-safety and can deadlock if the test binary runs
multi-threaded, while also dropping the custom error message across the fork/exec error pipe.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### pre_exec closure in host_process test allocates via io::Error::other, violating async-signal-safety

Reviewer record `direct-agent-test-gaps/f1` (finding, log line 1); location:
`crates/agent-host/tests/host_process.rs:451`.

Reviewed commit: 00f9bc41dd9344fc5f9d163b9bce70b02a40f435 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: In an agent-host process test, the guard that rejects an already-open file descriptor
before exec allocates memory inside a post-fork pre_exec hook, which violates Unix async-signal-safety and can deadlock
if the test binary runs multi-threaded, while also dropping the custom error message across the fork/exec error pipe.
Details: At crates/agent-host/tests/host_process.rs:447-458 (commit 00f9bc41dd9344fc5f9d163b9bce70b02a40f435 / tip
eb65f30ac97ace103892d916d4adaabb1ef9858b), `descriptors_are_not_inherited_and_the_host_does_not_pin_a_directory`
installs an `unsafe { command.pre_exec(...) }` closure with the safety comment
`// SAFETY: fcntl and dup2 are async-signal-safe.` Inside the closure:

```rust
if libc::fcntl(target, libc::F_GETFD) != -1 {
    return Err(std::io::Error::other("the dup2 target is already open"));
}
```

`std::io::Error::other(...)` heap-allocates (`Box::new` for the error and `Custom` payload), which is not
async-signal-safe after `fork()` and contradicts both Rust's `CommandExt::pre_exec` safety contract and the local
`// SAFETY:` comment. While `crates/agent-host/INTERNALS.md` (R-1JM4B) runs the suite single-threaded under libtest (and
nextest isolates each test), running plain `cargo test` runs tests concurrently in one multi-threaded process, where
hitting this branch can deadlock on the allocator lock. In addition, Unix `CommandExt::pre_exec` only transports OS
error numbers (or an error kind without the custom string) over the exec-failure pipe, so the string
`"the dup2 target is already open"` is not preserved to the parent. Fix: return a non-allocating
`std::io::Error::from_raw_os_error(libc::EEXIST)` (or `libc::EBUSY`) inside `pre_exec`, and add context on the
`.spawn().expect(...)` call in the parent.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-test-gaps/f1` (finding), group `direct-agent-test-gaps`, findings log line 1
