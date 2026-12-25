# Process reads: internals

Rules for changing how the hook collects its ancestry and how the OMP corridor reads a launch. The collection code runs
inside the hook process (through `crates/farhelm-supervisor/src/hook_report.rs`), long before the supervisor sees the
report, so its limits decide what evidence admission can ever have.

## Summary

- R-3M9FH: The hook collects its ancestry at report time within fixed budgets: 64 `Running` edges, 64 KiB argv per
  process, 1 MiB per walk, with over-budget or truncated argv recorded as missing (list in detail).
- R-E424H: Collection climbs until the ancestry ends, a process is unreadable or a budget runs out, records why, then
  re-reads every edge and image and cuts the chain below the first one that changed.
- R-FJ9PW: OMP attribution skips exactly the wrapper-prefix word count before classifying the agent program, without
  relaxing its process proof.

## Rules

### R-3M9FH: Collection budgets

Collection runs in the hook, when it makes its report: from the hook itself upwards, at most 64 `Running` edges, with
the hook's own start token verified first. Each edge captures its image (an unreadable image ends collection there; the
edge is kept, with an empty image, only when its command line is a terminal host's, whose program file an update may
have replaced, since R-T2GB1 can need it) and its argv as optional evidence: the /proc exe link plus a bounded
NUL-separated cmdline on Linux, a bounded `KERN_PROCARGS2` argv reader on macOS, 64 KiB per process and 1 MiB per walk.
Over-budget or truncated argv is recorded as missing rather than prefix-matched. Collection also captures the working
directory of Bun and Node processes, whose relative entry spelling OMP attribution resolves.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::only_a_host_keeps_its_link_when_its_image_cannot_be_read,
test:crates/farhelm-supervisor/src/procs.rs::collection_starts_at_the_live_reporter_and_climbs,
test:crates/farhelm-supervisor/src/procs.rs::procargs2_argv_parsing_refuses_truncation_and_over_budget_reads,
test:crates/farhelm-supervisor/src/procs.rs::cmdline_bytes_over_budget_or_unterminated_are_refused,
test:crates/farhelm-supervisor/src/procs.rs::the_omp_corridor_reads_the_recorded_working_directory, review

### R-E424H: Where collection stops, and the re-read

Collection does not know the terminal, so it climbs until the ancestry ends, a process cannot be read, or a budget runs
out, and notes why it stopped. Every edge and image is then re-read, and the chain is cut below the first one that
changed (an exec between observation and re-read).

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_link_that_changed_cuts_the_chain_below_it,
test:crates/farhelm-supervisor/src/procs.rs::collection_starts_at_the_live_reporter_and_climbs

### R-FJ9PW: OMP and the wrapper prefix

When a launch carries a wrapper prefix, OMP attribution skips exactly that many words before classifying the agent
program, and its process proof stays as strict as without a prefix.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_launch_provenance_skips_a_structured_wrapper_prefix, review
