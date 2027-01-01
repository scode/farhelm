# Trailing code review checkpoint

Last reviewed commit: `e9b79ca5e284d8880dfbdfe1931ed02140f3a76e`

This is the exclusive starting point for the next trailing code review of `main`. Advance it only after completing the
procedure in `review_feedback_queue/.agents/trailing-review.md`, together with any resulting queue updates. A proposed
checkpoint reaches `main` only when its review-result PR is merged.

This file holds only the checkpoint and the latest run's completion record. Earlier runs' records are in
`review_feedback_queue/TRAILING_REVIEW_HISTORY.md`.

## Review through e9b79ca5

Reviewed 714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b..e9b79ca5e284d8880dfbdfe1931ed02140f3a76e commit by commit. Of 552
commits, 216 had in-scope changes. The inventory has 1,984 path changes in product code and tests, 489 in the module
spec tree and 42 in executable tooling and configuration.

Excluded 1,621 path changes to ordinary documentation, release prose, instructions, plans, reports, queue and other
workflow records, and historical material. The manual exclusions included council decisions, the docs refresh marker,
deflake evaluation instructions and READMEs. Executable code that works on those records stayed in scope.

All 67 Codex sessions (gpt-6.3-astra, medium effort, up to 16 concurrent) passed the delivery audit for 228,025 patch
lines including headers (11,713,820 bytes). The later reads repaired the initial gaps. Unrecognized configuration
updates carried no source. Each session synthesized on turn two and finished with an empty discovery pass after
cross-group review. All 117 discovery passes are below. No unread scope, open leads or outstanding interface questions
remained. The review finished quiescent.

The 251 primary turns used 1,107,355,760 input tokens including 1,082,907,375 cached, and 1,055,950 output tokens. These
are the last cumulative totals per session. Verification was by source and contract. A verified path can depend on an
interleaving the reviewer did not observe.

Each arrow separates discovery turns. The two sides of the slash give the local IDs first reported in that pass and
retained as verified or unverified after investigation, respectively. A dash means none. Rejected and duplicate reports
do not count as new findings.

| Group             | PRs                                                                   | Patch lines | Session                              | Turns | New verified / unverified IDs by discovery pass |
| ----------------- | --------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | ----------------------------------------------- |
| adapter-1         | 7241 7257 7268 7275 7281 7332 7445 7446                               |        5385 | 01a2cfad-0ffc-7523-94d7-69088c293b2a |     6 | l8/– → l9/– → –/l10 → –/–                       |
| adapter-2         | 7335                                                                  |         914 | 01a2cfac-d577-77c1-831f-448650ceacc6 |     6 | l7/– → f2/– → –/l8 → –/–                        |
| adoption-1        | 7282 7287 7292 7420 7423 7426 7451                                    |        4129 | 01a2cfad-0fdf-7d71-95bb-bac3eac6995d |     3 | –/–                                             |
| readiness-1       | 7284 7285 7286 7288 7289 7291 7295 7313 7316 7439 7441                |        5152 | 01a2cfac-d1f5-7620-8cd6-01cc5738b740 |     4 | l7/– → –/–                                      |
| readiness-2       | 7319 7323 7327 7442 7444                                              |        1682 | 01a2cfad-0e14-7311-a07e-9f2a2cd5cba5 |     3 | –/–                                             |
| children-1        | 7341 7345 7348 7353 7355 7356 7357 7359 7360 7361 7384 7386 7449      |        5164 | 01a2cfad-0ba5-7121-8e88-fadae99c2021 |     6 | –/l8 → –/l9 → f4,f5/– → –/–                     |
| children-2        | 7522                                                                  |         106 | 01a2cfad-0f91-7e81-b97e-4b0d3a6f1a18 |     3 | –/–                                             |
| permissions-1     | 7362 7366 7368 7370 7378 7382 7389 7392 7394 7400 7402 7405 7429 7436 |        4809 | 01a2cfad-0bf8-7401-a5a2-cb576316ecfc |     3 | –/–                                             |
| questions-1       | 7358 7447 7408 7412 7414 7417 7419                                    |        4232 | 01a2cfad-0f91-7f32-a76f-52b1cc21513c |     3 | –/–                                             |
| launch-1          | 7482 7483 7484                                                        |        4209 | 01a2cfad-0fe6-7e90-8cdd-73e5ed3e0ad7 |     4 | l5/– → –/–                                      |
| launch-2          | 7482                                                                  |        4772 | 01a2cfad-0fa0-7702-b529-0f4fbaebd5f9 |     6 | l11/– → l12/– → l13/– → –/–                     |
| launch-3          | 7482 7484                                                             |        4049 | 01a2cfac-de10-71c2-9065-2e9c531b49ef |     4 | l4/– → –/–                                      |
| launch-4          | 7484 7539                                                             |        3306 | 01a2cfad-0fd9-7981-b476-4afe3ff0d6e1 |     5 | l10/l9 → l12/– → –/–                            |
| launch-5          | 7484                                                                  |        5086 | 01a2cfad-0f83-7e20-9741-033d26c44e8c |     3 | –/–                                             |
| launch-6          | 7484                                                                  |        3761 | 01a2cfad-0fa2-74b1-9dd7-901c4e968634 |     3 | –/–                                             |
| compact-1         | 7537 7541 7548                                                        |        2291 | 01a2cfad-100f-7301-8856-cdba60c6f713 |     3 | –/–                                             |
| compact-2         | 7537                                                                  |        4723 | 01a2cfb0-61c8-7f83-ac4f-836617e3dab8 |     4 | l4,l5/– → –/–                                   |
| compact-3         | 7537                                                                  |        3049 | 01a2cfb0-ff44-7fa2-b501-5b3bcbb95889 |     3 | –/–                                             |
| compact-4         | 7538                                                                  |        3378 | 01a2cfb2-4469-78a0-a791-2488e04abc0d |     3 | –/–                                             |
| compact-5         | 7541                                                                  |        5493 | 01a2cfb2-db5d-7782-ba7a-bfc418c412cd |     5 | –/l9 → l10/– → –/–                              |
| restart-history-1 | 7514                                                                  |         105 | 01a2cfb2-d9d0-77b2-9202-cd59f6539e69 |     3 | –/–                                             |
| restart-history-2 | 7514                                                                  |        5558 | 01a2cfb3-3ddf-7d30-8405-2c18be65ca4b |     3 | –/–                                             |
| selection-1       | 7418 7422                                                             |        2603 | 01a2cfb2-dbee-7b62-8189-94a5d3eb2f98 |     4 | l8/– → –/–                                      |
| selection-2       | 7512                                                                  |        4775 | 01a2cfb3-264f-7c40-b795-977808779b76 |     6 | l12,l14/– → l16/– → l19/– → –/–                 |
| chat-1            | 7406 7407 7410 7432 7469                                              |        5037 | 01a2cfb3-7b0c-7e92-8a78-ca5810f14740 |     4 | l12,l13/– → –/–                                 |
| chat-2            | 7438 7550                                                             |        1940 | 01a2cfb3-3c9a-73c1-adc0-330d80789b1b |     3 | –/–                                             |
| drafts-1          | 7350 7354 7440 7513 7554                                              |        3198 | 01a2cfb3-e802-7e51-85b6-aaded2afa549 |     3 | –/–                                             |
| dictation-1       | 7336 7343 7352 7398 7399 7454                                         |        3877 | 01a2cfb3-8513-77f1-8e2b-120e81f1283b |     4 | l12/– → –/–                                     |
| approvals-1       | 7342 7347 7452 7500                                                   |        4948 | 01a2cfb3-ce56-7a22-8cfe-ad31390f1753 |     3 | –/–                                             |
| scrollback-1      | 7312                                                                  |        4551 | 01a2cfb4-2ddc-7d21-9629-e6765dc231d9 |     3 | –/–                                             |
| terminal-1        | 7297 7305 7476 7465 7471                                              |        2416 | 01a2cfb3-e723-7421-ace5-8e3e2aac2279 |     4 | l3/– → –/–                                      |
| terminal-2        | 7472                                                                  |        2807 | 01a2cfb4-2e30-70e0-bee7-c1d671d12e8b |     3 | –/–                                             |
| commands-1        | 7331 7391 7395 7462 7487 7509                                         |        3955 | 01a2cfb5-e5e9-7d62-a3a0-f4e38f6e48ea |     3 | –/–                                             |
| commands-2        | 7474                                                                  |        1364 | 01a2cfb5-e5e2-72a1-bc82-7749696b30f9 |     3 | –/–                                             |
| restart-1         | 7397 7520 7531 7555                                                   |        4679 | 01a2cfb7-bf62-7041-b1de-d2c424fa1118 |     4 | l8/– → –/–                                      |
| trash-1           | 7337 7467 7481                                                        |        3734 | 01a2cfb8-3c97-73d2-aa30-391eab919423 |     6 | l6,l5,l7/– → l8/– → l9/– → –/–                  |
| trash-2           | 7477                                                                  |        4023 | 01a2cfb8-5fba-7291-9d72-0678f75b2d00 |     4 | f1/– → –/–                                      |
| warnings-1        | 7375 7496                                                             |        1912 | 01a2cfb8-9726-7520-8811-d3760c243308 |     3 | –/–                                             |
| warnings-2        | 7503                                                                  |        4051 | 01a2cfb9-3393-7f82-9c52-122184f96c3a |     3 | –/–                                             |
| sessions-1        | 7428 7434 7443 7468 7529                                              |        4683 | 01a2cfb8-f7b7-7a40-aba8-4bfc86daa187 |     3 | –/–                                             |
| sessions-2        | 7498                                                                  |        1004 | 01a2cfb9-76d7-7043-9c6f-06eba27c0e16 |     3 | –/–                                             |
| launcher-1        | 7499 7515 7516 7517 7518 7525                                         |        4878 | 01a2cfb9-8d7e-7073-89b7-509e9d4bc15f |     4 | l7/– → –/–                                      |
| launcher-2        | 7519                                                                  |         760 | 01a2cfb9-ae32-77d1-86e0-1f7acdd14633 |     4 | l4/– → –/–                                      |
| templates-1       | 7364 7371 7424 7461                                                   |        4430 | 01a2cfb9-9ba3-70f1-9365-abee40c9f813 |     3 | –/–                                             |
| templates-2       | 7425 7433                                                             |        2079 | 01a2cfb9-e3e5-7c42-a7b8-1c20db4928bc |     4 | l5/– → –/–                                      |
| validation-1      | 7388 7506                                                             |        4313 | 01a2cfba-6c7d-7ac3-a636-815eac01c709 |     3 | –/–                                             |
| validation-2      | 7511                                                                  |         942 | 01a2cfb9-eeb6-7cb2-bfd2-7f4235960b6a |     3 | –/–                                             |
| settings-1        | 7330 7390 7393 7497 7535                                              |        4704 | 01a2cfba-9e66-7900-a6a1-8bf7fafb02a1 |     3 | –/–                                             |
| credentials-1     | 7351 7380 7396 7502 7530                                              |        3268 | 01a2cfbb-d831-7003-8728-b4f2dd7e1103 |     3 | –/–                                             |
| menus-1           | 7411 7415                                                             |        2960 | 01a2cfbc-5b03-7333-b4a2-351e6be14846 |     3 | –/–                                             |
| update-1          | 7340 7338 7346 7404 7413 7492 7494                                    |        4278 | 01a2cfbc-7e7a-70f3-bed9-29aeff16d459 |     3 | –/–                                             |
| identity-1        | 7427 7504                                                             |        3143 | 01a2cfbd-5022-74c0-8776-9c770785f90a |     5 | l7/– → l9/– → –/–                               |
| identity-2        | 7532                                                                  |        4086 | 01a2cfbd-b6a8-7760-a6c6-96e1d8c3b5e3 |     4 | f1/– → –/–                                      |
| identity-3        | 7536                                                                  |        3627 | 01a2cfbc-e07d-7931-bf94-6602edb4516e |     3 | –/–                                             |
| hosts-1           | 7363 7431 7460 7478                                                   |        4070 | 01a2cfbd-c288-7da3-820e-12a17c9e018c |     3 | –/–                                             |
| hosts-2           | 7463 7464                                                             |        2030 | 01a2cfbd-e9bd-7471-8d9c-9df9165cb6ee |     3 | –/–                                             |
| reconnect-1       | 7383 7385 7435                                                        |        4774 | 01a2cfbe-0360-7822-90af-64237b7d8341 |     3 | –/–                                             |
| reconnect-2       | 7475 7501                                                             |        1304 | 01a2cfbe-2ac1-7a40-804b-6134f6e36519 |     4 | l4/– → –/–                                      |
| cleanup-1         | 7381 7401 7457 7551                                                   |        3397 | 01a2cfbe-65a7-7fd3-b022-5a9e63f7a0b8 |     4 | l11/– → –/–                                     |
| checkout-1        | 7322 7448                                                             |        4276 | 01a2cfbe-6ad2-7bf3-8e99-130a229e2714 |     5 | l9/– → l10/– → –/–                              |
| checkout-2        | 7473                                                                  |        1308 | 01a2cfbe-ffef-7411-ab77-87709fc696df |     3 | –/–                                             |
| recipes-1         | 7416 7450 7455 7458                                                   |        3924 | 01a2cfc0-11ca-7022-b657-40bd1a542f13 |     5 | f2/– → –/l12 → –/–                              |
| recipes-2         | 7459                                                                  |        1242 | 01a2cfbf-3ef3-7ce0-b951-c2fe61823b17 |     4 | l7/– → –/–                                      |
| provision-1       | 7374 7409 7430                                                        |        4045 | 01a2cfc0-5219-78e0-be40-9cc5b0a3e242 |     4 | f3/– → –/–                                      |
| provision-2       | 7437                                                                  |        2624 | 01a2cfc0-5a99-7552-a70d-7befd0375682 |     3 | –/–                                             |
| cli-1             | 7369 7377 7495 7523                                                   |        1173 | 01a2cfc1-9063-78e3-8bdf-ff1faa4d41cf |     4 | l6/– → –/–                                      |
| tooling-1         | 7373 7379 7372 7456 7276 7480 7491 7505 7510 7540 7544 7545 7557 7556 |        3480 | 01a2cfc1-a608-7142-bec2-8fadfb517178 |     6 | l5,l6/– → f7,f8,l7/– → f9,f10/– → –/–           |

The consolidated log has 339 active reports. Consolidating 16 overlapping reports left 323 distinct findings. Of these,
287 were verified by source, 24 were unverified after investigation and 12 were rejected as already covered or outside
the change. Of the 677 open candidates, 675 were set aside and two supported existing findings. Three more records were
withdrawn. No decisions are missing, stale or conflicting.

The 24 unverified findings are adapter-1/l1, adapter-1/l10, adapter-2/l3, adapter-2/l4, adapter-2/l8, children-1/l2,
children-1/l3, children-1/l5, children-1/l6, children-1/l8, children-1/l9, children-2/l3, compact-3/l10, compact-4/l2,
compact-4/l5, compact-5/l5, compact-5/l9, launch-2/l2, launch-4/l9, menus-1/l6, provision-2/l1, readiness-1/l2,
recipes-1/l12, tooling-1/l4. Only recipes-1/l12 adds evidence to an existing report. Multiline errors can move a paid
build button without invalidating its presentation check. Actual pointer delivery before the new frame appears remains
unverified. The remaining 23 need evidence of the missing vendor, platform or timing premise before queueing.

One fresh agent checked all 339 reports against existing feedback, filters, active decisions, plans, known bugs, planned
work and governing rules. The index already pointed at a missing file,
`trailing-restart-replace-wake-billed-sandbox.md`. Only its description was available. No report was dropped on that
description.

Thirty-four independent consultations checked 94 proposed decisions, including withdrawals, lowered consequences,
possible losses of work, and consolidation of overlapping reports. There were 91 agreements, two disagreements and one
ambiguous verdict. Kept all three contested reports.

- A child waiting for permission can hide a busy main turn from Stop and Restart. R-ZHVGQ names that temporary
  exception. Its warning about asking on every live session leaves the decision to ignore known work unexplained. Kept
  at highest.
- A wrong Delete diagnosis can outlive successful cleanup in the saved outcome. It need not correct itself.
- Upload verification can show stale progress. The evidence does not establish how rarely this happens.

The result adds 263 items (1 highest, 7 high and 255 other) and extends 12 existing items from 11 consolidated reports.
The held Save evidence applies to both recipes and credentials. Only the credential case moves to highest, because it
can overwrite the only stored token. The launcher finding about losing a newly refused message extends the existing
highest item. The exact timing remains inferred from source.

Of the 49 other distinct reports, 9 were already covered, 3 concerned unchanged behavior outside the range, and 37
matched filters. The last group includes 24 missing routes in shipped code, 10 rare transient failures or diagnostics, 2
scrollable explanations and 1 upgrade combined with a separate fault.

Private run `505226c8-ea9a-4766-b2f5-0ef844189cc8` retains `final/inventory.tsv`, `groups.json`, `schedule/`,
`dispositions.jsonl`, `consolidated.json`, `private-draft.md`, `coverage/answers.jsonl`, `register.jsonl`,
`verdicts.jsonl` and `summary.md`. Each group has its own `source.patch`, `manifest.json`, `findings.jsonl`,
`progress.md`, session handle, numbered replies, delivery audits and rollout references.
