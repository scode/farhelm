# A reconnect that discovers two discarded messages together omits the combined prompt and file counts

Reviewed commit: bd48358c9cc993da752c4446f8fe9bd45ee588b6

## TLDR

After a lost connection, several messages discarded together can get individual warnings without the promised total
number of messages and files to check.

## Details

Review messages-10/l6 at bd48358c9cc993da752c4446f8fe9bd45ee588b6

Static analysis of crates/farhelm-supervisor/src/direct_agent/runtime.rs:6799-6836. A second split-turn prompt can be
assigned and checkpointed while the previous input is outstanding. A discard acknowledgement for the first can arrive
during the checkpoint (7038-41,6785,3156-61), after the body was captured. This frees the sole input slot
(hosts/agent_client.rs:176-191). The same flush can send the second prompt before another checkpoint. With stdin closed
the host accepts and discards it immediately (crates/agent-host/CONTRACT.md:702-704). A disconnect before saving those
outcomes leaves both positions accepted but unwritten. At adoption runtime.rs:2946-2988 gathers the losses together but
reports each separately via 3030-34 and 2053-76. prompts.rs:442-455 starts a new counter each time, so 407-418 never
adds the total R-ATSYP and R-ACCKR require. Only the private Restart read sets the shared accumulator at
runtime.rs:6203. Check the two accepted positions against the previous checkpoint and aggregate newly lost prompts
during one reconciliation, preserving each warning and list order.

Suggested bucket: other, diagnostic omission with individual messages still recoverable. Confidence: likely, depends on
the first acknowledgement being processed while waiting for the checkpoint and the second send being admitted on that
same connection.

Possible coverage: none

Revision: Confirmed the input-slot premise in
crates/farhelm-supervisor/src/hosts/agent_client.rs:176-200,406-420,424-447. The checkpoint drives incoming
acknowledgements and clears the slot before returning. runtime.rs:6812-18,6874-6905 can hand off the next assigned ACP
prompt without checking urgency again. Confidence: confirmed by source, no execution.
