# A new conversation can inherit an unrelated step's details from before the handshake

Reviewed commit: 86970f9212de0c5101504c4c2c65b3b3e1d0772e

## TLDR

A fresh session's first step can display an earlier edit that arrived before any conversation was requested. A
subsequent permission request can show that unrelated edit too.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l16` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:2065`.

Source only. During initialization crates/farhelm-supervisor/src/direct_agent/acp.rs:5315-5325,4585-4607 accepts tool
starts before a session ID exists. At 1903-1908,5030-5040 losses there do not invalidate actions, appropriately outside
a live conversation. Yet 2065-2096,2150-2175,2300 keeps those calls for session/new. A real first start under the same
agent ID with a title alone now merges against this unrelated body at 4806-4841,4915-4923 and a subsequent ask inherits
it at 4185-4200. Prior to #6270 a start reset omitted fields. acp/tests.rs:13463-13485 even supplies starts during
initialize in its eviction case but checks only an unseen ID. Ignore pre-conversation tool reports or retire them before
opening. No named conversation, foreign permission answer or failed resume is necessary.

Suggested bucket: other, misleading details for out-of-order output.

Confidence: confirmed by source for the ordering. No established route through a shipped agent or evidence of loss of
work.

Possible cover: R-2G0T3 says the live conversation begins at its opening request and only a repeated start retains
omitted fields. It does not accept carrying prior actions into a fresh conversation.

Proposed drop: none
