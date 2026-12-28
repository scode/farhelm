# Trailing code review checkpoint

Last reviewed commit: `4ef2ac63c64b516487d49fa5fc4c1cd44dff5372`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through 4ef2ac63

The review covers `a0074f6bfa0191327f5153bc9e35a56e26375e58..4ef2ac63c64b516487d49fa5fc4c1cd44dff5372`. The 313 whole
commits cost 99,924 lines, counting additions and deletions per commit across all paths with rename detection. The next
commit, `1ae68abc72b7ceb3dcb8c9582fd07b29d2235cd2`, would bring that to 100,067. The 100,000-line limit determines where
to resume, even though main has moved on.

170 commits touched the review scope. Of 2,522 path occurrences, 824 were product code or tests, 346 module
specifications, 43 executable tools or configuration and one shipped notice. The remaining 1,308 were workflow metadata,
historical records, prose or static illustrations. The inventory gives the reason per path. A private adaptation of the
review script pinned the cutoff separately from the checkpoint on main and used Codex for the reviewers.

All 30 reviewers used `gpt-6.3-astra` at medium effort. The final delivery audits cover 98,457 patch lines including
headers and context (5,278,311 bytes). Two clipped reads received no credit. Complete reads cover the assigned ranges.
The only unrecognized events were configuration updates. There were no unread ranges or outstanding interface questions.
This was source and contract review without runtime reproductions.

The table gives the session, assignment and new distinct findings per discovery pass. A question mark means unverified
after investigation. The reviewers synthesized on turn two. All ended discovery with no new in-scope findings. The last
host-connection pass repeated the Update all finding and the last uninstall pass found only an expressly accepted
logical-host case. There were 90 discovery passes in 157 turns, including seven later recording turns that did no
discovery.

| Group and PRs                                                                                            | Patch lines | Session                              | Turns | New per search            |
| -------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | ------------------------- |
| bulk-actions #6308, #6309, #6310, #6311, #6312, #6313, #6314, #6318                                      |        4652 | 01a2be9f-5764-7062-b441-15656038c7ed |     7 | 2, 1, 0, 1, 0             |
| tabs #6337, #6338, #6339, #6340, #6341, #6315, #6317                                                     |        2329 | 01a2be9f-5919-7e11-b604-5f4d0f755a7e |     6 | 1, 1, 1, 0                |
| recovery #6342, #6343, #6344                                                                             |        3713 | 01a2be9f-5636-70b3-8b98-e85174d366c9 |     6 | 1, 1, 1, 0                |
| templates #6292, #6293, #6294, #6295, #6296, #6297, #6298, #6299                                         |        2675 | 01a2be9f-558e-7e01-aa77-6d3727e2456b |     8 | 2, 1, 1, 1, 0             |
| agent-lifecycle #6358, #6359, #6360                                                                      |        4132 | 01a2be9f-5c53-77e3-85c4-b3be4b0321cb |     6 | 1, 1, 1, 0                |
| agent-setup #6361, #6362, #6363, #6465, #6466, #6467                                                     |        2182 | 01a2be9f-5a8f-7b33-807d-988be39a8983 |     5 | 1, 0                      |
| restart #6364, #6365, #6366, #6367, #6391, #6455, #6456, #6457, #6458, #6468, #6469, #6470, #6471, #6472 |        3074 | 01a2be9f-605d-73c1-8f2b-3c58782a7c8a |     4 | 1, 0                      |
| activity #6372, #6373, #6374, #6375, #6377, #6378                                                        |        3339 | 01a2be9f-58cd-7b21-ad00-af438478159f |     5 | 1, 1, 0                   |
| notifications #6379, #6380, #6381, #6382, #6383                                                          |        2132 | 01a2be9f-76c5-7110-b13f-2159c56e5901 |     3 | 0                         |
| checkouts #6326, #6327, #6328, #6329, #6330, #6331, #6332, #6459                                         |        1988 | 01a2be9f-6d38-75e2-b7d4-2d41a5d9f856 |     4 | 0                         |
| launcher #6322, #6323, #6324, #6336                                                                      |        4266 | 01a2be9f-7c15-7753-be19-09d232920082 |     4 | 1, 0                      |
| launch-confirm #6368, #6369, #6370, #6371, #6440, #6392                                                  |        4385 | 01a2be9f-77ed-7ef3-a566-ae1108f7a76e |     5 | 1, 1, 0                   |
| messages #6301, #6316, #6320, #6325, #6376                                                               |        4555 | 01a2be9f-7d1d-7032-aad2-b8f805756b83 |     7 | 0 + 1?, 1, 2, 1, 0        |
| ssh #6334, #6335, #6345, #6346, #6347, #6348, #6349                                                      |        4771 | 01a2be9f-8740-7d10-ae64-e1ecbe9bebff |     6 | 1, 1, 1, 0                |
| uninstall #6384, #6386, #6387, #6388, #6389, #6390                                                       |        4483 | 01a2be9f-8599-7781-8df5-9bc82d686d35 |     6 | 1, 1, 0                   |
| reconnect #6404, #6405, #6406, #6407, #6408, #6409, #6410                                                |        3095 | 01a2be9f-8c91-7291-a450-43d0b272f7dd |    11 | 1, 1, 1, 1, 1, 1, 1, 1, 0 |
| host-connection #6412                                                                                    |        3403 | 01a2bea4-87ab-7221-b84a-84d9f298b12d |     4 | 2, 0                      |
| hosts #6415, #6416, #6417, #6418, #6420, #6422                                                           |        3730 | 01a2bea4-b5f4-7d53-a54a-3d6448d02d31 |     3 | 0                         |
| host-status #6411, #6424, #6426                                                                          |        2761 | 01a2bea4-8b94-7bf3-9151-c5468e75f53d |     6 | 1, 1, 0                   |
| desktop #6419, #6421, #6423, #6425, #6427, #6428, #6454, #6397, #6398, #6399, #6400                      |        3990 | 01a2bea3-d12d-71b0-b4be-4e4ef81b5dc1 |     4 | 0                         |
| maintenance #6393, #6394, #6414, #6450, #6451, #6452, #6453, #6521, #6429, #6430, #6431                  |        2171 | 01a2bea4-c563-7b31-a827-d1e7b2010e8a |     4 | 1, 0                      |
| release-checks #6395, #6396, #6401, #6402, #6403, #6413                                                  |        1388 | 01a2bea5-413e-70d1-bf30-d6e3d903c533 |     4 | 1, 0                      |
| terminal-tests #6433, #6434, #6435, #6436, #6437, #6438, #6439, #6461, #6462, #6463, #6464               |        2421 | 01a2bea5-9328-77c3-8e8e-819e288a96f1 |     4 | 1, 0                      |
| sandbox-build #6351, #6352, #6353, #6354, #6355, #6356, #6357                                            |        4287 | 01a2bea5-68b8-74c0-a64a-20fd46c11691 |     5 | 1, 0 + 1?, 0              |
| sandbox-keys #6432                                                                                       |        5374 | 01a2bea5-85da-7fa0-bd79-61365e4299c1 |     6 | 1, 1, 0, 0                |
| key-storage #6432                                                                                        |        2967 | 01a2bea7-15bd-7a62-9f89-08a68ce6485f |     8 | 1, 1, 0, 2, 1, 0          |
| key-ui #6432                                                                                             |        2820 | 01a2bea5-d801-7903-a34c-e7de39f54504 |     3 | 0                         |
| transport #6441, #6442, #6443, #6446, #6447, #6448                                                       |        2686 | 01a2bea5-9f42-77c0-9215-50d06489c064 |     7 | 1, 2, 1, 0                |
| host-check #6449                                                                                         |        2820 | 01a2bea5-ef15-7912-a2e7-94d727ac4aeb |     3 | 0                         |
| uploads #6350, #6444, #6445                                                                              |        1868 | 01a2bea7-235e-7a53-a0fb-11a2d8258c00 |     3 | 0                         |

The 272 active reports include 13 duplicates. Of the 259 distinct reports, 248 are supported by source and 11 are
unverified after investigation. These counts precede the recording checks. There were also 390 candidates set aside and
one withdrawal. The withdrawn report combined a Mac-only tunnel action with a Linux shutdown wait. The consolidated log
has no unresolved leads, conflicting decisions or stale records.

The following records document what the reviewers could establish and what evidence would settle the rest.

- `agent-lifecycle/l3` concerns a surviving program on a second Delete. Whether the pinned process survives a hangup
  remains open.
- `checkouts/f1` concerns losing a session record after a reboot. The rule names the gap without explaining why that
  loss is accepted.
- `host-check/l2` needs an automatic update scan to overtake manual admission.
- `host-status/l4` needs recovery before the held Resume reply. `host-status/l9` concerns whether Launch authorizes
  waking a host that still looked connected.
- `messages/l12` depends on the remaining space at maximum zoom.
- `release-checks/l1` depends on a guest staging command outliving the caller.
- `sandbox-build/l9` needs a retry to overtake the pending key write. `sandbox-build/l13` needs a legacy snapshot record
  whose origin is unclear.
- `transport/l2` needs a listed machine without visible deletion progress at the deadline.
- `uninstall/l7` depends on how a service manager reports a moved file.

One coverage reviewer compared 331 records with the queue, filters, known issues, decisions, plans and contracts at
`bcdbb36d44c4704a63acb8475406929d4e65aee2`. The same reviewer completed the routed reading and checked eight revised
records. Later changes inform what to record. They do not extend the reviewed range.

34 independent reviewers checked 162 entries. They agreed with 136, disagreed with nine and found 17 ambiguous. The
original reviewers recorded eight revised findings, including the missing coverage of a slow wrapper in a timeout test
and the advice to delete an item at the plugin path even when it is a file. The latter is in the highest bucket because
following that advice can delete unrelated work. The same priority applies to possible loss of a Linux supervisor and to
test cleanup that could affect a process outside the test. The rules describe those cases without clearly explaining
acceptance at that scope. An unseen target in Update all keeps the higher of the two proposed priorities because an
unwanted update can prevent reconnection.

Three further independent checks agreed on new grounds for omitting revised reports. Main now renames templates
atomically and guards a newly required wake even after editing the folder. The missing progress notice during a slow
machine removal still lacks an established route. These decisions leave four new items unverified after investigation,
concerning the second Delete, the session record after reboot, automatic update admission and a key write outliving a
timeout.

The result adds 201 items (9 highest, 7 high and 185 other), extends six and omits 52 distinct reports. The extensions
cover disconnected paste, a change of installation during an automatic update, unseen Update all targets, the
unavailable card after a host answers, a manual update check during download cancellation and recipe cleanup timeouts.
Their priorities are unchanged. The result is based on `e02477187331da05b7e29edec6dd2284c42adca5`. No intervening change
moved the checkpoint or changed an extended item.

Private run `0b45d342-2503-4b03-b6d3-8d2e13b16f9a` holds `plan.json`, `summary.json` with per-pass IDs and
`review/inventory.tsv`. Each group under `review/` has its patch, manifest, `findings.jsonl`, `report.md`, progress,
numbered replies and delivery audits. See `review/dispositions.jsonl` and `review/consolidated.json` for the counts. The
recording evidence is in `coverage/combined.jsonl`, `coverage/revised.jsonl`, `register.json`, `verdicts.json`,
`recheck.json`, `rechecked.json` and `actions.json`. Primary reviewers used 12,575,260 uncached input, 613,112,191
cached input and 632,335 output tokens.
