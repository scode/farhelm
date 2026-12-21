+++
summary = "The only process-table reader (Linux /proc, macOS sysctl): snapshot, one pid, exec-time environ, start identity as an opaque token; plus the attribution corridors (positional default, Grok backend ownership proof, OMP launch-shape proof)."
depends = ["crates/farhelm-proto","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/launch"]
implements_rules = ["R-AM9XZ"]
implements = ["process-cleanup","sessions-restart","harness-claude","harness-muse","harness-grok","harness-omp","harness-codex","harness-custom","harness-antigravity"]

[[owns]]
path = "crates/farhelm-supervisor/src/procs.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Process reads and report chains

What callers of the process-table reader may rely on when they turn a conversation report's process ancestry into
evidence. Conversation capture (`crates/farhelm-supervisor/src/service/capture`) decides what that evidence proves; this
module only says which chain it is.

## Summary

- R-T2GB1: The hook records its own ancestry when it reports, and the supervisor anchors that chain at the session's
  current terminal root process and cuts it there; the chain must be one unbroken parent line within the depth and argv
  budgets.

## Rules

### R-T2GB1: A report's chain is anchored at the terminal root

The hook records its own process ancestry when it makes a report (collection, R-3M9FH). Anchoring runs in the
supervisor, when it applies the report: the chain must contain the session's current terminal root process (its terminal
host's child), by pid and start token pinned while that process ran, and by pid alone for a child that had already
exited when its host was adopted (`procs::TerminalAnchor`), and the chain is cut there. It must be one unbroken line of
parents within the depth and argv budgets, re-checked here because by now the chain is file input.

Why: the chain arrives as file input, so the supervisor cannot trust the hook's own checks; and since every launch runs
a new root process, the anchor is what ties a report to its launch.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::anchoring_keeps_the_chain_up_to_the_launch_root,
test:crates/farhelm-supervisor/src/procs.rs::anchoring_refuses_a_broken_or_looping_chain,
test:crates/farhelm-supervisor/src/procs.rs::the_argv_budget_covers_only_the_anchored_slice,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_agents_hook_anchor_is_its_child,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_report_from_an_earlier_launch_is_discarded
