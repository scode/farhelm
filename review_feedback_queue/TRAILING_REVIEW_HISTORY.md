# Trailing code review history

NOTE: This file is not read during a trailing review and is on no reading list. It keeps the completion records of
earlier trailing reviews, newest first, for people who want the history. The current checkpoint and the latest run's
record are in `review_feedback_queue/TRAILING_REVIEW.md`.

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

## Review through 714c95a7

Reviewed 9fd2195358b3c2256cf3d5051a9393393a733b61..714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b by commit. Of 89 commits, 27
changed product code, tests, executable tooling, configuration or module specs. The inventory includes 386 path changes
(307 product code and tests, 79 spec tree) and excludes 324 changes to ordinary docs, release prose, historical records
and workflow metadata, including `product-council/decisions/2026-12-29-reading-place-after-restart.md` and
`scripts/plans-landing/README.md`.

All 9 Antigravity (`agy -p`) reviewers used `gemini-4-neon` at high effort with up to six running at once. The delivery
audits covered all 30,088 patch lines including headers (1,568,459 bytes) with zero missing ranges; only benign
`step_update:checkpoint` events went unrecognized. Each reviewer synthesized on turn two and ended discovery with an
empty pass after all interface-group syntheses and cross-group comparisons. No unread ranges, pending cross-group inputs
or open leads remain; the run finished quiescent. Reviewers used source and contract evidence only.

In 27 turns, including 9 discovery passes, reviewers used 6,130,257 uncached input, 206,460,783 cached input, 1,136,286
output and 815,628 thinking tokens.

| Group                       | Reviewed PRs             | Lines | Session                              | Turns | New IDs per search |
| --------------------------- | ------------------------ | ----: | ------------------------------------ | ----: | ------------------ |
| desktop-chrome-controls     | 7294 7304 7296 7301 7310 |  4298 | 6fadb5de-a459-4437-b023-23164c9b7c74 |     3 | 0                  |
| session-list                | 7298 7302 7307           |  3056 | 73bf6a37-7b8d-4305-8883-0a5021098961 |     3 | 0                  |
| gui-launcher                | 7314 7317 7324           |  3619 | 3bacb49f-2248-4a22-96ff-7284b0683592 |     3 | 0                  |
| direct-agent-supervisor     | 7293 7300 7311           |  4028 | fa4ed735-9315-4aa4-9408-12b759cee574 |     3 | 0                  |
| direct-agent-gui            | 7299 7308                |  2288 | 82fd3b3e-dca8-40b3-ab70-e415a4209972 |     3 | 0                  |
| host-connection-and-offline | 7303 7309                |  4001 | cb16d322-e52c-4f38-8daa-9d58580174b6 |     3 | 0                  |
| host-sign-in-and-stopped    | 7315 7320                |  3353 | 0caf5da9-25f1-4f8b-a7c2-6656369d619f |     3 | 0                  |
| containers-and-recipes      | 7318 7325 7328           |  2288 | c7567bd3-5163-4014-9cb1-becb10e58237 |     3 | 0                  |
| agent-cli-and-records       | 7321 7326 7329 7344      |  3157 | bb523fb1-e611-467b-982f-fcf71b8066e5 |     3 | 0                  |

The consolidated log has 11 active reports (10 verified, 1 rejected for an unverified vendor premise), zero duplicates,
zero unverified-after-investigation items, zero withdrawn records and 58 candidates set aside. No decisions are missing,
stale or conflicting.

One fresh agent checked coverage for all 11 active reports against `INDEX.md`, `FILTER.md`, `TODO.md`, `BUGS.md`,
`TRIAGE_OUTCOMES.md`, unlanded plans and governing specs. A second fresh agent ran the independent drop check on the
three-entry register (`direct-agent-supervisor/f1`, `host-sign-in-and-stopped/f2` and the `[could be highest]` candidate
`containers-and-recipes/c3`) and returned AGREE on all three.

The result adds 9 items (0 highest, 0 high, 9 other), extends none and omits 2 under `FILTER.md`: a false crash notice
after a failed Stop sweep (`direct-agent-supervisor/f1`, matching "Session status and history after a crash or a partly
failed operation") and an unverified two-line OpenSSH ProxyJump stderr eviction claim (`host-sign-in-and-stopped/f2`,
matching "Harm whose route is not established in shipped code"). One borderline item
(`podman-delete-cancel-step-prefix.md`) was kept because its filter match was unclear.

Private run d8d002dd-6141-49b5-ab7e-212d931a64c6 retains run/inventory.tsv, groups.json, schedule/, dispositions.jsonl,
consolidated.json, consolidated.md, coverage-report.md, drop-register.md and drop-verdicts.md. Each group has
source.patch, manifest.json, findings.jsonl, progress.md, numbered replies and delivery audits.

## Review through 9fd21953

Reviewed 6551db148c9fe44ad0125d55eba7a14b752ebafe..9fd2195358b3c2256cf3d5051a9393393a733b61 by commit. Of 202 commits,
73 changed product code, tests, executable tooling, configuration or module specs. The inventory includes 621 path
changes and excludes 1,284 changes to ordinary docs, release prose, historical records and workflow metadata, including
council records.

All 16 Codex reviewers used gpt-6.3-astra at medium effort with up to eight running at once. The delivery audits covered
all 51,763 patch lines including headers (2,686,056 bytes). Only configuration updates went unrecognized. Each reviewer
synthesized on turn two and ended discovery with an empty pass after the relevant cross-group comparisons. No unread
ranges or open leads remain. Reviewers used source and contract evidence only.

In 65 turns, including 31 discovery passes and two recording turns, reviewers used 5,525,195 uncached input, 252,170,709
cached input and 271,091 output tokens. Search passes are separated by commas. PRs 7231 and 7233 span groups. The
protocol group reviewed the shared contracts and wire changes.

| Group         | Reviewed PRs                                                                         | Lines | Session                              | Turns | New IDs per search          |
| ------------- | ------------------------------------------------------------------------------------ | ----: | ------------------------------------ | ----: | --------------------------- |
| host-proof    | 7184 7192 7193 7194 7195 7196                                                        |  3419 | 01a2c1bc-b8af-7513-990c-325326b35b10 |     4 | l7, 0                       |
| pointer       | 7187 7188 7224 7227 7229                                                             |  3613 | 01a2c1bc-b8d1-7450-8621-554d03b4009b |     3 | 0                           |
| voice         | 7218 7219 7220 7221 7222 7265 7279 7280                                              |  2407 | 01a2c1bc-b85e-7e91-8462-5c10c8fb4d33 |     3 | 0                           |
| settings      | 7207 7217 7215 7225 7228 7244 7254 7262 7277                                         |  2606 | 01a2c1bc-b82f-7ac2-a954-f32a1f4a68eb |     3 | 0                           |
| lifecycle     | 7204 7206 7223 7243 7246 7247 7248 7249 7250 7251 7252 7239 7242 7255 7264 7269 7274 |  3357 | 01a2c1bc-b862-7271-bdc8-3fab7951fe3e |     4 | 0                           |
| consent       | 7205 7245 7256 7260 7261 7263 7266 7267 7271 7270                                    |  3033 | 01a2c1bc-b85a-75f0-b3a6-abdcd2a9c864 |     3 | 0                           |
| launch        | 7203 7214 7212 7213 7226 7230 7240 7259                                              |  3867 | 01a2c1bc-b8f6-7532-8fcd-30b349fe0597 |     4 | l5, 0                       |
| model         | 7177                                                                                 |  3196 | 01a2c1bc-b888-7a41-bec8-1180314acd8d |     4 | 0                           |
| approval-ui   | 7231                                                                                 |  4486 | 01a2c1c0-ed69-76c1-a08d-9b6cf70b6e0b |     7 | l11, l12 l13, l14, l15, 0   |
| approval-host | 7231                                                                                 |  4265 | 01a2c1c1-5f27-7a21-a8d7-393386591774 |     3 | 0                           |
| protocol      | 7231 7233                                                                            |  2766 | 01a2c1c1-796b-7af0-b78d-31ad1cd4b7f3 |     3 | 0                           |
| agy           | 7232                                                                                 |  2416 | 01a2c1c1-90d2-7992-892f-c51958f95022 |     7 | l8 l9, l11 l12, l13, l14, 0 |
| codex         | 7233                                                                                 |  3979 | 01a2c1c1-ca9b-78a2-86f6-5a15c30269ed |     7 | l8, l10, l11, l12 l13, 0    |
| drafts        | 7253                                                                                 |  3126 | 01a2c1c2-b137-7dc1-8eda-29647bcd1fe2 |     3 | 0                           |
| messages      | 7178 7272 7273 7283                                                                  |  3739 | 01a2c1c2-948c-7c31-9285-6f448587bcbb |     4 | l5 l6, 0                    |
| yolo          | 7258                                                                                 |  1488 | 01a2c1c4-8ca1-70e2-80bb-f0a397636767 |     3 | 0                           |

Two further turns recorded disputed exclusions without reopening discovery. The consolidated log has 79 active reports,
including two duplicates, and 156 candidates set aside. All 77 distinct findings have source evidence. None was
classified as unverified after investigation. No decisions are missing, stale or conflicting. The oversized permission
row and restoring Clear share one visibility check. The missed Codex prompt echo affects model confirmation as well as
delivery. Both entries preserve the evidence from each review.

One reviewer checked coverage. Fifteen fresh reviewers checked 31 proposed decisions and agreed with 29. The other two
remain in the queue. Linux lock cleanup advice can lead someone to remove unrelated files, so it stays in highest. The
advice predates this range, and the scope of the revised ownership rule is disputed. For staged Codex permissions the
narrow layout rule permits dropping a qualifier while the product wording appears to require it.

The result adds 63 items (7 highest, 2 high, 54 other), extends five and omits nine. Six match filters, two match the
accepted late-tab exception and one concerns unchanged reuse of hook advice. The held Replace report moves to highest
because the session itself can end. The stale session list report moves to high because the permission shield can show a
current-looking result on reconnect. The microphone report now distinguishes an error already queued from one still on
its way.

Private run 7f0e583d-5977-4f15-9f63-44717b579990 retains run/inventory.tsv, groups.json, schedule/, dispositions.jsonl,
consolidated.json, coverage/answers.jsonl and drop/. Each group has source.patch, manifest.json, findings.jsonl,
progress.md, records.md, numbered replies and delivery audits.

## Review through 6551db14

The review covered 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372..6551db148c9fe44ad0125d55eba7a14b752ebafe. Of 2,019 commits,
611 touched product code, tests, module contracts, executable tools or configuration. The inventory includes 6,595 such
path changes. It excludes ordinary documentation, release prose, decision records, plans, queue entries and other
workflow metadata. Each patch was reviewed at its own revision.

All 142 primary reviewers used gpt-6.3-astra at medium effort through Codex, with up to 48 running at once. Their
delivery audits account for 616105 lines including headers and context (32902916 bytes). Clipped reads received no
credit. Complete reads covered the affected ranges. The only unrecognized events were configuration updates. No assigned
ranges remain unread.

Each reviewer synthesized on turn two. The 557 turns include 262 discovery passes. All ended with an empty search after
the last relevant input. No interface question remains open. The table counts distinct findings first reported on each
search pass. A question mark marks an additional concern unverified after investigation. A zero can reflect a duplicate,
a withdrawal or a subsequent correction. Split commits appear in each group that read part of them.

| Group         | Commits                                                                                                                                                                                                                 | Lines | Session                              | Turns | New per discovery pass |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----: | ------------------------------------ | ----: | ---------------------- |
| hosts-1       | 1ae68abc 88331399 9256e7ec e8e7dc1f d238a50b 6fe814b9 2837c6f1 19786278 71691de1 7bfe3156 4842e181 e71e05b2 ac678700 45ae7e88 e429a204 9dd3a466 a502bdd5 2c21643e ba4a23c2 9ad2d2c9 2bb7a508                            |  4805 | 01a2beee-040e-7800-85bc-e32f70a39972 |     4 | 1, 0                   |
| hosts-2       | db69e2fc a73762a5 66b97140 5df98fd7 59546a5f                                                                                                                                                                            |  4671 | 01a2beee-03fe-73b3-84ed-d1e176254df3 |     4 | 0                      |
| hosts-3       | e188eec2 f92f31f1 07f04012 fe51daaf 32918213 bd52f9e0 ac34f9a3 63905237 dbacc49e e960f23a 719b5c45 03fe72a0                                                                                                             |  4368 | 01a2beee-03ef-7ae0-afc7-f9fce3fab424 |     3 | 0                      |
| hosts-4       | 5ddc267c 1c06d21f ecf293d1 2e9f2efa 6e2f7dc0 2f46653c ca60f013 b85523f0 6e258a9b                                                                                                                                        |  4655 | 01a2beee-03fd-7452-ab27-8006ebb8e829 |     5 | 1, 0 + 1?, 0           |
| hosts-5       | de5b4884                                                                                                                                                                                                                |  5669 | 01a2beee-03ef-73a2-a549-57f872c408b2 |     4 | 1, 0                   |
| hosts-6       | b9979d92 18457105 bd3c47d9 25f4ceeb                                                                                                                                                                                     |  4763 | 01a2beee-0a5c-7c41-9e39-de1956869dd9 |     3 | 0                      |
| hosts-7       | bbf7aa77 eb63d852 8e5326c3 0331e497                                                                                                                                                                                     |  5240 | 01a2beee-0a5f-79c3-8079-f88535f3fd2c |     3 | 0                      |
| hosts-8       | 56ad37e1 88116c5c 17c8a910 8cc5f919                                                                                                                                                                                     |  5129 | 01a2beee-0a8b-7870-9a83-e03c6a8de585 |     5 | 1, 1, 0                |
| hosts-9       | 95ed178e b2c49939 4de9fa8c 5161519b 952550ed                                                                                                                                                                            |  4750 | 01a2beee-0a79-77b0-80fe-a9f79fc1cbbd |     5 | 1, 1, 0                |
| hosts-10      | 652e7545 828ec3d6 eef31813 3fa75d75                                                                                                                                                                                     |  4930 | 01a2beee-0ace-7682-9857-2e5ea9affe35 |     3 | 0                      |
| hosts-11      | 1cd2855a 1579132b                                                                                                                                                                                                       |  4684 | 01a2beee-0a5e-7992-a57d-e5e00ea4575e |     3 | 0                      |
| hosts-12      | ac55bc0b 39072d9b                                                                                                                                                                                                       |  4558 | 01a2beee-0a6e-7582-b754-e8d1dbed0de6 |     5 | 1, 1, 0                |
| hosts-13      | d8d36006 50dc5f35 3c00935a d75575fd                                                                                                                                                                                     |  4915 | 01a2beee-0a71-7cc3-aa06-61ed606fe1a4 |     3 | 0                      |
| hosts-14      | b0b16174 61fabee8 98b09e05 a84edcff                                                                                                                                                                                     |  4912 | 01a2beee-0ac2-73a0-b08d-6fe4a9e12d1a |     3 | 0                      |
| hosts-15      | 635570c7 5a560158 1790000f                                                                                                                                                                                              |  4942 | 01a2beee-0a7d-7302-9ba5-0b6012b2c00d |     3 | 0                      |
| hosts-16      | 39072d9b                                                                                                                                                                                                                |  5037 | 01a2beee-0fd4-7791-8d36-67c550d28aec |     4 | 1, 0                   |
| hosts-17      | 2fd65826 5c85508c 482246d6 4002de62 a7332c00 b49d322d                                                                                                                                                                   |  5079 | 01a2bef0-f63a-7c73-8d94-1fca73dd0831 |     5 | 0, 0, 0                |
| hosts-18      | 078adc2c 38b53166 ab10497a 42fbfebb 980938f5 19b343dd                                                                                                                                                                   |  4639 | 01a2bef1-7b0e-7860-b0b4-3f77dd2e451a |     3 | 0                      |
| lifecycle-1   | ef086fbb bfe3fdf9 d2182e86 6ad9debd 9851e875 a4760913 54f9ec19 a5d08de9 eab33359 a3b5d3e5 c3f1df4b 3510b900 322cd4b4 8a633838 37addeb4 ef2f095e 18bc015e 4f7b2589 20e39e85 3af03924 6bfd43c9 87125df7 7e36d74d 0af9139e |  4477 | 01a2bef1-9be7-72f1-9622-df1deeb66ee2 |     3 | 0                      |
| lifecycle-2   | 345fc298 00be9a2e 0055e57f 2a9778d3 ec2b948c 631d9103 cc798797 1acc3dd8                                                                                                                                                 |  4559 | 01a2bef1-d363-7773-b718-d7d2cedcaaa4 |     3 | 0                      |
| lifecycle-3   | 2a9778d3                                                                                                                                                                                                                |  4746 | 01a2bef1-e486-78f3-91a2-1b13cf4cdf44 |     4 | 1, 0                   |
| lifecycle-4   | b2f2c196 9ceb3eb5 05340f35 9e1b6ccc 32b2eb1d 08409b41                                                                                                                                                                   |  4258 | 01a2bef1-f583-70d2-a226-90b52d58b1be |     4 | 1, 0                   |
| lifecycle-5   | 8d74d70d 3e26b563 2a47d800 48860712 c45dfcca                                                                                                                                                                            |  4774 | 01a2bef1-f56e-71f0-a4d6-b9a7d107e0c5 |     5 | 0 + 1?, 1, 0           |
| lifecycle-6   | f6dacf0c 2b379b79 0b3a5c5d                                                                                                                                                                                              |  4365 | 01a2bef2-1b67-77b2-9599-e79e819de241 |     3 | 0                      |
| lifecycle-7   | 83c8f603 e026edce                                                                                                                                                                                                       |  4618 | 01a2bef2-25cd-7d73-aab5-348b2c196d67 |     5 | 1, 1, 0                |
| lifecycle-8   | e44ba28b 7873034e 04859e8e e286c6ef 5851f69d                                                                                                                                                                            |  4552 | 01a2bef2-35f7-7ff0-81b7-d3f243605011 |     6 | 1, 0, 1, 0             |
| lifecycle-9   | 319f41ed 53967463 3fb1b16c 17530045 1e029efb f8852029 ddfda2ff                                                                                                                                                          |  4632 | 01a2bef2-3b4c-7ce0-92da-20fb001d1320 |     3 | 0                      |
| lifecycle-10  | 33914d7c b0c1012a                                                                                                                                                                                                       |  4788 | 01a2bef2-4eef-7d20-a711-2cf5c7778063 |     4 | 0, 0                   |
| lifecycle-11  | 58f15468 944e6031                                                                                                                                                                                                       |  3523 | 01a2bef2-9bd2-7112-ac43-b0ffaad582a1 |     3 | 0                      |
| launch-1      | 4f0be56d a29505ca c0cc50b7 57a70a86 ea886363 b606f043 4da0a9eb 2feb2bde 2fa833d0 c19d5bb5 104ff5ab efe3504f 5030768f 226782c6 9d8a589e                                                                                  |  4536 | 01a2bef2-ef71-7bf3-ab55-3f0282aa6cdc |     3 | 0                      |
| launch-2      | 24707d50 db98662a e2980be9 16bc6a1d d59fb309 15db8297 3e9497ad a777b2c1 97bdb038                                                                                                                                        |  4746 | 01a2bef3-6de6-70d2-9967-9131b6389955 |     6 | 1, 2, 2, 0             |
| launch-3      | f2fb8ca1 d7945b2f 51a4c779 973ad53e                                                                                                                                                                                     |  4744 | 01a2bef3-6d76-7772-96ba-f315a737bf5b |     3 | 0                      |
| launch-4      | 58ea8862 961869dc 151195a5 9e386243                                                                                                                                                                                     |  4680 | 01a2bef3-9e6b-77e1-99cd-2c984b5da69b |     3 | 0                      |
| launch-5      | 8dfe535a 899e908a 67d1a911 c90d1028                                                                                                                                                                                     |  4748 | 01a2bef3-9d81-7703-bef3-aa19e9515678 |     3 | 0                      |
| launch-6      | 1b949d50 daec1140 df8ef626 fc13f98e 2e08b367 85921e6a 1286efdb                                                                                                                                                          |  4822 | 01a2bef3-9e8b-7761-9fef-578eb94f1d0a |     5 | 1, 1, 0                |
| launch-7      | 7d6ed7ca 42be1f69 bac8b2be 7315dc54                                                                                                                                                                                     |  4787 | 01a2bef3-9ece-7bc0-a96e-91d1016a6a22 |     4 | 0                      |
| launch-8      | 03786dec 2f134a10                                                                                                                                                                                                       |  4850 | 01a2bef3-9e8c-70b3-aef1-68a05fab046c |     4 | 0, 0                   |
| launch-9      | 03786dec 6468665d 3dedef33 d6763a0f 14d09677                                                                                                                                                                            |  4481 | 01a2bef3-9e17-7401-8acd-8b0e0c50dcbb |     4 | 2, 0                   |
| launch-10     | cc4ae54b ad29d80f 761c77d1                                                                                                                                                                                              |  4244 | 01a2bef3-9e6f-7072-a310-7495bfd7e558 |     6 | 0, 1, 1, 0             |
| launch-11     | 37a77aae                                                                                                                                                                                                                |  4743 | 01a2bef3-9edb-7153-a8f2-9cec89c4c180 |     4 | 1, 0                   |
| launch-12     | c294cdc6 ea7d7137                                                                                                                                                                                                       |  3473 | 01a2bef3-9eef-75f2-bdc3-e11a2f77be6a |     3 | 0                      |
| launch-13     | e038d521                                                                                                                                                                                                                |  2530 | 01a2bef3-9edb-7a01-9626-5a872a023739 |     4 | 1, 0                   |
| launch-14     | 56d651cc                                                                                                                                                                                                                |  3012 | 01a2bef3-9e6c-7752-9002-f2a1122bf1e6 |     7 | 1, 0 + 1?, 1, 1, 0     |
| misc-1        | 47f356ab 60e6e656 6319ea5b 49decf6c be870057 1ce936cb 92886d4d 29383855 1a7ff1ac 36f3a187 5c3dac01 ca9ffa14 f111119b 94a94c3e 18b2ee0b 7a1f6930 1c94f4c3 c84dddb2 7ba55887 561ac834                                     |  4890 | 01a2bef3-9f45-7e02-83a1-8873100c52ed |     6 | 0 + 1?, 1, 0           |
| misc-2        | 97914af2 8d27b019 286845dd 27274f10 f61c97ca 6993e5d1 201d1a39 66d3d508 2b6640f2 4772ebf7 baad7994 24042967 9cdc7fa0 59a2d7a2 44da693b                                                                                  |  4433 | 01a2bef3-9e89-7273-ba33-393c9d37e33c |     3 | 0                      |
| misc-3        | 4e583137 2c4f969d 11a354a0 0f6d7a84 206fdd82 323a10de d39b9770 b8d84c38 69b3d9ef                                                                                                                                        |  4988 | 01a2bef3-9f22-7b91-bfb5-c329ed8c7e0e |     3 | 0                      |
| misc-4        | 6316e9c2 475ae8e3 6633a8e9 113d82af e19001c9                                                                                                                                                                            |  5191 | 01a2bef3-9ed9-7f60-a7ae-ad1189c14f37 |     3 | 0                      |
| misc-5        | 83becce0 321c9907 cf82e61b 18e828cf 75d6645d 51e1363e 935f6d5d                                                                                                                                                          |  4680 | 01a2bef3-9ef8-7382-b867-fccc233bcf36 |     4 | 0, 0                   |
| misc-6        | 2b6f1b91 c2a4bee9 b91feabd c72cc0f8 90c741c3 4e7c87a8                                                                                                                                                                   |  4812 | 01a2bef3-9ff0-7dc1-bf3e-eaae53ace2cd |     3 | 0                      |
| misc-7        | f2a01012                                                                                                                                                                                                                |  2120 | 01a2bef3-9fa0-7191-bd58-b075b90a5863 |     6 | 1, 1, 1, 0             |
| environment-1 | d7d9bc78 95405774 7bdf3a3c 5265506a 1b58608e 727eb34f 71660a04 edb304af 42beb169 7196ecf5 7fc0171f d2e33cd6 a8963340 b924f101 fbf53fd9 80640642 e1e44a9c c4a2792e 113faf04 841f3e7d 104157cb                            |  4404 | 01a2bef3-a03f-7013-9b77-b1d63ac2362c |     3 | 0                      |
| environment-2 | a7f5507a 99390b72 07a71dc1 a0009f71                                                                                                                                                                                     |  5097 | 01a2bef3-9f7a-7922-963c-2fe2f7f6c1a9 |     3 | 0                      |
| environment-3 | 3551b169 95f7b4e6 3909805a 09cc1516 4e2fd898                                                                                                                                                                            |  4944 | 01a2bef3-9eda-7143-b97f-a1f1f18e2891 |     5 | 1, 0                   |
| environment-4 | 6d2d6ef9 7b5c8fcf a629153a 5cdeb8c1                                                                                                                                                                                     |  4637 | 01a2bef3-9f5e-7f91-b040-e31b0b3c1249 |     3 | 0                      |
| environment-5 | b771b1db 3beb0eb4 d9e9c747 2c363e88 3a918aaa                                                                                                                                                                            |  4364 | 01a2bef3-9fc7-7a51-9065-5fa8da886f83 |     4 | 1, 0                   |
| environment-6 | 2b2efa4f c38f60ca 8c205646 b0d78dea                                                                                                                                                                                     |  4962 | 01a2bef3-9f82-75a2-a3ee-caea8ed6471c |     3 | 0                      |
| environment-7 | f47a1140 c9ad8251 825588b1 cd1c497a 65d95237                                                                                                                                                                            |  4921 | 01a2bef3-a09a-71e1-bcfa-401f479bbfea |     5 | 1, 1, 0                |
| environment-8 | 1bc85c88 b7ad1b7f                                                                                                                                                                                                       |  2534 | 01a2bef3-a00f-7660-8b95-c429ede69832 |     3 | 0                      |
| voice-1       | 33db586c 924a48e1 d0ed5c30 1054a074 79dc0cde b11701e2 e011a053 8bfed536 a039ad68 844c96d4 9f83f757 f4887063 3b423b2a 3d235e74                                                                                           |  4619 | 01a2bef3-9ff1-70f2-9f64-f0a664b6c067 |     3 | 0                      |
| voice-2       | a3217e38 e03dbe85 ea7a5a8b 45e4f43c                                                                                                                                                                                     |  2992 | 01a2bef3-a007-7c31-a41d-30a96df66ead |     3 | 0                      |
| terminal-1    | 0adc1143 16cc1fc5 7ddf0628 67a6682e 2f5de4c8 9b4c5502 bb0edcc1 737db4c7 be189cef 8b88ee92 efbd772c 3681d09f 79bd42d5                                                                                                    |  4049 | 01a2bef3-a0cb-72d2-97ab-3d74f0dfc4d7 |     4 | 0                      |
| terminal-2    | fe5abe14 2bf4f1b2 605f8a51 60a7efd3                                                                                                                                                                                     |  4499 | 01a2bef3-a000-7480-99fd-fc00b0fd5942 |     3 | 0                      |
| terminal-3    | 2c9f01ac                                                                                                                                                                                                                |  4339 | 01a2bef3-a072-7543-b033-3d48001583fe |     6 | 1, 0, 0                |
| terminal-4    | 92bec5e5 06f575db 36ca4b72                                                                                                                                                                                              |  3361 | 01a2bef3-a0b0-7773-823e-08611b94d9f0 |     3 | 0                      |
| terminal-5    | f0c7ecf1                                                                                                                                                                                                                |  4380 | 01a2bef6-6b6e-7e53-819f-7f1110476eec |     4 | 2, 0                   |
| terminal-6    | 909ed533                                                                                                                                                                                                                |  2596 | 01a2bef6-84d7-7720-9049-385d09d6b8c5 |     4 | 0, 0                   |
| terminal-7    | 1255f0c0                                                                                                                                                                                                                |  2868 | 01a2bef6-8e11-76d3-abd9-d83bc2b35eaf |     4 | 1, 0                   |
| terminal-8    | da3e4a1e                                                                                                                                                                                                                |  3864 | 01a2bef7-1fdc-7483-809e-5a825a496abe |     3 | 0                      |
| navigation-1  | 55645008 a5a2a1b7 d4e290bc ae2bf3fa 19202a95 45e60400 cee1dab0 7ad5dbb9 24b7994e c360aa03 0e9c3bda                                                                                                                      |  4779 | 01a2bef7-4d01-7320-b650-2ba016303c25 |     3 | 0                      |
| navigation-2  | 1c0fe6df 67c1f613 7d3cfb6b b0f63dae cd7a8c1d 817276b2 90c2dd38 37c70914 0caf1404 44e8adbe 12ceda38 56117b49                                                                                                             |  4775 | 01a2bef7-60ea-7011-a59f-7c9e9ad55949 |     3 | 0                      |
| navigation-3  | 76b36d32 5bafd0ff 02355b13 ae0d73d2 abfac29a                                                                                                                                                                            |  4449 | 01a2bef8-106d-7033-8c3e-51bbbec706a0 |     3 | 0                      |
| navigation-4  | 60c1971f 31ff0618 22463439 397863cc                                                                                                                                                                                     |  4215 | 01a2bef8-72d2-78a2-b691-65cf56b60334 |     3 | 0                      |
| navigation-5  | 18aa6cde                                                                                                                                                                                                                |  3094 | 01a2bef8-786c-7973-ad17-350e3345e77b |     3 | 0                      |
| navigation-6  | 5e79128d                                                                                                                                                                                                                |  1835 | 01a2bef8-878a-7141-8f18-c06389c688df |     6 | 0 + 1?, 1, 1, 0        |
| codex-1       | 68bd1422 40a77bed 83efc2ce 1a7162b1                                                                                                                                                                                     |  4381 | 01a2bef8-a7c1-7ab3-b770-27c4a48d8f24 |     3 | 0                      |
| codex-2       | 83efc2ce                                                                                                                                                                                                                |  5071 | 01a2bef8-accc-7bd1-95c2-95c201e3cde4 |     3 | 0                      |
| codex-3       | 1a7162b1                                                                                                                                                                                                                |  4795 | 01a2bef8-be71-7d70-a5f4-af9a41eeac8c |     4 | 1, 0                   |
| codex-4       | 88d4fd33                                                                                                                                                                                                                |  4809 | 01a2bef8-c362-7f93-a928-171f033c87b5 |     6 | 1, 0 + 1?, 1, 0        |
| codex-5       | 88d4fd33                                                                                                                                                                                                                |  5358 | 01a2bef8-c8c8-70e3-9bfa-0fd23b785d59 |     6 | 1, 2, 1, 0             |
| codex-6       | 76da7162                                                                                                                                                                                                                |  5022 | 01a2bef8-d88a-7c01-a16e-dd2d996ac93e |     3 | 0                      |
| codex-7       | 76da7162 4202cc9c                                                                                                                                                                                                       |  5204 | 01a2bef8-e308-7a73-bdda-0c0144f2eea8 |     6 | 0 + 1?, 0, 1, 0        |
| codex-8       | 4202cc9c                                                                                                                                                                                                                |  3533 | 01a2bef8-e311-7481-be44-e4e965f09bb6 |     6 | 1, 0, 0, 0             |
| codex-9       | 4202cc9c                                                                                                                                                                                                                |  5709 | 01a2bef9-37f5-7420-bb05-1bf0819d91a1 |     8 | 3, 0 + 1?, 1, 1, 1, 0  |
| codex-10      | 0fcde06d                                                                                                                                                                                                                |  4368 | 01a2bef9-4863-7632-9b52-3a1f16a12f08 |     3 | 0                      |
| codex-11      | 0fcde06d                                                                                                                                                                                                                |  5075 | 01a2bef9-5282-7b70-8dd5-8c1ee06b0314 |     7 | 2, 2, 1, 1, 0          |
| codex-12      | 0fcde06d 48dc0d23                                                                                                                                                                                                       |  4593 | 01a2bef9-85e6-7241-b3ce-dd286ed26d62 |     4 | 0, 0                   |
| codex-13      | ee9bd6df                                                                                                                                                                                                                |  4347 | 01a2bef9-85fe-7311-9c94-8933098dbbe0 |     4 | 1, 0                   |
| codex-14      | 49244895                                                                                                                                                                                                                |  4543 | 01a2bef9-9233-7eb3-b1fd-af3074216bc5 |     3 | 0                      |
| codex-15      | e7a81f73                                                                                                                                                                                                                |  2755 | 01a2bef9-925e-7fc3-8330-2aa13671428f |     3 | 0                      |
| codex-16      | fe592960                                                                                                                                                                                                                |  3564 | 01a2bef9-9d6e-7ae2-ad9f-9bab187712b3 |     5 | 2, 1, 0                |
| agent-1       | 3c6c5dab dbf6bbdd cde7248e efff26ae e26857b7 44fde9ca 2ae26b43 de1bfd72 22509e9e 70a3dfa9 dd42987b be00e9f9 b99e727a fbd39bc9 f8b17af1                                                                                  |  4417 | 01a2bef9-a8f7-7f10-a447-c4d68934844f |     6 | 0 + 1?, 1, 0           |
| agent-2       | bd8bf55c fb9c0cb6 7ba0054a d5ab9c46 f6e74377 ddb930f3 383e61a8                                                                                                                                                          |  4742 | 01a2bef9-a8e6-77d3-9958-fd23dc5e6ce6 |     3 | 0                      |
| agent-3       | 21e1cac8 abea561c e534f39a d6a92c49                                                                                                                                                                                     |  4502 | 01a2bef9-ae65-7d21-b97c-f2654b56b2db |     5 | 1, 2, 0                |
| agent-4       | 88294d2c 9f296fa8 bdd3dffe 898326a6 bb9ca28f                                                                                                                                                                            |  4424 | 01a2bef9-b9a3-77f1-b4e1-982689778f29 |     4 | 1, 0                   |
| agent-5       | 0ec8074a 9b0a07a5 8e878203 685d30ea 061401af                                                                                                                                                                            |  4652 | 01a2bef9-ddd6-7110-a980-f335eb348b85 |     4 | 2, 0                   |
| agent-6       | b721e68b a98cf36c                                                                                                                                                                                                       |  3169 | 01a2bef9-e802-7f62-bf9a-3c19e2442f93 |     4 | 0                      |
| agent-7       | bb561490                                                                                                                                                                                                                |  3106 | 01a2bef9-eec4-78c2-a55a-0974301720a7 |     3 | 0                      |
| focus-1       | 9262de52 807c0d33 25042fde 749ed806 49ede8eb 1d3da781 9d582a12 3b9f04f4 78442d25 981d0a88 06a4af38 efcdc429 1f164471                                                                                                    |  3918 | 01a2bef9-f8e8-73d0-b523-8ca6c3813d42 |     4 | 1, 0                   |
| focus-2       | a36b5f25 e179f996 023bc9ac 88f7caf3 ddef6cd9                                                                                                                                                                            |  4663 | 01a2befa-033f-7893-af51-f3b1df1fe892 |     4 | 1, 0                   |
| focus-3       | c539fa4f 4f428f24                                                                                                                                                                                                       |  2172 | 01a2befa-08c1-7e90-b959-050aee3acc35 |     4 | 0                      |
| focus-4       | f41b21b5                                                                                                                                                                                                                |  2550 | 01a2befa-1dc8-7802-affb-f1d62df65e3a |     3 | 0                      |
| release-1     | 95e2e7b4 f65321a4 140f7ffe 06786fe6 3b9ab17f c2752e78 79cd1b77 7bf33481                                                                                                                                                 |  2353 | 01a2befa-1dc8-74b3-8959-a4be7336b3e5 |     3 | 0                      |
| release-2     | 46c3a05b                                                                                                                                                                                                                |  4154 | 01a2befa-2e51-7701-8bdc-3ad5ba8c3c5f |     3 | 0                      |
| settings-1    | bd173f0e e3a2db6d 5cfd4258 6e60362e 99ae5d88 b3ee093d cad2937d fba803ae 2ac72248 ba0989ce 816bfaaf 567e5940 4f9a6c0d                                                                                                    |  4229 | 01a2befa-2e87-74c1-94e1-a8f07a8ef58d |     3 | 0                      |
| settings-2    | 55781a0b 8906d091 11e57bd2                                                                                                                                                                                              |  4613 | 01a2befa-2e5f-7b50-bfa5-db253579419f |     3 | 0                      |
| settings-3    | df7912e7 e482cb42 a5ad09fa 160605a7                                                                                                                                                                                     |  3224 | 01a2befa-5b0e-7e61-99df-ceaaee94aab7 |     3 | 0                      |
| settings-4    | 15cb208d 65a90984                                                                                                                                                                                                       |  4214 | 01a2befa-7c28-70b3-9ecf-799653c50bf4 |     7 | 2, 1, 2, 1, 0          |
| settings-5    | 071c404d                                                                                                                                                                                                                |  3774 | 01a2befa-7be9-7463-9ed1-dc21eb53e8ba |     5 | 0, 0                   |
| settings-6    | 071c404d                                                                                                                                                                                                                |  2514 | 01a2befa-8c0d-7fe2-8f32-f2facc5fc729 |     3 | 0                      |
| tooling-1     | 1393ef26 6ffd13cd b340378d cb02ed77 f7432353 1da014ca d5d29cf5 ef366371 30b7ab77 9a6a741f 8d126935                                                                                                                      |  3031 | 01a2befa-aa70-7bd1-935e-8bc730475c7f |     6 | 0 + 1?, 1 + 1?, 1, 0   |
| messages-1    | ac2cff2c 0c224ff3 f48959b1 3cb887dd 177da803 cfc73709 1bde3a6f d352f5c5 26e985cf fe3648f0 bf7813dd                                                                                                                      |  4544 | 01a2befa-ba15-7e93-9505-f9c93fe1fe46 |     3 | 0                      |
| messages-2    | 6cd8d759 8bf83ef5 2bbcc29e 8ade105e                                                                                                                                                                                     |  4285 | 01a2befa-e1f9-7633-a37e-3c08f57fdcb2 |     3 | 0                      |
| messages-3    | 8bf83ef5 5d8f9419 f28e3812                                                                                                                                                                                              |  4366 | 01a2befa-ec76-7860-a4ed-6859e1b90ea2 |     5 | 0, 1, 0                |
| messages-4    | 79a7286a c664df93                                                                                                                                                                                                       |  5121 | 01a2befa-f6bb-7a03-a242-04351dcead78 |     4 | 2, 0                   |
| messages-5    | 5d8f9419                                                                                                                                                                                                                |  5540 | 01a2befb-17b6-7b93-af13-b25037bf0b00 |     6 | 0, 1, 2, 0             |
| messages-6    | c664df93                                                                                                                                                                                                                |  4839 | 01a2befb-67dc-7eb2-9bc8-b27b42b4b8ed |     3 | 0                      |
| messages-7    | 6a14eb78 5a91396c                                                                                                                                                                                                       |  4657 | 01a2befb-6d10-7383-b236-067cb4600bd1 |     4 | 0                      |
| messages-8    | 6a14eb78                                                                                                                                                                                                                |  4821 | 01a2befb-9618-7330-aa63-7a98cc23efec |     3 | 0                      |
| messages-9    | 6a14eb78 02b3bf76 d2446de0                                                                                                                                                                                              |  4863 | 01a2befb-d84d-72e0-86f4-3d2f32e13e11 |     3 | 0                      |
| messages-10   | bd48358c fef83e68                                                                                                                                                                                                       |  4269 | 01a2befb-dcf4-7071-b08e-1c6cddb1ae21 |     5 | 1, 1, 0                |
| messages-11   | bd48358c 1c9087c0                                                                                                                                                                                                       |  5052 | 01a2befc-0164-75a3-b609-f8a7f2eb3e11 |     4 | 0, 0                   |
| messages-12   | 921dafaf 6f9daf6a                                                                                                                                                                                                       |  4556 | 01a2befc-102f-74a3-a67e-84add9ff99ca |     6 | 1, 1, 1, 0             |
| messages-13   | a0741ad3 d4c66c2e ddf83b47                                                                                                                                                                                              |  4513 | 01a2befc-5c06-7f20-9fda-60dd7822911c |     3 | 0                      |
| messages-14   | 5a053d40 d3750eed 0b0869dc                                                                                                                                                                                              |  4551 | 01a2befc-71cd-7ea3-a6b9-a97445b5c909 |     3 | 0                      |
| messages-15   | c3967540 fa420478 84f3f03d                                                                                                                                                                                              |  4175 | 01a2befc-7770-7601-8e17-ed3ee15af35d |     3 | 0                      |
| messages-16   | c3967540 524987b3                                                                                                                                                                                                       |  4637 | 01a2befc-7d1a-71e1-ae38-b812c3f29c4d |     3 | 0                      |
| composer-1    | f6d820c2 9d0cfc45 52dfe9ad                                                                                                                                                                                              |  3954 | 01a2befc-7d0e-75f0-82eb-7d1ecf707649 |     4 | 1, 0                   |
| composer-2    | 9d0cfc45 792f2928                                                                                                                                                                                                       |  4893 | 01a2befc-8c8f-7400-b9d4-36207564786c |     3 | 0                      |
| composer-3    | 9d0cfc45 8bf54d0e                                                                                                                                                                                                       |  5050 | 01a2befc-aa24-73b2-a15c-e4f801fbb334 |     3 | 0                      |
| composer-4    | 52dfe9ad                                                                                                                                                                                                                |  4273 | 01a2befc-af5c-7511-9777-c51a634bf997 |     3 | 0                      |
| composer-5    | 9cace0a0                                                                                                                                                                                                                |  3099 | 01a2befc-dc9f-7943-b8b8-039908f713f7 |     5 | 0 + 1?, 1 + 1?, 0      |
| composer-6    | 1c09beda                                                                                                                                                                                                                |  2067 | 01a2befc-e23b-7403-95df-c06fb87f6b3c |     3 | 0                      |
| chat-1        | 5c89980f 856a8555 7a1e0010 b7c4b8c8 087d7191 a4133469 313d731a 70605215 3e3c3543                                                                                                                                        |  4678 | 01a2befc-e816-75f2-a871-3e9c7729e523 |     4 | 0, 0                   |
| chat-2        | d9ecf9d5 fc14cddb d1507234                                                                                                                                                                                              |  4488 | 01a2befc-fb30-70d2-8ee0-fb2c656791dc |     3 | 0                      |
| chat-3        | 7ed2e742 f95d00ee                                                                                                                                                                                                       |  4642 | 01a2befd-09dd-76b0-b573-27aa3fc58187 |     5 | 1, 1, 0                |
| chat-4        | be36ef95 57a39908 f38295ce eb504f00 c2dcd441                                                                                                                                                                            |  4788 | 01a2befd-1046-7e90-bb64-730d7d8df6cb |     5 | 1, 1, 0                |
| chat-5        | cc0c7be1 4309f9fe e039d4df 1ea315ca 6c304b37                                                                                                                                                                            |  4789 | 01a2befd-19ef-7cc1-9312-a2170a770bd9 |     3 | 0                      |
| chat-6        | 3cc4aff6 c06c5335 6945c2c3 ced02a7d de164cf3 15a24f90                                                                                                                                                                   |  4668 | 01a2befd-4357-7192-ba06-5fd82f08b405 |     3 | 0                      |
| chat-7        | 6a67ac92 494e947b 52b57a6c                                                                                                                                                                                              |  4179 | 01a2befd-4334-7ed1-9d0c-dbdb03f90da7 |     3 | 0                      |
| chat-8        | 72b25ab4 350f4156 6d0fd91e                                                                                                                                                                                              |  4635 | 01a2befd-4dff-7973-b24c-08cccfc0ebdd |     3 | 0                      |
| chat-9        | dbdbb482                                                                                                                                                                                                                |  5048 | 01a2befd-78d9-7e51-a172-4b3ffc1068b2 |     4 | 1, 0                   |
| chat-10       | 2b93add7 4c921e92                                                                                                                                                                                                       |  3392 | 01a2befd-7f44-7fc3-9e29-5e4087521da3 |     3 | 0                      |

Before recording checks, 511 distinct reports remain. The consolidated decisions identify 477 supported by source and 34
unverified after investigation. Reviewers used static evidence. No runtime reproductions were attempted. There are no
open leads or missing, stale or conflicting decisions.

- agent-1/l4 — A hidden row's Replace question may put its answers below the window with no scroll path. (omitted after
  recording checks)
- agent-1/l6 — A Replace answer scrolled out of the list can take Enter before its new recovery card is shown.
- agent-6/f1 — Feedback Cancel immediately discards a draft despite the general editor dismissal rule
- codex-11/l1 — Early goal output and worker starts before the resume reply are silently ignored (omitted after
  recording checks)
- codex-4/l12 — A second sequential goal before a steer reply would fail the session as overlapping (omitted after
  recording checks)
- codex-7/l6 — A child command could go uncounted if it starts before parentage is confirmed or arrives after turn
  completion (omitted after recording checks)
- codex-7/l8 — Blocking displacement can restore cancelled composition text in an optional answer (omitted after
  recording checks)
- codex-9/f1 — Late spawn confirmation can put the first assignment beside a subsequent child turn (omitted after
  recording checks)
- codex-9/f2 — Commands started by an old conversation’s still-working child after /clear are omitted from background
  work (omitted after recording checks)
- codex-9/l1 — A command started before child linkage disappears from background tracking when its turn ends (omitted
  after recording checks)
- codex-9/l9 — A live thread start during an early activity lookup can lose to an older idle reply (omitted after
  recording checks)
- composer-5/l10 — Undo during composition can undo the meaning of an earlier paste one step too soon (omitted after
  recording checks)
- composer-5/l8 — A spelled paste can commit unfinished input-method text that ordinary Paste replaces (omitted after
  recording checks)
- composer-6/l1 — Long drafts can crowd the transcript out of a small closed chat at maximum zoom (omitted after
  recording checks)
- environment-8/l4 — A host round trip during checkout setup refresh can leave the launcher waiting for a reply it
  already discarded (omitted after recording checks)
- focus-1/l2 — Scrolling a sidebar control fully out of view can put its old help over an open popover for a frame
- focus-3/l1 — A tall approval queue can still cover Linux window buttons during a dialog (omitted after recording
  checks)
- focus-4/l3 — M ignores right clipping only at widths below the shipped minimum (omitted after recording checks)
- hosts-4/l14 — A late session-absent answer skips the tunnel cleanup performed for the same timely answer (omitted
  after recording checks)
- hosts-8/l2 — Import can pass its live check before a conflict freezes and begin replacement afterwards
- launch-14/l7 — A composition started under a held setup button may retire the question during the save (omitted after
  recording checks)
- launch-5/l2 — Reconfirming a pending default releases it for any further replacement before history settles (omitted
  after recording checks)
- launch-5/l3 — A host pick from the old frame can clear the folder warning for a replacement installation (omitted
  after recording checks)
- lifecycle-5/l9 — Desktop license output may silently succeed on a read-only stdout (omitted after recording checks)
- messages-4/l1 — A dropped ACP configuration notification can leave the old model’s context on screen (omitted after
  recording checks)
- misc-1/l5 — Wayland would skip automatic session selection if an input method resent composition text without a press
  during a pending create (omitted after recording checks)
- misc-1/l9 — Held Backspace can cross a shell exit after a click followed solely by input-method keys (omitted after
  recording checks)
- navigation-1/l1 — Offset marks may change spacing at RTL row breaks (omitted after recording checks)
- navigation-6/l6 — Bell Retry can leave the loss warning beyond keyboard reach under a tall host title
- settings-2/l2 — Wayland input-method digits can queue a template despite the keypad exclusion (omitted after recording
  checks)
- terminal-8/f1 — A receipt timeout reports a lost connection even if only output failed (omitted after recording
  checks)
- tooling-1/l4 — Interrupted boat manifest copy could leave warm runs repeatedly reporting missing references (omitted
  after recording checks)
- tooling-1/l6 — Two executors flagging the same stall could both get permission to notify (omitted after recording
  checks)
- voice-2/l7 — A fresh modifier immediately after native activation may be sampled as already down (omitted after
  recording checks)

The primary reviewers used 53,214,435 uncached input tokens, 2,441,195,328 cached input tokens and 2,413,984 output
tokens. The 597 active reports include 86 duplicates. The six final recording turns preserved the disputed findings
under their original IDs. No further discovery ran on those turns.

One coverage reviewer compared all 596 original reports, seven revised records and six later revisions. Its initial
programmatic search left a reading gap. The same reviewer read the entire index, filters, routed summaries and matching
sections directly before completing the comparisons. The 58 independent reviewers used the same model and effort. They
checked 333 decisions on 309 records, agreeing with 316, disagreeing with 13 and leaving four ambiguous. Agreement to a
merge preserves the other report's evidence. Two reports about when Codex first mentions a command remain distinct,
though the check agreed that neither establishes the required ordering in shipped Codex.

The Trash question can freeze different checkouts under indistinguishable totals. That stays in highest pending
confirmation of the timing. A prompt carried across a failed clear and a host takeover also stays in highest under the
rule for disputed reductions. The reviewers recommend high for unintended dispatch, with no established loss of work.
The recipe import warning still deserves review even though the missing draft predates the change. Save as template
moves to high because even edits made during the write can be lost. The report about clearing cached checkouts concerns
the assurance made to the user. The deletion of an older nested checkout itself is an accepted gap.

The result is based on 5a5aa4bdc64ba86631ac3c011831fc01126a67ab. The 27 intervening commits did not move the checkpoint.
The same coverage reviewer reconciled 14 affected comparisons. A fresh reviewer agreed with all three updated exclusions
in recheck.json. The folder click fix landed in #7187. The earlier decision about sending a different recording stands.
A sustained Cancel press losing newly added speech and a single Enter reaching a recovery card after group collapse
remain separate from the two removed entries. The latter still depends on layout and event timing.

Four new items remain unverified after investigation. They concern import during a host identity conflict, scrolling to
the permanent deletion warning, Replace on a recovery card and a tooltip covering a menu. The feedback extension also
leaves open whether the general editor rule applies to Cancel. Each file records the evidence and remaining premise.

The result adds 415 items (highest 37, high 15, other 363), extends 16 existing entries with 18 distinct reports and
omits 78 distinct reports.

Private run 932d91ff-e140-48fa-8b21-49db548638a5 retains plan.json, summary.json with per-pass IDs, register.json,
verdicts.json and review/inventory.tsv. Each group under review/ has its source.patch, manifest.json, findings.jsonl,
progress.md, report.md, replies and numbered delivery audits. See review/dispositions.jsonl and review/consolidated.json
for the decisions and review/coverage/ for the original and revised assessments.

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

## Review through a0074f6b

This review stops at the first whole commit past the requested 200,000 changed lines. The range is
`e734645f07093eba5de0e895f525f62ace42e65b..a0074f6bfa0191327f5153bc9e35a56e26375e58`. It includes 554 commits, of which
222 touch the review scope. Counting additions and deletions across individual patches with renames detected gives
200,596 lines. A scratch adaptation of the inventory and grouping tool kept the cutoff and both sides of renames.
Counting every file moved by the GPUI upgrade as a deletion and an addition would have put that change alone over the
limit.

Of 7,565 per-commit paths, 2,254 are product code or tests, 632 are specifications, 61 are executable tooling or
configuration and 3 are build configuration or shipped notices. The other 4,615 are repository workflow metadata,
historical records or prose. The inventory gives the exclusion for each path.

The review completed with no unread patch ranges and no outstanding interface questions. The final delivery audits match
all 307,319 patch lines including context and headers (14,794,058 bytes). Seven clipped reads received no credit.
Complete reads cover those ranges. The only unrecognized records were configuration updates. All 79 Codex sessions used
`gpt-6.3-astra` at medium effort. They synthesized on turn 2 and ended discovery with an empty pass. The speech-1
reviewer resumed the same session after a blocked turn and completed its source and contract checks. The review used no
builds or runtime reproductions.

The table counts new distinct findings in each discovery pass, with a question mark for those unverified after
investigation. Recording continuations count toward turns only. There were 408 turns and 244 successful discovery
passes.

| Group and PRs                                                                  | Patch lines | Session                              | Turns | New per search                    |
| ------------------------------------------------------------------------------ | ----------: | ------------------------------------ | ----: | --------------------------------- |
| approval-1 #6044, #6073, #6129, #6172, #6173, #6184                            |        4498 | 01a2b581-d89c-75f3-a8e5-5d88b72d39cb |     3 | 0                                 |
| approval-2 #6192, #6219, #6280, #6291, #6300                                   |        3335 | 01a2b581-d9af-7c32-83b9-787c2ac13151 |     6 | 2, 0, 0, 0                        |
| work-1 #6039, #6043, #6045, #6047                                              |        4334 | 01a2b581-d9ce-74a3-848d-5feaa5fa4251 |     4 | 1, 0                              |
| work-2 #6047                                                                   |        4558 | 01a2b581-d9a8-7183-aeac-5c871852b548 |     8 | 2, 2, 1, 1, 1, 0                  |
| work-3 #6047, #6050                                                            |        2543 | 01a2b581-d963-7493-9d92-526e110344a1 |     5 | 1, 1, 0                           |
| tools-1 #6042, #6048, #6049, #6057, #6051, #6063, #6084, #6085, #6131          |        3506 | 01a2b581-da1d-7132-9c93-5e815c08688f |     7 | 1, 1, 3, 1, 0                     |
| gpui-1 #6052, #6053, #6054                                                     |        3993 | 01a2b581-d9da-7353-9705-f9a561ca7c82 |     4 | 1, 0                              |
| dependencies-1 #6052                                                           |        5158 | 01a2b581-d918-7c71-b996-32accc9c271b |     3 | 0                                 |
| core-1 #6052                                                                   |        6572 | 01a2b581-d9a8-7831-ada4-ccf55d5c44d7 |     3 | 0                                 |
| core-2 #6052                                                                   |        2950 | 01a2b581-d8e6-7790-9918-c643a4802238 |     4 | 1, 0                              |
| locks-1 #6052                                                                  |        7233 | 01a2b581-d984-7d63-8e5b-77785658eb6a |     3 | 0                                 |
| locks-2 #6052                                                                  |        5955 | 01a2b581-d9a9-79e2-ba1c-9fb487eee510 |     3 | 0                                 |
| locks-3 #6052                                                                  |        4507 | 01a2b581-d9ae-79c2-8f8b-b0527ab0f1e5 |     3 | 0                                 |
| locks-4 #6052                                                                  |        4666 | 01a2b581-d96d-7e62-a36b-1c7c6847c5b7 |     3 | 0                                 |
| linux-1 #6052                                                                  |        1953 | 01a2b581-d95b-7e60-a6b7-62f08000bc30 |     5 | 1, 1, 0                           |
| macos-1 #6052                                                                  |        4485 | 01a2b581-ef74-7642-8b3f-4b038a2dfa9c |     4 | 1, 0                              |
| wgpu-1 #6052                                                                   |        5787 | 01a2b584-318c-7613-aebd-887d1b0025d4 |     4 | 0, 0                              |
| drawing-1 #6052                                                                |        4684 | 01a2b584-7e79-7d32-8046-c845afa1e974 |     3 | 0                                 |
| drawing-2 #6052                                                                |        6689 | 01a2b584-a2f0-7d51-bd0f-88bf96c8cebc |     5 | 1, 1, 0                           |
| drawing-3 #6052                                                                |        4133 | 01a2b584-c145-7073-9427-f34d32e7b4a7 |     4 | 1, 0                              |
| examples-1 #6052                                                               |        2801 | 01a2b585-4423-7f51-8408-a0d68ba88b62 |     5 | 1, 1, 0                           |
| window-1 #6052                                                                 |        4163 | 01a2b585-5b0b-7a30-a79d-9c4092dc4210 |     6 | 0, 2, 1, 0                        |
| patches-1 #6052                                                                |        7872 | 01a2b585-6962-77b3-ac58-6e4b8c219c05 |     4 | 1, 0                              |
| patches-2 #6052                                                                |        1474 | 01a2b585-ed2d-71a0-86b1-7fb0865d49bb |     3 | 0                                 |
| questions-1 #6059                                                              |        4910 | 01a2b586-2ec4-7583-849f-418de61f56fb |     4 | 2, 0                              |
| questions-2 #6059, #6060                                                       |        5175 | 01a2b586-62e3-77b3-93d6-82ad8c29eeb7 |     4 | 2, 0                              |
| questions-3 #6061, #6065                                                       |        2649 | 01a2b586-b9ec-7df3-bb4e-0dda6cacd90d |     7 | 1, 1, 1, 2, 0                     |
| questions-4 #6065                                                              |        5316 | 01a2b587-12be-7352-8ec4-ae4ec775db62 |    12 | 2, 2, 4, 3, 0, 2, 0 + 1?, 1, 4, 0 |
| questions-5 #6065                                                              |        2938 | 01a2b587-276e-7572-939f-4b3fe8a57c03 |     5 | 1, 0, 0                           |
| streams-1 #6068, #6162, #6247, #6249, #6250, #6251, #6270, #6272               |        4153 | 01a2b587-33b1-7572-bcaf-a7748b7fdc87 |     7 | 3, 3, 3, 0, 0                     |
| streams-2 #6276                                                                |        2851 | 01a2b587-3e23-7c63-8deb-c85a4448d675 |     4 | 1, 0                              |
| settings-1 #6069, #6070, #6089, #6093                                          |        4490 | 01a2b587-78e3-7f23-832c-3daa28aef6dc |     5 | 1, 1, 0                           |
| settings-2 #6094, #6095                                                        |        2027 | 01a2b587-d4ec-7362-8515-485e96401fd1 |     3 | 0                                 |
| tables-1 #6071, #6110, #6111                                                   |        4772 | 01a2b588-4328-7511-b9ae-ee408296a513 |     4 | 1, 0                              |
| tables-2 #6130, #6252, #6269                                                   |        2976 | 01a2b588-8251-7cc2-809b-747a57a439b7 |     4 | 2, 0                              |
| clear-1 #6072, #6074, #6168, #6169, #6170                                      |        4131 | 01a2b588-8ae8-7173-9473-c611f62a44f0 |     7 | 2, 1, 1, 1, 0                     |
| clear-2 #6171                                                                  |        1259 | 01a2b588-dec4-7633-88cc-86a3a2f62016 |    10 | 1 + 1?, 1, 1, 1, 1, 1, 0, 0       |
| tunnels-1 #6076, #6077, #6078, #6079, #6157                                    |        1673 | 01a2b589-283e-7553-898a-26132e3ef580 |     4 | 2, 0                              |
| credentials-1 #6080, #6082, #6136, #6137, #6149, #6158                         |        3751 | 01a2b589-c4ac-7903-9591-3d117e4baaa7 |     6 | 1, 2, 0                           |
| credentials-2 #6159                                                            |        1572 | 01a2b58a-8c8f-7b13-84b5-828fba0bbf3c |     4 | 1, 0                              |
| templates-1 #6075, #6083, #6091                                                |        4553 | 01a2b58a-caae-7633-80b4-d37a82558996 |     3 | 0                                 |
| templates-2 #6092, #6156, #6302, #6303, #6305                                  |        3077 | 01a2b58b-153f-7c72-a2f5-ee77c6b6f0fe |     3 | 0                                 |
| create-1 #6086, #6087                                                          |        4710 | 01a2b58b-7939-7f72-a09b-8baaa3444f1a |     3 | 0                                 |
| create-2 #6090                                                                 |        4294 | 01a2b58c-5452-77a0-b75f-2aeb5a139ec4 |     3 | 0                                 |
| systemd-1 #6096, #6097, #6098                                                  |        3620 | 01a2b58c-67eb-7c42-8740-ea592743b182 |     3 | 0                                 |
| systemd-2 #6104, #6138                                                         |        4071 | 01a2b58c-c855-7df2-93b2-51661b6730db |     5 | 1, 1, 0                           |
| systemd-3 #6155                                                                |        2601 | 01a2b58c-cc71-7f41-aa02-f419373a4f15 |     5 | 1, 3, 0                           |
| composer-1 #6106, #6107                                                        |        2486 | 01a2b58c-d2cd-73a1-88db-d849a2ce8685 |     6 | 1, 1, 1, 0                        |
| composer-2 #6107                                                               |        4404 | 01a2b58d-015f-7631-ae40-4d2291810a89 |     8 | 1, 1, 1, 0, 1, 0                  |
| keys-1 #6126, #6127, #6128, #6120, #6121, #6122, #6123, #6124, #6125, #6304    |        4244 | 01a2b58d-6805-7b42-a010-5de864a262fa |     9 | 0 + 1?, 0 + 1?, 1, 2, 0, 0        |
| render-1 #6118, #6119, #6134, #6246, #6248                                     |        5023 | 01a2b58d-8235-7612-a49a-fce2780143f2 |     3 | 0                                 |
| render-2 #6279                                                                 |         873 | 01a2b58d-a10c-72f2-9a38-d16883eb964b |     3 | 0                                 |
| warnings-1 #6141, #6142, #6143, #6150, #6151, #6152                            |        4898 | 01a2b58d-a4e4-7442-9d51-684c7ff643fc |     3 | 0                                 |
| warnings-2 #6153, #6144, #6145, #6146, #6148, #6306, #6319, #6321              |        3690 | 01a2b58e-00ed-7eb1-98a7-4647a05dc1c6 |     7 | 1, 1, 1, 1, 0                     |
| restart-1 #6140, #6154, #6163, #6181                                           |        4361 | 01a2b58e-3ec6-72c1-91e1-3a148d6882b9 |     5 | 2, 1, 0                           |
| restart-2 #6182, #6183                                                         |        4035 | 01a2b58e-e156-73b0-b80e-1cf5c45a0094 |     6 | 1, 2, 0                           |
| folders-1 #6164, #6165, #6166, #6160, #6222, #6223, #6224, #6225, #6226, #6227 |        4030 | 01a2b58f-61ba-7be2-99ab-a11d38b6f5db |    10 | 1, 1 + 1?, 1, 1, 1, 1, 0          |
| folders-2 #6228, #6229                                                         |         906 | 01a2b58f-eb4d-74e0-b60c-85b53ad09d9d |     3 | 0                                 |
| menus-1 #6175, #6176, #6177, #6178, #6179                                      |        4416 | 01a2b590-b3cc-72b0-a817-4e2d6abc18a1 |     7 | 0 + 1?, 1, 1, 1, 0                |
| menus-2 #6147                                                                  |         587 | 01a2b590-ee30-7cf1-bb95-9fab87fdaea1 |     4 | 0, 0                              |
| delete-1 #6208, #6209, #6210, #6211, #6212, #6213                              |        4454 | 01a2b591-41f4-7273-90f0-1840c107d0c8 |     6 | 3, 2, 1, 0                        |
| delete-2 #6214, #6215, #6216                                                   |        4808 | 01a2b591-84db-74c1-b5bc-cfce1948ce84 |     4 | 1, 0                              |
| updates-1 #6196, #6197, #6198, #6199, #6200, #6201, #6203, #6205               |        4001 | 01a2b591-a44c-7bc3-a563-0f7498f77d54 |     5 | 2, 2, 0                           |
| confirm-1 #6253, #6254, #6255, #6256, #6257                                    |        4477 | 01a2b592-092b-7790-9c7d-47540a533f24 |    11 | 2, 1 + 1?, 1, 1, 0, 1, 1, 0       |
| resume-1 #6185, #6188, #6202, #6204, #6220, #6221                              |        4851 | 01a2b592-c7ba-7be0-a5db-e1b26c03a954 |     7 | 2, 1, 1, 1, 0                     |
| resume-2 #6231                                                                 |        1317 | 01a2b592-dddd-7311-a0a7-5462fdcdda19 |     3 | 0                                 |
| speech-1 #6180                                                                 |        4555 | 01a2b592-e1b4-77d0-997f-a5f334dec3dd |     8 | blocked, 2, 2, 1, 0, 0            |
| speech-2 #6187                                                                 |        2851 | 01a2b593-3a22-7890-a30f-b94c90ff2345 |     9 | 1, 1, 1, 1, 1, 1, 0               |
| speech-3 #6217, #6244                                                          |        4518 | 01a2b593-5df3-7541-9815-1b29f858f2d8 |     9 | 1, 1, 1, 1, 1, 1, 0               |
| history-1 #6258, #6259, #6268, #6273, #6274, #6277, #6271, #6275               |        4316 | 01a2b593-dabe-7da1-9b66-4eb4cf06780c |     5 | 2, 1, 0                           |
| history-2 #6278                                                                |         427 | 01a2b593-ed31-72c3-87fc-0b10bf40dfee |     3 | 0                                 |
| sandboxes-1 #6190, #6194, #6207, #6218, #6233, #6245                           |        4560 | 01a2b594-07b7-7462-994c-02d9b538486b |     8 | 4, 2, 1, 2, 0 + 1?, 0             |
| config-1 #6260, #6261, #6262, #6263, #6264, #6265, #6266, #6267                |        4187 | 01a2b594-163a-70c2-b8f4-509aa6b269db |     4 | 1, 0                              |
| containers-1 #6234, #6235, #6236, #6237, #6238, #6239, #6240, #6241            |        4764 | 01a2b594-7896-7b50-8a70-a7108611763c |    13 | 1, 1, 2, 1, 1, 1, 1, 1, 1, 2, 0   |
| host-1 #6242                                                                   |        4556 | 01a2b595-b177-7e82-b001-2b185a5cccdf |     6 | 2, 2, 2, 0                        |
| host-2 #6243, #6307                                                            |        4607 | 01a2b595-c45b-7ec2-b80e-657ceafb1fa4 |     3 | 0                                 |
| upload-1 #6281, #6282, #6283, #6284, #6285, #6286                              |        4589 | 01a2b596-e514-7431-9789-a29deb3254cb |     5 | 3, 2, 0                           |
| download-1 #6287, #6288, #6289, #6290                                          |        3667 | 01a2b596-e582-7c90-9d8b-c5712884eae1 |     5 | 2, 1, 0                           |
| brick-1 #6088                                                                  |        2443 | 01a2b597-3c39-72e3-bc51-6125340b9889 |     3 | 0                                 |

The 700 active reports yielded 623 distinct findings supported by source and 18 unverified after investigation. These
counts precede recording checks. The latter records are `brick-1/f3`, `clear-2/l5`, `confirm-1/l11`, `credentials-1/l2`,
`delete-2/f2`, `download-1/f1`, `folders-1/l13`, `keys-1/l1`, `keys-1/l10`, `keys-1/l14`, `keys-1/l7`, `menus-1/l6`,
`questions-4/l29`, `restart-2/l5`, `sandboxes-1/l26`, `sandboxes-1/l7`, `tables-2/l6`, `tunnels-1/l2`. Their findings
logs give the evidence, the missing premises and what would settle them.

The initial 697 reports yielded 621 distinct source-supported findings and 17 unverified after investigation. A separate
coverage agent compared 782 records with the current rules, plans, known issues and queue. Later fixes count only for
the parts they address. A changed promise alone does not establish a runtime fix. The review stops at the pinned tip
even where a later correction informs a recording decision.

53 independent consultations checked 473 proposed decisions. These include 258 coverage decisions, 77 combinations, 70
set-aside candidates, 15 withdrawals or retractions, 11 reviewer proposals, 37 narrower descriptions and five priority
reductions. The consultants agreed with 455 within the stated limits, disagreed with 14 and found four ambiguous. The
counts are decisions, not findings. The same report can require several checks.

- Five original reviewers took one more turn each to record six decisions. The case-insensitive cleanup fixture and the
  whole-name cleanup rule remain as narrower findings. The generation-zero retry after a restore remains unverified and
  in the highest bucket. The session-row reveal and the tab opened after confirming a queued replacement also stay
  there. The recipe cleanup exception applied at the reviewed revision. The independent check rejected that basis today
  but confirmed a later fix. The item records both conclusions.
- The two failed-start reports distinguish early shutdown from losing a chance to identify the child on a second
  connection. The latter evidence belongs with the retry. Both routes remain. Two reports about a moving session menu
  stay together. The demonstrated result is an unintended Pin. The stronger consequence depends on a separate,
  unestablished sequence.
- Other disagreements retained keyboard access to a refusal, retrying an unmoved pointer, stale guidance on opening a
  form, the Mac close shortcut's first-input condition, ambiguous wording about a newer lease, a paste surviving a
  refusal, an outstanding sandbox creation, leftover recording metadata and the transfer test's untested failure path.
  Narrow agreements also leave the hidden command menu's Escape hint and other partial fixes in the queue.

The six extensions concern repeated tool starts, right-to-left approval and question text, stale advice on a repeated
creation request, manual installation on an unsupported host, an empty first message and promises about moving a
checkout to Trash. Their priorities are unchanged. Three new items remain unverified after investigation. One concerns a
retry after restoration, one ordering of late failure notices, and one a change to the confirmation preference during a
tab close.

Coverage compares against `1f1644719cdae76793179f47318d03cf877620eb`, the fetched main when this run started. The result
is based on `e00adbbc9b92ecc2a3fb6646c78cc402eaf4373d`. In between, no other review moved the checkpoint or changed any
item extended here. The later commits remain outside the reviewed range. The reviewers' original attribution is included
for issues that predate the change but still affect the reviewed behavior.

The queue adds 494 items (29 `highest`, 33 `high`, 432 `other`). 6 existing items gained evidence.

Private run `9c63a54c-329e-4823-aff0-04c1ceded4e1` holds the per-commit inventory, group assignments, patches, manifests
and turn audits. For each group see `findings.jsonl`, `report.md` and the numbered replies. `summary.json` gives the
session and per-pass IDs. `dispositions.jsonl` and `consolidated.json` reconcile the groups. See
`coverage/answers.jsonl`, `checks/register.jsonl` and `checks/verdicts.jsonl` for the recording checks. Primary reviewer
usage was 31,692,735 uncached input, 1,647,711,028 cached input and 1,733,020 output tokens.

## Review through e734645f

The review covers `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b`. Of 119 commits
(0 merge commits), 21 touched product code, tests, executable maintainer tooling or the module spec tree; the table
lists their PRs. The other 98 touched only excluded material. The inventory classifies all 685 per-commit paths. The 311
in scope are product code and tests (220), spec tree (89) and maintainer tooling and configuration (2). The 374 excluded
are plans and reports (214), review feedback queue (64), historical records (30), release prose (20), TODO, flake and
bug records (16), decision ledgers (16), agent instructions (5), ordinary documentation (5) and effort briefs (4).

The review is complete and ended quiescent. The eight groups ran as Claude Code `claude -p` sessions with
`claude-opus-5-6` at medium effort, the commissioning session's own configuration. The delivery audits matched every
mandatory patch line (31,275 lines, 1,723,012 bytes) with no missing ranges, rejected packets or unfinished calls. Their
only `unrecognized` records were `system:status` stream records, which carry no tool output. Each group synthesized on
turn 2 and ended with an empty discovery pass. Reviewers worked from source and contracts and ran no repository tests or
builds. They read the rules that govern their changes in full but not every index-tier rule or neighbouring spec
summary.

| Group                                                       | Patch lines | `claude` session                     | Turns | New per search |
| ----------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| acp-approvals (`#6002`, `#6022`, `#6030`, `#6033`, `#6035`) |        4809 | 829d3b8c-61d4-422d-8ebc-c81ebead83ce |     5 | 0, 1, 0        |
| direct-listing (`#6008`)                                    |        2767 | 1f1ac252-f210-41be-a43a-bef7609b5d51 |     4 | 0, 0           |
| direct-restart (`#6001`, `#6004`, `#6010`)                  |        3760 | 1545829a-da40-436b-9100-89d26bec7174 |     5 | 0, 1, 0        |
| prompt-ids (`#6026`)                                        |        4290 | 1b1dc031-4e80-4c46-91cb-d756b5ccc626 |     4 | 0, 0           |
| gui-prompts (`#6028`)                                       |        3947 | 6ab7ccea-17fc-4d18-b769-f3aa0a2c583a |     6 | 1, 1, 0, 0     |
| gui-consent (`#5993`, `#6006`, `#6009`, `#6024`, `#6027`)   |        3680 | d40ec69c-19e4-4f50-9b16-7d8eaeb5a8fc |     4 | 1, 0           |
| launch-options (`#6029`)                                    |        3479 | b49ecaab-d411-484b-ada7-111fd87df613 |     3 | 0              |
| helm-config (`#5995`, `#6003`, `#6005`, `#6007`)            |        4543 | ec19d355-32d9-4fb6-9073-cde19abed663 |     3 | 0              |

Reviewers logged 34 active findings and withdrew three records that later findings replaced (`direct-restart/c9`,
`helm-config/l1` and `helm-config/l2`). Three of the 34 duplicate items already in the queue (`DR11`). Two more are the
same defect as another group's finding: `prompt-ids/f2` as `gui-prompts/l1`, and `gui-prompts/l4` as `prompt-ids/f1`.
One finding, `direct-listing/l1`, stays unverified after investigation and is not queued (`DR10`). Several others are
only likely, and their files name the unverified premise. The commissioner turned one set-aside candidate,
`gui-consent/c6`, into an item after the drop check disagreed with setting it aside. Its reviewer's session was already
closed, so its log still calls it a candidate. The other 87 set-aside candidates stay in the logs.

Two fresh-context agents judged the drop register, one the approval entries and one the rest. "No route" means
`FILTER.md`, "Harm whose route is not established in shipped code":

- `DR1` (`acp-approvals/f1`, a tool message behind other text on its line; candidates `c4` and `c10` are variants):
  `AGREE`, no route, and outside `highest`.
- `DR2` (`acp-approvals/f2`, output lost between turns together with a refused `/clear`): `AGREE`, no route only.
  `R-2G0T3` describes this gap without accepting it, and the question about it in
  `plans/reports/lost-tool-details.report.md` stays open.
- `DR3` (`acp-approvals/f4`, an update for a tool call never announced): `AGREE`, no route, and outside `highest`.
- `DR4` (`acp-approvals/f5`, approvals that leave out `rawInput` and `_meta`): `AGREE` for the part `R-2G0T3` accepts.
  The conflict with `R-N40W8` is recorded.
- `DR5` (`acp-approvals/f6`, output lost under an older build): `DISAGREE`, so it is recorded.
- `DR6` (`acp-approvals/f7`, a request without a call ID): `AGREE`, no route.
- `DR7` (`acp-approvals/l1`, tool activity after a turn's answer): `AGREE`, no route.
- `DR8` (`direct-listing/f2`, Uninstall after a supervisor restart): `DISAGREE`, so it is recorded.
- `DR9` (`gui-consent/c6`, bulk Replace with open tabs and confirmations skipped): `DISAGREE`, so it is recorded.
- `DR10` (`direct-listing/l1`, a refused agent host keeping a sandbox running): `AGREE`, no route. `R-0AT2H` does not
  cover it.
- `DR11` (`gui-prompts/l3`, `l6` and `c4`): `AGREE`, already queued.
- `DR12` (`gui-prompts/c6`, a paste lost while a refused prompt returns): `AGREE`, under `FILTER.md`, "Rare,
  self-correcting glitches and imprecise diagnostics".
- `DR13` (whether losing a submitted prompt's text is outside `highest`): `DISAGREE` for `gui-prompts/l7` and
  `direct-restart/f5`, `AMBIGUOUS` for `gui-prompts/l1` and `l9`, so all four are `highest`. `AGREE` for
  `direct-restart/f1`, whose defect is the missing warning.

The queue adds 21 new items (5 `highest`, 3 `high`, 13 `other`). Five existing items gained new routes or evidence.
`trailing-bulk-replace-loses-unpublished-conversation.md` stays `highest` and
`trailing-closed-run-cutoff-retraction-maybe-sent.md` stays `other`. Following `DR13`,
`trailing-bind-run-clears-retracting-on-replacement.md` and `trailing-multiple-before-clear-in-flight-dropped.md` moved
from `other` to `highest`. `trailing-retracting-missing-before-clear.md` moved from `other` to `high`, to match the new
`trailing-cutoff-prompt-note-claims-not-received.md`, which has the same consequence.

Private run `49f55b64-44ef-47fe-afb9-c8dfd78b50e8` holds the inventory, the group patches, manifests, briefs, findings
logs, turn streams, audits, dispositions, `consolidated.json`, the coverage answers, and the drop register with its
verdicts. Reviewer usage across the 34 turns was 5,622,235 uncached input tokens (cache writes included), 65,872,138
cache-read tokens and 574,640 output tokens.

## Review through 02a74e95

The review covers `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321`. Of 212 commits
(0 merge commits), 50 touched product code, tests, executable maintainer tooling or the module spec tree; the table
lists their PRs. The other 162 touched only excluded material. The inventory classifies all 896 per-commit paths. The
343 in scope are product code and tests (243), spec tree (80) and maintainer tooling and configuration (20). The 553
excluded are plans and reports (297), review feedback queue (88), decision ledgers (58), release prose (42), historical
records (36), agent instructions (15), TODO, flake and bug records (9), effort briefs (5) and ordinary documentation
(3).

The review is complete and ended quiescent. The eight groups ran as Claude Code `claude -p` sessions with
`claude-opus-5-6` at medium effort, the commissioning session's own configuration. The delivery audits matched every
mandatory patch line (30,902 lines, 1,702,090 bytes) with no missing ranges, rejected packets or unfinished calls. Their
only `unrecognized` records were `system:status` stream records, which carry no tool output. Each group synthesized on
turn 2 and ended with an empty discovery pass. `labels-and-tooling` found nothing in any of its three passes, but the
first skipped the tooling commits and the second skipped `#6012` to `#6015`, so each got a pass of its own. Reviewers
worked from source and contracts and ran no repository tests or builds. They read the rules that govern their changes in
full but not every index-tier rule or neighbouring spec summary.

| Group                                                                                            | Patch lines | `claude` session                     | Turns | New per search |
| ------------------------------------------------------------------------------------------------ | ----------: | ------------------------------------ | ----: | -------------- |
| tables-parts-and-titles (`#5922`, `#5924`, `#5927`, `#5928`, `#5932`, `#5933`, `#5951`, `#5989`) |        5321 | 949fd9b2-3357-4a9f-87e7-ff187138fe7e |     3 | 0              |
| tables-drawing (`#5940`)                                                                         |        4138 | 8be6a45d-07e5-412e-9625-7ef6f0ae08fd |     3 | 0              |
| slash-menu (`#5955`–`#5957`, `#5960`, `#5971`, `#5998`, `#5999`)                                 |        3621 | cba903f3-8b11-4dc2-b672-4f5dc7497ef2 |     3 | 0              |
| links-and-agent-text (`#5962`, `#5965`, `#5966`, `#5996`, `#5997`)                               |        2873 | 2512d99b-7cb7-41f1-9fea-b88cac4c1af0 |     3 | 0              |
| questions-and-guards (`#5961`, `#5984`, `#5988`, `#5991`, `#5992`, `#5994`)                      |        3342 | 26093ada-78f1-43bc-aea4-783ac5736b40 |     4 | 1, 0           |
| supervisor-direct-agents (`#5958`, `#5959`, `#5963`, `#5964`, `#5967`, `#5973`, `#5977`)         |        4436 | b935667e-aede-4e69-bbba-6bd1991835a0 |     5 | 1, 2, 0        |
| helm-config-and-hosts (`#5969`, `#5972`, `#5974`, `#5975`, `#5979`, `#5983`, `#5986`, `#5987`)   |        2989 | b8ab7a8d-4556-4d08-8b10-f4ad0288d6fe |     3 | 0              |
| labels-and-tooling (`#6000`, `#6012`–`#6018`)                                                    |        4182 | decf3760-e3b4-4855-aa65-c872d7341eda |     5 | 0, 0, 0        |

Reviewers logged 19 active findings and withdrew one (`helm-config-and-hosts/f1`). Two of the 19 duplicate items already
in the queue. The commissioner and the drop check also turned three set-aside candidates into items. No finding was left
as unverified after investigation, but several are only likely, and their files name the unverified premise. The other
97 set-aside candidates stay in the logs.

One fresh-context agent judged the drop register:

- `DR1` (`slash-menu/f2`, Enter on `/clear` right after a reconnect): `DISAGREE`, so it is recorded.
- `DR2` (`helm-config-and-hosts/f1`, an Add sandbox answer across an import): `AGREE` for the ordinary app flow. The
  remainder, a connection lost during the import, is recorded.
- `DR3` (`supervisor-direct-agents/f1`, Stop's ended-agent guard): `AGREE` that it is outside `highest`. It is recorded
  as `other`.
- `DR4` (`supervisor-direct-agents/f2`, the same guard for Delete and Replace): `AGREE`, accepted by `R-9BG71`.
- `DR5` (`questions-and-guards/c5`, approval cards' pause and window activation): `AGREE`, no harmful route established.
- `DR6` (`slash-menu/c2`, a `/clear` click over a conversation drawn under the reconnect card): `DISAGREE`, so it is
  recorded.
- `DR7` (`helm-config-and-hosts/l1`, a failed credential lookup after a take-over): `AGREE`, no route other than a
  storage error.
- `DR8` (`helm-config-and-hosts/f2`, a retired containerized session refusing Delete): `AGREE`, under `FILTER.md`,
  "Upgrades from older releases combined with another rare condition".
- `DR9` (`questions-and-guards/f3`): `AGREE`, already queued as
  `trailing-bulk-env-reword-moves-gone-target-to-others.md`.
- `DR10` (`supervisor-direct-agents/f6`): `AGREE`, already queued as `trailing-acp-gap-keeps-stale-tool-actions.md` and
  `trailing-acp-overlong-tool-call-dropped.md`.

The queue adds 18 new items (7 `highest`, 0 `high`, 11 `other`) and extends none. The commissioner raised two from the
reviewers' `other` to `highest`: `trailing-permission-option-off-window-counts-shown.md` and
`trailing-bulk-replace-loses-unpublished-conversation.md`. It also recorded
`trailing-hung-shell-tab-blocks-close-and-delete.md`, which the reviewer had set aside as older than the range.

Private run `c4aca11f-bdb8-4d1e-ba5f-a172f866535f` holds the inventory, the group patches, manifests, briefs, findings
logs, turn streams, audits, dispositions, `consolidated.json` and `register.md`. Reviewer usage across the 29 turns was
5,928,968 uncached input tokens (cache writes included), 63,807,738 cache-read tokens and 583,350 output tokens.

## Review through b0f61124

The review covers `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf`. Of 124 commits
(0 merge commits), 19 touched product code, tests, executable maintainer tooling or the module spec tree: `#5917`,
`#5920`, `#5921`, `#5926`, `#5937`, `#5938`, `#5939`, `#5941`, `#5942`, `#5943`, `#5944`, `#5945`, `#5946`, `#5947`,
`#5948`, `#5949`, `#5950`, `#5952` and `#5954`. The other 105 touched only excluded material. The inventory classifies
all 533 per-commit paths. The 169 in scope are product code and tests (126), spec tree (38) and maintainer tooling and
configuration (5). The 364 excluded are plans and reports (238), review feedback queue (56), decision ledgers (30),
release prose (16), historical records (12), TODO, flake and bug records (5), effort briefs (4), ordinary documentation
(2) and agent instructions (1).

The review is complete and ended quiescent. The four groups ran as Claude Code `claude -p` sessions with
`claude-opus-5-6` at medium effort, the commissioning session's own configuration. The delivery audits matched all
11,950 mandatory patch lines (639,171 bytes) with no missing ranges, rejected packets or unfinished calls. Their only
`unrecognized` records were `system:status` stream records, which carry no tool output. Each group synthesized on turn 2
and ended with an empty discovery pass. `session-prompts-consent` needed four passes: turn 4 found `f5`, turn 5 found
`l2`, and turn 6 was empty. Reviewers read source and contracts only, apart from one passing run of the six `ReviewPage`
tests in `scripts/plans-landing/test-landing.py`. They read the governing rules in full but not every index-tier rule,
and several reported most of the helm's `sessions.rs` outside Replace as unread context.

| Group                                                                                                                   | Patch lines | `claude` session                     | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| recipe-labels — recipe labels (#5917)                                                                                   |        2372 | 32239a8f-87ad-4504-abd3-feeb66b47baf |     3 | 0              |
| recipe-delete-and-disk — hosts blocking a recipe's delete, disk too small for its snapshot (#5920, #5921)               |        3761 | 16bb8e01-d7ae-4e16-91fa-1f9fa14ad710 |     3 | 0              |
| session-prompts-consent — session prompts and consent (#5937–#5939, #5941–#5943, #5945, #5952)                          |        2020 | 7d689a85-b766-4afa-80dc-d6b6ecc26528 |     6 | 0, 1, 1, 0     |
| settings-focus-terminal-tooling — Settings, voice, Trash, terminal links and tooling (#5926, #5944, #5946–#5950, #5954) |        3797 | fb223c89-fa61-4ca1-96e4-d8e96b35c6f6 |     3 | 0              |

Reviewers logged 12 active findings, all verified, and 39 open set-aside candidates. No finding was withdrawn or
lowered; the 5 withdrawn records are leads reopened under another ID. `f4` was recorded at the commissioner's request on
turn 4, from wording points the reviewer had set aside.

One fresh-context agent judged the drop register:

- `DR1` (`settings-focus-terminal-tooling/f1`, save-at-once switches in a host's settings act on an unshown value):
  `AGREE` for the six host switches, covered by the pending plan `act-on-shown-frame.md`; `DISAGREE` for the App
  section's automatic updates switch, which that plan leaves out. The commissioner dropped that remainder under
  `FILTER.md`, "Harm whose route is not established in shipped code": only the user's own press changes that value
  (`desktop/updates.rs`), and the checker did not consider it `highest`.
- `DR2` (`session-prompts-consent/f3`, late import, environment Delete and uninstall questions accept unseen answers):
  `AGREE`, covered by the same plan.
- `DR3` and `DR4` (`session-prompts-consent/f1` and `f2`, same-text failed runs): `AGREE`, accepted by the detail of
  `R-G7ACS` and `R-2PHC8`.
- `DR5` (`session-prompts-consent/c6`, a second quick Enter on the Trash and host removal questions): `AGREE` on the
  plan's coverage only, not on `R-YNKQ8`.
- `DR6` (`session-prompts-consent/l2`, Settings' delayed close question and the recipe editor's "Delete anyway"):
  `AGREE`, covered by the same plan.

`DR1`, `DR2`, `DR5` and `DR6` rest on `act-on-shown-frame.md` landing with its current scope. If it is dropped or
narrowed, those findings need recording.

The checker also noted that Settings' delayed close question starts on Save, although `R-DJG9G` says late questions
start on their harmless answer. The commissioner did not record it: Save keeps the user's edits, and `R-W310D` starts
the matching template question on Save on purpose. This is a judgment call that triage can revisit.

The queue adds 7 new items (1 `highest`, 0 `high`, 6 `other`) and extends none. The `highest` item,
`trailing-session-switch-keeps-shell-tab-link-press.md`, was raised from the reviewer's `other` because the same defect
on tab switches was `highest`; its file records the uncertainty.

Private run `e8b5f226-58d4-447b-8d4a-899122f1c799` holds the inventory, the group patches, manifests, briefs, findings
logs, turn streams, audits, dispositions, `consolidated.json` and `register.md`. Reviewer usage across the 15 turns was
3,191,812 uncached input tokens (cache writes included), 29,279,439 cache-read tokens and 271,750 output tokens.

## Review through ee83080a

The review covers `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a`, reconciled on
top of PR `#5929` (which ran concurrently over the strict prefix
`47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba`, moved to
`TRAILING_REVIEW_HISTORY.md`; the 4 additional commits in `f7c38096..ee83080a` are excluded `chore(plans): approve ...`
metadata commits). Of 35 commits (0 merge commits), 12 touched product code, tests, executable maintainer tooling, or
the module spec tree (`#5906`, `#5907`, `#5908`, `#5909`, `#5910`, `#5901`, `#5904`, `#5905`, `#5915`, `#5916`, `#5918`,
`#5919`). The other 23 touched only excluded material. The inventory classifies all 222 per-commit paths. The 116 in
scope (58 product code and tests, 33 executable maintainer tooling, 25 spec tree; 0 binary patches) are preserved as
per-commit patches (13,859 raw diff lines / 760,198 bytes; 13,871 lines / 761,681 bytes with 12 commit headers across 4
groups). The 106 excluded paths are plans and reports (41), review feedback queue and bookkeeping (18), agent
instructions (15), historical records (10), TODO records (7), release prose (7), ordinary documentation (6), and effort
briefs (2).

All 13,871 mandatory patch lines (761,681 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Three groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` (1) and `step_update:checkpoint` (1) on `launcher-recipe-build` and
`direct-agent-activity-and-spinner`, and `step_update:checkpoint` (1) on `direct-agent-folding-and-header`) that carried
no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at xhigh effort. All 13 turns completed
across 4 disjoint functional groups. Every group synthesized on turn 2 with cross-group reconciliation across interfaces
(`direct-agent-folding-and-header` widened `l2` across all status-only folded stats and found `f1` on turn 2, while
`direct-agent-activity-and-spinner` resolved `turn_pending`, `Transcript::add` `OutputGap` handling, `activity_line`
width fitting, and inert/reduced-motion glyph checks across turns 2 and 3; `launcher-recipe-build` promoted `l4` and
found `f2` on turn 2, found `f3` on turn 3 discovery pass 1, and returned an explicit empty discovery pass on turn 4;
`skydive-brick-test-tooling`, `direct-agent-folding-and-header`, and `direct-agent-activity-and-spinner` returned
explicit empty discovery passes on turn 3). The search counts list newly verified findings per discovery pass. No open
leads, unread ranges, or pending cross-group inputs remained, and the run ended quiescent. These are source and contract
checks only (with `skydive-brick-test-tooling` also confirming the existing 472 `releasing/mac-vm-test` unit tests).

| Group                                                                                                               | Patch lines | `agy` session                        | Turns | New per search |
| ------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| skydive-brick-test-tooling — Skydive guest supervision, timing, window bounds, transitions, and panel (#5906–#5910) |        3216 | 4ec80ddb-188c-4a21-89d2-7874fdd1c1f7 |     3 | 0              |
| launcher-recipe-build — missing-only builds, launcher build flow, and sandbox preparation (#5901, #5904, #5905)     |        4477 | 2b0a63e9-6a70-4160-af2d-a84a8e835186 |     4 | 1, 0           |
| direct-agent-folding-and-header — command folding and current-state header cleanup (#5915, #5916)                   |        2794 | c79f71d4-3041-4bdc-b0ed-116dabfe7064 |     3 | 0              |
| direct-agent-activity-and-spinner — pinned activity line above editor and moving spinner (#5918, #5919)             |        3384 | 355273f6-b135-4b48-9b26-a6d20591660a |     3 | 0              |

Reviewers logged 14 active findings (13 verified, 1 unverified after investigation) and 32 open set-aside candidates
(zero withdrawn, zero open leads). Consolidation yielded 13 verified finding groups, 1 unverified-after-investigation
group (`skydive-brick-test-tooling/l5`), and 32 excluded candidate groups, with zero undispositioned, stale, or
conflicting records.

The independent drop-check register (`register.json`) had 8 entries covering every commissioner-proposed drop (4) plus
defense-in-depth `highest`-adjacent and spec-accepted set-aside candidates (4) (zero findings were withdrawn, zero
carried reviewer `proposed_drop`, and zero were lowered), adjudicated by two fresh-context consultations
(`306867f4-53f2-47f0-8f66-e0ff8de0bfba` for `DR1`, `DR2`, `DR7`, `DR8` and `186346ea-b210-4dc1-aaa2-ae81a005be57` for
`DR3`–`DR6`, recorded in `register-verdicts.json`):

- `DR1` (`skydive-brick-test-tooling/l1`, `require_frame_changes` zoom shrink/restore misclassification and `break`
  skipping `states[4..6]`): `AGREE` (narrow) — primary defect dropped as duplicate of
  `trailing-window-geometry-zoom-regression-downgraded.md`, and that file extended with the uncovered `states[4..6]`
  `break` remainder.
- `DR2` (`skydive-brick-test-tooling/l5`, `[unverified after investigation]` `skydive_control.swift`
  `NSScreen.main == nil` `exit(1)`): `AGREE` — dropped under `FILTER.md`, "Harm whose route is not established in
  shipped code" (unverified macOS AppKit runtime behavior).
- `DR3` (`launcher-recipe-build/f1`, hidden launcher retaining `recipe_builds.pulse`): `AGREE` — dropped as full
  duplicate of `trailing-hidden-launcher-retains-recipe-build-pulse.md`.
- `DR4` (`launcher-recipe-build/l4`, billed snapshot build buttons lacking `ActionFrame` presentation gating vs
  `R-5NHH8`/`R-XRNS6`): `DISAGREE` (Route 1 `DISAGREE`, Route 2 `AMBIGUOUS`, Route 3 `DISAGREE`) — recorded as
  `trailing-snapshot-build-buttons-missing-action-frame.md` (`high`, borderline `high`/`other`, naming `R-5NHH8` and
  `R-XRNS6` as `possible_cover`).
- `DR5` (`launcher-recipe-build/l1`, `POST /api/tensorlake/recipes/{name}/build` 2 MiB default limit vs `R-H8X3D` 64 KiB
  and `BuildSnapshot` `deny_unknown_fields`): `AGREE` — kept set aside (refuted).
- `DR6` (`launcher-recipe-build/c5`, Rebuild joining an admitted `OnlyMissing` build that exits at first state write,
  and `check_recipe_name` grammar): `AGREE` — kept set aside (spec-accepted Known gap under `tensorlake/CONTRACT.md`
  `R-327ED`, and refuted by `check_recipe_name`).
- `DR7` (`direct-agent-folding-and-header/l1 + l5`, `Transcript::refused` replay fallback without `PermissionRequested`
  and `ask_bar`/`ask_ready` permission gating): `AGREE` — kept set aside (spec-accepted under `direct_agent/CONTRACT.md`
  `R-F20D9` detail text, and refuted by `ask_ready`).
- `DR8` (`direct-agent-activity-and-spinner/l1 + c2`, slash-menu anchor height budgeting / `R-51AQN` and `R-4WW0S` /
  `R-F20D9` summary cadence phrasing): `AGREE` — kept set aside (refuted and confirmed verbatim in
  `spec-lore/HISTORY.md:1774-1777`).

The queue extends 3 existing items from `#5929` (`trailing-window-geometry-zoom-regression-downgraded.md`,
`trailing-ensure-snapshot-passes-build-intent-always.md`, and `trailing-folded-zero-output-command-stat-width.md`) and
adds 9 new items (0 `highest`, 1 `high`, 8 `other`), with the `high` item recording borderline `high`/`other` bucket
uncertainty for unattended surfacing (`trailing-snapshot-build-buttons-missing-action-frame.md`, elevated from
reviewer's `other`). All recorded items were checked against `main` (`649b5362b83a683d669e47dc7d139a506cf09eed`) and
remain live.

Private run `029acdd0-64be-4a03-9003-266b486426ca` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for
`skydive-brick-test-tooling`, `direct-agent-folding-and-header`, and `direct-agent-activity-and-spinner`; turn 4 is the
final audit and empty discovery pass for `launcher-recipe-build`). Cumulative primary reviewer usage across the 4
sessions (latest `result.usage` per session) was 3,500,739 uncached input tokens, 106,210,515 cache-read tokens, and
693,761 output tokens (467,519 thinking).

## Review through f7c38096

The review covers `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba`. Of 31 commits (0
merge commits), 12 touched product code, tests, executable maintainer tooling, or the module spec tree (`#5906`,
`#5907`, `#5908`, `#5909`, `#5910`, `#5901`, `#5904`, `#5905`, `#5915`, `#5916`, `#5918`, `#5919`). The other 19 touched
only excluded material. The inventory classifies all 210 per-commit paths. The 116 in scope (58 product code and tests,
33 executable maintainer tooling, 25 spec tree; 0 binary patches) are preserved as per-commit patches (13,859 raw diff
lines / 760,210 bytes; 13,879 lines / 761,693 bytes with 12 commit headers across 4 groups). The 94 excluded paths are
plans and efforts (31), review feedback queue and bookkeeping (18), agent instructions (15), historical records (10),
TODO records (7), release prose (7), and ordinary documentation (6).

All 13,879 mandatory patch lines (761,693 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Three groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` (1) and `step_update:checkpoint` (1) on `direct-agent-activity-and-spinner`,
`agy_envelope:run_command` (1) on `direct-agent-transcript-and-header`, and `step_update:checkpoint` (1) on
`launcher-recipe-build`) that carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at
high effort. All 14 turns completed across 4 disjoint functional groups. Every group synthesized on turn 2 with
cross-group reconciliation across interfaces (`direct-agent-transcript-and-header` and
`direct-agent-activity-and-spinner` verified `#5916` → `#5918`/`#5919` state precedence, `tab_hidden()` teardown, and
`folded_title` preservation at tip `f7c38096`, and on turn 3 discovery both surfaced missing `.aria_value(...)` on
`direct_agent/view.rs` `Role::Label` nodes—with `direct-agent-activity-and-spinner` revising `c2` from candidate to
finding and adding `CONNECTING_ID` `Live::Polite`/`aria_value`—before both returned an explicit empty discovery pass on
turn 4; `skydive-tooling` and `launcher-recipe-build` returned explicit empty discovery passes on turn 3). The search
counts list newly verified findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs
remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                       | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| skydive-tooling — Skydive guest supervision, timing, window bounds, transitions, and panel (#5906–#5910)    |        3220 | e8e300e8-6ef7-4ad2-adce-abe8a2dfab01 |     3 | 0              |
| launcher-recipe-build — missing-only builds, launcher build flow, and sandbox preparation (#5901, #5904–05) |        4479 | 97351a70-6ead-4bdf-a4c0-2aab14a4e64e |     3 | 0              |
| direct-agent-transcript-and-header — command folding and current-state header cleanup (#5915, #5916)        |        2795 | 8fdf69b0-56b8-4492-b333-ae530ff28cf9 |     4 | 1, 0           |
| direct-agent-activity-and-spinner — pinned activity line above editor and working spinner (#5918, #5919)    |        3385 | 2df16958-413e-4cac-a1d9-27daa3ae0884 |     4 | 1, 0           |

Reviewers logged 6 active findings and 28 open set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 5 verified finding groups (`direct-agent-transcript-and-header/f2` and `direct-agent-activity-and-spinner/c2`
consolidated into one group), 0 unverified-after-investigation groups, and 28 excluded candidate groups, with zero
undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 6 defense-in-depth entries covering the `highest`-adjacent and
spec-accepted set-aside candidates (zero findings were withdrawn, zero carried `proposed_drop`, zero were lowered, and
zero were dropped during coverage or filter checks), adjudicated by two fresh-context consultations
(`e0abf02e-4e88-4de7-a14a-f5242d825402` for `DR1`–`DR4` and `26efce48-8cf6-4450-a992-e92cf6e4de40` for `DR5`–`DR6`,
recorded in `register-verdicts.json`):

- `DR1` (`launcher-recipe-build/c1`, `POST /api/tensorlake/recipes/{name}/build` 2 MiB default limit vs `R-H8X3D` 64 KiB
  `BODY_LIMIT`): `AGREE` — kept set aside (refuted).
- `DR2` (`launcher-recipe-build/c2`, `reread_account` retaining prior `Ready` `LaunchAvailability` on read error vs
  `R-H5QV0`/`R-623VR`): `AGREE` — kept set aside (refuted).
- `DR3` (`launcher-recipe-build/c4`, Rebuild joining an admitted `OnlyMissing` build that exits at its first state
  write): `AGREE` — kept set aside (spec-accepted under `tensorlake/CONTRACT.md` `R-327ED` detail text).
- `DR4` (`launcher-recipe-build/c5`, live-state checks in `Launcher::build_recipe` and `Recipes::build`): `AGREE` — kept
  set aside (refuted under `R-DT3YT`/`R-2TZ5M` and spec-accepted under `CONTRACT/helm-connection.md` `R-5NHH8` detail
  text).
- `DR5` (`direct-agent-transcript-and-header/c2`, `Transcript::rebuild` clearing `self.refused` on bounded snapshot
  replay dropping `PermissionRequested`): `AGREE` — kept set aside (spec-accepted under `direct_agent/CONTRACT.md`
  `R-F20D9` detail text).
- `DR6` (`direct-agent-activity-and-spinner/c7`, `HostSentence::prepend_text` escaping/BiDi isolation under
  `R-TVR0D`/`R-67S0N` and 4 KiB title bound at 4 Hz): `AGREE` — kept set aside (refuted; a separate out-of-range note
  that `HostSentence::prepend_text` in untouched `host_text.rs` does not shift `self.links.ranges` was verified against
  all 9 repo callers to have no shipped caller combining `link()` with `prepend_text()`).

The queue extends 0 existing items and adds 5 new items (0 `highest`, 1 `high`, 4 `other`), with the `high` item
recording borderline `high`/`other` bucket uncertainty for unattended surfacing
(`trailing-direct-agent-role-label-missing-aria-value.md`).

Private run `5ab26c2e-9d4a-43fe-8c54-90e3c1af472c` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for
`skydive-tooling` and `launcher-recipe-build`; turn 4 is the final audit and empty discovery pass for
`direct-agent-transcript-and-header` and `direct-agent-activity-and-spinner`). Cumulative primary reviewer usage across
the 4 sessions (latest `result.usage` per session) was 2,732,422 uncached input tokens, 71,886,599 cache-read tokens,
and 514,155 output tokens (350,070 thinking).

## Review through 47a0a6f8

The review covers `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b`. Of 13 commits (0
merge commits), 5 touched product code, tests, fixtures, or the module spec tree (`#5899`, `#5895`, `#5897`, `#5896`,
`#5898`). The other 8 touched only excluded material. The inventory classifies all 169 per-commit paths. The 119 in
scope (96 product code and tests, 23 spec tree; 9 binary `.blob` checkpoint fixture patches) are preserved as per-commit
patches (13,755 raw diff lines / 682,145 bytes; 13,761 lines / 682,732 bytes with 5 commit headers across 4 groups). The
50 excluded paths are review feedback queue and bookkeeping (15), plans and reports (13), historical records (13),
release prose (5), TODO records (3), and ordinary documentation (1).

All 13,761 mandatory patch lines (682,732 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. One group reported a single harmless `unrecognized` audit record
(`agy_envelope:run_command` (1) on `direct-agent-readable-replies`) that carried no missed reads. Each Antigravity CLI
(`agy -p`) session used `gemini-4-neon` at high effort. All 12 turns completed across 4 disjoint functional groups.
Every group synthesized on turn 2 with cross-group reconciliation across interfaces (`voice-origin-protocol` and
`voice-prompt-folding` verified `queue_would_refuse`, `validate_recordings`, `InFlight` settlement, full wire/checkpoint
validation coverage, and sorting of unsorted wire-valid recordings in `prompt_parts`; `voice-prompt-folding` and
`direct-agent-readable-replies` corroborated `HostSentence::folded_title` ignoring `named_by_parent` and confirmed
`Row::path` / `RowText::Recording` handling under `#5898`; `voice-prompt-folding` split `f2` out of `l3` on turn 2), and
all 4 groups returned an explicit empty discovery pass on turn 3. The search counts list newly verified findings per
discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run ended quiescent. These
are source and contract checks only.

| Group                                                                                                      | Patch lines | `agy` session                        | Turns | New per search |
| ---------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| sandbox-create-flows — explain sandbox costs and cleanup before creation (#5899)                           |        3720 | d965a3d9-0d3d-4c44-a236-d01fda53c10d |     3 | 0              |
| voice-origin-protocol — preserve recording details across agent restarts (#5895)                           |        3719 | 70115f2a-e1bf-4ee1-99df-b5731841c531 |     3 | 0              |
| voice-prompt-folding — fold sent voice prompts (#5897)                                                     |        2838 | 7d59ff44-5ed7-4549-827e-3bba4818aec4 |     3 | 0              |
| direct-agent-readable-replies — render quotes, italics, link labels, and shorten long paths (#5896, #5898) |        3484 | 518cbeeb-ce2c-4c28-afbd-b647c3fcf5cd |     3 | 0              |

Reviewers logged 11 active findings and 22 open set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 11 verified finding groups, 0 unverified-after-investigation groups, and 22 excluded candidate groups, with zero
undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 5 defense-in-depth entries covering the `highest`-adjacent
set-aside candidates (zero findings were withdrawn, zero carried `proposed_drop`, zero were lowered, and zero were
dropped during coverage or filter checks), adjudicated by a fresh-context consultation
(`6b5c5c0b-b228-48cf-b8ad-1b02ba1b455d`, recorded in `register-verdicts.json`):

- `DR1` (`sandbox-create-flows/l3`, SSH key disclosure on setup reruns `R-XJC7V`, `folded_wait`, and `TensorlakeForm`
  in-flight locking): `AGREE` — kept set aside (refuted).
- `DR2` (`sandbox-create-flows/c1`, Add/Rerun skip chains, kind-switch guard, and `confirm_creation` footer pinning):
  `AGREE` — kept set aside (refuted).
- `DR3` (`voice-origin-protocol/c1`, positional JSON array smuggling of queued recordings past `state_fits_format` for
  format `< 6`): `AGREE` — kept set aside (refuted).
- `DR4` (`voice-origin-protocol/c5` + `voice-prompt-folding/c2`, unvalidated/out-of-bounds/unsorted recordings reaching
  GUI slicing): `AGREE` — kept set aside (refuted).
- `DR5` (`voice-prompt-folding/l4`, unbounded opened recording drawer lines from a malicious remote host): `AGREE` —
  kept set aside (spec-accepted under `CONTRACT/global.md` `R-S4PS3` detail text; secondary citation notes recorded).

The queue extends 0 existing items and adds 11 new items (0 `highest`, 2 `high`, 9 `other`), with both `high` items
recording borderline `high`/`other` bucket uncertainty for unattended surfacing
(`trailing-cancelled-sandbox-inline-ghost-tab-stop.md`, and `trailing-scrollable-question-drawn-bounds-clipping.md`
elevated from reviewer's `other` to `high`).

Private run `e17639ab-9b39-43bb-a9a3-e96b710e26aa` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for all 4 groups).
Cumulative primary reviewer usage across the 4 sessions (latest `result.usage` per session) was 2,613,013 uncached input
tokens, 58,374,891 cache-read tokens, and 396,310 output tokens (267,399 thinking).

## Review through 2698b7e7

The review covers `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc`. Of 50 commits (0
merge commits), 13 touched product code, tests, executable maintainer tooling, website build config, or the module spec
tree (`#5877`, `#5878`, `#5879`, `#5880`, `#5881`, `#5884`, `#5886`, `#5887`, `#5888`, `#5890`, `#5892`, `#5893`,
`#5894`). The other 37 touched only excluded material. The inventory classifies all 421 per-commit paths. The 273 in
scope (206 product code and tests, 62 spec tree, 4 maintainer tooling, 1 website build config; 0 binary patches) are
preserved as per-commit patches (27,764 raw diff lines / 1,363,713 bytes; 27,778 lines / 1,365,318 bytes with 14 commit
headers across 8 groups). The 148 excluded paths are plans and reports (64), ordinary user-facing docs (23), historical
records (17), TODO records (10), release prose (10), docs refresh notes (8), review feedback queue and bookkeeping (6),
frozen visual design mockup files (5), effort briefs (3), agent instructions (1), and docs-refresh checkpoint
bookkeeping (1).

All 27,778 mandatory patch lines (1,365,318 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Two groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` (1) and `step_update:checkpoint` (1) on `direct-agent-turn-layout`, and
`step_update:checkpoint` (1) on `env-create-consent`) that carried no missed reads. Each Antigravity CLI (`agy -p`)
session used `gemini-4-neon` at high effort. All 24 turns completed across 8 disjoint functional groups. Every group
synthesized on turn 2 with cross-group reconciliation where interfaces existed (reconciling `recipe-deletion-cleanup/c5`
into `recipe-build-move/f1`, `exclude_registration()` / `add_confirmations` lock ordering across `recipe-build-move`,
`recipe-deletion-cleanup`, and `env-create-consent`, `RecipePlaceView` vs `CreationProposal.unavailable_reason` across
`recipe-place-readiness` and `env-create-consent`, `RecipeState::source_refusal` with `size: None` across
`recipe-sandbox-sizing` and `env-create-consent`, and `voice::overlay` contrast/height budgets across
`direct-agent-turn-layout` and `voice-claude-and-docs-tooling`; `direct-agent-turn-layout` surfaced `l11` during turn 2
synthesis), and all 8 groups returned an explicit empty discovery pass on turn 3. The search counts list newly verified
findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run ended
quiescent. These are source and contract checks only.

| Group                                                                                                                      | Patch lines | `agy` session                        | Turns | New per search |
| -------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| voice-claude-and-docs-tooling — voice cancel hint, Claude 5.6 models, docs-shots tooling (#5877, #5886, #5894)             |        3251 | f8edcf9b-9b9f-416b-9595-630f7d9156e9 |     3 | 0              |
| direct-agent-turn-layout — direct-agent goldens, ACP updates, transcript & turn status (#5884, #5887, #5888, #5890, #5893) |        4278 | 78ed2245-c2de-48b8-b0dd-e23969411d2e |     3 | 0              |
| sandbox-idle-auto-suspend — idle sandbox suspend with jobs in extra shell tabs (#5879)                                     |        1530 | 13cba432-630a-4093-a1d7-19f050ebb1da |     3 | 0              |
| recipe-build-move — provider-agnostic recipe build infrastructure & callers (#5878 part 1)                                 |        4223 | 93179ab1-7da0-4462-8bf0-1bf3fa7c6bc6 |     3 | 0              |
| recipe-deletion-cleanup — provider-aware recipe deletion blocking & cleanup (#5878 part 2)                                 |        3952 | 2988011b-da9e-49bd-9e53-473c381f09ce |     3 | 0              |
| recipe-place-readiness — recipe readiness by destination in Settings (#5880)                                               |        2893 | af9a5289-d936-47c0-8bd5-b97a27b6bcde |     3 | 0              |
| recipe-sandbox-sizing — recipe sizing only for sandbox-capable bases (#5881)                                               |        2289 | 2c11c20e-003c-4294-b4eb-815f90ed02a7 |     3 | 0              |
| env-create-consent — bind sandbox creation to user-approved work (#5892)                                                   |        5362 | 1c76b1c2-3926-4489-a096-82d70e6e6fcc |     3 | 0              |

Reviewers logged 13 active findings, 59 open set-aside candidates, and 1 withdrawn candidate
(`recipe-deletion-cleanup/c5`, withdrawn in Turn 3 in agreement with `recipe-build-move/f1`), with zero open leads.
Consolidation yielded 13 verified finding groups, 0 unverified-after-investigation groups, and 59 excluded candidate
groups, with zero undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 2 entries, adjudicated by a fresh-context consultation
(`a1217ae1-422c-4792-8214-1fac6572cdfd`, recorded in `register-verdicts.json`):

- `DR1` (`recipe-build-move/f3`, panicking Tensorlake build/prepare tasks leaking `Registry` entries, `FILTER.md` "Harm
  whose route is not established in shipped code"): `AGREE` — dropped (no panic or `.abort()` route exists in shipped
  `tensorlake/build.rs` build/prepare paths).
- `DR2` (`env-create-consent/c6`, `CreationScope` not hashing non-size recipe fields on session launch): `AGREE` — kept
  set aside (refuted: `CreationScope` matches all disclosed fields on session confirmations and agent approval cards;
  recipes are user-only loopback mutations; `R-W34RE`/`R-CZ971`/`R-JABXZ` resolve tunnels and credentials live).

The queue extends 0 existing items and adds 12 new items (4 `highest`, 1 `high`, 7 `other`), with all 4 `highest` items
recording borderline bucket uncertainty for unattended surfacing (`trailing-settings-recipes-summary-unescaped.md`,
borderline `highest`/`other`; `trailing-agent-launch-env-card-omits-size-and-prepare.md`,
`trailing-launcher-creation-question-reads-live-state.md`, and `trailing-add-host-skip-ignores-displayed-size.md`,
borderline `highest`/`high`).

Private run `6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for all 8 groups).
Cumulative primary reviewer usage across the 8 sessions (latest `result.usage` per session) was 4,871,540 uncached input
tokens, 165,275,830 cache-read tokens, and 826,542 output tokens (533,602 thinking).

## Review through 87730896

The review covers `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd`. Of 18 commits (0
merge commits), 5 touched product code, tests, executable maintainer tooling, or the module spec tree (`#5865`, `#5866`,
`#5869`, `#5870`, `#5871`). The other 13 touched only excluded material. The inventory classifies all 88 per-commit
paths. The 31 in scope (19 maintainer tooling and tests, 8 product code and tests, 4 spec tree; 0 binary patches) are
preserved as per-commit patches (2,620 raw diff lines / 146,878 bytes; 2,625 lines / 147,477 bytes with commit headers).
The 57 excluded paths are review feedback queue and bookkeeping (22), plans and reports (19), agent instructions and
flow procedures (8), TODO records (5), release prose (2), and historical records (1).

All 2,625 mandatory patch lines (147,477 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. One group reported a single harmless `unrecognized` audit record
(`agy_envelope:run_command` on `voice-icon-and-suspend-cap`) that carried no missed reads. Each Antigravity CLI
(`agy -p`) session used `gemini-4-neon` at high effort. All 6 turns completed across 2 disjoint functional groups. Both
groups synthesized on turn 2 and returned an explicit empty discovery pass on turn 3. The search counts list newly
verified findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run
ended quiescent. These are source and contract checks only.

| Group                                                                                                                              | Patch lines | `agy` session                        | Turns | New per search |
| ---------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| mac-vm-brick-skydive — macOS release brick-test and Skydive harness tooling & tests (#5865, #5866, #5871)                          |        1737 | 58d39030-9243-4f15-bb30-25e3416141a7 |     3 | 0              |
| voice-icon-and-suspend-cap — GUI voice microphone icon, ten-minute stalled recording discard cap, tests & spec tree (#5869, #5870) |         888 | d18eff7e-f7c5-46e7-9069-78efce5d95b2 |     3 | 0              |

Reviewers logged 3 active findings and 15 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
3 verified finding groups, 0 unverified-after-investigation groups, and 15 excluded candidate groups, with zero
undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 0 entries: zero findings were withdrawn, zero carried
`proposed_drop`, zero were lowered out of `highest`, zero were proposed for dropping during coverage or filter checks,
and zero set-aside spec-accepted candidates could belong in `highest`.

The queue extends 0 existing items and adds 3 new items (0 `highest`, 1 `high`, 2 `other`), with 1 borderline item
recorded in its higher bucket for unattended bucket-uncertainty surfacing
(`trailing-voice-notice-banner-static-label.md` elevated from the reviewer's `other` to `high`, borderline
`high`/`other`).

Private run `5f75567d-0222-4546-b2a6-bf090a6d6d40` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for both groups).
Cumulative primary reviewer usage across the 2 sessions (latest `result.usage` per session) was 805,349 uncached input
tokens, 27,882,745 cache-read tokens, and 241,145 output tokens (194,795 thinking).

## Review through 2fd8c363

The review covers `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`. Of 33 commits (0
merge commits), 9 touched product code, tests, executable maintainer tooling, or the module spec tree (`#5835`, `#5836`,
`#5839`, `#5843`, `#5855`, `#5857`, `#5858`, `#5860`, `#5862`). The other 24 touched only excluded material. The
inventory classifies all 313 per-commit paths. The 227 in scope (153 product code and tests, 72 spec tree, 2 maintainer
tooling; 9 binary `.blob` checkpoint fixture patches) are preserved as per-commit patches (25,612 raw diff lines /
1,257,860 bytes; 25,623 lines / 1,259,156 bytes with commit headers). The 86 excluded paths are plans and reports (46),
review bookkeeping (12), release prose (8), history (7), TODO records (7), agent instructions (3), efforts metadata (2),
and ordinary documentation (1).

All 25,623 mandatory patch lines (1,259,156 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Two groups reported harmless `unrecognized` audit records
(`step_update:error_message` on `voice-prefs-and-capture` and `step_update:checkpoint` on `voice-controls-and-settings`)
that carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 24 turns
completed across 7 functional groups. Every group synthesized on turn 2 with cross-group inputs where interfaces existed
(reconciling CoreAudio UID validation, `voice_preamble` helm validation, macOS modifier dedup across blur/focus,
`HostText` BiDi isolation across `controller.rs` and `overlay.rs`, `Intent::Send` async drain vs `VoiceGuard` snapshot
and `/clear` handling, `DirectAgentView::clock` 1-second vs 30-second lending to `voice::overlay::indicator`, ACP timing
edge payloads, and Guarded mode config options), then ran discovery after its interface neighbors completed synthesis.
`voice-prefs-and-capture` (`f2`) and `antigravity-acp-mode-config` (`f3`) each found 1 new verified finding on their
first discovery pass and returned an explicit empty discovery pass on turn 4; `voice-controls-and-settings` reopened on
turn 4 after receiving `voice-prefs-and-capture/f2` as cross-group input and returned an explicit empty discovery pass;
the remaining four groups returned an explicit empty discovery pass on turn 3. The search counts list newly verified
findings per discovery pass. No open leads, unread ranges, or pending cross-group inputs remained, and the run ended
quiescent. These are source and contract checks only.

| Group                                                                                                                         | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| voice-prefs-and-capture — Voice prefs, proto, store/config bundle, installer, macOS capture & GPUI patches (#5835, #5836)     |        4279 | 4dd6718d-b75d-49f6-9493-ce2eb52dd9e9 |     4 | 1, 0           |
| voice-controller-and-wire — Voice contracts, wire/helm/client path, and GUI voice controller/actions/focus (#5839 part 1)     |        2987 | 6a92d938-8a12-4829-a97f-517c786d2d91 |     3 | 0              |
| voice-delivery-and-panes — Voice delivery into session pane, terminals, and direct-agent views (#5839 part 2)                 |        2547 | c2b35a04-03f9-423c-b6e4-dd07ce6cc5c4 |     3 | 0              |
| voice-controls-and-settings — Voice UI controls, Settings Voice page, overlay, shortcuts, goldens (#5843) & menu test (#5862) |        4005 | 703ca8e1-889f-4c44-b49e-656f16924404 |     4 | 0, 0           |
| direct-agent-timing-backend — Direct-agent live work timing in proto, supervisor runtime/ACP/transcript/checkpoints (#5855)   |        4259 | 115a2eaf-27a2-4949-a788-3bfd74ac951b |     3 | 0              |
| direct-agent-timing-gui — Direct-agent GUI reply ages, elapsed work tracking, display & ticker (#5855 GUI, #5857, #5858)      |        3555 | 41cf8b8e-363e-41ba-9f1c-c2be7ea1f671 |     3 | 0              |
| antigravity-acp-mode-config — Confirm Antigravity permission modes through ACP config options (#5860)                         |        3991 | 26279a90-5066-4725-abe2-2b9a71847bee |     4 | 1, 0           |

Reviewers logged 20 active findings and 48 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
19 verified finding groups (deduplicating `voice-controller-and-wire/f2` and `voice-controls-and-settings/f1`), 0
unverified-after-investigation groups, and 48 excluded candidate groups, with zero undispositioned, stale, or
conflicting records.

The independent drop-check register (`register.json`) had 0 entries: zero findings were withdrawn, zero carried
`proposed_drop`, zero were lowered out of `highest`, zero were proposed for dropping during coverage or filter checks,
and zero set-aside spec-accepted candidates could belong in `highest`.

The queue extends 1 existing item (`trailing-config-update-clears-deferred-effort-unknown.md`, `other`) and adds 18 new
items (1 `highest`, 3 `high`, 14 `other`), with 4 borderline items recorded in their higher bucket for unattended
bucket-uncertainty surfacing (`trailing-terminal-voice-guard-after-drain.md` in `highest`, borderline `highest`/`high`;
`trailing-macos-modifier-dedup-drops-post-focus-press.md` and `trailing-lone-modifier-chord-leaves-voice-error-pill.md`
in `high`, borderline `high`/`other`; and `trailing-voice-overlay-readiness-missing-aria-live.md` elevated from the
reviewer's `other` to `high`, borderline `high`/`other`).

Private run `69d3f120-286b-4b3f-a916-8cfe1abd748b` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 7 sessions (latest `result.usage` per session) was 3,814,905
uncached input tokens, 170,032,894 cache-read tokens, and 791,548 output tokens (527,953 thinking).

## Review through a0bcc9b1

The review covers `2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00`. Of 45 commits (0
merge commits), 6 touched product code, tests, or the module spec tree (`#5841`, `#5834`, `#5837`, `#5840`, `#5848`,
`#5849`). The other 39 touched only excluded material. The inventory classifies all 261 per-commit paths. The 143 in
scope (98 product code and tests, 45 spec tree, 0 maintainer tooling) are preserved as per-commit patches (13,607 raw
diff lines / 687,819 bytes; 13,613 lines / 688,561 bytes with commit headers; 0 binary patches). The 118 excluded paths
are plans and reports (64), review bookkeeping (24), history (10), TODO records (9), efforts metadata (5), release prose
(5), and ordinary documentation (1).

All 13,613 mandatory patch lines (688,561 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets, and zero unfinished calls. Three groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` and `step_update:checkpoint` on `suspend-cause-and-proto` and
`direct-agent-turn-transcript`, plus `step_update:checkpoint` on `auto-suspend-gui`) that carried no missed reads. Each
Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 12 turns completed across 4 functional
groups. Every group synthesized on turn 2 with cross-group inputs where interfaces existed (reconciling
`SuspendCause`/`HostStateView::Suspended`, `Preferences::idle_auto_suspend_minutes` validation and config bundle import,
unified Podman/Tensorlake `lifecycle::change_locked`, supervisor `has_running_children` fail-closed sampling, and GUI
pause-reason and auto-suspend disclosures across `suspend-cause-and-proto`, `auto-suspend-backend`, and
`auto-suspend-gui`), then ran discovery on turn 3 after its interface neighbors completed synthesis, each returning an
explicit empty discovery pass. The search counts list newly verified findings per discovery pass. No open leads, unread
ranges, or pending cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                                                                       | Patch lines | `agy` session                        | Turns | New per search |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| suspend-cause-and-proto — Provider-neutral suspend cause & preference across proto, store, config bundle, podman/tensorlake lifecycle, supervisor, and #5841 (#5841, #5834) |        5061 | 372852a2-03b2-429c-9379-622f4b66044f |     3 | 0              |
| auto-suspend-backend — Automatic idle suspension for Tensorlake sandboxes: helm auto-suspend engine, activity tracker, and supervisor signals (#5837)                       |        2370 | e808792b-a149-4537-ac32-9f3b619836d2 |     3 | 0              |
| auto-suspend-gui — GUI idle suspension settings, search, provisioning wording, pause-reason display across hosts/launcher/session surfaces, and goldens (#5840)             |        1691 | b9e61831-7259-4cbb-86e3-878b0e4d0692 |     3 | 0              |
| direct-agent-turn-transcript — Antigravity (ACP) direct-agent turn transcript: read/search grouping, expandable tool results, current work, and approvals (#5848, #5849)    |        4491 | 8a526c65-47ee-4028-943a-c010985a05fc |     3 | 0              |

Reviewers logged 6 active findings and 39 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
6 verified finding groups, 0 unverified-after-investigation groups, and 39 excluded candidate groups, with zero
undispositioned, stale, or conflicting records.

The independent drop-check register (`register.json`) had 1 entry judged by fresh-context agent
`a4ffb117-1363-40f4-96b3-81985f516a11`:

- `DR1` (`auto-suspend-backend/f2`, commissioner-proposed drop under `review_feedback_queue/FILTER.md`, "Harm whose
  route is not established in shipped code"): `AGREE` — dropped from the queue while `AGENT_PROMPTS_ENABLED` remains
  `false`.

The queue extends 2 existing items (`trailing-ask-bar-guard-arms-while-covered.md`, `highest`;
`trailing-config-replaced-stale-refusals.md`, `other`) and adds 3 new items (0 `highest`, 2 `high`, 1 `other`), with 2
borderline `high`/`other` items recorded in `high` for unattended bucket-uncertainty surfacing
(`trailing-delete-checkout-trash-missing-idle-guard.md` elevated from the reviewer's `other`;
`trailing-settings-idle-notes-missing-aria-value.md` kept at `high` with uncertainty noted).

Private run `c892217e-7277-435f-8406-07b33623bd35` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json`, and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id`, and the turn prompts,
streams, replies, and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 4 sessions (latest `result.usage` per session) was 2,737,961
uncached input tokens, 91,531,853 cache-read tokens, and 519,656 output tokens (365,101 thinking).

## Review through 2f628b96

The review covers `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3`. Of 100 commits
(0 merge commits), 32 touched product code, tests, executable maintainer tooling or the spec tree (`#5775`, `#5778`,
`#5782`, `#5788`, `#5793`, `#5794`, `#5796`, `#5797`, `#5798`, `#5799`, `#5800`, `#5804`, `#5806`, `#5807`, `#5808`,
`#5809`, `#5810`, `#5813`, `#5814`, `#5815`, `#5816`, `#5817`, `#5819`, `#5822`, `#5823`, `#5824`, `#5825`, `#5826`,
`#5827`, `#5831`, `#5832`, `#5838`). The other 68 touched only excluded material. The inventory classifies all 693
per-commit paths. The 436 in scope (300 product code and tests, 94 spec tree, 42 maintainer tooling) are preserved as
per-commit patches (37,901 raw diff lines / 1,971,741 bytes; 37,954 lines / 1,975,476 bytes with commit headers; 0
binary patches). The 257 excluded paths are plans and reports (116), agent instructions (38), history (25), TODO records
(21), review bookkeeping (18), release prose (16), ordinary documentation (14), efforts metadata (7) and docs notes (2).

All 37,954 mandatory patch lines (1,975,476 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Eight groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` on `ssh-tunnels-relay-runtime`, `ssh-tunnels-gui`, `disposable-stop-suspend-backend`,
`billing-stop-gui-and-bulk`, `disposable-phase-and-suspending`, `disposable-labels-and-sidebar`, `bulk-env-gui`, and
`session-availability-and-misc`, plus `step_update:checkpoint` on turn 3 of `session-availability-and-misc`) that
carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 35 turns
completed across 11 functional groups. Every group synthesized on turn 2 with cross-group inputs (reconciling
identity-stripped SSH tunnel import across `ssh-tunnels-store-proto`, `ssh-tunnels-relay-runtime`, and
`ssh-tunnels-gui`; empty-tunnel failure rendering and whitespace-save no-op behavior across `ssh-tunnels-relay-runtime`
and `ssh-tunnels-gui`; async Stop-and-suspend / Suspend prompt `.starts_on_cancel()` and `.wait_until_shown()` omissions
between `billing-stop-gui-and-bulk` and `bulk-env-gui`; `card.rs:444` Suspend recovery omission across
`billing-stop-gui-and-bulk`, `bulk-env-gui`, and `session-availability-and-misc`; Tensorlake 120s Resume lock-hold
behavior against `disposable-stop-suspend-backend`; and billing/delete-failure indicators across
`disposable-phase-and-suspending`, `disposable-labels-and-sidebar`, and `session-availability-and-misc`), then ran
discovery after its interface neighbors completed synthesis. Nine groups returned an explicit empty discovery pass on
turn 3; `disposable-labels-and-sidebar` (`f2`) and `bulk-env-gui` (`f3`) each found 1 new verified finding on turn 3 and
returned an explicit empty discovery pass on turn 4. The search counts list newly verified findings per discovery pass.
No open leads, unread ranges or pending cross-group inputs remained, and the run ended quiescent. These are source and
contract checks only (with `drift-and-plan-tooling` also running the read-only Python unit tests for `todo-picker.py`
and `landing.py`).

| Group                                                                                                                                                                      | Patch lines | `agy` session                        | Turns | New per search |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| ssh-tunnels-store-proto — Outbound tunnels per SSH installation: proto, store, config bundle, HTTP contract (#5775)                                                        |        2700 | 71c87981-ddf5-40fc-948b-144d1245f78a |     3 | 0              |
| ssh-tunnels-relay-runtime — Outbound tunnel relay lifecycle on connected SSH hosts, supervisor relay, and e2e tests (#5778)                                                |        2578 | f6fc6ff7-ba21-457e-b334-622505412607 |     3 | 0              |
| ssh-tunnels-gui — GUI SSH host settings outbound tunnels editor, remedies, recipes transfer, and goldens (#5782)                                                           |        3772 | c6fde834-e4b4-4376-a96d-b4321fdcc27a |     3 | 0              |
| disposable-stop-suspend-backend — Helm/proto billing-safe Stop, manually started host Resume, and grouped host stop-before-suspend (#5796, #5799, #5819)                   |        2973 | 41fe9bbc-1d86-4d1f-88f1-9650f758ad12 |     3 | 0              |
| billing-stop-gui-and-bulk — GUI billing-safe single Stop+Suspend, bulk Stop skipping billed/unresolved hosts, and goldens (#5797, #5798, #5804)                            |        3722 | eec26624-8d54-49aa-a4f1-0223a48fad95 |     3 | 0              |
| disposable-phase-and-suspending — Environment-changing lifecycle transitions and pending suspension vs stopped compute (#5813, #5815)                                      |        5013 | 465d89aa-de79-4ba9-b7d3-e97816b8b5bf |     3 | 0              |
| disposable-labels-and-sidebar — Recipe-based session environment labels in Hosts, sidebar billing indicator, and sidebar delete-error reason (#5816, #5817, #5832)         |        3390 | cdaec169-c99d-4f7e-99a2-43b1b92cdc9a |     4 | 1, 0           |
| bulk-env-gui — GUI marked-session coordination by environment and bulk suspend/resume (#5824, #5827)                                                                       |        4525 | 025338c7-0e66-404e-8ad6-f361da941c6a |     4 | 1, 0           |
| session-availability-and-misc — Unified session action availability across controls plus login-shell drain, launcher test, and root INTERNALS (#5814, #5788, #5831, #5838) |        3498 | 89e819a1-4c1f-4001-b456-e1e3dda7ab48 |     3 | 0              |
| skydive-brick-test-tooling — Supervised Skydive Mac VM brick-test runner, guest checks, assignments, and Tart/window fixes (#5807-#5810, #5822, #5823, #5825, #5826)       |        3916 | b71c1ce1-bb5c-4f0f-8d9e-f062ae25ec4b |     3 | 0              |
| drift-and-plan-tooling — Wrapper-prefix & declared-command real-agent drift tests and plan/TODO Python scripts (#5793, #5794, #5800, #5806)                                |        1867 | fdea59ee-fdaf-496c-ae96-4e510be2d289 |     3 | 0              |

Reviewers logged 22 active findings and 66 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
22 verified finding groups, 0 unverified-after-investigation groups, and 66 excluded candidate groups, with zero
undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 1 entry judged by fresh-context agent
`00342e39-9830-442f-978e-f19d1701dd48`:

- `DR1` (`ssh-tunnels-relay-runtime/f1`, commissioner-proposed drop under `review_feedback_queue/FILTER.md`, "Rare,
  self-correcting glitches and imprecise diagnostics"): `AGREE` — dropped from the queue.

The queue extends 1 existing item (`trailing-import-colliding-ssh-host-keeps-grants-and-creds.md`, `highest`) and adds
20 new items (2 `highest`, 4 `high`, 14 `other`), with 4 borderline `high`/`other` items recorded in `high` for
unattended bucket-uncertainty surfacing (`trailing-transfer-export-frame-not-cleared.md` and
`trailing-tensorlake-resume-on-suspending-stalls-120s.md` elevated from the reviewers' `other`;
`trailing-single-stop-suspend-moved-on-silent-drop.md` and `trailing-bulk-stop-suspend-skips-require-complete-stops.md`
kept at `high` with uncertainty noted).

Private run `bc158e91-4087-4905-a98a-97c000a09286` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json` and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id` and the turn prompts,
streams, replies and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 11 sessions (latest `result.usage` per session) was 5,463,926
uncached input tokens, 197,528,355 cache-read tokens and 1,136,372 output tokens (784,108 thinking).

## Review through 274581c8

The review covers `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4`. Of 115 commits
(0 merge commits), 23 touched product code, tests, executable maintainer tooling or the spec tree (`#5734`, `#5735`,
`#5750`, `#5751`, `#5752`, `#5754`, `#5758`, `#5759`, `#5760`, `#5762`, `#5763`, `#5764`, `#5766`, `#5767`, `#5768`,
`#5769`, `#5770`, `#5772`, `#5776`, `#5777`, `#5779`, `#5780`, `#5781`). The other 92 touched only excluded material.
The inventory classifies all 566 per-commit paths. The 289 in scope (219 product code and tests, 64 spec tree, 6
maintainer tooling) are preserved as per-commit patches (31,875 raw diff lines / 1,520,712 bytes; 31,912 lines /
1,523,480 bytes with commit headers; 9 binary `.blob` checkpoint fixture patches paired with `.view.json` fixtures). The
277 excluded paths are plans and reports (168), history (26), TODO records (25), release prose (16), review bookkeeping
(14), agent instructions (10), ordinary documentation (10), efforts metadata (5) and docs notes (3).

All 31,912 mandatory patch lines (1,523,480 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Three groups reported harmless `unrecognized` audit records
(`agy_envelope:run_command` on turn 1 and `step_update:checkpoint` on turn 2 of `diagnostics-startup-and-helm`, and
`step_update:checkpoint` on turn 2 of `muse-and-waiting-alerts` and `host-connection-backend`) that carried no missed
reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 27 turns completed across 9
functional groups. Every group synthesized on turn 2 with cross-group inputs (reconciling `acp.rs:2159` and
`accepted_at` restore bounds between `acp-checkpoint-v4` and `acp-restart-runtime-and-hosts`, `HostsPanel::follow_runs`
vs `publish_refresh` incarnation semantics between `gui-session-pane-and-host-error` and `host-connection-backend`,
tokenless Claude delivery with `#5758`/`#5766`/`#5770`, and Muse drift profile updates), then ran discovery on turn 3
after its interface neighbors completed synthesis, each returning an explicit empty discovery pass. The search counts
list newly verified findings per discovery pass. No open leads, unread ranges or pending cross-group inputs remained,
and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                                            | Patch lines | `agy` session                        | Turns | New per search |
| ------------------------------------------------------------------------------------------------------------------------------------------------ | ----------: | ------------------------------------ | ----: | -------------- |
| host-connection-backend — Host connection error retention across retries (#5734)                                                                 |        5389 | 98848626-2ab7-4440-ae71-a0f24010bd62 |     3 | 0              |
| diagnostics-ssh-and-podman — Redaction-audit diagnostics for SSH setup, credential delivery, and Podman (#5758, #5762)                           |        4940 | e35f9c35-8258-414a-82f0-995af790897b |     3 | 0              |
| diagnostics-startup-and-helm — Redaction-audit diagnostics for startup, credential files, and helm config/API failures (#5766, #5770)            |        4203 | 142dad60-f540-4310-87f8-2aa527c4e87d |     3 | 0              |
| acp-checkpoint-v4 — Direct-agent checkpoint v4 format for model and effort choices (#5752)                                                       |        3354 | 18288d9f-e1b4-4fac-b2d6-e7feea4567b2 |     3 | 0              |
| acp-restart-runtime-and-hosts — Antigravity ACP restart model/effort, /clear retry test, and host high-water tests (#5750, #5754, #5759)         |        2701 | 525bfb26-d16f-4f42-b6f2-c273bc215854 |     3 | 0              |
| gui-session-pane-and-host-error — GUI one-click host connection error, New terminal placement, and closed-editor notice (#5751, #5735, #5772)    |        2793 | 97a9e442-109c-438a-8f71-a871204020d6 |     3 | 0              |
| gui-wrapped-terminal-links — Wrapped terminal link underlining and single-row redraw recognition (#5767, #5769)                                  |        2425 | c2595f15-5466-4ba5-81eb-7a99a96866e6 |     3 | 0              |
| muse-and-waiting-alerts — Muse Code waiting detection, model/effort catalog, and waiting-alert Settings copy/search (#5760, #5763, #5776, #5779) |        2102 | 21a84f3a-3a5e-4862-ba42-082ec0c7e7fc |     3 | 0              |
| claude-tokenless-and-harness-drift — Claude tokenless API endpoints and harness drift suites/runners (#5768, #5764, #5777, #5780, #5781)         |        4005 | acc0023b-7389-4af7-ae1f-0c1003b07310 |     3 | 0              |

Reviewers logged 12 active findings and 63 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
13 verified finding groups (including `gui-wrapped-terminal-links/c1` escalated to `verified` after `DR2` `DISAGREE`,
and `acp-restart-runtime-and-hosts/c5` deduplicated into `acp-checkpoint-v4/l1`), 0 unverified-after-investigation
groups, and 61 excluded candidate groups, with zero undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 2 entries judged by fresh-context agent
`29d6321d-04d2-4b34-aa47-ed2a4015188d`:

- `DR1` (`gui-wrapped-terminal-links/f1`, `proposed_drop` citing `CONTRACT/terminal-links.md` `R-4F29C`, `R-6KVKF`, and
  `spec-lore/HISTORY.md:1234-1237`): `AGREE` — dropped as spec-covered.
- `DR2` (`gui-wrapped-terminal-links/c1`, conservatively checked for OSC 8 press/release invalidation): `DISAGREE` —
  retained in the queue (`trailing-overbudget-osc8-edit-keeps-link-equal.md`, bucket `other`, citing `R-7ED6A`,
  `R-WESKB`, `R-ZS6G6`, `R-BTRYC`, and `spec-lore/HISTORY.md:1229-1232` as possible cover).

The queue extends 0 existing items and adds 12 new items (0 `highest`, 1 `high`, 11 `other`), with 1 borderline bucket
(`trailing-drop-core-discards-config-overrides.md`, elevated from `other` to `high` for unattended bucket-uncertainty
surfacing).

Private run `4def9ebb-0c4c-435f-8dda-a0c970d9c7b8` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json`, `register-verdicts.json` and `metrics-summary.json`. Each group directory holds
`source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`, `progress.md`, `conversation_id` and the turn prompts,
streams, replies and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 9 sessions (latest `result.usage` per session) was 5,385,756
uncached input tokens, 225,991,836 cache-read tokens and 995,264 output tokens (680,976 thinking).

## Review through 0acd7fe2

The review covers `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f`. Of 71 commits (0
merge commits), 13 touched product code, tests, executable maintainer tooling or the spec tree (`#5721`, `#5722`,
`#5723`, `#5727`, `#5728`, `#5729`, `#5730`, `#5731`, `#5732`, `#5733`, `#5741`, `#5742`, `#5743`). The other 58 touched
only excluded material. The inventory classifies all 239 per-commit paths. The 44 in scope (24 product code and tests,
12 spec tree, 8 maintainer tooling) are preserved as per-commit patches (4,333 raw diff lines / 235,219 bytes; 4,456
lines / 241,181 bytes with commit headers; 0 binary patches). The 195 excluded paths are plans and reports (102), review
bookkeeping (40), agent instructions (23), TODO records (17), efforts metadata (6), flake records (3), release prose
(2), ordinary documentation (1) and history (1).

All 4,456 mandatory patch lines (241,181 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. One group (`direct-agent-gui-history`) reported one harmless `unrecognized` audit
record (`agy_envelope:run_command` on turn 1, inspected as a truncated non-evidence command) that carried no missed
reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 15 turns completed across 5
functional groups. Every group synthesized on turn 2 with cross-group inputs (reconciling `pin_child` and retraction
settlement across the direct-agent GUI, supervisor direct-agent delivery, and supervisor restart groups), then ran
discovery on turn 3 after its interface neighbors completed synthesis, each returning an explicit empty discovery pass.
The search counts list newly verified findings per discovery pass. No open leads, unread ranges or pending cross-group
inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                                                                   | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| direct-agent-gui-history — Direct-agent GUI prompt history exit settlement and hidden slash-command choice preservation (#5729, #5742)                                  |         970 | 06c97df0-5d30-4e2e-80f4-74fda40ec529 |     3 | 0              |
| supervisor-direct-agent-delivery — Supervisor direct-agent input delivery states, retry/duplicate input tests, and two-prompt retraction recovery (#5730, #5733, #5741) |         780 | 1315140a-70f7-4cec-b7ee-bfca6f2c0c3d |     3 | 0              |
| supervisor-restart-and-terminal-tests — Supervisor failed-restart cleanup/late-host tests and terminal-host readiness/polling helpers (#5727, #5731, #5732, #5743)      |         817 | 46d87872-947a-405f-8831-016520598996 |     3 | 0              |
| desktop-login-path-startup — Desktop startup login-shell failure notices, timeout, helm notice storage, GUI rail notices, and contracts (#5728)                         |         902 | 3889479a-b0c3-4f72-bc07-8c198c9cf8f2 |     3 | 0              |
| maintainer-todo-and-landing-scripts — Executable maintainer Python tooling for TODO picking and plan landing effort tracking (#5721, #5722, #5723)                      |         987 | c2e538dd-abd5-490d-b3e0-13cec9942c21 |     3 | 0              |

Reviewers logged 7 active findings and 26 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
7 verified finding groups, 0 unverified-after-investigation groups, and 26 excluded candidate groups, with zero
undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 0 entries (0 withdrawn findings, 0 findings with
`proposed_drop`, 0 lowered consequences, 0 proposed coverage or filter drops, and 0 `could_be_highest` candidates), so
no fresh-context drop-check consultation was needed.

The queue extends 0 existing items and adds 7 new items (0 `highest`, 1 `high`, 6 `other`), with no uncertain buckets.

Private run `8aefe8da-7bf9-4fbe-bc32-4287fff299b8` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `findings-summary.json`, `consolidated.json`,
`consolidated.md`, `register.json` (0 entries) and `metrics-summary.json`. Each group directory holds `source.patch`,
`manifest.json`, `brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts,
streams, replies and `turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each
group). Cumulative primary reviewer usage across the 5 sessions (latest `result.usage` per session) was 1,659,720
uncached input tokens, 44,222,686 cache-read tokens and 407,074 output tokens (309,807 thinking).

## Review through 9236782a

The review covers `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa`. Of 128 commits
(0 merge commits), 37 touched product code, tests, executable maintainer tooling or the spec tree. The other 91 touched
only excluded material. The inventory classifies all 933 per-commit paths. The 565 in scope (421 product code and tests,
92 spec tree, 52 maintainer tooling and config) are preserved as per-commit patches (52,825 raw diff lines / 2,866,693
bytes; 53,126 lines / 2,878,914 bytes with commit headers; 0 binary patches). The 368 excluded paths are plans and
reports (193), ordinary documentation (48), agent instructions (47), TODO records (24), history (19), review bookkeeping
(18), release prose (15) and docs notes bookkeeping (4).

All 53,126 mandatory patch lines (2,878,914 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Three groups reported one harmless `unrecognized` audit record each
(`agy_envelope:run_command` on turn 1 of `agent-host-and-spec-docs-tooling` and turn 4 of `copy-settings-and-chrome` for
empty-output commands, and `step_update:checkpoint` on turn 2 of `host-settings-unsaved-codex-tailscale-ntfy`); all
three were inspected and carried no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high
effort. All 45 turns completed across 13 functional groups. Every group synthesized on turn 2 with cross-group inputs,
then ran discovery passes until an explicit empty discovery pass after its last cross-group input (with
`copy-settings-and-chrome` reopened on turn 4 for cross-group `#5669` checks and returning an explicit empty pass on
turn 5). The search counts list newly verified findings per discovery pass. No open leads, unread ranges or pending
cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                                                                                                                   | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| copy-launcher-and-templates — Plain-language copy pass: launcher, templates, permission words, and contracts (#5669)                                                                                                    |        4612 | 9362e960-4348-4f8e-86ee-edf6703ace33 |     5 | 3, 1, 0        |
| copy-settings-and-chrome — Plain-language copy pass: settings, updater, feedback, notices, and app chrome (#5669)                                                                                                       |        4096 | b79d08fd-e3db-4e52-bdf8-40acb6d0c072 |     5 | 0, 2, 0        |
| copy-sessions-terminal-and-smoke — Plain-language copy pass: session list, session pane, terminal, trash, and GUI e2e smoke (#5669, #5674)                                                                              |        4137 | 99aa977a-2acb-4273-9983-34b9fbc0819e |     4 | 1, 0           |
| copy-hosts-approvals-and-goldens — Plain-language copy pass: hosts, approvals, environment UI, and goldens (#5669)                                                                                                      |        4161 | 148ad2ed-b487-4da7-b446-d2154f5440f7 |     4 | 1, 0           |
| direct-agent-and-trash-focus — Direct-agent composer/put-back/history-walk, copy pass, and trash cancel focus (#5669, #5683, #5685, #5686)                                                                              |        3269 | c46d7dd3-1c11-4bb9-8686-226ca755fe67 |     3 | 0              |
| host-settings-sidebar — Host settings section sidebar redesign, shared layout helpers, and goldens (#5689, #5692, #5693)                                                                                                |        4025 | ebc09f5b-326c-4c61-81e3-2f2eb0619d7f |     3 | 0              |
| host-settings-unsaved-codex-tailscale-ntfy — Host settings leave prompt, Codex custom-command home, Tailscale macOS CLI/path, ntfy, and attach refusals (#5680, #5682, #5684, #5703, #5704, #5705, #5708, #5711, #5714) |        3520 | ce180805-9a8c-45d7-bb37-538526e98448 |     3 | 0              |
| agent-host-and-spec-docs-tooling — Agent-host bounds/CI/mutant-killing tests plus spec-for and docs tooling (#5667, #5668, #5672, #5688, #5698, #5699)                                                                  |        4177 | ea4a035c-9433-439b-868e-2b7df7a8f293 |     3 | 0              |
| mac-vm-test-p0-and-brick — Mac VM brick-test and P0 trial rehearsal harness (#5676, #5677, #5678, #5696, #5715, #5716, #5717, #5718)                                                                                    |        3922 | d6445f40-63d5-4ce7-9367-8e094e066568 |     3 | 0              |
| tmux-floor-provisioning-and-store — Upgrade floor v0.39.0, drop bundled tmux setup, and supervisor store/host/contract removal (#5690, #5691, #5694 part 1)                                                             |        3568 | fb13787d-d5c5-4d91-8612-2b4ee6723649 |     3 | 0              |
| tmux-startup-and-process-cleanup — Supervisor old-terminal startup removal and restarted-session process-scan removal (#5694 part 2, #5700)                                                                             |        4409 | 7e6e2f44-d90f-4037-a06e-bb20970a2c8d |     3 | 0              |
| tmux-vocab-supervisor — Supervisor tmux-era pane vocabulary rename: supervisor, helm, and contracts (#5701 part 1)                                                                                                      |        3932 | 13d48a45-f5e7-454f-85ab-8347fc127ea3 |     3 | 0              |
| tmux-teststate-and-vocab-tests — Remove tmux teststate tooling and rename pane vocabulary in fixtures/tests (#5695, #5701 part 2)                                                                                       |        5298 | 5cddb9d5-83e4-4c88-92bd-f1a2f6b62983 |     3 | 0              |

Reviewers logged 44 active findings and 82 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
35 verified finding groups (combining 5 records into `trailing-screenshot-scenes-stale-5669-waits.md`, 4 records into
`trailing-hardcoded-provider-wording-outside-env-ui.md`, and 2 records into
`trailing-experimental-direct-agent-hardcodes-antigravity.md`), 1 unverified-after-investigation group
(`agent-host-and-spec-docs-tooling/f2`, recorded as `trailing-agent-host-out-of-descriptors-macos-rlim-infinity.md`
because `OutOfDescriptors::drop` was not executed on macOS), and 82 excluded candidate groups, with zero
undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 1 entry: `DR1` (`tmux-floor-provisioning-and-store/f1`,
`highest`, reviewer-proposed drop as an accepted gap in `R-GYJQN`, `R-KFY6N` and `R-A8JR4`, backed by the 2026-12-17
decision in `spec-lore/HISTORY.md:1936-1943`). Fresh-context consultation (`19c34991-2d9e-41ad-b7ac-98dadb7a8dd5`)
returned `AGREE` for the full scope of `DR1` with zero side leads, so `f1` was dropped.

The queue extends 0 existing items and adds 35 new items (3 `highest`, 2 `high`, 30 `other`). Per the unattended
bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in each feedback file:
`highest`/`high` for `trailing-trash-delete-all-cancel-delayed-focus-jump.md` (`direct-agent-and-trash-focus/l3`) and
`trailing-skip-confirmations-help-drops-single.md` (`copy-hosts-approvals-and-goldens/f1`), `highest`/`high`/`other` for
`trailing-agent-trust-scope-disclosure-inaccurate.md` (`copy-settings-and-chrome/f3`), and `high`/`other` for
`trailing-stale-report-file-terminal-less-spin-loop.md` (`tmux-startup-and-process-cleanup/l3`) and
`trailing-host-own-sessions-help-contradicts-commands.md` (`copy-hosts-approvals-and-goldens/f3`, elevated from the
reviewer's `other (borderline with high)`).

Private run `d6fcea25-f091-4dd0-8001-ae8a724576c1` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `consolidated.md`, `register.json` (1
entry), `drop-check-verdict.md` and `metrics-summary.json`. Each group directory holds `source.patch`, `manifest.json`,
`brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (the final turn is the final audit and empty discovery pass for each group). Cumulative
primary reviewer usage across the 13 sessions (latest `result.usage` per session) was 6,981,131 uncached input tokens,
230,508,753 cache-read tokens and 1,082,912 output tokens (597,158 thinking).

## Review through ff174b18

The review covers `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200`. Of 22 commits (0
merge commits), 12 touched product code, tests or the spec tree (`#5644`, `#5647`, `#5648`, `#5651`, `#5652`, `#5654`,
`#5655`, `#5656`, `#5657`, `#5658`, `#5659`, `#5660`). The other 10 touched only excluded material. The inventory
classifies all 166 per-commit paths. The 63 in scope (40 product code and tests, 23 spec tree, 0 maintainer tooling) are
preserved as per-commit patches (8,295 raw diff lines / 463,548 bytes; 8,611 lines / 477,258 bytes with commit headers;
0 binary patches). The 103 excluded paths are review bookkeeping (41), triage ledgers (24), plans and reports (14),
release prose (12), history (7), ordinary documentation (4) and TODO records (1).

All 8,611 mandatory patch lines (477,258 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. One group (`surface-focus-paste-and-transcript`) reported one harmless `unrecognized`
audit record (`agy_envelope:run_command` on turn 1, an empty-output non-evidence command) that was inspected and carried
no missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 6 turns completed
across 2 functional groups. Both groups synthesized on turn 2 (reconciling `prompt-notes-attachments-and-status/c1` with
`surface-focus-paste-and-transcript/f1` and uncovering cross-group interaction
`prompt-notes-attachments-and-status/f5`), then ran discovery on turn 3 after exchanging all cross-group inputs, each
returning an explicit empty discovery pass. The search counts list newly verified findings per discovery pass. No open
leads, unread ranges or pending cross-group inputs remained, and the run ended quiescent. These are source and contract
checks only.

| Group                                                                                                                                                                  | Patch lines | `agy` session                        | Turns | New per search |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| surface-focus-paste-and-transcript — Inert veil, screen-reader status, IME/focus/Escape/Copy, async prompt paste, and transcript diffs/drawers/retire                  |        4263 | b38dacdf-9e31-4eef-a0b8-761fbf3fb6ac |     3 | 0              |
| prompt-notes-attachments-and-status — Reconnect prompt-restore attachments, ask-bar shortcuts, file-only/put-back notes, unread count, upload layout, closed chips, UI |        4348 | 024a7284-f40b-4614-8a5b-89ca646c1489 |     3 | 0              |

Reviewers logged 8 active findings and 12 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
7 deduplicated verified finding groups (combining `surface-focus-paste-and-transcript/f1` and
`prompt-notes-attachments-and-status/c1` on pre-veil `DirectAgentView` click handlers omitting `view.inert`), zero
unverified-after-investigation groups and 12 excluded candidate groups, with zero undispositioned, stale or conflicting
records.

The independent drop-check register (`register.json`) had 1 entry: `DR1` (`prompt-notes-attachments-and-status/f2`,
proposed drop as fully covered by existing open queue item `trailing-bind-run-single-prompt-reached-supervisor.md`).
Fresh-context consultation (`57eb47a4-1ee3-491c-991e-d6cf65efb6d9`) returned `AGREE` for the entire scope of `DR1`, so
`f2` was dropped without duplicating the existing item.

The queue extends 0 existing items and adds 6 new items (0 `highest`, 0 `high`, 6 `other`), with no uncertain buckets.

Private run `39098e91-ece4-443f-9ed1-a97b4fecbce1` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `consolidated.md`, `register.json` (1
entry), `drop-check-verdict.md` and `metrics-summary.json`. Each group directory holds `source.patch`, `manifest.json`,
`brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for both groups). Cumulative primary
reviewer usage across the 2 sessions (latest `result.usage` per session) was 1,705,543 uncached input tokens, 55,587,632
cache-read tokens and 168,460 output tokens (93,740 thinking).

## Review through 847c8a9b

The review covers `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`. Of 43 commits (0
merge commits), 32 touched product code, tests, executable maintainer tooling or the spec tree. The other 11 touched
only excluded material. The inventory classifies all 337 per-commit paths. The 128 in scope (92 product code and tests,
32 spec tree, 4 maintainer tooling) are preserved as per-commit patches (14,405 raw diff lines / 813,907 bytes; 15,299
lines / 853,495 bytes with commit headers; 0 binary patches). The 209 excluded paths are review bookkeeping (80), triage
ledgers (62), release prose (28), plans and reports (19), history (19) and ordinary documentation (1).

All 15,299 mandatory patch lines (853,495 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. One group (`slash-menu-origin-ui-and-tooling`) reported one harmless `unrecognized`
audit record (`agy_envelope:run_command` on turn 1) that was inspected and carried no missed reads. Each Antigravity CLI
(`agy -p`) session used `gemini-4-neon` at high effort. All 13 turns completed across 4 functional groups. Every group
synthesized on turn 2 with cross-group inputs, then ran discovery passes until an explicit empty pass after its last
cross-group input (`clear-recovery-and-status` found `f3` on turn 3 and returned an explicit empty pass on turn 4). The
search counts list newly verified findings per discovery pass. No open leads, unread ranges or pending cross-group
inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                          | Patch lines | `agy` session                        | Turns | New per search |
| ------------------------------------------------------------------------------------------------------------------------------ | ----------: | ------------------------------------ | ----: | -------------- |
| prompt-history-and-editor — Prompt history recall, draft preservation, and editor undo across slash completion                 |        3380 | 7841248e-2089-4d98-abd9-d8a5ccda5198 |     3 | 0              |
| clear-recovery-and-status — Supervisor direct-agent `/clear` recovery, oversize replies, checkpoints, settings & status row    |        3951 | 60fe9b26-d791-4b6b-8280-ca05fd2c2cfb |     4 | 1, 0           |
| slash-menu-guards-and-focus — Slash-menu presentation/reconnect guards, click/focus/layer dismissal, hover & choice commands   |        3991 | e3eab538-68bb-4946-9c00-e2e9ba0767dd |     3 | 0              |
| slash-menu-origin-ui-and-tooling — Slash-menu origin badges, host-text typing, layout/a11y/status-line UI & docs-shots scripts |        3977 | fdf6bd1f-0c3f-4cf8-ab96-3855ce3d79d3 |     3 | 0              |

Reviewers logged 14 active findings and 23 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
13 deduplicated verified finding groups (combining `slash-menu-origin-ui-and-tooling/f2` and
`slash-menu-guards-and-focus/f4` on the `PlacedPopover` missing-redraw root cause), zero unverified-after-investigation
groups and 23 excluded candidate groups, with zero undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 1 entry: `DR1` (`slash-menu-guards-and-focus/f3`, `highest`,
proposed drop under `R-5NHH8`). Fresh-context consultation (`2dc2169b-ecfc-4e73-a48b-f664589a74c5`) returned `DISAGREE`
because `R-51AQN` names the reconnect click guard under `R-G9KB0` without citing `R-5NHH8` or stating a drawn-only
accepted gap (unlike `R-51AQN:381` elsewhere in the same rule), so `f3` was retained as
`trailing-slash-click-reconnect-guard-unpresented.md`.

The queue extends 1 existing item (`trailing-escape-retracts-during-empty-history-walk.md`, adding the `R-DBDAA` wording
gap left after `#5620` from `prompt-history-and-editor/f4`) and adds 12 new items (5 `highest`, 3 `high`, 4 `other`).
Per the unattended bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in
each feedback file: `highest`/`high` for `trailing-tab-completes-unseen-moved-slash-default.md`
(`slash-menu-guards-and-focus/l1`) and `trailing-moved-default-refusal-retires-on-pre-refusal-frame.md`
(`slash-menu-guards-and-focus/f2`), `highest`/`high`/`other` for
`trailing-put-back-leading-space-lookalike-unescaped.md` (`prompt-history-and-editor/f1`), and `high`/`other` for
`trailing-reopened-choice-menu-unhighlighted.md` (`slash-menu-guards-and-focus/l2`).

Private run `e1bf850f-3543-4a79-93dd-fee336dbfec0` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `consolidated.md`, `register.json` (1
entry), `drop-check-verdict.md` and `metrics-summary.json`. Each group directory holds `source.patch`, `manifest.json`,
`brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass for the three GUI/tooling groups; turn 4
is the final audit and empty discovery pass for `clear-recovery-and-status`). Cumulative primary reviewer usage across
the 4 sessions (latest `result.usage` per session) was 4,058,130 uncached input tokens, 82,307,737 cache-read tokens and
394,443 output tokens (250,305 thinking).

## Review through fd420b44

The review covers `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4`. Of 13 commits (0
merge commits), 4 touched product code, tests or the spec tree (`#5605`, `#5607`, `#5608`, `#5611`). The other 9 touched
only excluded material. The inventory classifies all 286 per-commit paths. The 62 in scope (40 product code and tests,
22 spec tree, 0 maintainer tooling) are preserved as per-commit patches (15,220 raw diff lines; 15,280 lines / 876,052
bytes with commit headers; 0 binary patches). The 224 excluded paths are release prose (117), review bookkeeping (86),
plans and reports (9), history (5), ordinary documentation (4), triage ledgers (2) and TODO and flake records (1).

All 15,280 mandatory patch lines (876,052 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. One group (`supervisor-queue-proto-core`) reported two harmless `unrecognized` audit
records (`step_update:checkpoint` and one non-evidence `agy_envelope:run_command`) that were inspected and carried no
missed reads. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 15 turns completed across
5 functional groups. Every group synthesized on turn 2 with cross-group inputs, then ran discovery on turn 3 returning
an explicit empty pass after its last cross-group input. The search counts list newly verified findings per discovery
pass. No open leads, unread ranges or pending cross-group inputs remained, and the run ended quiescent. These are source
and contract checks only.

| Group                                                                                                       | Patch lines | `agy` session                        | Turns | New per search |
| ----------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| supervisor-queue-proto-core — Supervisor prompt queue core, protocol, helm attention, service wiring, specs |        3278 | cd95200f-ad02-49ab-b2a6-ac46a2f303fd |     3 | 0              |
| supervisor-queue-unit-tests — Proto, helm-client, supervisor unit/checkpoint/service tests & macOS fixtures |        2784 | 9d0473a2-7ae7-443d-bea0-47a4278cb101 |     3 | 0              |
| gui-direct-agent-view — GUI direct-agent prompt submission, transcript rendering, session pane, GUI specs   |        3270 | cf79209a-737e-482d-a36e-c334754116a0 |     3 | 0              |
| gui-direct-agent-tests — GUI direct-agent unit test suite updates for host-side prompt queue                |        4437 | 89f3ed63-0b19-449e-b04e-7c5270048ccd |     3 | 0              |
| cross-layer-integration-tests — GUI terminal-set tests and end-to-end direct-agent prompt queue tests       |        1511 | 188d555e-20f6-401b-93fb-011e14cb891e |     3 | 0              |

Reviewers logged 17 active findings and 29 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
11 deduplicated verified finding groups, zero unverified-after-investigation groups and 29 excluded candidate groups,
with zero undispositioned, stale or conflicting records.

The independent drop-check register (`register.json`) had 0 entries (zero withdrawals, zero `proposed_drop` records,
zero lowered consequences and zero commissioner drops), so no drop-check consultation was required.

The queue extends 0 existing items and adds 11 new items (0 `highest`, 2 `high`, 9 `other`). During rebase onto `main`
before merge, `#5620` (`27185613`) fixed the `put_back()` half of `gui-direct-agent-view/f3` and removed
`trailing-direct-restore-overwrites-history-browse-draft.md`; the remaining unfixed `DirectAgentView::escape()` half is
recorded as `trailing-escape-retracts-during-empty-history-walk.md`. Per the unattended bucketing rule, uncertain
buckets were placed in the higher bucket with the uncertainty recorded in each feedback file: `high`/`other` for
`trailing-bind-run-single-prompt-reached-supervisor.md` (`gui-direct-agent-view/f1` + `gui-direct-agent-tests/f3`) and
`trailing-escape-frame-reuse-across-reconnect-and-overlays.md` (`gui-direct-agent-view/f6` +
`gui-direct-agent-tests/f1`, scoped to the uncovered remainder beyond
`trailing-parked-direct-agent-keeps-armed-state.md`'s `tab_hidden()` / `SessionPane::park` coverage).

Private run `eb3a347b-f6e7-4660-8130-28db9ff8cef3` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `consolidated.md`, `register.json` (0
entries) and `metrics-summary.json`. Each group directory holds `source.patch`, `manifest.json`, `brief.md`,
`findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (turn 3 is the final audit and empty discovery pass). Cumulative primary reviewer usage
across the 5 sessions (latest `result.usage` per session) was 5,589,502 uncached input tokens, 92,353,859 cache-read
tokens and 427,628 output tokens (274,557 thinking).

## Review through eb65f30a

The review covers `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b`. Of 235 commits
(0 merge commits), 141 touched product code, tests, executable tooling or the spec tree. The other 94 touched only
excluded material. The inventory classifies all 1,757 per-commit paths. The 813 in scope (529 product code and tests,
257 spec tree, 27 maintainer tooling) are preserved as per-commit patches (82,682 lines / 4,485,705 bytes with commit
headers; 0 binary patches). The 944 excluded paths are review bookkeeping (582), plans and reports (161), release prose
(89), history (71), ordinary documentation (23), workflow instructions (10) and TODO and flake records (8).

All 82,682 mandatory patch lines (4,485,705 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Four groups reported minor harmless `unrecognized` audit records that were inspected
and carried no missed reads (`step_update:checkpoint` on `launcher-and-templates`, `codex-profile-service-and-cutover`
and `tunnels-notices-and-consent`; one non-evidence `agy_envelope:run_command` on `maintainer-tooling-and-spec-for`).
Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 80 turns completed across 25 functional
groups. Every group synthesized on turn 2, then ran discovery passes until an explicit empty pass after its last
cross-group input. The search counts list newly verified findings per discovery pass. No open leads, unread ranges or
pending cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                                                       | Patch lines | `agy` session                        | Turns | New per search |
| --------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| host-provisioning-core — Host provisioning run slots, combined environment launch budget, retargeted refusals, held sign-in |        3397 | 5c1eaf03-e9c1-4cde-a115-f330e09acb2c |     3 | 0              |
| host-creds-and-regression-tests — SSH host credentials UI fixes and core regression tests                                   |        2920 | fe15bf26-d2d6-4469-8d2a-3b5f98e0d98d |     3 | 0              |
| retired-cursor-and-experimental-labels — Retired Cursor polish and experimental agent labels / launcher choice stability    |        3820 | 51da3a5b-36b7-4d20-a3d4-60403436879d |     4 | 1, 0           |
| launcher-and-templates — Launcher recent setups, YOLO consent saves/wake, and template editor binding                       |        3056 | a4752628-1990-42b3-ab60-178884a86531 |     4 | 1, 0           |
| terminal-tabs-menus-streams — Terminal tabs, row/marked menus, file copy status, and undecodable stream stops               |        3661 | 48e13cc8-0192-4bbe-b89e-38bdd39e54e0 |     3 | 0              |
| direct-agent-startup-replay — Direct-agent startup, replay notices, capped output, and cross-run isolation                  |        2698 | 5583cd3e-d793-4f47-bfa1-97c4a1ac104b |     4 | 2, 0           |
| settings-close-and-search — Settings dialog close/discard/delete guards, custom-agent footer press, and search              |        3632 | a23ea259-fb0b-4cf1-9da3-13ef2f8d7a8d |     3 | 0              |
| dialogs-focus-and-rename — Focus return from bulk/Templates questions, Rename escaping, Quick switcher, and Welcome         |        2012 | bf50134b-61c2-4cf8-966a-30f3423cde39 |     3 | 0              |
| direct-agent-runtime-sync — Direct-agent runtime catch-up, leftover asks, pre-handshake gap, and host reachability          |        2871 | da44d9d3-dbfd-4696-984c-efd1e6ba786b |     3 | 0              |
| direct-agent-runtime-hardening — Direct-agent huge settings cutover, broken input fail-fast, launch settings & ended state  |        3658 | 1f377199-6e94-400b-97ca-07cc4b5c60ff |     3 | 0              |
| transcript-links-and-overlays — Direct-agent transcript link parity, overlay click refusal, and per-copy hover display      |        3972 | 364417a9-6607-412f-9f9f-5385e70e2310 |     4 | 1, 0           |
| tunnels-notices-and-consent — Tunnel failure persistence, busy refusal on close, renamed host aliases, and consent wait     |        3554 | 7805667a-44d5-40dd-9595-54601e478b33 |     3 | 0              |
| slash-command-submission — Slash command submission: tab-completed Enter, literal typed/pasted, and recalled prompts        |        3416 | 80b9ca20-c9cc-4b07-82de-0a1bc098eaf2 |     3 | 0              |
| slash-menu-navigation-and-picks — Slash menu navigation, lost pick recovery, scrolled default, and click cancellation       |        4275 | fadafa50-b7a1-45f0-b144-917fef4d3aea |     3 | 0              |
| direct-agent-delete-and-reclaim — Direct-agent delete of stopped hosts, startup reclaim, and leftover earlier runs          |        3760 | 36ea4f5c-3af4-4dbe-8e23-acd9c123deef |     3 | 0              |
| direct-agent-stop-and-restart — Direct-agent stop exit codes, restart confirm/unwind, keeper pipes, activity & tab guards   |        3199 | 2520e47b-8783-49cd-9627-e366cb17ec5c |     3 | 0              |
| config-bundle-store-export-load — Configuration bundle store: layout, proto, specs, export/scrub, untrusted SQLite load     |        3292 | 0cc3a781-8a59-459f-bd26-496ac76b43ab |     3 | 0              |
| config-bundle-store-apply-tests — Configuration bundle store: destination blockers, apply/replace, and store unit tests     |        2511 | 4285ae38-b4ef-4611-93f8-a0aad58ea896 |     3 | 0              |
| config-bundle-http — Configuration export/import HTTP endpoints, client transfers, and helm subsystem hooks                 |        3744 | a6d546ba-b466-443b-8cba-78150b86ddae |     3 | 0              |
| config-bundle-gui — Settings configuration export and import UI                                                             |        3862 | 9ec4249d-8c6c-4388-93c1-ba2025b4ac0b |     4 | 1, 0           |
| codex-profile-launch-compile — Codex per-session profile compilation: agent_kind, bounded_command, launch, and specs        |        3935 | 67fac591-f8b6-43d6-90bb-3f04f1eb8d1e |     3 | 0              |
| codex-profile-service-and-cutover — Codex profile supervisor service integration and helm/GUI cutover off -c                |        3436 | f7fc82f4-8447-4edc-9298-db8594c68648 |     3 | 0              |
| codex-profile-e2e-and-drift — Codex profile E2E tests, drift harness updates, and profile spec updates                      |        2584 | 6a19d1b0-6c92-4e97-b77c-824d2c32dc52 |     3 | 0              |
| direct-agent-test-gaps — Direct-agent, agent-host, /clear checkpoint, and fake-ACP test gaps                                |        2384 | 23834089-27b0-4789-af22-237fcc13fb24 |     3 | 0              |
| maintainer-tooling-and-spec-for — spec-for routing warnings & exemption, and maintainer harness tooling fixes               |        3033 | 869b104f-9c59-4908-9368-a40c13c280bf |     3 | 0              |

Reviewers logged 82 active findings and 170 set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 82 deduplicated verified finding groups, zero unverified-after-investigation groups and 170 excluded candidate
groups, with zero undispositioned, stale or conflicting records.

Three fresh-context independent drop-check consultations (outside `persistent-review`, using native `research` subagents
inheriting `gemini-4-neon` at high effort) judged all 6 entries in `register.json` (`DR1`–`DR6`):

- `AGREE` (dropped / kept excluded): `DR1` (`codex-profile-service-and-cutover/f2`, both container/sandbox wrapper home
  and trusted-project `<project>/.codex/config.toml` precedence spec-accepted under `R-ANTM3`/`R-T7RS3`/`R-V0VJX` and
  `spec-lore/HISTORY.md`), `DR2` (`codex-profile-service-and-cutover/f3`, pre-0.47.0-rc.6 saved Guarded Codex sessions
  gaining `approvals_reviewer = "auto_review"` spec-accepted under `R-ANTM3`/`R-T7RS3`/`R-46AQ9` and
  `spec-lore/HISTORY.md`), `DR4` (`direct-agent-startup-replay/f5`, retracted `high` finding revised to refuted
  candidate at L13 confirmed across all `self.slash.lost` consumers), `DR5` (`direct-agent-stop-and-restart/f2`, exact
  duplicate of existing `trailing-failed-direct-restart-drops-pinned-child.md`), and `DR6` (`host-provisioning-core/f2`,
  filtered under `FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics").
- `DISAGREE` (retained and recorded in `other`): `DR3` (`slash-command-submission/f3`, `R-51AQN` describes the
  implemented predicate without stating the Wayland cross-application multi-cursor gap as accepted; `slash.rs:720-722`
  is a code comment, not spec acceptance).
- Side lead from `DR6` consultation: while verifying `AttemptOutcome::Stopped`, the consultant noticed that
  `crates/farhelm-helm/src/manager.rs:5072-5104` spawns automatic `change_with_manager(..., true)` after
  `release_shared_connections(&row).await` without re-checking `taken_nudge` or `incarnation`. Because the owning
  primary group (`host-provisioning-core`) was already closed, this lead was recorded as a `likely` `other` finding
  (`trailing-stopped-host-auto-start-after-release-await.md`) per `review_feedback_queue/.agents/recording.md`.

The queue extends 0 existing items and adds 79 new items (9 `highest`, 7 `high`, 63 `other` — 78 from the primary review
plus 1 `likely` side lead from `DR6`). Per the unattended bucketing rule, uncertain buckets were placed in the higher
bucket with the uncertainty recorded in each feedback file: `highest`/`high` for `config-bundle-store-export-load/l1`,
`config-bundle-store-export-load/l4`, and `slash-command-submission/l1`; `highest`/`high`/`other` for
`config-bundle-http/f2`; and `high`/`other` for `launcher-and-templates/f1` (elevated from reviewer's
`other (could be high ...)`), `retired-cursor-and-experimental-labels/l7`, and `terminal-tabs-menus-streams/f1`.
Partially overlapping findings whose existing queue items are already planned were recorded separately with their
overlap noted rather than mutating already-planned items (`slash-command-submission/l1` vs
`trailing-slash-hidden-recall.md` / `plans/queue/prompt-history-drafts.md` PR 01; `slash-command-submission/f2` vs
`trailing-slash-tab-setting.md` / `plans/queue/direct-agent-slash-menu-origin.md` PR 16).

Private run `16ae1f02-0598-42d8-b35f-9d7d4037c8cf` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`groups-plan.json`, `current.json`, `dispositions.jsonl`, `consolidated.json`, `register.json` (6 entries),
`drop-check-verdicts.json` (sessions `89968a9a-fa23-44f1-9389-dfc242526a4e`, `a85be8a5-d03f-40a4-897b-6adcf0d58d1f`,
`f8cc2f07-915b-49ec-b693-94d40abb3c73`), and `metrics-summary.json`. Each group directory holds `source.patch`,
`manifest.json`, `brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts,
streams, replies and `turnN.audit.json` reports (the highest turn is the final audit and empty discovery pass).
Cumulative primary reviewer usage across the 25 sessions (latest `result.usage` per session) was 14,794,739 uncached
input tokens, 565,664,650 cache-read tokens and 2,578,317 output tokens (1,608,625 thinking).

## Review through ed4d8a9e

The review covers `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`. Of 212 commits,
84 touched product code, tests, executable tooling or the spec tree. The other 128 touched only excluded material. The
inventory classifies all 1,505 per-commit paths. The 724 in scope (360 product code and tests, 329 spec tree, 35
maintainer tooling) are preserved as per-commit patches (63,749 raw patch lines; 65,442 lines / 3,715,001 bytes with
commit headers; 7 binary `.blob` direct-agent checkpoint v3 fixture patches paired with UTF-8 `.view.json` projections).
The 781 excluded paths are review bookkeeping (353), plans and reports (240), history (78), release prose (44), ordinary
documentation (31), workflow instructions (18) and TODO and flake records (17).

All 65,442 mandatory patch lines (3,715,001 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 68
turns completed across 20 functional groups. Every group synthesized on turn 2, then ran discovery passes until an
explicit empty pass after its last cross-group input (reopened `acp-failed-and-flags` ran a second discovery cycle after
`agent-run-adopt/f4` and `agent-run-delete` Turn 3 inputs). The search counts list newly verified findings per discovery
pass. No open leads, unread ranges or pending cross-group inputs remained, and the run ended quiescent. These are source
and contract checks only.

| Group                                                                                                                                         | Patch lines | `agy` session                        | Turns | New per search |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| acp-approvals-mode — ACP launch/restart conversation & command approvals and Guarded-mode enforcement                                         |        3053 | ea0ebf90-6e77-4316-b2d1-fd7fe0dfe6ac |     3 | 0              |
| acp-busy-order — Busy ACP session recoverability and viewer prompt/turn-start ordering                                                        |        3009 | f879843d-f961-472a-a245-46aa2435d084 |     3 | 0              |
| queued-prompts — Queued prompt delivery: stale Escape/Ctrl+C, replacement-run isolation, session switch retention, unsent notes               |        3916 | 2e68a911-fda0-4193-9500-c04d59437cd2 |     4 | 2, 0           |
| acp-clear-restart — ACP clear-and-restart recovery: reconnect persistence, clear/restart races, held prompts, replayed warnings               |        2503 | 0806fbf4-57cc-4c92-977b-e8fbac8999f9 |     3 | 0              |
| agent-run-adopt — Direct-agent socket-folder validation and unconfirmed launch adoption                                                       |        4107 | b37fe254-e616-40a2-a7d8-22db416af02c |     4 | 1, 0           |
| agent-run-delete — Direct-agent recorded-run checks before delete, unheld launch settle before restart, and restart reply summary             |        3569 | c2057a05-26e2-45f3-84f6-8d520e80edbb |     3 | 0              |
| agent-run-reap — Direct-agent pinned-child process-tree reaping and restart consent recheck while stopping input                              |        4290 | 69adbf74-8acb-49ed-b8e7-e2921b4f8994 |     3 | 0              |
| perm-stream-id — Direct-agent per-tool stream IDs and checkpoint v3 fixture/transcript migration                                              |        3676 | 1e035405-a523-4053-8036-4f11e248c647 |     3 | 0              |
| perm-whole-action — Direct-agent permission request whole-action display before allow                                                         |        3467 | af71eeb8-4b13-4603-845c-df8abf9f7a00 |     3 | 0              |
| perm-ui-input — Direct-agent permission UI consent: attachment-only send, fresh keypress, visible ask binding, multi-line drawer              |        3509 | 51a9e0a6-3a66-41a8-afb1-012e7e255a65 |     4 | 1, 0           |
| perm-replay-restart — Direct-agent permission request trim survival, large tool/ask persistence across restarts, and replay command isolation |        2903 | c845f7fd-c23f-4763-88bf-367477446a6e |     3 | 0              |
| acp-failed-and-flags — Stopped failed Antigravity ACP sessions counting as ended, and hidden-character escaping in template custom flags      |        3572 | f56210c9-d01e-4b6c-8687-2e24075b17d3 |     5 | 0, 1, 0        |
| notify-activity — Held-activity unread suppression, notify refusals and disconnect completion, blocked-mark and alert attention rules         |        2882 | 54a7642c-f6b5-4942-ab09-d665bdc7d16f |     3 | 0              |
| reply-files-and-records — Reply file-path linking & oversize-file cards, xtask records tool hardening, and small CLI/installer/GUI copy fixes |        3673 | a0e462b4-cecd-4de0-8a5c-46f98d4c0836 |     3 | 0              |
| spec-for-routing — spec-for routing & self-test gaps, shard target, check performance optimization, and --since delta routing                 |        2081 | b0ee9677-5f49-440b-91de-35c225826462 |     3 | 0              |
| spec-for-disclosure — spec-for progressive disclosure (root summaries, rule index, expand), implements_rules blast radius, and --summaries    |        2865 | 1b53bfb7-4f23-4ac9-8b1e-279bb928d385 |     4 | 1, 0           |
| spec-accuracy — Product and module spec accuracy corrections and summary obligations                                                          |        2889 | 11d21a77-1489-4e2a-945c-cf70aa864666 |     3 | 0              |
| spec-citations — Module manifest additions (#5366), rule-ID citation alignment (#5397), and code-comment accuracy fixes                       |        2829 | 69363a86-f552-4d13-8859-07ca6eaa55c9 |     3 | 0              |
| spec-mod-gui — Splitting GUI mega-hub spec modules (settings, launcher) and tightening GUI/desktop/root product spec summaries                |        3401 | af142384-829a-4228-9d06-8674ec338a85 |     4 | 1, 0           |
| spec-mod-core — Splitting supervisor/core mega-hub spec modules (hosts, service/core) and tightening supervisor/helm/proto spec summaries     |        3248 | ae53f8c7-dac0-47ea-a146-c84e9f2db5c9 |     4 | 3, 0           |

Reviewers logged 74 active findings and 119 set-aside candidates (zero withdrawn, zero open leads). Consolidation
yielded 68 deduplicated verified finding groups (merging `perm-whole-action/f2` into `perm-stream-id/f1`,
`perm-whole-action/f8` into `perm-stream-id/f2`, `perm-ui-input/f2` into `perm-whole-action/l1`,
`perm-replay-restart/f2` into `perm-ui-input/l1`, `perm-ui-input/f3` into `perm-replay-restart/l1`, and
`agent-run-adopt/f4` into `acp-failed-and-flags/f3`, plus corroborating candidates `agent-run-reap/c5` into
`acp-failed-and-flags/f2` and `agent-run-reap/c7` into `agent-run-delete/f3`), zero unverified-after-investigation
groups and 117 excluded candidate groups, with zero undispositioned, stale or conflicting records.

Two fresh-context independent drop-check consultations (outside `persistent-review`, using `gemini-4-neon` at high
effort) judged all 7 entries in `register.json` (`DR1`–`DR7`):

- `AGREE` (dropped / kept excluded): `DR1` (`acp-clear-restart/l1`, spec-accepted by `R-BPTZ2`/`R-BWGME`/`R-BQ832`),
  `DR2` (`agent-run-adopt/f3`, spec-accepted by `R-4RH4T`), `DR4` (`perm-whole-action/f7`, fully covered by
  `trailing-direct-agent-transcript-memory-and-drawer-bugs.md` `g21/f3` and unlanded
  `plans/queue/direct-agent-surface-and-composer.md` PR 06/07), and `DR7` (`agent-run-delete/c3`, spec-accepted
  candidate under `R-ZHVGQ`/`R-CYAAA`/`R-BQ832`).
- `DISAGREE` (retained and recorded in `highest`): `DR3` (`perm-whole-action/f6`, `R-2G0T3` states what is ignored
  without stating why), `DR5` (`perm-whole-action/f3`, >4 MiB `tool_call`/`tool_call_update` permission route is
  uncovered by `plans/queue/direct-agent-clear-recovery.md` PR 02; only the `session/load` sub-part is covered), and
  `DR6` (`acp-failed-and-flags/f2`, `plans/queue/direct-agent-runtime-stability.md` PR 05 does not cover
  `DirectStatus::agent_running()` arm order or `Link::Closed`/`close_if`).

Three non-`highest` findings were dropped without requiring the `highest` drop check: `agent-run-delete/f1` (`other`,
covered by `trailing-direct-agent-startup-reclaim-and-record-handling.md` `g16/f11` and unlanded
`plans/queue/direct-agent-supervisor-lifecycle.md`), `perm-ui-input/f1` (`other`, covered by
`trailing-direct-agent-composer-attachments-and-refusals.md` `g20/l3`, `trailing-blank-send-notes.md`, and unlanded
`plans/queue/direct-agent-surface-and-composer.md` PR 06/08), and `agent-run-adopt/f2` (`other`, filtered under
`FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics": suppressed duplicate warning log line only).

The queue extends 1 existing item (`trailing-sentinel-error-misclassifies-retained-failure.md`, `highest`, with
`acp-failed-and-flags/f3` and `agent-run-adopt/f4`) and adds 61 new items (14 `highest`, 4 `high`, 43 `other`). Per the
unattended bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in each
feedback file: `highest`/`high` for `acp-approvals-mode/l1`, `queued-prompts/f3`, `acp-failed-and-flags/f2`
(`highest`/`high`/`other`), and `acp-failed-and-flags/f5`; `highest`/`other` for `perm-stream-id/f2` +
`perm-whole-action/f8`, `perm-whole-action/l1` + `perm-ui-input/f2`, and `spec-mod-gui/f1`; and `high`/`other` for
`queued-prompts/f1`, `queued-prompts/f4`, and `agent-run-delete/f3`.

Private run `201be36a-7d6a-4d2b-a40b-2796a9d28d62` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`current.json`, `dispositions.jsonl`, `consolidated.json`, `register.json` (7 entries),
`check-1-supervisor-lifecycle.md` (session `967903b0-f2ac-48ef-9835-2c68764a90ad`), and `check-2-perm-whole-action.md`
(session `01b29a92-251d-47bb-bd34-5e47164dad21`). Each group directory holds `source.patch`, `manifest.json`,
`brief.md`, `findings.jsonl`, `record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and
`turnN.audit.json` reports (the highest turn is the final audit and empty discovery pass). Cumulative primary reviewer
usage across the 20 sessions (latest `result.usage` per session) was 14,222,135 uncached input tokens, 503,999,834
cache-read tokens and 2,290,944 output tokens (1,409,938 thinking).

## Review through fca597bc

The review covers `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381`. Of 94 commits,
32 touched product code, tests, executable tooling or the spec tree. The other 62 touched only excluded material. The
inventory classifies all 950 per-commit paths. The 447 in scope (297 product code and tests, 143 spec tree, 7 maintainer
tooling) are preserved as per-commit patches (40,570 raw patch lines; 40,750 lines / 2,187,416 bytes with commit
headers; 0 binary patches). The 503 excluded paths are review bookkeeping (317), plans and reports (111), release prose
(26), ordinary documentation (19), history (12), TODO and flake records (11) and workflow instructions (7).

All 40,750 mandatory patch lines (2,187,416 bytes) matched the delivery audits with zero missing ranges, zero rejected
packets and zero unfinished calls. Each Antigravity CLI (`agy -p`) session used `gemini-4-neon` at high effort. All 46
turns completed across 14 functional groups. Every group synthesized on turn 2, then ran discovery passes until an
explicit empty pass after its last cross-group input. The search counts list newly verified findings per discovery pass
(reopened `acp-attach` ran a second discovery cycle after `link-tunnel/f8`). No open leads, unread ranges or pending
cross-group inputs remained, and the run ended quiescent. These are source and contract checks only.

| Group                                                                                          | Patch lines | `agy` session                        | Turns | New per search |
| ---------------------------------------------------------------------------------------------- | ----------: | ------------------------------------ | ----: | -------------- |
| acp-attach — ACP 32-file attachment limit before upload and product spec                       |        2310 | 99d799f0-ac2a-4914-9ff8-a65751225356 |     5 | 0, 2, 0        |
| opencode-release — OpenCode 2.x model choice and release-notes commentary tooling              |        1548 | a54539e2-b81d-4f36-992c-085ca223529a |     3 | 0              |
| grok-sup — Grok Build 2.x launch choice — supervisor layer                                     |        4259 | 9ea553e7-31d1-485c-92a9-cf5baa060898 |     3 | 0              |
| grok-core — Grok Build 2.x launch choice — product specs, proto, helm, and CLI                 |        4292 | f4be1c93-a4e4-458b-8ee8-088a3ca0c587 |     4 | 1, 0           |
| grok-gui — Grok Build 2.x launch choice — desktop GUI and goldens                              |        2255 | d71b9aae-728f-4e4a-874f-80448180677e |     3 | 0              |
| grok-tests — Grok Build 2.x launch choice — e2e tests, drift tests, and scripts                |        3029 | 67057d2d-ea3f-45c9-b14d-d5017ffba0c6 |     3 | 0              |
| visible-ctrl — Visible-control-actions consent fixes and Replace-with spec update              |        1846 | 3725d005-26f9-49ea-9d51-0f8ff77e40c6 |     3 | 0              |
| bulk-replace — Bulk replacement resume preservation and excluded-session guards                |        3984 | 8c536e5a-987f-4c4c-8531-e3fb9d9ff3e5 |     3 | 0              |
| tab-protect — Protect newly opened shell tabs during Delete and Replace                        |        3349 | f7fa819d-d4a6-46cc-aad0-d9ffef671718 |     3 | 0              |
| failed-run-sup — Bind failed-agent actions to displayed run — spec, proto, and supervisor      |        2937 | cf21f9d5-4142-4efe-8154-628f9e723d2f |     3 | 0              |
| failed-run-gui — Bind failed-agent actions to displayed run — helm, GUI, and e2e               |        2377 | 6b3c9624-350c-40c6-a1d8-7ee285883e05 |     3 | 0              |
| host-cleanup — Recipe Claude login cleanup, Mac uninstall mount guard, and security spec fixes |        1054 | 53f21f8c-d0af-4e0d-bca1-9ec8ba18d314 |     3 | 0              |
| ssh-creds — SSH host credential save, sync, delivery confirmation, and takeover retry          |        4400 | f824d1f0-7335-4c32-b128-cd5d05477a46 |     3 | 0              |
| link-tunnel — Formatted link spoofing, localhost/tunnel consent, and screen-reader warnings    |        3110 | e2fe5ba9-1d3b-4ebf-b86b-3f35585ffab4 |     4 | 1, 0           |

Reviewers logged 40 active findings and 67 set-aside candidates (zero withdrawn, zero open leads). Consolidation yielded
38 deduplicated verified finding groups (with `grok-gui/f3` deduplicated into `grok-core/f2` and `ssh-creds/f1`
deduplicated into `host-cleanup/l1`), zero unverified-after-investigation groups and 67 excluded candidate groups, with
zero undispositioned, stale or conflicting records. The queue adds 32 new items (15 `highest`, 4 `high`, 13 `other`,
with `grok-gui/f1` and `grok-core/f3` sharing one file and `grok-core/l1` and `tab-protect/f3` sharing one new file
after #5366 closed `trailing-module-manifests-under-declare.md` on `main`).

Two fresh-context independent drop-check consultations (outside `persistent-review`, using `gemini-4-neon` at high
effort) judged all 4 proposed drops in `register.json` (`DR1`–`DR4`) and returned `AGREE` for all four: `DR1`
(`acp-attach/f2`, already covered by `trailing-direct-agent-composer-attachments-and-refusals.md` and
`TRIAGE_OUTCOMES.md:5474-5511`), `DR2` (`link-tunnel/f6`, already covered by
`trailing-direct-agent-link-detection-and-disclosure-bugs.md` and `TRIAGE_OUTCOMES.md:5380-5434`), `DR3`
(`failed-run-sup/l2`, `highest`, covered by unlanded `plans/queue/agent-run-cleanup.md` PR 03 and
`trailing-direct-agent-delete-skips-recorded-hosts.md`), and `DR4` (`grok-core/f1`, filtered by `FILTER.md` as an
unconfirmed non-first-class harness payload edge case with no established route).

Per the unattended bucketing rule, uncertain buckets were placed in the higher bucket with the uncertainty recorded in
each feedback file: `highest`/`high` for `host-cleanup/l1`+`ssh-creds/f1`, `visible-ctrl/f2`, and `link-tunnel/f2`;
`highest`/spec-boundary for `failed-run-gui/f1` and `failed-run-gui/f2`; and `high`/`other` for `grok-gui/f2` and
`link-tunnel/f8`. One retained item (`grok-tests/l1`) carries `likely` confidence pending live confirmation of whether
`grok` accepts a bare trailing `--`.

Private run `77f58fd5-a0cb-4808-9be0-ed27e884dd68` holds `inventory.tsv`, `in-scope-commits.json`, `commits-all.txt`,
`current.json`, `dispositions.jsonl`, `consolidated.json`, `register.json` (4 entries) and `check-1-gui.md` /
`check-2-sup-grok.md`. Each group directory holds `source.patch`, `manifest.json`, `brief.md`, `findings.jsonl`,
`record.json`, `progress.md`, `conversation_id` and the turn prompts, streams, replies and `turnN.audit.json` reports
(the highest turn is the final audit and empty discovery pass). Cumulative primary reviewer usage across the 14 sessions
(latest `result.usage` per session) was 11,341,080 uncached input tokens, 385,205,275 cache-read tokens and 1,572,869
output tokens (1,011,069 thinking).

## Review through f677bd92

The review covers `c077ca07355ee7dc386d6da49e49b9c09bb02aa8..f677bd92fbe8e8a2e05117c293808c31e9ce5f61`. Of 106 commits,
20 touched product code, tests, executable tooling or the spec tree. The other 86 touched only excluded material. The
inventory classifies all 692 per-commit paths. The 332 in scope are preserved as per-commit patches, including Git
binary patches for the changed fixtures. The rest are plans and reports (162), review bookkeeping (87), TODO (23),
ordinary documentation (34), release prose (18), history (32) and workflow instructions (4).

All 37,066 patch lines (1,983,580 bytes) matched the delivery audits. Each Codex session used `gpt-6.3-astra` at high
effort. All 88 turns completed. Every group synthesized on turn 2, then searched until a pass found no new issue of
either kind. The search counts include reports later filtered or withdrawn and omit duplicates. No open leads, unread
ranges or outstanding questions between groups remained. These are source and contract checks only.

| Group                                                                                                                                            | Patch lines | Codex session                        | Turns | New per search                                  |
| ------------------------------------------------------------------------------------------------------------------------------------------------ | ----------: | ------------------------------------ | ----: | ----------------------------------------------- |
| link — ACP tunnel approval, terminal parity and revised link rules                                                                               |        1661 | 01a26874-b354-7362-ab7e-c111d2127b3b |     7 | 8, 5, 2, 1, 0                                   |
| badge — Experimental launch warnings, search, recents, radio and goldens                                                                         |        2582 | 01a26874-b37d-7e41-868d-a539ccf49c60 |     6 | 2, 2, 1, 0                                      |
| clear — New conversation input, attention, ACP driver, runtime and tests                                                                         |        4328 | 01a26874-b31b-7b00-bda9-5d071547662a |     9 | 9, 2 + 1 uncertain, 5, 1, 0 + 1 uncertain, 1, 0 |
| restore — Clear persistence, binary fixtures (git binary patches), reload, service and end-to-end tests, startup protocol and checkpoint changes |        3230 | 01a26874-b395-7bf0-a720-40fd9244144d |     8 | 3, 2, 1, 1, 1, 0                                |
| slash — Desktop slash command selection, keyboard, focus, prompt alignment and integration                                                       |        4127 | 01a26874-b36a-7261-af29-c613cc0791b6 |    14 | 3, 2, 5, 1, 2, 1, 1, 1, 1, 3, 1, 0              |
| send — Mid-turn sends, usage handling and early cancellation across client and server                                                            |        3493 | 01a26874-b379-72c0-b244-b4f7aca9463c |     6 | 5, 2, 1, 0                                      |
| ready — Startup and failure presentation, transcript, readiness and protocol refinements                                                         |        4020 | 01a26874-b382-77b1-be62-4cdf9ae113b9 |    11 | 5, 3, 2, 3, 2, 2, 1, 1, 0                       |
| queue — Discard queued ACP prompts on clear across protocol, runtime and desktop                                                                 |        3184 | 01a26874-b37e-7bc2-9ac8-228f9aa96593 |     6 | 3, 2, 1, 0                                      |
| agents — Codex Guarded review, OpenCode session routing, Claude stale waits and tests                                                            |        2264 | 01a26874-b39a-7ef2-a930-9f01659145b2 |     4 | 2, 0                                            |
| retire — Cursor retirement in product rules, storage, launch, legacy sessions, CLI, protocol and supervisor                                      |        3322 | 01a26874-b3a7-7590-b838-fd288efbebee |     6 | 1, 2, 1, 0                                      |
| picker — Cursor retirement in desktop launch, session actions, templates and goldens                                                             |        3411 | 01a26874-b3b4-73d0-bf4c-7fefec1ceba2 |     8 | 2, 1, 1, 1, 1, 0                                |
| drift — Cursor retirement across test tooling, drift and integration tests                                                                       |        1444 | 01a26874-b3bc-7e21-978e-b795458f2500 |     3 | 0                                               |

The reviewers logged 242 active findings and 225 candidates. Consolidation yielded 198 verified groups, 2 unverified
after investigation, 224 excluded and 26 rejected. No stale, conflicting or undecided records remained. The queue adds
145 items (33 highest, 11 high, 101 other) and extends 17. Related findings can share a file.

Nine fresh consultations checked 38 proposed exclusions (including four withdrawals) and two proposed priority
reductions. They agreed to 32 exclusions. Those include the early interrupts R-HCKBW covers, a corrected spec summary,
unchanged link behavior, an existing manifest report, the attachment plan, and cases matching the filters for rare
diagnostics, partial failures, upgrades or missing prerequisites. The two reports of a blocked queue after a failed
write (DR18 and DR19) stay together. The obstruction goes beyond an inaccurate status. I also kept the stale failure on
Restart, tunnel refusal, repeated-link preview and obscured prompt warning (DR28, DR30, DR34 and DR36). After this
range, bcc99b7af appears to address DR28 and DR36. I kept the findings at the reviewed revisions and flagged that later
change in both.

I kept the erased recovery notice at highest (DR12). Its first line can be the user's entire remaining copy. I accepted
the lower priority for an unchanged, explicitly warned clear becoming ready before redraw (DR14). I kept the higher
bucket where an established route could lose a conversation, grant permission or end work beyond the action shown. The
timing descriptions in R-BPTZ2 and R-5NHH8 alone did not settle those cases.

Two findings remain **unverified after investigation**. Both match the missing-route filter (DR25 and DR39) and stay in
the review evidence. In clear/l29 the driver can ignore a fresh conversation's command list during opening if the agent
never repeats it. The opening tests and fake agent supply no such ordering. In clear/l40 the first unrestricted mode,
reported only in an update, could incorrectly latch YOLO without a switch. The fake supplies the mode on opening and the
test repeats a known mode. The receiver code permits both sequences. Establishing either needs a supported agent's trace
or a guarantee about its initial reports.

Private run `f187755b-4a23-460b-8dec-d25b17040ee8` holds `commits`, `inventory.tsv`, `current.json`,
`dispositions.jsonl`, `consolidated.json`, `register.json` (40 entries) and `check-*/verdict`. Each group directory
holds `source.patch`, `manifest.json`, `findings.jsonl`, `record.json`, `coordination`, and the turn prompts, replies
and audits. For turn N, `turnN.audit.json` identifies the session, snapshot, lines and delivery evidence. The last turn
is the final audit and its reply records the empty search. Primary reviewer usage was 584,695,576 input tokens
(572,351,360 cached) and 710,900 output tokens.

## Review through c077ca07

The range starts after `0707b8918569d7e6cbfe7be26310413179fc1784` and includes
`c077ca07355ee7dc386d6da49e49b9c09bb02aa8`. Of the 128 commits inventoried, 23 have in-scope patches: boat sandbox
pooling, leases and `exec` framing under `scripts/boat/`; drift-test and `screen_status` test updates; SSH host
credential storage, delivery, take-over settlement, supervisor file sync, Host settings UI and their contracts; the
`agent-host` crate, protocol, tests and `farhelm internal agent-host` entry point; the Antigravity (ACP) agent type,
launch vocabulary, approval cards and contracts; the direct-agent ACP driver, runtime core, supervisor lifecycle,
reload, Restart, Delete, `farhelm internal agent-stdio` and e2e tests; and the direct-agent desktop GUI surface
(transcript, markdown links, permission ask bar, composer attachments, keyboard/IME focus,
header/shield/launcher/Welcome updates and their contracts). The other 105 commits contain only excluded material: plans
and their reports, review queue and triage bookkeeping, TODO and flake records, changelog fragments, agent instructions
and prose documentation. Excluded paths inside in-scope commits were read only as context.

Each in-scope commit was reviewed as its own patch, rename-aware, with three lines of context: 95,603 mandatory lines
(4,567.8 KiB) in 42 snapshots, against an extract of the pinned tip for context. Antigravity CLI `agy -p`
(`gemini-4-neon` at high reasoning effort) reviewed 23 functional groups over 80 turns: initial, synthesis and discovery
passes on every group until a clean empty-search discovery pass (15 groups took one discovery pass, 5 took two and 3
took three). Delivery audits matched every mandatory line in every group with zero missing ranges, zero rejected packets
and zero failed turns, and the run ended quiescent with no open leads. Cumulative reviewer token usage across the 23
sessions was 15,571,871 input, 2,792,859 output (18,364,730 total), 655,268,245 cache-read and 1,538,635 thinking
tokens.

Reviewers logged 150 open findings and 132 set-aside candidates (zero withdrawn, zero open leads). Consolidation
verified 126 deduplicated finding groups, kept 1 unverified-after-investigation finding group and excluded 129 candidate
groups (zero undispositioned, stale or conflicting records). Three fresh-context independent drop-check consultations
judged a 10-entry drop register (`DR-01`–`DR-10`): 6 entries received `AGREE` and were dropped (`DR-03` R-VWMFB, `DR-04`
R-7NVTN/R-NVVVC, `DR-05` R-4FXJF, `DR-08` `FILTER.md` unestablished route, `DR-09` and `DR-10` already covered by
`trailing-module-manifests-under-declare.md`), and 4 entries received `DISAGREE` and were recorded in `highest` (`DR-01`
uncovered remainder, `DR-02`, `DR-06` and `DR-07`). The queue adds 66 new items (27 `highest`, 18 `high`, 21 `other`)
and extends 2 existing items (`trailing-grid-decode-error-reconnects-forever.md` and
`trailing-module-manifests-under-declare.md`). The review inventory, delivery audits, findings logs, disposition log,
drop register and verdicts are retained under run `ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`.

## Review through 0707b891

NOTE: This review did not complete. One group's discovery pass never ran (see "The gap" below). The maintainer chose on
2026-12-09 to advance the checkpoint anyway and to have that pass done as a separate review feeding this queue, so the
next trailing review does not repeat the rest of the range.

The range starts after `b2d540a8dacfb94140e5eb0927d78e447ce46111` and includes
`0707b8918569d7e6cbfe7be26310413179fc1784`. Of the 77 commits inventoried, 43 have in-scope patches: the terminal tab
strip's pinned main tab and overflow controls; blocked agents marked on their sessions and shown as waiting, ntfy
alerts' grace period, quiet hours and the blocked alert's reason; the module spec tree (its root files, every module's
specs, the product parts, the shared contracts, the rewrite of code citations from the old root specs to rule IDs,
settling its open questions) and `scripts/spec-for` with its later routing, manifest and summary-cap changes; trash
rechecks after a failed read; Restart held until a freshly started Claude reports; a newer copy winning over a pending
file contents copy; sign-in needed kept across a helm restart; the close-tab chord and the focus-return changes; the
helm no longer linking the supervisor (the `farhelm-common` crate) and the named-resume fill moved into proto;
subscription logins removed from Settings, storage and delivery; current Gemini model suggestions for Antigravity; the
drift tests' persistent hook files and Codex `--no-daemon` isolation; and boat runs from agent scratch checkouts. The
other 34 commits contain only excluded material: plans and their reports, review queue bookkeeping, TODO records,
changelog fragments, agent instructions and prose documentation. `spec-lore/` (the frozen old root specs and the
migration ledger) is historical record and was excluded, as was the deletion of the two old root spec files in
`87530b2c3`, whose content is byte-identical to `spec-lore/frozen/SPEC.md` and `spec-lore/frozen/SPEC_impl.md`.

Each in-scope commit was reviewed as its own patch, rename-aware, with three lines of context (one for the citation
rewrite `b77af4809`): 159,167 mandatory lines (9.1 MiB) in 1,356 snapshots, against an extract of the pinned tip for
context. Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 52 functional groups over 181
turns, refused turns included. Delivery audits matched every mandatory line in every group. 51 groups completed their
initial, synthesis and discovery passes and ended with no open leads. The reviewer model's safety filter refused turns
in five groups as a request for internal reasoning; after the first refusals, every later discovery prompt dropped its
sentence about the reviewer's private reasoning and was narrowed to source inspection, and four of the five groups then
finished on their own sessions.

The gap: group `c08`, commit `502fb05324d94894535b0504111416c2c505c414` "fix: keep sign-in needed across a helm restart
(#5204)", 1,245 patch lines in the helm's manager, store, provisioning, SSH sign-in, transport and their contracts. Its
initial and synthesis passes ran with full delivery and recorded six refuted candidates and no findings. Its discovery
pass was refused three times across two prompts and never ran. Until the separate review runs, #5204 has had no
discovery pass.

Consolidation verified 165 finding records, excluded 409 set-aside candidates and rejected 3 findings; one more was
folded into its duplicate. Four fresh-context Claude consultations judged a 26-entry drop register; on their verdicts,
four set-asides were recorded after all, and two questions nobody had checked were added as notes to the items they bear
on. The queue adds 33 items (6 `highest`, 2 `high`, 25 `other`) and extends 2. The review inventory, delivery audits,
findings logs, disposition log, drop register and verdicts are retained under run
`bfc60e63-3574-41fe-ad2f-3f5afa0bed46`.

## Review through b2d540a8

The range starts after `dbb153ec94149a598a747af8ab306a3df0514641` and includes
`b2d540a8dacfb94140e5eb0927d78e447ce46111`. Of the 272 commits inventoried, 49 have in-scope patches with 20,412
additions and 5,916 deletions across individual commits, touching 180 unique paths: Settings saves and closing while
work is out (the credential editor, the Tensorlake SSH key and key forms, the recipe editor's leave and Delete
questions, custom agent draft names and the footer binding); the terminal tab close slot and Cmd+T/Cmd+W; Delete with
open tabs and the marked menu's focus; copying a terminal file's contents, the too-large hint and the helm client's
small-file read; Paste via file upload; agents asking for a Tailscale host and the hosts table's Tailscale column;
reliable ntfy waiting alerts, `farhelm agent notify` and asking agents to notify when blocked; Claude's reported
transcript, Restart starting Claude fresh, and Codex fork and app-server conversations; ending a failed restart's host
at startup and the tab sweep's backoff; unchanged session rows, kept change hints, the 30-second host poll and
once-a-minute activity stamps; a helm Replace refusing a changed destination and the removal of the legacy
sandbox-sessions route and dead Replace checkout code; Stop's refusal wording and the agent-Delete cleanup notices; CLI
option parsing and the installer's forwarder; the brick-test harness and the release-notes screenshot script; the
real-agent drift tests (base turns, Codex's process tree, Guarded footers, the private config mirror and the
conversation rotation category); and the old root product and implementation specs. The other 223 commits contain only
excluded material: plans and their reports, review queue and triage bookkeeping, TODO records, changelog fragments,
agent instructions, prose documentation (including the docs website and `docs/` pages), the published release notes and
release procedure prose. Excluded paths inside in-scope commits were read only as context.
`docs/gpui/screenshot-scenes.json` and `docs/docs-shots/scenario.json5` were reviewed as configuration of the screenshot
tooling.

Each in-scope commit was reviewed as its own patch, one snapshot per file, with three lines of context: 40,116 mandatory
lines (2,066 KiB) in 355 snapshots, against an extract of the pinned tip for context. Claude Code `claude -p`
(`claude-opus-5-5` at high reasoning effort) reviewed 38 functional groups over 123 turns: an initial, synthesis and
discovery turn per group, further discovery passes for the five groups whose discovery kept finding something new (g01,
g02, g03, g20, g34; g02 also reopened once for cross-group input from g01 and g03), and one reopening continuation each
for the two groups that received a disagreement or lead from the independent drop check (g10, g18). Those two turns ran
outside the scheduler, which cannot reopen a completed identity; they used the same sessions, launch scripts and audits.
Delivery audits matched every mandatory line in every group with no rejected, unfinished or unrecognized records. Every
group ended with a discovery pass that found nothing new, and the run ended quiescent with no open leads.

The reviewers logged 43 findings and 236 set-aside candidates; none was withdrawn, and one candidate was revised into a
finding after the drop check disagreed with its set-aside. Consolidation produced 38 verified defect groups, 2 groups
unverified after investigation and 225 excluded candidate groups. Cross-group duplicates were folded into their items,
and findings from different groups with one cause were merged (the drift runner's per-case budget; three routes to a
waiting close showing a page without its reason). Four fresh-context Claude consultations judged a 12-entry drop
register. They agreed with the plan cover for the Agent is blocked help text
(`blocked-notify-attention-and-debounce.md`, not landed), with two route-not-established filter drops, with two
rare-glitch filter drops, with the spec acceptance of Claude's fresh restart under a wrapper that remaps its home, and
with three possibly-`highest` set-asides (the hidden tab close button, bulk Delete following the switch, and copied
escape bytes, the first only down to a one-frame window). They agreed with the Cmd+W double-tap drop only for its
behavior, leaving the test's overstated claim queued. They disagreed with one rare-glitch filter drop (a second Close
inheriting the first one's refusal), which is recorded, and with the set-aside of a Delete that ends a tab opened after
the drawn frame, which its reviewer then recorded with the consultant's lead folded in. A lead about failed create
reservations went back to its reviewer and established no route. A lead about the not-landed plan's own Settings strings
concerns plan text and was not recorded. The queue adds 34 items (3 `highest`, 5 `high`, 26 `other`) and extends none.
The review inventory, delivery audits, findings logs, disposition log, drop register and verdicts are retained under run
`ef8bcf48-a7d4-4d80-9e04-457b0ff30acc`.

## Review through dbb153ec

The range starts after `f0c042c9efea4a46bc02e0ad880c1a30aae3c85f` and includes
`dbb153ec94149a598a747af8ab306a3df0514641`. Of the 117 commits inventoried, 23 have in-scope patches with 10,807
additions and 1,740 deletions across individual commits, touching 126 unique paths: Wayland text-field paste in the
vendored GPUI; supervisor restart-with generation sync, reaping a child that outlived its killed host, tab close retry
and Stop refused on an unconfirmed start; per-registration custom agent wrappers in the helm and launcher; the Settings
custom agent Delete question and Tensorlake key-change leftovers; bulk restart/replace of marked sessions and restart
progress on rows; the right-press session menu; Replace with keeping the source's folder; a launch's late wake failure;
the Podman place proof, recipe admission failures and proxy-free recipe images; the agent Delete notice in the bell and
the tagged resume outcome in the hosts list; the records tool's pushing host; the brick-test announcements quit and
drift upgrades in a transient user scope; and `SPEC.md` and `SPEC_impl.md`. The other 94 commits contain only excluded
material: plans and their reports, review queue and triage bookkeeping, TODO records, changelog fragments, agent
instructions and prose documentation. Excluded paths inside in-scope commits (changelog fragments, TODO, agent
instructions, docs pages, `vendor/README.md`, and the `vendor/patches/` mirror of the vendored source changes, which
were reviewed directly) were read only as context.

Each in-scope commit was reviewed as its own patch, one snapshot per file, with three lines of context: 19,055 mandatory
lines (952 KiB) in 187 snapshots. Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 19
functional groups over 60 turns: an initial, synthesis and discovery turn per group, a second discovery pass for the one
group whose first discovery found something new, and one reopening continuation each for the two groups that received a
lead from the independent drop check. Those two turns ran outside the scheduler, which cannot reopen a completed
identity; they used the same sessions, launch scripts and audits, and each ended with a search that found nothing new.
Delivery audits matched every mandatory line in every group with no rejected, unfinished or unrecognized records. Every
group ended with a discovery pass that found nothing new, and the run ended quiescent with no open leads.

The reviewers logged 13 findings and 117 set-aside candidates. One finding was withdrawn by its reviewer, and one
candidate was revised into a finding after the drop check's lead. Consolidation produced 9 verified defect groups and
114 excluded candidate groups. Six cross-group duplicates were folded into their items, and two findings from different
groups (the first-row and hidden-row routes of one bulk Replace window) were merged into one item. Two fresh-context
Claude consultations judged a 6-entry independent drop register: they agreed with both spec-based drop proposals, one
filter drop and the reviewer withdrawal; they agreed with a second filter drop only on its narrow question and with a
set-aside possibly-`highest` candidate only for its after-reboot route. The returned remainder was settled by the two
owning reviewers from source, which established the route behind the new `highest` item and withdrew that filter drop.
One lead from a consultation concerned code outside the range and was not recorded. The queue adds 9 items (1 `highest`,
0 `high`, 8 `other`) and extends none. The review inventory, delivery audits, findings logs, disposition log, drop
register and verdicts are retained under run `d38277be-dafb-4108-84f3-71e16e489fa8`.

## Review through f0c042c9

The range starts after `953603f1a036eb5846ebf251d1564c5efd9c8e67` and includes
`f0c042c9efea4a46bc02e0ad880c1a30aae3c85f`. Of the 247 commits inventoried, 105 have in-scope patches with 30,465
additions and 6,649 deletions across individual commits, touching 317 unique paths: custom agents in the launcher,
templates, Settings, the protocol, helm and supervisor; Settings close and save rules and the trust and hook switches;
Claude workspace trust at launch, custom trust overrides, the hook warning after agent handoff and committed hook
reports; Tailscale socket directories, master retirement and pinned uninstall, manual host actions after ssh sign-in and
install locks; sandbox and container consent, Podman output bounds, Tensorlake setup reruns and repository cache sweeps;
restart cleanup after deletion and refusals during deletion; the YOLO and hook questions across host wake; the
launcher-style quick dialogs, rename, What's new and Welcome; terminal tab shortcuts and host dialogs; the golden render
tooling, the drift and screen-fixture tooling, the brick-test and changelog tooling, the new records tool and the plan
landing tooling; and `SPEC.md` and `SPEC_impl.md`. The other 142 commits contain only excluded material: plans and their
reports, review queue and triage bookkeeping, TODO records, changelog fragments, agent instructions and prose
documentation. Excluded paths inside in-scope commits were read only as context.

Each in-scope commit was reviewed as its own patch, one snapshot per file, with three lines of context: 62,826 mandatory
lines (3.1 MB) in 757 snapshots, the largest (the records tool's tests) cut in two. Claude Code `claude -p`
(`claude-opus-5-5` at high reasoning effort) reviewed 56 functional groups in 16 themes over 177 turns: an initial,
synthesis and discovery turn per group, a second discovery pass for six groups and a third for one whose earlier pass
found something new, and one reopening continuation for the group that received a lead from the independent drop check.
That last turn ran outside the scheduler, which cannot reopen a completed identity; it used the same session, launch
script and audit. Delivery audits matched every mandatory line in every group with no rejected, unfinished or
unrecognized records. Every group ended with a discovery pass that found nothing new, and the run ended quiescent with
no open leads.

The reviewers logged 39 findings and 417 set-aside candidates. Two findings were revised to candidates by their own
reviewers. Consolidation produced 35 defect groups (29 verified, 6 retained as unverified after investigation) and 419
excluded candidate groups; two findings were not queued because they fully match FILTER.md's first filter, and one was
narrowed to its remainder for the same reason. Three pairs of findings were merged into single items. Two fresh-context
Claude consultations judged an 11-entry independent drop register: they disagreed with all four spec-based drop
proposals (so those findings are queued, one of them raised to `highest`) and agreed with the three filter drops, the
two reviewer withdrawals, one set-aside candidate marked as possibly `highest`, and one narrowed consequence staying
outside `highest`. One returned lead was settled by the owning reviewer from source. The queue adds 32 items (2
`highest`, 2 `high`, 28 `other`) and extends none. The review inventory, delivery audits, findings logs, disposition
log, drop register and verdicts are retained under run `70f0f28c-538d-461e-b80e-783ddaafaadb`.

## Review through 953603f1

The range starts after `ba8dbf0e98a9f2cdff1f7ca533d5ee6baa529d38` and includes
`953603f1a036eb5846ebf251d1564c5efd9c8e67`. Of the 91 commits inventoried, 45 have in-scope patches with 6,198 additions
and 4,187 deletions across individual commits, touching 123 unique paths: workspace trust and hook hints in the GUI,
Settings and approval cards; helm and supervisor workspace trust, including automatic trust in disposable sessions;
Podman container host claims, cleanup and recipe places; Tensorlake leftover cleanup; helm-wide managed checkout history
and the removal of the supervisor's repository search; launcher checkout refusals and host wake; Claude first-run setup
on recipe hosts; session removal and environment deletion; terminal tab close and trash confirmations; the goldens list
and the screenshot scene list; and `SPEC.md` and `SPEC_impl.md`. The other 46 commits contain only excluded material:
plans and their reports, review queue and triage bookkeeping, TODO records, changelog fragments and prose documentation.
Excluded paths inside in-scope commits were read only as context.

Each in-scope commit was reviewed as its own patch, one snapshot per file, with three lines of context: 18,844 mandatory
lines (0.95 MB). Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 17 functional groups over
55 turns: an initial, synthesis and discovery turn per group, a second discovery pass for three groups whose first one
found something new, and one reopening continuation for the group that received a lead from the independent drop check.
That last turn ran outside the scheduler, which cannot reopen a completed identity; it used the same session, launch
script and audit. The largest commit (`b2f51bbeea`, #4938) was split at file boundaries across five groups (helm store,
protocol and spec with helm tests, supervisor removal, launcher view, launcher tests), and `cc9bec6cf7` (#4955) between
an implementation group and the group holding its helm tests. Delivery audits matched every mandatory line in every
group with no rejected, unfinished or unrecognized records. Every group ended with a discovery pass that found nothing
new, and the run ended quiescent with no open leads. Cross-group synthesis reconciled two conflicting claims, both
resolved by the reviewer that had set the concern aside withdrawing its spec-acceptance basis.

The reviewers logged 26 findings and 124 set-aside candidates, none withdrawn. Consolidation produced 24 defect groups
(15 verified, 7 retained as unverified after investigation, 2 not queued) and 121 excluded candidate groups. Three
candidates were folded into findings as duplicates, and two pairs of findings were merged. One fresh-context Claude
consultation judged a 2-entry independent drop register and agreed with both spec-acceptance drops: automatic workspace
trust in a session's own sandbox or container beside delivered credentials, and the Claude home-folder trust seeded on
disposable session hosts. It returned one lead about Claude's Settings help text, which the owning reviewer refuted from
source. The queue adds 22 items (0 `highest`, 2 `high`, 20 `other`) and extends none. The review inventory, delivery
audits, findings logs, disposition log, and drop-check verdict are retained under run
`fee35ad2-3831-4a91-b555-fe8cb1f8f1ae`.

## Review through ba8dbf0e

The range starts after `f6d8d8bb212be18c1f5cb6566d4fa2f92d64bacd` and includes
`ba8dbf0e98a9f2cdff1f7ca533d5ee6baa529d38`. Of the 186 commits inventoried, 71 have in-scope patches with 11,069
additions and 2,750 deletions across individual commits, touching 214 unique paths: product code and tests across the
CLI, helm, supervisor, GUI and grid model; the live agent drift tests and their runner; maintainer tooling (screenshot,
capture, test-worker, CentOS and release brick-test scripts, the dist build setup); and `SPEC.md` and `SPEC_impl.md`.
The other 115 commits contain only excluded material: plans and their reports, review queue and triage bookkeeping, TODO
records, agent instructions, changelog fragments, and ordinary documentation. Excluded paths inside in-scope commits
(changelog fragments, docs prose, agent instructions) were read only as context.

Each in-scope commit was reviewed as its own patch, restricted to in-scope paths with three lines of context: 26,906
mandatory lines (1.41 MB). Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 25 functional
groups (drift runner and categories, maintainer evidence and release tooling, terminal file hovers, links and grid
output, supervisor cleanup, approvals, notices, the session launcher, templates, hosts and provisioning, credential
delivery, and the two spec-correction commits) over 79 turns: an initial, synthesis and discovery turn per group, a
second discovery pass for two groups whose first one found something new, and one reopening continuation each for two
groups that received the independent drop check's input. The one commit over the per-group size limit (`3ed37d4c20`,
#4777) was split at a file boundary between an implementation group and a tests group. Delivery audits matched every
mandatory line in every group with no rejected, unfinished or unrecognized records. Every group ended with a discovery
pass that found nothing new, and the run ended quiescent with no open leads.

The reviewers logged 34 findings and 200 set-aside candidates, none withdrawn. Consolidation produced 34 verified defect
groups and 198 excluded candidate groups (two concerns were each raised by two groups and deduplicated). One
fresh-context Claude consultation judged a 6-entry independent drop register. It agreed with three filter drops (an
uncaught installer download exception in the drift runner, a sub-pixel refusal of a printed-link click, and an
interrupted-upload notice that can lose its session name), agreed that a would-be-highest file-click concern was
correctly refuted, disagreed with a reviewer's narrowing of one drift copy-back finding (returned to its reviewer, which
widened it), and agreed that a spec acceptance did not cover the legacy Claude settings finding. The queue adds 31 items
(2 `highest`, 1 `high`, 28 `other`) and extends none. The review inventory, delivery audits, findings logs, disposition
log, and drop-check verdicts are retained under run `f5f754bc-8a0f-4663-acd1-def0ed220ae2`.

## Review through f6d8d8bb

The range starts after `e159ffc79ab147be44e92a92b59571650a4f322d` and includes
`f6d8d8bb212be18c1f5cb6566d4fa2f92d64bacd`. Of the 7 commits inventoried, 1 has an in-scope patch: 90 added lines in
`scripts/docs-shots/release-notes.py` from `b0608d96` (#4773), the three v0.45.0 release-note screenshot steps. The
other 6 commits contain only excluded material: TODO records, planning and review instructions, the previous run's queue
bookkeeping, and the v0.45.0 changelog and fragment removal. The two other paths in `b0608d96`, the generated
`website/src/data/docs-shots.json` and the release-note listing `website/src/release-notes/v0.45.0.json`, were excluded
as generated docs data and release prose and read only as context.

Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 1 functional group over 3 turns (initial,
synthesis, discovery) in session `182b6c45-9bcd-4312-a847-3b2f671360e3`. Delivery audits matched all 505 mandatory lines
(the 98-line patch and the 407-line file at the tip) on every turn. Synthesis completed the governing `SPEC_impl.md`
reading and the custom-agent form the first turn relied on; the discovery pass found nothing new. The run ended
quiescent with no open leads.

The reviewer logged 2 active findings, 0 withdrawn, and 9 candidates. Consolidation produced 2 verified defect groups
and 9 excluded candidate groups. One fresh-context Claude consultation judged the 2-entry independent drop register and
agreed with both drops: a blank failure reason when the scenario loses the guarded-Replace shot's session (filtered as
an imprecise diagnostic) and an unproven fold position of the announcements switch (filtered as an unestablished route).
The queue adds 2 items (0 `highest`, 0 `high`, 2 `other`) and extends none. The review inventory, delivery audits,
findings log, disposition log, and drop-check verdicts are retained under run `7c1cb54d-c73b-4387-bc50-5406ecc9bae4`.

## Review through e159ffc7

The range starts after `1b3fe49af86979aebc2719965682a17f8c6366ac` and includes
`e159ffc79ab147be44e92a92b59571650a4f322d`. Of the 67 commits inventoried, 18 have in-scope patches with 12,058
additions and 2,082 deletions across individual commits, touching 95 unique paths. The other 49 contain only excluded
material: plans, review bookkeeping, TODO records, changelog fragments, agent instructions, brick-test procedure prose,
and ordinary documentation. The generated IANA list `crates/gui/farhelm-grid-model/src/link_claims/tlds.txt` was
reviewed only through its header (lines 1-40).

Claude Code `claude -p` (`claude-opus-5-5` at high reasoning effort) reviewed 12 functional groups over 46 turns. The
groups covered the hyperlink-text address scanner and its tests, the link mismatch warning across rows and its tests,
the GUI's warning and full-destination display, inert non-web hyperlinks, terminal colour resolution and printed URLs
ending at faint text, the signed announcement feed in the helm and the bell, the brick test's announcement check, host
credential delivery on lookup failure, and the agent listing CLI with the update pill. Delivery audits matched every
assigned patch line (about 13,900 mandatory lines). Every group completed later-turn synthesis and a final discovery
pass with no new findings; three groups were reopened for cross-group input and closed again on an empty pass. The run
ended quiescent with no open leads or pending cross-group input.

The reviewers logged 48 active findings, 0 withdrawn, and 70 open candidates. Consolidation produced 41 verified defect
groups and 67 excluded candidate groups. Three fresh-context Claude consultations judged the 10-entry independent drop
register: they agreed with 3 drops (spec-accepted quiet joins across a row break, the faint-text threshold band, bare
names on uncommon endings), agreed in part with 2 (the stale `SPEC_impl.md` CLI sentence is covered only for `--effort`;
the bell's silent failure is filtered only for its empty-list case), and disagreed or were ambiguous on 5, which were
recorded. The queue adds 36 items (3 `highest`, 15 `high`, 18 `other`) and extends 2
(`trailing-later-codex-github-failure-hides-claude-cleanup-warning.md`, `trailing-cli-effort-hyphen-and-spec-drift.md`).
Buckets for hyperlink warning bypasses (`high`) and the printed-URL hue cut (`highest`) follow the maintainer's
2026-11-24 decision; the deleted-credential and signed-feed-replay items were uncertain and recorded at the higher
bucket. One new item preserves an unverified perceptual premise. The review inventory, delivery audits, findings logs,
disposition log, and drop-check verdicts are retained under run `71907637-41f3-4337-888c-8515d58c5dbb`.

## Review through 1b3fe49a

The range starts after `66ad3aaa95ef03a2130e2d0194d58353912ae9da` and includes
`1b3fe49af86979aebc2719965682a17f8c6366ac`. Of the 185 commits inventoried, 68 have in-scope patches with 25,307
additions and 7,099 deletions across individual commits, touching 321 unique paths. The other 117 contain only excluded
material, including plans, review bookkeeping, TODO and flake records, agent instructions, historical records, ordinary
documentation, and release prose.

Antigravity `agy` (`gemini-4-neon` at high reasoning effort) reviewed 64 functional groups over 200 turns. The groups
covered macOS service stop grace and brick-test coordinator, guest workflow, remote-Mac uninstall, and test suites;
maintainer drift-upgrade, private-config, and test-worker tooling; Claude trust home-directory policy and release notes;
Tensorlake sandbox identity, leftover discovery, and Stop-and-suspend feedback; removing the retired
`Agent's own setting` permission mode and guarded plain-Replace; Codex recipe credentials across helm, supervisor, and
specs; stale launcher choices and approval-card wording; Wayland clipboard file paste; toolkit reduced motion and Trash
animation; remembered-tab fallback and Muse conversation reporting; repository-cache lock redesign; removing the host
sign-in route lock; GUI button restyling and release golden gates; pending-upgrade sidebar reminders; host automatic
updates after 2FA sign-in; registered custom agents end to end across protocol, supervisor, CLI, helm, e2e tests,
Settings, launcher, and templates; positional hook attribution for Grok, Codex, and shared corridors; and OSC 8 terminal
link disclosure. Delivery audits matched all 57,876 assigned patch lines. Every group completed later-turn synthesis and
a final discovery pass with no new findings, and the run ended quiescent with no open leads or pending cross-group
input.

The reviewers logged 172 active findings, 0 withdrawn findings (1 withdrawn candidate superseded by a verified finding),
and 334 open candidates before deduplication and independent checks. Consolidating all 506 open records produced 133
verified defect groups, 2 unverified-after-investigation groups, 6 rejected groups (5 reviewer-proposed spec-accepted
drops and 1 filter drop), and 333 excluded candidate groups. Two fresh-context `agy` (`gemini-4-neon`, high)
consultations checked all 6 entries in the independent drop register, agreeing with all 6 and noting no unrelated leads.
The resulting queue adds 130 items (5 `highest`, 15 `high`, and 110 `other`; 2 additional `other` findings were
deduplicated against fixes already landed post-tip in `#4752`, and `trailing-cli-effort-hyphen-and-spec-drift.md` was
narrowed to what remains open after `#4752`) and extends 3 existing items
(`trailing-template-summary-misstates-unsupported-permissions.md`,
`trailing-ssh-route-lock-leaks-cache-locks-on-delete-race.md`, and
`trailing-hosts-menu-rerun-reads-live-host-state.md`). Source inspection supports 128 new items and all 3 extensions; 2
new items preserve unverified premises after investigation. The review inventory, delivery audits, findings logs,
disposition log, and independent verdicts are retained under run `746bd2ca-c078-44c7-90d6-305e2a679dca`.

## Review through 66ad3aaa

The range starts after `df6199142d6495a95b2d008400ba2686efb775c6` and includes
`66ad3aaa95ef03a2130e2d0194d58353912ae9da`. Of the 226 commits inventoried, 88 have in-scope patches with 20,414
additions and 6,611 deletions across individual commits, touching 338 unique paths. The other 138 contain only excluded
material, including plans, review bookkeeping, TODO and flake records, agent instructions, historical records, ordinary
documentation, and release prose.

Antigravity `agy` (`gemini-4-neon` at high reasoning effort) reviewed 46 functional groups over 141 turns. The groups
covered maintainer and test-worker tooling, GUI shortcuts, templates, bulk marking, Tensorlake runtime and specs,
wake-on-launch flows and tests, Claude/Codex/Muse/Pi/Antigravity workspace trust, SQLite and restart scope cleanup,
interrupted upload notices, recipe credential delivery, compact launcher checkout UI, terminal wide-character rendering
and erase semantics, GUI refactors, remote exit-status wrapping, Podman recipe rebuilds and place-identity verification,
UI-channel slow-host bypasses, and Tailscale SSH transport, store, provisioning, and GUI support. Delivery audits
matched all 49,481 assigned patch lines. Every group completed later-turn synthesis and a final discovery pass with no
new findings, and the run ended quiescent with no open leads or pending cross-group input.

The reviewers logged 140 active findings, 1 withdrawn finding, and 250 candidates before deduplication and independent
checks. Consolidating all 390 open records produced 96 verified defect groups, 1 unverified-after-investigation group, 4
rejected spec-accepted groups, and 248 excluded candidate groups. Three independent `agy` (`gemini-4-neon`, high)
consultations checked 9 register entries (1 withdrawal, 5 reviewer-proposed drops across 7 records, and 3
highest-adjacent candidates), agreeing with 7 and disagreeing with 2 (retaining both in `highest`) while noting 1
separate hardening lead recorded in `other`. The resulting queue adds 94 items (11 `highest`, 16 `high`, and 67 `other`;
2 additional `other` findings were deduplicated against `claude-trust-settings-omit-folder-exemptions.md` and
`launcher-new-environment-folder-omits-repository-prompt.md` landed in `#4650`) and extends 3 existing items
(`hook-save-uses-newer-replace-warning.md`, `stale-host-retry-can-continue-sandbox-delete.md`, and
`trailing-trust-hint-save-errors-use-live-selection-instead-of.md`). Source inspection supports 93 new items and all 3
extensions; 1 new item preserves an unverified platform premise after investigation. The review inventory, delivery
audits, findings logs, disposition log, and independent verdicts are retained under run
`34570dac-b635-4682-a942-3a3fc1728e12`.

## Review through df619914

The range starts after `1a53d9d35889d7dde96e31320cc1681dd013737d` and includes
`df6199142d6495a95b2d008400ba2686efb775c6`. Of the 107 commits inventoried, 33 have in-scope patches with 4,010
additions and 1,400 deletions across individual commits, touching 122 paths. The other 74 contain only excluded
material, including plans, review bookkeeping, historical records, ordinary documentation, and release prose.

Codex `gpt-6.2-sol` at high reasoning effort reviewed 15 groups over 75 turns. The groups covered host provisioning, SSH
tunnels and credentials, checkout notices and placement, Podman and recipes, desktop scrollback and status marks, macOS
window restoration, release tooling, shell stop, terminal recovery, supervisor lifecycle tests, and the related product
and implementation contracts. Delivery audits matched all 11,589 assigned patch lines. Every group completed later
synthesis and a final search that found no new distinct issue. No source leads or interface questions remained. The
review used source, documented behavior, and existing assertions. The provisioning reviewer resumed those checks after a
cybersecurity safeguard ended one turn. The run also recovered a private evidence launcher whose execute permission was
lost.

The reviewers logged 122 active findings before deduplication and coverage checks. The resulting queue adds 113 items,
with 3 highest, 7 high, and 103 other, and extends one existing notice item. Source inspection supports 107 retained
findings. Six preserve uncertainty after investigation. Fifteen independent readers checked 216 proposed exclusions,
withdrawals, or priority changes. The review inventory, delivery audits, findings logs, and independent verdicts are
retained under run `4d6e9e3b-26c2-4fd0-aeb6-997bfc824377`.

## Review through 1a53d9d3

The range starts after `470e9e6ceb01d87cfc776fa7dab8bae04ae5d24e` and includes
`1a53d9d35889d7dde96e31320cc1681dd013737d`. Of the 88 commits inventoried, 37 have in-scope patches with 12,650
additions and 4,217 deletions across individual commits, touching 204 paths. The scope includes product code and tests,
executable maintainer tools, build and runtime configuration, and current product specs. The other 51 commits contain
only excluded material, including plans, review bookkeeping, ordinary documentation, and release prose.

Codex `gpt-6.2-sol` at high reasoning effort reviewed 34 groups over 165 turns. The launcher accounted for 14 groups and
12,036 assigned patch lines, Settings and hooks for 12 and 7,771, the sidebar, prompts, and terminal for three and
2,145, maintainer tools for three and 1,896, and cross-cutting contracts for two and 779. The delivery audits matched
all 24,627 assigned patch lines. Every group finished synthesis and a final discovery pass with no new findings. The
final record has no open leads or pending interface questions. Three turns encountered cybersecurity safeguards. The
original reviewers continued with source and contract inspection and completed their assigned scope.

The reviewers logged 211 active findings before deduplication and independent checks. This review adds 119 queue items,
with 9 highest, 8 high, and 102 other. Source inspection supports 114 findings. Five retain uncertainty after
investigation. Twenty-one independent readers checked 287 proposed exclusions or priority changes. The inventory,
delivery audits, findings logs, and independent verdicts are retained under run `e551ad05-1866-44a9-b97b-9e47d1d67375`.

## Review through 470e9e6c

The range starts after `8bcca67df1afe6eb0f184ef73b9952ed7ebb329f` and includes
`470e9e6ceb01d87cfc776fa7dab8bae04ae5d24e`. The inventory covers 219 commits. Seventy-six have in-scope patches with
13,455 added and 4,002 removed lines across individual commits, touching 198 paths. The scope covers Settings, upgrade
highlights and updates, Antigravity, the launcher and templates, hosts and terminals, and installed-agent, release, and
screenshot tooling. It includes product tests, build and runtime configuration, and current product specs. The other 143
commits contain only excluded material, including plans, review bookkeeping, ordinary docs, and release prose.

Twenty-eight groups used Codex `gpt-6.2-sol` at high reasoning effort over 116 review turns and two log-only
continuations. The delivery audits matched all 24,289 assigned patch lines. Each group completed synthesis and final
discovery, and the final register has no open leads. Three turns encountered cybersecurity safeguards. The original
reviewers resumed with source inspection and documented contracts and completed their assigned scope.

The reviewers logged 155 active findings before deduplication and independent checks. The result adds 73 items (7
highest, 10 high, 56 other). Source inspection supported 70 findings. Three retain uncertainty after investigation.
Fourteen independent reviewers checked 158 proposed dispositions over 21 turns, including seven clarifications. The
inventory, delivery audits, findings logs, and independent verdicts are retained under run
`d3e8a4e8-dfeb-4080-a7b4-080b9065a167`.

## Review through 8bcca67d

The range starts after `b6e33332cd8beab675da31b04509fbbee70be8bb` and includes
`8bcca67df1afe6eb0f184ef73b9952ed7ebb329f`. The inventory covers 89 commits. Eleven have in-scope patches with 3,192
added and 827 removed lines across the individual commits. The scope includes remembered terminal tabs, Antigravity
Restart capture, Tensorlake suspend attribution, desktop login PATH and relaunch, and Bash and Zsh sessions.
Seventy-eight commits contain only excluded material, including plans, review bookkeeping, ordinary docs and release
prose.

Ten reviewers used Codex `gpt-6.2-sol` at high reasoning effort over 42 turns. The delivery audits matched all 7,807
assigned patch lines. Every group finished synthesis and a final discovery pass with no new findings or open leads. One
discovery turn stopped at a cybersecurity safeguard. The same reviewer completed a source-only continuation, with no
assigned scope left unread. The review used source and contract inspection.

The reviewers logged 77 active findings before deduplication and independent checks. The result adds 58 findings (8
highest, 9 high, 41 other) and extends one existing item. The consolidated dispositions include 54 source-supported
entries and five unverified after investigation. Independent checks covered 124 proposed dispositions. Two disputed
exclusions and one ambiguous exclusion resulted in retained entries. The commit inventory, manifests, discovery and
delivery records, and independent verdicts are retained under run `328737fe-cec4-4461-9ba9-d042969d54c1`.

## Incomplete review through b6e33332

**The maintainer explicitly authorized advancing the checkpoint to the pinned tip with the review incomplete.**

The range starts after `c3569dc51cdab52fd8cd9e7887dcf1e9b67e8718` and includes
`b6e33332cd8beab675da31b04509fbbee70be8bb`. The inventory covers 29 commits. Sixteen contain in-scope changes, with
7,816 added lines and 2,943 removed lines across individual patches. The scope includes SSH sign-in and host
maintenance, automatic host updates, desktop attention cues, product specs, tests, and maintainer tooling. The other 13
commits contain only excluded material, such as plans, review bookkeeping, ordinary documentation, and release prose.

Twenty Codex `gpt-6.2-sol` high-effort reviewer groups ran 56 turns. All initial patch delivery audits passed. Eight
groups completed synthesis and discovery. Twelve remained incomplete after cybersecurity safeguards stopped some turns
and the maintainer directed the review away from work likely to trigger them. Remaining gaps cover SSH transport and
sign-in, host maintenance, attention integration, retirement of manual sign-in help, and identity checks in automatic
updates. Findings reconciliation and independent checks on proposed drops remain incomplete.

The result records 40 new findings (0 highest, 4 high, 36 other) and extends one existing finding. Of these 41 entries,
37 are supported by source and contract inspection and four retain uncertainty after investigation. Evidence is retained
under run `116de16d-0880-420e-9e7e-87f8b9869bf3`.

## Incomplete review through c3569dc51

**The maintainer explicitly authorized advancing the checkpoint to the pinned tip despite incomplete coverage and
findings reconciliation.**

The range starts after `da8366b7fe746762c5f27ea6da30ce915a68cece` and includes
`c3569dc51cdab52fd8cd9e7887dcf1e9b67e8718`. The inventory covers 439 commits. Of those, 155 contributed patches for
product code, tests and fixtures, executable maintainer tooling, behavior-bearing configuration, or product
specifications. The other 284 contained only excluded material, such as plans, review bookkeeping, ordinary
documentation, and release prose.

The 88 reviewer groups used Codex `gpt-6.2-sol` at high reasoning effort over 467 turns. All initial patch delivery
audits passed. Seventy groups completed the full review, five completed narrower passes, and thirteen stopped before
required passes finished. Fifteen assignments encountered safeguard blocks, including some source-only follow-ups.
Remaining gaps include parts of host takeover and provisioning, terminal ownership and lifetime, launcher and
confirmation behavior, and session-group placement and membership. Findings reconciliation and the independent checks on
proposed drops are incomplete.

The result records 22 new findings, with 2 highest, 4 high, and 16 other. Conclusions come from source and contract
inspection. Review evidence is retained under run `72ff71f6-2b0b-46a7-946c-7f0293f7890d`. The next trailing review
starts after the pinned tip. Commits that landed later remain eligible for the next review.

## Checkpoint reset to the v0.40.0 base, without review

**No review ran; the maintainer explicitly instructed this checkpoint move.**

The checkpoint moves from `00de0b6c9cf206f1a7c9c5ad1c76b5b10eaf85db` to `da8366b7fe746762c5f27ea6da30ce915a68cece`, the
`main` commit v0.40.0 was cut from (the release commit itself, tagged `v0.40.0`, is not on `main`). The 714 commits in
`00de0b6c9cf206f1a7c9c5ad1c76b5b10eaf85db..da8366b7fe746762c5f27ea6da30ce915a68cece` were not trailing-reviewed and will
not be covered by the next review, which starts after `da8366b7`. The move is not evidence that those commits were
reviewed.

## Abbreviated review through 00de0b6c

**Review incomplete; checkpoint advance explicitly authorized by the maintainer despite the unmet completion
requirements.**

Pinned range: `6e423e30068b62c6cfa276c6d720ee35bb70387a..00de0b6c9cf206f1a7c9c5ad1c76b5b10eaf85db`, 166 commits. Scope
and deliberate exclusions, all 1092 identities/2782 events, returned replies, confidence, withdrawals, proposed
dismissals and unresolved leads are preserved in
[records/review-through-00de0b6c/README.md](records/review-through-00de0b6c/README.md).

At collection, 199 of 200 primary groups were complete; the final group had returned but its last turn was not fully
judged. Exhaustive recording reconciliation and the independent dismissal/consequence-lowering gate did not finish.
Further discovery, source investigation, coverage searches, claim checks, independent dismissal checks and any new
verification phase were explicitly stopped. This record does not claim the normal trailing-review completion
requirements were met.

The result collects 332 new items (63 highest, 30 high, 239 other; provisional buckets) and 9 extensions. Unverified
claims and unapproved dismissals remain visibly labelled. Clearly source-refuted candidates stay in the complete record
instead of being asserted as open bugs. No product fixes, triage or automatic merge are included.

The checkpoint advances to the pinned tip only because the maintainer expressly instructed it. Commits after that tip
remain outside this review. The proposed marker reaches main only when the draft result PR is merged; the advance is not
evidence of a completed review.

## Review through 6e423e30

Reviewed range: `0bc984b71384e7b754b55d007b53ebbeb9a076ca..6e423e30068b62c6cfa276c6d720ee35bb70387a`, 93 commits. The
exclusive checkpoint and inclusive main tip were pinned and ancestry verified. All 361 commit/path changes were
inventoried: 114 original per-commit patch snapshots selected and 247 deliberately excluded. Retained pieces reconstruct
every selected patch exactly. Mandatory manifest ranges contain 21,301 lines and 1,202,085 bytes across 26 functional
groups, 215–1,140 lines each and at most 63,117 bytes. No mandatory range remains unread.

Scope was landed product code, tests/helpers/fixtures, executable maintainer tooling, behavior-bearing build/runtime
configuration and current product specifications. Plans/reports, queue/triage/TODO/flake records, agent instructions,
historical records, ordinary documentation and release prose were excluded as targets. The inventory preserves their
scope reasons; relevant context and recording coverage were read selectively. The line ceiling implies eleven groups,
the byte ceiling nineteen. Twenty-six groups preserve behavior boundaries across large rewritten files and related test
phases rather than assigning arbitrary file counts.

The primary persistent review is **complete and quiescent**. Twenty-six original external Codex `gpt-6.1-sol`
identities, **high reasoning**, completed initial review, later-turn synthesis after verified delivery and final empty
discovery after their last relevant interface input. There were 137 scheduled turns against a 78-turn minimum, including
83 discovery turns, with concurrency capped at nineteen. Each group's exact assignment, session identity, actual turn
and discovery counts, per-pass new finding IDs, investigated leads and final empty stopping evidence remain in its
manifests, progress and final record. No pending cross-group input or open substantive lead remains.

Every final supported audit reports complete delivery, zero unfinished calls and no unrecognized record kinds. Five
historical clipped packets across five groups earned no credit; separately matched smaller reads cover all required
text. No replacement identity, blocked scope or direct implementation-payload transcript fallback was used. Each group's
three-part final record was rendered once after its actual last turn. These checks establish delivery and protocol
completion, not attention, understanding, correctness or exhaustive discovery.

The result records **26 new items: 0 highest, 2 high and 24 other**, and extends three existing items. The extensions
add independent fallible teardown prerequisites to the owned-resource cleanup finding, the newer existing-host Resume
test to premature create-trap retirement, and the single-release native Suspend producer to the existing unversioned
Remove-dialog release uncertainty. The two new high items are failed launches reopening over later work, and a delayed
Hosts Suspend question interrupting later input. No product fix or triage decision is part of this result.

Final reconciled dispositions contain **21 verified and 8 unverified-after-investigation groups**, plus 195 excluded and
9 rejected groups. The 59 raw reviewer-open findings include aliases and rejected claims; they are not 59 defects. There
are no undecided, stale, conflicting, duplicate-only or under-investigation groups. Of the new items, nineteen are
source/contract-verified and seven retain investigated uncertainty; the eighth uncertainty is the native Suspend-release
extension. The uncertain records preserve actual source checks and results, missing native ordering, geometry, real-Git
collision or contract precedence premises, and what evidence would settle them. Conditional source mechanisms are not
runtime observations.

The full register reconciles all 254 reviewer-local identities and 548 events, preserving original wording, every
withdrawal, proposed drop, consequence lowering and parent recording proposal regardless of bucket. The parent checked
all 137 delta replies against the durable records, including prose-only-drop flags and harmless abbreviated IDs.
Twenty-nine fresh native consultations outside persistent-review judged 64 named decisions, each in one actual turn: six
specification acceptances, two exact existing-item covers, one later source repair, three retained-priority judgments
and 52 bounded source refutations. All agreed narrowly, with checked references and no new leads. Same-turn priority
clarification did not start additional turns. The verdicts do not accept destructive harm outside the cited exceptions
or certify surrounding subsystems; possible stronger consequences remain attached to their original records.

Recording-time main was `6652f84fe3ecd9427b2631fb4bca4e06fa7fc741`, with the saved checkpoint unchanged. The clean,
empty working copy moved onto it; no implementation change was replayed. Later product and workflow changes were
recording context, not additional primary-review scope. The later Stop-and-suspend repair `086d4ff9` captures both
clicked guards before its activity read and forwards them unchanged on both paths, also covering this review's pending
Add-terminal producer. Fresh independent agreement permits omitting that repaired highest-consequence item; its former
queue item was removed by the repair, so no obsolete extension is appended. The Restart repair `b3d6b3ef` covers the
case after a positive running/stale listing observation. Its narrower reboot-before-observation residual remains here,
with the landed plan's explicit acceptance and the product specification's contrary card promise both named for triage.
Header recovery remains available, and the independent check agreed to other priority for that established consequence.

Current coverage checks found Planned empty and no exact repair in the two indexed unlanded tmux-removal plans for the
retained GUI/test causes. The accepted BUGS item concerns another SSH-helper hang. Removed focus TODOs and specific
older focus-item discards do not establish blanket acceptance of these new routes. Exact existing opening-token queue
items retain their obsolete-opening uncertainty; duplicate recording was omitted without declaring that harm refuted.

This was source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no live
installation changed. Matching dependency sources supported named investigations. Private Deno checks validate
bookkeeping only. Primary cumulative usage was 354,657,715 input tokens, including 347,703,552 cached, and 1,019,077
output tokens (244,777 reasoning output). Each resumed identity contributes only its latest cumulative usage.
Orchestrator and consultation totals and monetary cost were unavailable.

Private evidence remains under run `3033ee5b-b95a-4e16-8ecc-c4a9e727335a`: current-state.json, schedule records,
prep/groups.json, inventory.json and inventory-proof.json, group manifests/session handles/final audits/final-record.md,
findings.jsonl/progress.md, dispositions.jsonl and consolidated.json. The full prep/drop-register-final.json, exact
parent-proposal join, parent completeness audit, consultation prompts and checked verdicts, completion-stats.json and
current-main coverage registers preserve scope, delivery, confidence, exclusions and provenance. Queue updates, the
preceding-record move into history and this checkpoint proposal belong to one draft PR for separate manual merging.
Preparing it does not advance main.

## Review through 0bc984b7

Reviewed range: `1cf6e79af4548fa9158ee0f12dff6348cccdbc99..0bc984b71384e7b754b55d007b53ebbeb9a076ca`, 81 commits. The
exclusive checkpoint and inclusive main tip were pinned and ancestry verified. All 548 commit/path changes were
inventoried: 387 original per-commit patch snapshots selected and 161 workflow-metadata or ordinary-prose changes
deliberately excluded. Retained pieces reconstruct every selected patch exactly. Mandatory manifest ranges contain
61,962 lines and 2,109,519 bytes across 58 functional groups, 215–1,995 lines each and at most 63,283 bytes. The initial
62,039-line estimate counted additional trailing empties; the final number comes from the required manifest ranges. No
mandatory range remains unread.

Scope was landed product code, tests/helpers/fixtures, executable maintainer tooling, behavior-bearing build/runtime
configuration and current product specifications. Plans/reports, queue/triage/TODO/flake records, agent instructions,
historical records, ordinary documentation and release prose were excluded as targets. The inventory preserves their
scope reasons; relevant context and recording coverage were read selectively. The group count reflects functional and
byte-budget boundaries, including the generated binary corpus, rather than the line-only lower bound.

The primary persistent review is **complete and quiescent**. Fifty-eight original external Codex `gpt-6.1-sol`
identities, **high reasoning**, completed initial review, later-turn synthesis after verified delivery and final empty
discovery after their last relevant interface input. There were 232 scheduled turns against a 174-turn minimum, with 116
discovery passes and concurrency capped at nineteen. Each group's exact assignment, identity, turn count, discovery
work, investigated leads and empty stopping evidence remain in its manifests, progress and final record. No pending
cross-group input or open substantive lead remains.

Every final supported audit reports complete delivery, zero unfinished calls and no unrecognized record kinds. Thirty
historical clipped packets across twenty-one groups earned no credit; separately matched smaller reads cover all
required text. No replacement identity, blocked scope or direct implementation-payload transcript fallback was used.
Each group's three-part final record was rendered once after its actual last turn. These checks establish delivery and
protocol completion, not attention, understanding, correctness or exhaustive discovery.

The result records **35 new items: 1 highest, 0 high and 34 other**, and extends four existing items. The extensions add
an undisclosed URL-opening consequence to empty-history queue accounting (promoting that existing item to highest), a
failed-initial-launch producer of post-purge task registration, the native legacy-refusal fallback-lock oracle, and the
approval requester-title consumer of capped full-value tooltips. New highest is the no-question Stop-and-suspend path
that weakens its original no-tabs guard. Its related Suspend/Resume direction route retains its high consequence and
unmeasured timing/normative qualification within that group.

Final reconciled dispositions contain **29 verified and 10 unverified-after-investigation groups**, plus 334 excluded
and 16 rejected groups. The 77 raw reviewer-open findings are not 77 defects. There are no undecided, stale,
conflicting, duplicate-only or under-investigation groups. Of the new items, 26 are verified and nine retain
investigated uncertainty; the remaining uncertainty is the native fallback-lock extension. Those records preserve actual
source checks, their results, the missing producer, native ordering, geometry, supported scale or latency premise, and
evidence that would settle it. Source-confirmed conditional mechanisms are not reported as runtime observations.

The full drop register reconciles all 411 reviewer-local identities, preserving every withdrawal, proposed drop,
consequence lowering and parent exclusion regardless of bucket. Twenty-four fresh native consultations outside
persistent-review judged eighty-five named entries; one used a second actual turn to clarify the revised retained
priority. The ambiguous stale-Retry exclusion was not adopted: the original owner performed additional dispatch
investigation and retained it as unverified after investigation, with independent agreement only to other priority. An
ambiguous direction-consequence narrowing was also not adopted; its high route remains. Narrow same-dialog Cancel/submit
acceptance lowers only that matching-warning, matching-guard consequence, retaining the required opening and
claim-ownership defects. It does not waive no-tabs destructive guards or establish cross-opening substitution.
Explicitly accepted destructive consequences remain distinguished from source refutations.

This was source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no live
installation changed. Read-only primary dependency sources supported named investigations. Private Deno helper checks
validate bookkeeping only. Primary cumulative usage was 540,658,512 input tokens, including 528,945,792 cached, and
1,944,476 output tokens (501,630 reasoning output). Each resumed identity contributes only its latest cumulative usage.
Orchestrator and consultation totals and monetary cost were unavailable.

Private evidence remains under run `4c16ab16-96f7-4f02-9410-50839f5ab1f8`: current-state.json, groups.json,
inventory.json, inventory-proof.json, session handles and scheduled turn records, final audits and each final-record.md,
findings.jsonl/progress.md, dispositions.jsonl, consolidated.json, catalog.json, drop-register.json and its consulted
version, consult-batches.json and the original consultation prompts, consult-verdicts.json, the retained revised-entry
clarification, drop-register-parent-audit.md, completion-stats.json and the curated queue recording inputs preserve
scope, delivery, confidence, exclusions and provenance.

Recording-time main was `1ffa65c9ac86ccb9ef1926cf2fcc2720ad9eeca3`, checkpoint unchanged. Later commits modify TODO and
the nonblocking-session-actions plan/index/report only; they change no reviewed product source, covering specification,
queue, filter or ledger. Planned remains empty. The new plan decision preserves session-facing Suspend/Resume exclusion
with launches and host changes; it does not explicitly repair rendered guards, opening identity, frozen answers or the
other retained causes. No unlanded plan states an exact repair for them. Later commits were not added to the pinned
review. Queue updates, the preceding-record move into history and this checkpoint proposal belong to one draft PR for
separate manual merging. Preparing it does not advance main.

## Review through 1cf6e79a

Reviewed range: `25d8a9435662e6c832bc2e7fbf4b03a3ebbe1652..1cf6e79af4548fa9158ee0f12dff6348cccdbc99`, 27 commits. The
exclusive checkpoint and inclusive main tip were pinned and ancestry verified. All 139 commit/path changes were
inventoried: 69 original per-commit patch snapshots were selected and 70 metadata or ordinary-prose changes deliberately
excluded. Reconstruction matched every selected patch. Mandatory manifests contain 9,383 lines (9,314 newline-delimited
physical lines plus each snapshot's trailing empty line), 501,918 bytes, across eleven functional groups, each within
2,000 lines and 64 KiB. No mandatory range remains unread.

Scope was landed product code, tests/helpers/fixtures, executable maintainer tooling, behavior-bearing build/runtime
configuration and current product specifications. Plans, reports, queue/triage/TODO/flake records, agent instructions,
historical records, ordinary documentation and release prose were excluded as review targets. The inventory preserves
each exclusion's reason; necessary context and recording coverage were read selectively.

The primary persistent review is **complete and quiescent**. Eleven original external Codex `gpt-6.1-sol` identities,
**high reasoning**, completed initial review, later-turn synthesis after verified delivery and final empty discovery
after their last relevant interface input. There were 37 scheduled turns against a 33-turn minimum and 14 discovery
passes. Startup records, floor contract, floor consumers and fit each took four turns; startup lifecycle, remote floor,
cleanup scope, cleanup sweep, cleanup callers, checkout service and checkout UI each took three. Concurrency was capped
at eleven. No pending cross-group input or open substantive lead remains.

Every final supported audit reports complete mandatory delivery, zero unfinished calls and no unrecognized records.
Remote floor and cleanup scope each had one historical clipped packet that earned no coverage credit; independently
verified delivery covers all required text. No replacement identity, blocked scope or direct transcript-payload fallback
was used. Each group's three-part final record was rendered once, after its last turn, from its events, progress and
final audit. Delivery, synthesis and an empty search do not establish attention, understanding, correctness or
exhaustive discovery.

The result records **8 new items: 0 highest, 3 high and 5 other**, and extends the existing oversized-initial-grid item.
Final reconciled dispositions contain **5 verified and 3 unverified-after-investigation groups**, plus 64 excluded
groups. Twenty-two raw reviewer-open findings are not 22 distinct defects. There are no undecided, stale, conflicting,
duplicate-only or under-investigation groups. The three retained uncertainties are a supported nonprefixed tmux
executable producer, upgrade-floor applicability to stopped supervisors, and the row metrics/paint ordering needed by a
test-readiness concern. Their checks, missing premises and settling evidence are explicit in the queue files. Two
verified test-oracle gaps remain conditional source mechanisms without observed runtime failures.

The complete drop register reconciles all 87 reviewer-local identities, preserving original and latest wording, every
withdrawal, proposed drop, consequence narrowing and parent exclusion regardless of bucket. Three fresh native Codex
consultations outside persistent-review judged fourteen named entries and agreed narrowly with each. Their agreement
covers the historical recovery wording corrected inside this range, current recovery and refusal source refutations,
checkout authorization/projection/snapshot/NUL checks, explicit first-starter ownership acceptance, root-validation
refutation, and the two narrowed fit/retry consequences. It does not discard the main cleanup survivors, the existing
oversized-size evidence extension or the unresolved support boundary of the failed-Restart variant. Transient startup
annotation publication and malformed-record refusal diagnostics were filtered only for queue recording; those filters do
not make the behaviors acceptable in product code.

This was source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no live
installation changed. Read-only upstream primary sources supported named investigations. Private helper checks validate
bookkeeping only. Primary cumulative usage was 97,364,583 input tokens, including 95,300,608 cached, and 392,298 output
(115,081 reasoning output). Each resumed identity contributes only its latest cumulative usage. Orchestrator and
consultation totals and monetary cost were unavailable.

Private evidence remains under run `ee465fa5-0b29-4ce7-b1fe-8fabdb679cfe`: current-state.json, groups.json,
inventory.json, inventory-proof.json, session handles and scheduled turn records, final audits, each final-record.md,
findings.jsonl/progress.md, dispositions.jsonl, consolidated.json, catalog.json, drop-register.json, the three
independent consultation records and usage.json preserve scope, delivery, exclusions, confidence and provenance.

Recording-time main was `c3501d260a969b832af79aa10f7f0a1b1f407789`, with its checkpoint unchanged. The only later commit
was a plan-report metadata update; it changes no retained cause or coverage. Planned was empty; no unlanded plan
explicitly removes a retained cause. Queue, filters, known bugs, ledger and specifications were unchanged. The
old-terminal discard preference may apply to the lost-tab-marker finding; whether successful Delete permanently
stranding jobs meets its serious-problem exception is left explicit for triage. Later commits were not added to the
pinned review. Queue updates, the previous-record history move and this checkpoint proposal belong to one draft PR for
separate manual merging. Preparing it does not advance main.

## Review through 25d8a943

Reviewed range: `9e3ab60b86025ca74948ededd09b99cd81a2477c..25d8a9435662e6c832bc2e7fbf4b03a3ebbe1652`, 55 commits. The
fetched checkpoint and inclusive main tip were pinned and ancestry verified. All 155 commit/path changes were
inventoried; 32 original per-commit patch snapshots were selected, preserving intermediate text. Reconstruction matched
every selected patch. Mandatory delivery was 6,204 physical lines and 344,449 bytes across nine functional groups,
131–1230 lines and at most 57,973 bytes per group. Manifests also include the final empty line in each snapshot. No
in-scope mandatory range remains unread.

Scope was landed product code, tests/helpers/fixtures, executable maintainer tooling, behavior-bearing build/runtime
configuration and current SPEC.md/SPEC_impl.md contracts. Workflow metadata, plans/reports/queue/triage/TODO/flake/agent
instructions, historical records, ordinary documentation and release prose were deliberately excluded as review targets.
Inventory entries preserve each exclusion's reason; relevant contracts and recording coverage were read selectively.

The primary persistent review is **complete**. Nine original external Codex `gpt-6.1-sol` identities, **high
reasoning**, completed initial review, later-turn synthesis after verified delivery, and final empty discovery after
their relevant interface inputs. Forty-one scheduled turns include 23 discovery/search passes, against a 27-turn
minimum, with concurrency capped at nine. Mac planning, contract, implementation-contract, release and install groups
each took five turns; native Mac tests took four, toolchain six, GUI three and monitor three. Each group's progress and
final record preserve its checks, novel finding IDs, confidence revisions and final stopping evidence.

All final supported audits have complete mandatory coverage, zero unfinished calls and no unrecognized records. Mac
release has one historical clipped packet that earned no credit; required patches were already delivered and relevant
context was subsequently read in smaller packets. No refusal, blocked review scope, replacement identity or direct
transcript-payload fallback occurred. Each group's three-part final record was rendered once after its last turn from
its append-only events, final audit and progress.

The result records **10 new items: 0 highest, 1 high and 9 other**. Final reconciled dispositions contain **8 verified
and 2 unverified-after-investigation groups**, plus 63 excluded candidate groups. Thirty-four reviewer-open findings
before semantic deduplication are not 34 distinct defects. No undecided, stale, conflicting, duplicate-only or
under-investigation group, open lead or pending cross-group input remains. The run was quiescent. The investigated
uncertainties are Rosetta's exact SSH shell/child architecture chain and the pinned Darwin compiler artifact's actual
LLVM loader layout; their checks, missing premises and settling evidence remain explicit in their queue files. The
verified app-confirmation and missing-plist mechanisms retain their separate contract-applicability uncertainties. The
host-start item is a confirmed invariant inconsistency, without a demonstrated incompatible startup pair.

The complete register reconciles all 100 reviewer-local identities, including every withdrawal, proposed drop,
consequence narrowing and parent exclusion regardless of bucket. Three fresh native Codex consultations outside
persistent-review judged ten named entries. They agreed narrowly to five explicit highest-capable source refutations,
the initially conditional loaded-registration claim, the established app-bypass consequence's other rating, and three
producer withdrawals. No agreement was expanded to discard the missing-plist guard, app-bypass finding or other retained
remainder. Partial authorized writes and Linux-only developer payload staging remain source observations, without an
established separately violated promise. Original wording, all revisions, exact bases and checked-source verdicts remain
in the register. Delivery, synthesis and empty searches do not certify attention, understanding, correctness or
exhaustive discovery.

This was a source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no
live installation changed. Read-only primary-source retrieval supported named investigations; private helper checks
validated bookkeeping only. Primary cumulative usage was 116,075,633 input tokens, including 114,121,472 cached, and
379,402 output. Each resumed identity contributes only its latest cumulative usage. Orchestrator/consultation totals and
monetary cost were unavailable.

Private evidence remains under run `fc41a3a3-d917-41d0-bf2f-3aad9a7d6f3a`: completion.json, groups.json, original
session identities/turn counts, inventory.json, inventory-proof.json, final audits, each final-record.md,
findings.jsonl/progress.md, dispositions.jsonl, consolidated.json, drop-register-final.json, independent-verdicts.json
and usage.json preserve scope, delivery, exclusions, confidence and provenance.

Recording-time main was `b089325887a1ffdfae78fa053e37ce700e2b9cad`, with the saved checkpoint unchanged. Later changes
add an upgrade floor, stop-during-start handling and terminal-fit fixes, plus workflow state; none removes a retained
cause. The new floor still permits cross-build updates above it. Queue, filters, known bugs and ledger were unchanged;
Planned remains empty, and no unlanded plan explicitly removes a retained cause. An older GNU-stat ledger decision
concerns a Linux test script executed on a Mac, not production Mac provisioning. Later commits were not added to the
pinned review. Queue updates, the previous-record history move and this checkpoint proposal belong to one draft PR for
separate manual merging. Preparing it does not advance main.

## Review through 9e3ab60b

Raw reviewer-open findings number 47 before semantic deduplication and exclusions. Final dispositions below distinguish
retained roots from source-refuted and covered records; every original identity remains in the private register.

Reviewed range: `49ce8cb76e9f4c841e15122a89264c7c908171dc..9e3ab60b86025ca74948ededd09b99cd81a2477c`, 277 commits. The
fetched exclusive checkpoint and inclusive main tip were pinned and ancestry verified. Every commit/path change was
inventoried; 320 original per-commit patch packets were selected, including intermediate and deleted text. Initial
reconstruction matched every selected patch; a supplemental audit restored two initially excluded behavior-bearing JSON
inputs (tool checksum pins and the host-list wire fixture). Final mandatory delivery is 41,422 physical lines and
2,110,752 bytes across 48 functional groups, 23–1474 lines and at most 62,756 bytes per group. No in-scope mandatory
range remains unread.

Scope was landed product code, tests/helpers/fixtures, executable maintainer tooling, behavior-bearing build/runtime
configuration and SPEC.md/SPEC_impl.md contracts. Workflow metadata, plans/reports/queue/triage/TODO/flake/agent
instructions, historical records, ordinary documentation and release prose were deliberately excluded as review targets.
Excluded paths and reasons remain in inventory.json; necessary contracts and recording coverage were inspected
selectively.

The primary persistent review is **complete**. All 48 original external Codex `gpt-6.1-sol` identities, **low
reasoning**, completed initial review, later-turn synthesis after verified delivery, and a credible final empty
discovery pass after pertinent interface input. There were 172 successful scheduled turns, against the 144-turn minimum,
with concurrency capped at 19. Delivery repairs include g030's separate final-line repair/synthesis before discovery;
uncredited clipped or oversized packets earned no coverage. Every final supported audit is complete, with no unfinished
call or unrecognized record. No refusal, blocked scope, replacement identity or direct transcript-payload fallback
occurred. Each group's three-part final record was rendered once after its last turn from its append-only history, final
delivery audit and progress.

The final result records **15 new items: 2 highest, 1 high and 12 other**, and extends three existing other-priority
worker-harness items (sibling cleanup, aggregate exit status and checkpoint polling) with their Rust-runner
counterparts. Reconciled dispositions contain **14 verified and 4 unverified-after-investigation groups**, including
extensions. No undecided, stale, conflicting, duplicate-only or under-investigation group remains, and no open lead or
pending cross-group input remains. Four investigated uncertainties concern native resolver lifetime impact, the delayed
joined-path hover, the shallow-pause observer's actual schedule, and the service producer needed for permanent
checkpoint polling. Their actual checks, missing premises and settling evidence remain explicit. The source-confirmed
capture guard defects do not establish a vendor-displayed secret or actual publication.

Discovery continued after productive searches and independent consultations. Seventy-three discovery/search turns
include later interface reconciliation; two further turns only corrected durable uncertainty labels (g013 turn6 after
its turn5 empty search, and g045 turn7 after its turn6 empty search). Initial review and synthesis account for the
remaining turns. completion.json and group progress preserve per-pass additions, original IDs and final stopping
evidence. The combined Stop and expired-origin grant remainders remain HIGHEST with their policy tensions; narrower
tabs-only, logical-entry and source-refutation agreements were not expanded to discard those remainders. Delivery,
synthesis and empty searches do not certify attention, understanding, correctness or exhaustive discovery.

The full register reconciles 223 reviewer-local records, all original severity labels, withdrawals, proposed drops,
lowered consequences and parent exclusions. Fourteen fresh native Codex consultations outside persistent-review judged
named entries with exact source/policy excerpts; three received a second clarification turn. Ambiguous or partial
verdicts retained the delayed-publication, combined-Stop, independent Rust privacy-guard and same-install live-card
remainders. Independent agreement applies HIGH to the residual settings-save race under the exact prior triage rating,
without accepting or dropping that race; OTHER agreements preserve hypothetical security/publication consequences if
their missing routes are later established. Remaining ordinary source-refuted, explicit-policy and fully matching
rare-diagnostic/safe-retry exclusions retain their exact bases.

This was a source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no
live installation changed. Read-only dependency/primary-source retrieval supports named investigations; private helper
checks validate bookkeeping only. Primary cumulative usage was 262,241,849 input tokens, including 254,993,536 cached,
and 597,610 output. Each resumed thread contributes only its latest cumulative usage. Orchestrator/consultation totals
and monetary cost were unavailable.

Private evidence remains under run `f57167f6-e8b1-4ac6-ac31-413e21137114`: completion.json, groups.json, the original
sessions and actual turn counts, final audits, each final-record.md, findings.jsonl/progress.md, inventory-proof.json,
supplement-proof.json, dispositions.jsonl, consolidated.json, drop-register-final.json, outcomes.json and
independent-verdicts.json preserve coverage, exclusions, confidence and provenance.

Recording-time main is `3942b85bdad615556dd9e1fed1795e907af6d8a7`, with the original checkpoint unchanged. Its later
changes are planning state/reports and a TODO note; no reviewed product cause, governing specification, queue, filter or
triage decision changed. Planned remains empty. Unlanded plans do not explicitly remove a retained cause; the rail bell
adds a different notification system, and the scoped-stop plan changes process cleanup rather than combined-prompt
authority. Later commits were not added to the pinned review. Queue updates, the previous-record history move and this
checkpoint are proposed in one draft PR for separate manual merging. Preparing it does not advance main.

## Review through 49ce8cb7

Reviewed range: `407a49435278844248d573083fdea6e23fd96c02..49ce8cb76e9f4c841e15122a89264c7c908171dc`, 48 commits. The
fetched exclusive base and inclusive main tip were pinned and ancestry verified. Every commit/path change was
inventoried: 166 selected patches and 179 deliberate exclusions. An independent reconstruction of the retained packets
matches every original selected per-commit patch, including intermediate and deleted text. The 16 functional groups
contain 16,172 mandatory lines and 822,488 bytes, each 523–1,529 lines and at most 64,471 bytes, within the
2,000-line/64-KiB ceilings. No mandatory range remains unread. Changed physical lines are 9,569 code/test/tooling lines
(8,388 added, 1,181 removed) and 804 specification lines (495 added, 309 removed), counting comments and whitespace per
commit and excluding diff context from those changed-line totals.

Scope was landed product code, tests/helpers/fixtures, executable maintainer tooling and behavior-bearing configuration,
plus SPEC.md/SPEC_impl.md contracts. Workflow metadata, plans/reports/queue/triage/TODO/flake/agent instructions,
historical records, ordinary documentation and release prose were deliberately excluded as review targets. Necessary
contracts and recording coverage were inspected selectively; those exclusions are not unread gaps.

The primary persistent review is **complete**. All 16 original external Codex `gpt-6.1-sol` identities, high reasoning,
completed initial review, later-turn synthesis after verified delivery and a credible final empty discovery search after
their last pertinent input. The 58 successful scheduled turns comprise 16 initial, 16 synthesis, 1 cross-synthesis, 18
discovery, 4 cross-discovery, 1 investigation and 2 recording-only turns, with a concurrency cap of 16. After late cache
evidence, scheduler label `g015r` resumed the same original g015 thread for its fourth actual turn. Label `g009r`
likewise resumed original g009 only to correct the uncertainty label. These are 18 scheduling labels for 16 model
identities, not replacement reviewers. No refusal, blocked scope or direct transcript-payload fallback occurred.

Final supported delivery audits match all required ranges. Historical clipped packets in g008 earn no credit; smaller
successful reads repaired those gaps. Each group's three-part final record was rendered once after its last turn from
its append-only findings history, delivery audit and progress. All labels are complete, with no running or queued turn,
pending cross-group input, unjudged turn or open lead. The discovery records retain per-pass additions and final empty
stopping evidence, including source-confirmed catalog starvation and cache-lock findings and the subsequently
spec-covered pre-disable mode concern. Delivery and empty searches do not prove attention, understanding, correctness or
exhaustive defect discovery.

The result records **9 new items: 0 highest, 2 high and 7 other**, plus an other-priority extension to the existing
unfenced browser-write cleanup item for an accepted recipe POST outliving independent deletion. Consolidated retained
dispositions contain **9 verified and 1 unverified-after-investigation groups**, including that extension; 78 groups are
excluded. Raw reviewer-open findings number 26 before exclusions and deduplication. No undecided, stale, conflicting,
duplicate-only or under-investigation group remains. The retained uncertainty concerns vendor renewal/invalidation after
an ambiguous Codex seed upload; its source facts, actual checks, exact missing premise and settling evidence remain
explicit. The separate JSON-depth entry retains a confirmed wording mismatch without alleging an affected vendor file.

The complete register reconciles all 104 reviewer-local records, original severities, withdrawals, later qualifications
and parent-proposed drops. Outside persistent-review, six fresh external Codex consultations at the same model/effort
judged 32 named entries with exact cited text; one second turn clarified the Codex uncertainty's index priority.
Independent agreement excludes only the demonstrated concurrent-GUI credential-name-reuse route under the explicit
one-GUI exception, without denying its loss consequence or inferring a non-GUI mutator. The Codex exactly-once exception
was judged partial, so its uncertain credential-loss remainder is retained; explicit agreement places it in other under
the missing-source-premise rule. The high missed-zero cancellation race remains retained, and its independent
outside-highest agreement does not acquit cancellation. Narrow duplicate and source-refutation verdicts retain their
scope and original provenance. No ambiguous verdict was used to discard or lower a remainder.

This was a source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no
live installation changed. Read-only dependency/primary-source retrieval supports named investigations; private helper
checks validate bookkeeping only. Primary cumulative usage was 104,919,610 input tokens, including 102,174,464 cached,
and 473,747 output. Each resumed thread contributes only its latest cumulative usage. Orchestrator totals and monetary
cost were unavailable.

Private evidence remains under run `4ca8e296-4f73-4429-a34b-031af1582085`: completion.json/md preserve exact
assignments, original sessions, actual turns, discovery judgments and final stopping evidence. Each group's
final-record.md retains all three reporting parts. inventory-proof.json, code-counts.json, final audits,
consolidated.json, dispositions.jsonl, drop-register-final.json, independent-verdicts.json, the independent replies and
recording decisions preserve coverage, confidence, exclusions and deduplication.

Recording-time main is `fca3a695dc66a871f9d7f403c991e23d288f56a2`, with the original checkpoint unchanged. Its later
trash-removal and old-terminal notification changes alter no retained cause, governing credential/cache contract, queue,
filter, triage decision or instruction. Planned remains empty. Unlanded plans concern Mac tunnel exit, cut path links
and Stop closing tabs; none removes a retained cause. Later commits were not added to this pinned review. The result
proposes queue updates, the previous-record history move and this checkpoint in one draft PR for separate manual
merging. Preparing it does not advance main.

## Review through 407a4943

Reviewed range: `8a8c9579e04299410652f0e4681975a7198dfc7b..407a49435278844248d573083fdea6e23fd96c02`, 48 commits. The
exclusive base and inclusive main tip were fetched and pinned, with ancestry verified. Every commit/path change was
inventoried: 364 selected patches and 199 deliberate exclusions. Selected packets preserve intermediate and deleted text
and reconstruct every original selected patch apart from its final newline. They contain 53,764 mandatory lines and
2,728,372 bytes across 60 functional groups, each 21–1,623 lines and at most 59,975 bytes, within the 2,000-line/64-KiB
ceilings. No assigned text remains unread.

Scope was landed product code, product tests/helpers/fixtures, executable maintainer tooling and behavior-bearing
configuration, plus current SPEC.md/SPEC_impl.md contracts. Workflow metadata,
plans/reports/queue/triage/TODO/flake/agent instructions, ordinary documentation and release prose were deliberately
excluded as review targets. They were inspected selectively for contracts and recording coverage. The changed-code count
is 32,969 added/deleted physical lines: 22,858 test lines (14,614 added, 8,244 removed) and 10,111 non-test lines (6,188
added, 3,923 removed), counting inline Rust tests, comments and whitespace per commit. Specifications add 1,244 changed
lines (696 added, 548 removed).

The primary persistent review is **complete**. All 60 original external Codex `gpt-6.1-sol` identities, high reasoning,
completed initial review, later synthesis after verified delivery and a credible final empty discovery search after
their last pertinent input. There were 256 scheduled attempts, 255 successful and 1 failed, with at most 19 primary
reviewers running concurrently. The label counts are {"initial":60,"synthesis":60,"discovery":136}. A service-filtered
continuation added no review credit; its same original identity completed a narrower permitted defensive source/contract
continuation with no blocked scope. A separately retained interrupted g001 startup attempt resumed that same original
session and is not counted as a required synthesis or discovery turn. No replacement identities, manual
transcript-payload fallback or hidden-reasoning inspection were used.

Supported final audits verify all mandatory delivery. Historical clipped/rejected packets earn no credit; smaller
replacement reads repaired their gaps. Every group's three-part final record was rendered once after its last turn from
the append-only findings history, audit and progress. The final scheduler has all 60 groups complete, with no live or
queued turn, pending cross-group input, unjudged turn or open lead. Delivery is not proof of attention, understanding,
correctness or exhaustive defect discovery.

This result records **54 new items: 6 highest, 0 high and 48 other**, plus a highest-priority extension to the existing
launcher live-draft item. Its specific pending-Resume Custom-permission edit has a source-complete permission-widening
route; earlier generic target/container input sequences retain their original investigated uncertainty. Consolidated
retained dispositions contain **46 verified and 9 unverified-after-investigation groups**, including that extension.
Every uncertainty preserves source facts, actual checks/results, the exact missing premise, why available evidence
cannot settle it and what would. The report-origin uncertainty remains highest after independent ambiguity over whether
its missing ordinary collision sequence is an unestablished route or an unmeasured conditional ordering. No incident or
practical frequency is inferred from source confidence.

All reviewer-local records, original severities, withdrawals and later qualifications are reconciled in the complete
drop register and dispositions. There are no undecided, stale, conflicting, duplicate-only or under-investigation
groups. Independent exclusion consultation ran outside persistent-review: 25 fresh native one-turn agents checked 144
named judgments, with exact sources and agreement scopes retained. Native model/effort and token totals were not
separately exposed. The original failed-create fault-independence exclusion stayed ambiguous; new full exclusive-base
cause-and-production-exposure proof received a separate narrow scope agreement, not approval of that superseded
specification rationale. The report-origin whole-drop and later priority reduction remained ambiguous, so its
uncertainty is retained at highest. The empty-history queue is excluded only as an independently matched existing item;
its browser-scope uncertainty remains, and the owner's false 8 ms empty-entry drain bound was corrected. No unresolved
ambiguity was used to exclude or lower its remainder.

This was a source-only review. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no
live installation changed. Read-only pinned dependency/primary-source retrieval supports named investigations; private
helper tests validate bookkeeping only. Primary cumulative usage was 1287661007 input tokens, including 1265663360
cached, and 3190062 output. Each resumed thread contributes only its latest cumulative usage. Orchestrator/native
consultation totals and monetary cost were unavailable.

Private evidence remains under run `7c7c7b55-12fc-4573-b10e-01d690187f50`: completion.json/md preserve exact
assignments, original sessions, actual turns, discovery judgments and final stopping evidence; each group's
final-record.md retains all three reporting parts. inventory-proof.json, code-counts.json, final audits,
consolidated.json, dispositions.jsonl, drop-register-final.json, the two independent-verdict files,
recording-choices.json and curated drafts preserve coverage, confidence, exclusions and deduplication.

Recording-time main is `21c3a99263c37a5bcb7622eac9ab15c32737894c`, with the original checkpoint unchanged. Only a
near-term TODO request for faster background/concurrent trash-checkout deletion landed after the pinned tip; Planned
remains empty, and no retained cause, specification, queue, filter, triage or governing instruction changed. The two
unlanded blocked plans concern settings credentials and Mac tunnel exit, with no exact repair of a retained cause. The
result proposes the queue updates, previous-record history move and checkpoint through 407a4943 in one draft PR for
separate manual merging. Preparing it does not advance main; later commits were not added to the reviewed range.

## Review through 8a8c9579

Reviewed range: `c5ae8548439cc5bfa33c11ef7ce8da6129d8072a..8a8c9579e04299410652f0e4681975a7198dfc7b`, 159 commits. The
exclusive base and inclusive main tip were fetched and pinned, with ancestry verified. All 801 individual commit/path
patches were inventoried, including intermediate and deleted text: 81,974 lines, 4,427,539 bytes, assigned once across
90 functional groups. Groups contain 58–1,726 mandatory lines and at most 65,516 bytes, within the 2,000-line/64-KiB
ceilings. Reconstruction was checked against all 159 original commit patches; the sole serialization difference is their
final newline. No assigned text remains unread.

This batch retains its original full scope, including plans, review records and other workflow metadata. The maintainer
requested a scope change while it was underway and explicitly kept this batch unchanged. Future reviews select product
code, product tests/helpers/fixtures, executable maintainer tooling and behavior-bearing configuration, plus `SPEC.md`
and `SPEC_impl.md`; workflow metadata and ordinary prose are excluded as review targets. Those future exclusions were
not applied retrospectively here. Surrounding source and recording coverage were inspected selectively.

The primary persistent review is **complete**. All 90 original external Codex `gpt-6.1-sol` identities, high reasoning,
completed initial review, later-turn synthesis after verified delivery, and a credible final empty discovery search
after their last pertinent input. There were 393 actual turns: 90 initial, 90 synthesis and 213 discovery, with at most
nineteen concurrent primary reviewers. Discovery additions received further searches; globally known duplicates did not
inflate novelty. The final scheduler has all 90 groups complete, with no live or queued turn, pending cross-group input,
unjudged turn or open lead. Reopened scheduler aliases resumed the same original sessions, logs, working directory and
model rather than replacing reviewers.

Supported final delivery audits cover every assignment. Historical clipped/rejected packets earn no credit; smaller
replacement packets repaired their gaps. No manual transcript-payload fallback or hidden-reasoning inspection was used.
Each group's three-part final record was rendered once after its final turn from the append-only findings history,
replies and audit ranges. Delivery proves neither attention nor understanding, correctness or exhaustiveness.

There are **112 new items: thirteen highest, five high and ninety-four other**, plus one extension to the existing
settings-test restoration record for the bulk-Delete test's optimistic sort save. Consolidated dispositions contain **78
verified and 35 unverified-after-investigation groups**, including that extension. New items therefore comprise 78
source-confirmed concerns and 34 investigated uncertainties. Each uncertainty preserves established source facts, checks
and results, the missing premise, why available evidence cannot settle it, and what would. Exact priority and material
caveats remain in every queue record; a source-confirmed conditional mechanism does not claim an observed incident.

The 997 reviewer-local identities and their complete event histories include duplicates, corrected claims, refuted
candidates and withdrawals. They are not 997 independent defects. Final consolidation has 630 excluded candidate groups
and 33 rejected groups, including five interface-only composite encodings whose named roots remain handled. There are no
undecided, stale, conflicting, under-investigation or open-lead records. The recorder preserves candidate disagreements,
contributing severity suggestions and supplemental evidence, including first-file concurrent-save loss and the
durability report's overbroad revocation claim.

Independent exclusion consultation ran outside persistent-review: 25 fresh native agents checked 155 named judgments,
followed by three bounded clarifications of unclear or changed stated bases. Native agents inherited the orchestrator's
defaults; separate model/effort metadata is unavailable. All outputs were read, including checked sources, agreement
scopes and unresolved remainders. The initial results were 150 AGREE, four DISAGREE and one AMBIGUOUS; no blanket safety
inference follows. The original disagreements and ambiguity remain historical evidence. Exact additional source proof
supports the later narrow PTY-hangup exclusion, and an explicit same-run development-tooling policy supports the
fixture-PID exclusion; neither reinstates its earlier inadequate refutation. The orphan ownership race remains highest,
the universal normalization wording concern remains queued, and the accepted-skew policy does not justify dropping the
older-browser sensitive-approval gap. No disagreement or ambiguous verdict was used as permission to exclude or lower
its unresolved concern. No incidental independent lead remained pending.

This was a source-only review. Named investigations used pinned repository/dependency source and read-only primary
documentation/source retrieval. No product runtime, browser, cloud, process or network-endpoint experiment ran, and no
live installation was changed. No measured exploit, credential disclosure, user-data loss or provider behavior is
implied by the source-derived findings. Only private coordination helpers were executed and checked; their tests
validate bookkeeping, not product behavior. Primary reviewer cumulative usage was 1,048,440,571 input tokens, including
1,029,843,584 cached, and 3,446,440 output tokens. Reasoning-output metadata was 895,606. Each resumed session
contributes only its latest cumulative usage; native consultation and current orchestrator totals are unavailable.

Private evidence remains under run `dc410e54-098d-481c-be02-f2f9b4826f83`. `completion.json` and `completion.md`
preserve exact assignments, original sessions, actual turns, aliases, discovery judgments and final stopping evidence.
Each group's `final-record.md` preserves all three reporting parts and historical wording. `inventory-proof.json`, final
audits, `consolidated.json`, `dispositions.jsonl`, `drop-register-final.json`, `independent-verdicts.json`,
`recording-choices.json` and the curated queue drafts preserve reconstruction, semantic deduplication, confidence,
coverage, filters and every consulted exclusion scope.

Recording-time main is `fdacdba6f69eadd144d2238f3bae9d6f097c433e`, with the original checkpoint unchanged. Later
planning state, three unlanded plans, test stand-ins and diagnostic additions were reconciled without expanding the
pinned review. Product specs, known bugs, triage ledger and queue coverage are unchanged. No later change inspected
removes a retained cause; the credential and fresh-checkout plans have different stated scope from the remaining
authentication, concurrent-editor and Restart-with findings. Ambiguous coverage stays visible for triage. The result
proposes the checkpoint, history move, queue additions/extension and future scope instructions in one draft PR for
separate manual merging; preparing it does not advance main.

## Review through c5ae8548

Reviewed range: `ca9b0a19856dc136f63ad2d14f1076027edce1eb..c5ae8548439cc5bfa33c11ef7ce8da6129d8072a`, 91 commits. The
exclusive base and inclusive main tip were fetched and pinned, with ancestry verified. All 502 individual commit/path
patch parts were reconstructed exactly, including intermediate, reverted and deleted text: 38,917 lines, 2,640,331
bytes, assigned once across 59 functional groups. Each group stayed below 2,000 lines and 64 KiB; actual sizes were
75–1,258 lines. No assigned patch text remains unread. Surrounding code and recording coverage were inspected
selectively.

The primary persistent review is **complete**. All 59 original external Codex `gpt-6.1-sol` identities, high reasoning,
completed initial review, later-turn synthesis after verified delivery, and a credible final empty discovery search.
There were 186 completed primary turns: 59 initial, 59 synthesis, 67 discovery and one focused layout investigation,
with at most nineteen concurrent reviewers. Discovery retained two new source-confirmed concerns and one investigated
uncertainty; the latter was subsequently verified without counting it twice. Further searches followed those additions.
Every substantive lead has a final disposition, and no cross-group input remains pending. The final scheduler state has
all 59 groups complete and no live or queued turn.

Supported delivery audits cover every assignment. Historical clipped packets receive no credit; their missing content
was delivered in smaller packets. No manual transcript-payload fallback or hidden-reasoning inspection was used. Each
reviewer's three-part final record was rendered once from its final append-only log, replies and audit ranges. Delivery
does not prove attention, understanding, correctness or exhaustiveness.

There are **22 new items: four highest, zero high and eighteen other**, plus extensions to eight existing queue records.
Twenty new items have source-confirmed defects or complete conditional mechanisms. Two remain **unverified after
investigation**: an old announcement close reaching a reopened history dialog, and repeated screen-reader speech when
pending Replace progress changes surfaces. Their records preserve matching framework checks, confirmed source
transitions, missing event/assistive-technology premises and the evidence needed to settle them.

The eight extended records gain hostile-host acceptance context in two browser findings, later repair evidence for grid
drop refusal, NUL-separated link identities, checkpoint measurement buffering and strikeout fixtures, the orderly-stop
consequence of resize-filled journals, and further baseline-browser reporting evidence. The last extension separately
retains an investigated uncertainty about four browser observations' latent-flake classification. An inspected retained
Rust run did not establish latent flakes: available source explains its stale assertions and malformed fixture, while
exact recorded-head equivalence remains unverified. No existing item was fixed, removed or triaged.

Consolidated dispositions contain **28 verified and three unverified-after-investigation groups**, representing the new
and extended concerns. One additional duplicate-only group is already retained by the existing hidden-live-tmux highest
item. The raw reviewer logs contain 61 open findings and 376 candidates across 437 local IDs and 837 events; these are
not 437 independent bugs. There are no stale, conflicting, undecided, under-investigation or open-lead records.

Independent exclusion consultation covered 62 named judgments: sixteen fresh one-turn external Codex `gpt-6.1-sol`, high
reviewers checked sixty, and one fresh native consultant checked the two Unicode priority boundaries. The native
consultant inherited the orchestrator's defaults; separate model/effort metadata is unavailable. Fifty-nine judgments
agree only with their stated narrow scopes. Three are ambiguous about outside-highest placement: stale hyperlink
mismatch warnings and deletion of ordinary formatting or standalone printable Kirat Rai characters from retained
terminal text. All three remain highest. Correct destination disclosure, unproved irreversible useful-work loss, and the
refuted filler-width theory retain their qualifications. No ambiguous verdict was treated as permission to drop or lower
a finding. The failed-recovery child-root finding remains highest under its conditional documented macOS route; it was
not reproduced end to end.

Five recorder-wrapped focused attempts informed the findings: one Python decoder check, two feedback-layout probes and
two launch-pill geometry attempts. The decoder condition is established under explicit legacy-encoding startup
conditions, not through a real tmux capture. Both feedback probes completed measurement successfully in static
Chromium/WebKit fixtures and showed native Tab recovery. Both pill attempts completed with exit 1 at their final bounds
assertion; failed evidence is retained. The first included overlong invalid aliases; the second corrected them and also
rediscovered the archived fixture, whose invalid repeats receive no credit. Corrected samples confirm decorative-edge
clipping while refuting elapsed-text loss. These observations do not certify compiled Dioxus, native macOS, real
feedback submission or assistive-technology behavior. No live installation was changed, and no broad product runtime
suite ran.

Private evidence remains under run `ffa3b94e-5eb1-4569-8eb5-1a52b62110d1`. `completion.json` and `completion.md`
preserve exact commit/path/range assignments, manifests, session identities, actual turns, per-pass novelty judgments,
final replies, audit evidence and stopping states. Per-group `final-record.md` files preserve all three reporting parts;
`consolidated.json` and `dispositions.jsonl` preserve semantic deduplication and confidence. The seq800/seq804 drop
registers, `independent-verdicts.json`, `unicode-priority/verdicts.json` and `recording-gate-final.json` preserve
complete screening, exact consulted scopes, verdicts and the final constructor-citation correction.

Recording-time main is `1c6732f7d869f434b385880e4e30db9c335de3f0`, with the original checkpoint unchanged. Later TODO,
planning-state and report changes were reconciled without expanding the pinned review range. The product specs, known
bugs, ledger and relevant queue coverage remained unchanged; the only unlanded plan concerns launcher permission words
and warning colors. Repository validation inspects changed Markdown, whitespace, queue/index consistency, required
fields, portable provenance and instruction pointers. The result stays in one draft PR for separate manual merging;
preparing it does not advance main.

## Review through ca9b0a19

Reviewed range: `a98147fb2eaaefb448473107529ada69114d7b03..ca9b0a19856dc136f63ad2d14f1076027edce1eb`, 41 commits. The
exclusive base and inclusive main tip were fetched and pinned, with ancestry verified. All 851 individual commit/path
patches, including intermediate and deleted text and all vendored changes, were reconstructed exactly from 882 immutable
parts and assigned once across 203 bounded functional groups. Every mandatory group stayed below 2,000 lines and 64 KiB.
Surrounding code and coverage sections were inspected selectively; no assigned patch text remains unread.

The primary review is **complete** under persistent-review: all 203 original identities completed initial review,
later-turn synthesis after verified delivery, and a separate credible final empty discovery search. There were 643
completed primary turns and 237 discovery passes. Thirty distinct source-confirmed concerns emerged during discovery;
new findings received further searches. Material additions to known cleanup and snapshot-link families retain their
original identities and subsequent search evidence. New local IDs, aliases and source witnesses were not counted as new
global defects.

Another 105 fresh independent reviewers checked potentially highest exclusions, including withdrawals, misleading
severity flags and prose-only candidates. The maintainer clarified during this run that these exclusion-gate reviewers
do not require persistent-review; only the primary review does. The orchestrator had unnecessarily applied full cycles
to them before that clarification. Their 324 completed turns remain evidence, but no saturation claim or additional gate
cycle is required. The last optional search was deliberately stopped, with exit 143 and its already appended findings
preserved; it receives no completed-turn credit. Its inspected initial and synthesis judgments remain valid. No required
independent judgment is outstanding.

All reviewers used Codex `gpt-6.1-sol`, high reasoning, with at most nineteen concurrent external reviewers. The 308
identities completed 967 actual turns. Supported delivery audits cover every required assignment, including the added
neighbor-link context. Historical clipped reads receive no credit. One optional audit of five already delivered primary
replies lacks only each final blank line; those tails remain uncredited and were not required assigned text. No manual
transcript-payload fallback or hidden-reasoning inspection was used.

There are **114 new items: eleven highest, three high and 100 other**. Of these, 108 have source-confirmed narrow
defects or complete conditional mechanisms; six remain **unverified after investigation**. Those six concern width-table
history restoration, physical headroom in snapshot-memory tests, incidental directory replacement during shutdown,
placeholder-test re-adoption timing, hyperlink identity collisions, and the replacement-history test's effective false
pass. Their records preserve actual checks, missing premises, unavailable evidence and what would settle them. A
confirmed structural bound or accounting omission does not establish its separately qualified material availability
consequence.

The highest findings concern colliding interrupted starts, gap recovery changing Bash paste submission, remote control
bytes in debug traces, hidden live tmux tabs, displaced input crossing takeover, asynchronous signal authority, a test
selecting another directory's host, resize-only journal pressure, retained Delete consent, and two distinct printed-URL
target mismatches. Each keeps its configuration, source, timing and acceptance qualifications. The high findings concern
late host adoption, a retained Restart seed reply and extreme browser history numbering. No runtime damage, occurrence
rate or deployed exploitability is claimed.

Five existing records gain named callers or scope: child ownership before cleanup registration, second-create failure,
sequential session cleanup, inherited Git repository selection, and frozen grid file links after copying. All five have
source-confirmed narrow mechanisms. The grid file-link addition preserves the earlier discard's narrower classic web
scope. No existing finding is fixed, removed or triaged. Together the new and extended records represent 119 retained
concerns: 113 source-confirmed and six investigated uncertainties.

Independent exclusions remain narrow: exact accepted crash and proven older-release subsets, synchronous or same-run
tooling PID limits, captured identities and row evidence, actual whole-paste queueing, exact recovery fallbacks, source
refutations and existing queue/ledger coverage. Harness intent does not prove disposable shell work; output-task joins
do not join input pumps; pending-link guards do not cover omitted hover dependencies. The mixed input-acknowledgement
concern was later source-confirmed through Linux allocation failure and coalescing, replacing its earlier missing
reopen-producer premise. Production agent prompts remain disabled, so its record does not promote the dormant prompt
consequence to an established highest finding.

Private evidence remains under run `37478d09-7e36-409b-8efa-b13d1f793dd5`. `completion.md` and `completion.json`
preserve exact assignments, roles, model configuration, identities, actual turns, manifests, audits, replies and
stopping states. `dispositions.json`, both finding catalogs, parent notes and the explicit confidence/novelty ledgers
preserve all 1,010 reviewer-local identities and 1,989 append-only events. The 989 latest open and 21 withdrawn records
include duplicates and audit verdicts, not 1,010 bugs. Delivery establishes neither attention, understanding,
correctness nor exhaustiveness.

Recording-time main is `fadc3be725c00657383494c7045443c5a6e7acba`, with the original checkpoint still saved there. Its
queue, ledger, product specification, planned work and known bugs were unchanged; later relevant source and
implementation specification changes were checked for repairs or acceptance without expanding the reviewed range. This
was source-only: no product runtime suite, reproduction, browser/native experiment, vendor-agent turn or live-install
action ran, and no historical runtime pass was reused. Private bookkeeping helpers received separate recorder-wrapped
checks, with their same-session failure evidence retained. Repository checks cover changed Markdown, whitespace,
queue/index consistency, required fields, exact assignments and instruction pointers. This result stays in one draft PR
for separate manual merging; preparing it does not advance main.

## Review through a98147fb

Reviewed range: `d6645f771bee8ed03a66486ef8755834937d759d..a98147fb2eaaefb448473107529ada69114d7b03`, eighteen commits.
The maintainer selected this prefix, about one third of the original range's gross added lines, and explicitly requested
advancing to this endpoint. The initially fetched main was `adc23b138d8e4a5ffd58275a1b6e39449af7b73e`; commits after the
selected endpoint are outside this review.

The review is **complete** under the persistent-review protocol for that agreed scope. All 319 included individual
commit/path patches, including deleted and intermediate text, were reconstructed exactly from immutable Git history and
assigned once across 49 bounded functional groups. By explicit request, the upstream trees `vendor/alacritty_terminal/`
and `vendor/vte/` were excluded: 49 commit/path patches received no review. Farhelm's patch files, paired patch tests
and integration remained included. This intentional exclusion does not claim upstream coverage. Thirteen independent
auditors checked potentially highest exclusions, including withdrawals and prose-only candidates. All 62 mandatory
manifests have complete supported delivery audits, below 2,000 lines and 64 KiB per group. No required text remains
unread; surrounding source and coverage sections were inspected selectively.

All 62 identities used Codex `gpt-6.1-sol`, high reasoning, with at most nineteen concurrent external reviewers. Each
completed initial review, later-turn synthesis and a separate final empty discovery search on the same identity: 189
completed actual turns and 65 discovery passes. New desktop-smoke cleanup and late-output test findings received further
searches. The local state-path quoting exclusion candidate also received a second search and fresh independent audit.
Every final empty pass has an inspected work summary and resolved lead dispositions. No recording or independent-review
step remains unresolved.

There are **ten new items, all other**: contradictory legacy quickstart advice, an inherited-lock test's descriptor
collision, Linux desktop ownership missing its boot domain, literal executable-suffix normalization, desktop-smoke
ownership publication, and five terminal test-oracle or containment gaps. All ten have source-confirmed narrow defects
or conditional mechanisms; zero distinct concerns are retained as unverified after investigation. Stronger consequences
remain separately qualified: no actual identity collision, qualifying user-work loss, test-process survivor duration or
memory exhaustion was observed. The Linux development-build argument is not applied to macOS. The allocating-worker
finding concerns Farhelm's test harness, not a present upstream emulator defect.

One existing child-cleanup record gains supervisor and terminal-host fixture instances, preserving direct-child,
process-group and separately hosted-child ownership differences. This is one source-confirmed extension after semantic
consolidation. Another existing record is narrowed to SSH prerequisite admission: the reviewed manager-readiness repair
already removes that portion. No product fix or triage outcome is executed. The earlier desktop survival-oracle concern
was repaired after the selected tip by `58094288259b0c29f74ea25936d4fe006c72128f`, so it is not recorded open.

Independent exclusions remain narrow: pinned local dependency selection, recorded short-window or same-run PID reuse,
explicit detached-desktop marker and replacement policies, constructor-before-attachment ordering, retained cleanup
ownership, and operator-configured local helm state-path trust. The aggregate-budget candidate has no shipped consumer
at the selected tip; later terminal integration is outside this review and is not cleared. None of these conclusions is
a blanket subsystem-safety verdict.

Evidence remains private under run `4b58b499-b330-4a1c-841a-38eda725531a`. `completion.md` is the compact record;
`completion.json` preserves assignments, session identities, actual turns, manifests, final audits, progress and reply
pointers. `finding-events.json` and `dispositions.json` preserve all 64 reviewer-local finding identities and 173
events, including revisions, withdrawals, independent verdicts and queue mappings. The 57 latest open and seven
withdrawn identities include duplicates and audit verdicts, not 64 distinct bugs. Rejected clipped exploratory reads
earn no credit. No manual transcript fallback or hidden-reasoning inspection was used. Monitoring relied on metadata,
compact audits, findings, progress and final replies; no cybersecurity block or stuck reviewer occurred. Delivery proves
neither attention nor understanding, correctness or exhaustiveness.

Recording-time main is `b7227751f968e78005d8bccfffcf4323b21d24c5`, with the original checkpoint still saved there. Later
source and coverage changes were checked selectively for repairs or acceptance, without expanding the reviewed range.
This was source-only: no product/runtime suite, bug reproduction, browser/native experiment, vendor-agent turn or
live-install action ran, and no historical runtime pass was reused. Private bookkeeping helpers received separate
recorder-wrapped load checks. Repository validation covers changed Markdown, whitespace, queue/index consistency,
required fields, exact assignments and instruction pointers. This result stays in a draft PR for separate manual
merging; preparing it does not advance main.

## Review through d6645f77

Reviewed range: `da9d7411fd5c69255ea6d0b857a6a3aa48bd0c6c..d6645f771bee8ed03a66486ef8755834937d759d`, 224 commits. The
exclusive checkpoint and inclusive main tip were fetched and pinned, with ancestry verified. The recording-time fetch
found the same main, checkpoint and coverage sources. No later commit is claimed reviewed.

The review is **complete** under the persistent-review protocol. Every individual commit/path patch, including deleted
text and intermediate changes, was reconstructed from immutable history: 1,180 commit/path diffs assigned once across
188 bounded functional groups. Seventy-eight independent auditors checked possibly-highest exclusions and cross-group
questions, including withdrawals and candidates mentioned only in prose. All 277 mandatory manifests, including eleven
supplements, have complete supported delivery audits. Combined assignments remain below 2,000 lines and 64 KiB. No
assigned text remains unread; surrounding source and coverage sections were inspected selectively.

All 266 reviewer identities used Codex `gpt-6.1-sol`, high reasoning, with at most nineteen concurrent external
reviewers. Each completed initial review, later-turn synthesis after delivery and separate discovery on the same
identity. There were 919 attempted turns and 914 completed reviewer turns; five failed attempts receive no completion
credit. Every group ended in an inspected credible empty search. Genuinely new verified or investigated-uncertain
discoveries received another search; new local IDs for global duplicates did not inflate productive-pass counts.
Individual pass counts, new IDs, checks and empty-pass evidence remain in each reviewer's progress and actual replies.

Five automatic cybersecurity stops affected five reviewer identities. Their exact attempts, sessions and transcript
pointers remain in the private failure ledger. Later defensive source-only passes on the original identities resolved
the outstanding protocol gaps without reproducing bugs, constructing exploits or developing alternate attack routes. In
particular, the stopped token-path and initialized-container-file leads were reconciled with independently retained
global findings, then their original reviewers completed credible discovery passes. This does not retroactively credit
failed attempts or claim new independent verification from duplicate reconciliation. One optional failed turn followed
an already completed required pass. The original nineteen externally launched jobs lack separate retained CLI exit
files; their completed-turn events, final replies and delivery audits are retained. No exit code is inferred for them.

The result records **134 new items: fifteen highest, five high and 114 other**. Of those, 102 have source-confirmed
defects or complete conditional mechanisms, and 32 remain **unverified after investigation**. The highest items concern
container approval/Stop disclosure, initialized-file cleanup, configured-token and proxy credential exposure, detached
inner work, retained startup authority over replacement checkouts, critical durability and retained approvals/Resume,
stored-wrapper prompt literalness, and checkpoint-image inspection. Their configuration, recovery and contract
conditions are preserved; no runtime damage or deployed incidence is claimed. Missing harmful routes remain in lower
buckets rather than becoming security findings by implication.

Thirteen existing records gain source locations, callers or independent provenance. They cover late test saves and
creates, capture-history restoration, download wording, Muse abort pinning, Trash viewport movement, shorter rail
height, selected-menu focus contrast, overview/host-dialog admission, helper readiness and retained launcher/shortcut
uncertainties. Three extensions have source-complete conditional mechanisms; ten retain investigated uncertainty in
their additional scope. Together the new and extended records represent 147 retained concerns: 105 source-confirmed and
42 investigated-uncertain. No existing item is fixed, removed or triaged.

Independent exclusions remain narrow: exact legacy/child-report intervals and Latest-slot behavior, explicitly accepted
checkout and Trash cases, captured targets and lifecycle ownership, particular template matching/Undo decisions,
historical display and release-record policies, actual SQL durability settings, ordinary host-ID nonreuse, and shipped
runtime ownership through database drain. None is a blanket subsystem-safety verdict. Ordinary host-ID nonreuse does not
settle rollback with a preserved registry namespace; FULL/EXTRA selection does not prove Mac media durability; normal
keeper admission does not settle checkpoint inspection; named approvals and explicit IDs do not waive concealed or
understated consequences. Ambiguous coverage remains in the retained records.

Private evidence is retained under run `1e4abedb-1946-4bfb-93a4-fd2f4e241acd`. `completion.md` is the compact record;
`completion.json` preserves assignments, identities, manifests, actual turns, final audits and progress/reply pointers.
`finding-events.json` and `dispositions.json` preserve all 1,039 reviewer-local finding identities and 2,387 events,
including revisions, withdrawals, independent verdicts and parent queue mappings. The 795 latest open and 244 withdrawn
identities include duplicates and audit verdicts, not 1,039 distinct bugs. Rejected clipped packets earn no credit;
supported smaller reads supply required delivery. No manual delivery-audit fallback or hidden reasoning inspection was
used. Delivery proves neither attention nor understanding, correctness or exhaustiveness.

This was source-only. No product/runtime suite, browser/native experiment, vendor-agent turn, server or live-install
action ran, and no historical runtime pass was reused. Private bookkeeping helpers were checked separately through the
test recorder. Repository validation covers changed Markdown, whitespace, queue/index consistency, required fields,
bounded exact assignments and instruction pointers. This checkpoint proposal stays in a draft PR for separate manual
merging; preparing it does not advance main.

## Review through da9d7411

Reviewed range: `d64ae3a81547729100529d210d3ea50434ff933d..da9d7411fd5c69255ea6d0b857a6a3aa48bd0c6c`, 26 commits. The
exclusive checkpoint and inclusive main tip were fetched and pinned, with ancestry verified. Recording-time fetches
found the same main and checkpoint. No later commit is claimed reviewed.

The review is **complete** under the persistent-review protocol. All 134 individual commit/path patches, including
intermediate changes and deleted text, were reconstructed exactly from 135 immutable parts and assigned once across 15
bounded functional groups. Three independent auditors checked potentially highest exclusions, including withdrawn and
prose-only candidates. Every combined mandatory assignment remained below 2,000 lines and 64 KiB. Surrounding source and
coverage sections were inspected selectively; no assigned patch text remains unread.

All 18 reviewer identities used Codex `gpt-6-astra`, high reasoning, and completed initial review, later-turn synthesis
and separate discovery on the same identities. There were 62 actual turns and 24 discovery passes. Three productive
discovery passes received further searches: the refusal-fixture issue, target-hover directionality and focused tunnel
Allow concern. Every group ended with an inspected, credible empty search. Late cross-group exclusions received
independent source checks and renewed discovery. No recording or independent-exclusion step remains unresolved.

Five new records are retained, all **other**. One is source-confirmed: a folder-dropdown test's mock refusal omits the
build stamp and puts its later assertions into version-mismatch mode. No actual test failure or false pass is claimed.
Four remain **unverified after investigation**: notices becoming unreachable in an extremely short launcher; a delayed
launch using choices different from those shown; the target hover grouping ordinary right-to-left host/folder text
differently; and repeated/composing Enter reaching the focused Allow tunnels button without a fresh affirmative action.
Each record preserves its source basis, investigation, missing native or producer premise and possible coverage. No
security or user-work-loss route was established. No existing item is extended or removed.

Independent exclusions remain narrow: captured answer tokens and destructive preconditions, explicitly accepted
single-Trash click-time identity, ordinary template buttons, simulated capture backends, bodyless uninstall planning,
Undo restoring values rather than execution authority, Custom flags clearing across agents, preview revision checks,
named-conversation refusal before managed retry, historical trust stripping and separate Command assertions.
Cancel-first focus and guarded container Enter do not settle the retained directly focused Allow concern.
Reachable-scrolling acceptance does not settle unreachable content. These are not blanket subsystem-safety verdicts.

Private evidence is retained under run `2b7a8eaf-c4e9-42ab-be93-1acf29106132`. `completion.md` is the compact record;
`completion.json` preserves assignments, manifests, exact session identities, actual turns, replies, progress and final
delivery audits. `finding-events.json` and `dispositions.json` retain all 112 reviewer-local finding identities and
their histories, independent verdicts and queue mappings. The 106 latest open and six withdrawn identities include
duplicates and audit verdicts, not 112 distinct bugs. All 26 mandatory manifests have complete delivery evidence.
Rejected clipped reads earned no credit. One reviewer initially wrapped its packets and received zero delivery credit;
the same identity reread supported raw packets before synthesis. Another initially omitted immediate log appends for
prose candidates; its truthful delayed records and independent audits preserve them. No manual transcript fallback was
used. Delivery proves neither attention nor understanding, correctness or exhaustiveness.

This was source-only. No product/runtime suite, browser/native experiment, vendor-agent turn or live-installation action
ran, and no historical runtime pass was reused. Validation covers changed Markdown, whitespace, queue/index consistency,
record fields, exact patch assignment and instruction pointers; the pointer check retains two unrelated existing
warnings. No fixes, triage decisions or plan actions were executed. This checkpoint proposal stays in a draft PR for
separate manual merging; writing it does not advance main.

## Review through d64ae3a8

Reviewed range: `9b19f8d754bf7658761ef246cfda0ea8397f4f21..d64ae3a81547729100529d210d3ea50434ff933d`, eleven commits.
The exclusive checkpoint and inclusive main tip were fetched and pinned, with ancestry verified. The recording-time
fetch found the same main, checkpoint and coverage sources. No later commit is claimed reviewed.

The review is **complete** under the persistent-review protocol. All 67 individual commit/path patches, including
intermediate changes and deleted text, were assigned once across eight bounded functional groups and reconstructed
exactly from Git. Two fresh independent auditors checked potentially highest exclusions, including withdrawn and
prose-only candidates. Each assignment remained below 2,000 lines and 64 KiB. Surrounding source and specification
context were inspected selectively; no assigned patch text remains unread.

All ten reviewer identities used Codex `gpt-6-astra`, high reasoning. Each completed initial review, later-turn
synthesis and a separate credible final empty discovery search on the same identity: 30 actual turns, ten synthesis
turns and ten discovery passes. Final discovery produced no new verified or investigated-uncertain findings. No
recording or independent-exclusion step remains unresolved.

Seven new records are retained, all **other**. Six have source-established defects or conditional mechanisms:
interrupted Close all, narrowed confirmation buttons, request cards covering tunnel controls, obsolete plan-question
deferrals, stale answers consuming replacement questions, and delayed block handling. The seventh, a floating tunnel
error covering approval facts, remains **unverified after investigation** as a harmful approval path. Native overlap and
hit testing were not measured. The confirmed stale-answer mutation also retains its unestablished downstream
authorization harm; executor instructions are not mechanical enforcement. These stronger consequences are not counted as
separate defects. Possible specification or operational-artifact coverage remains explicit where ambiguous. No new
security or user-work loss route was established, and no existing record is extended or removed.

Independent exclusions remain narrow: shared render-bound action callbacks and stable session identity, captured
listener IDs checked against their session, and closed-literal visual fixture HTML. The native Delete paint-order
concern is an exact duplicate of an existing investigated uncertainty, which remains open. Failed-command report
accounting matches the explicit operational-artifact discard. None of these dispositions is a blanket subsystem-safety
verdict.

Private evidence is retained under run `6b8af8f0-1a32-459b-89e9-6cea539af957`. `completion.md` is the compact record;
`completion.json` preserves assignments, manifests, session identities, actual turns, replies, progress and delivery
audits. `finding-events.json` and `dispositions.json` retain all sixteen reviewer-local finding identities and their
revisions/withdrawals, independent verdicts and queue mappings. Ten latest open and six withdrawn identities include
duplicates and audit verdicts, not sixteen distinct bugs. Rejected clipped reads earned no credit; complete supported
packets supply all mandatory delivery. No manual transcript fallback was needed. Delivery proves neither attention nor
understanding, correctness or exhaustiveness.

This was source-only. No product/runtime suite, browser/native experiment, vendor-agent turn or live-installation action
ran, and no historical runtime pass was reused. Version-matched dependency source was inspected statically. Validation
covers changed Markdown, whitespace, queue/index consistency, record fields, exact patch assignment and instruction
pointers. No fixes, triage decisions or plan actions were executed. This checkpoint proposal stays in a draft PR for
separate manual merging; writing it does not advance main.

## Review through 9b19f8d7

Reviewed range: `98bb15850f5f5ba1df6ed66873338261c45ff948..9b19f8d754bf7658761ef246cfda0ea8397f4f21`, nine commits. The
exclusive checkpoint and inclusive main tip were fetched and pinned, with ancestry verified. A final recording-time
fetch found the same main, checkpoint and coverage sources; no later commit is claimed reviewed.

The review is **complete** under the persistent-review protocol. All 127 individual commit/path diffs, reconstructed
exactly from 130 immutable patch parts, were assigned once across 20 bounded functional groups. Two fresh independent
auditors checked potentially highest exclusions, including withdrawn and prose-only candidates. Every required group
remained below 2,000 lines and 64 KiB, including the second auditor's additional candidate inventory. Surrounding source
and specification context were inspected selectively; no assigned patch text remains unread.

All 22 original reviewer identities completed initial review, later-turn synthesis and a separate credible final empty
discovery search: 70 actual turns, including 22 synthesis turns and 24 discovery passes. A new narrow-sidebar test issue
found in discovery received another search. Targeted framework clarification of Remove retirement was followed by
another empty search. No recording or independent-exclusion step remains unresolved. Five concerns are retained as
unverified after source investigation; that disposition does not claim their suspected runtime consequences occurred.

There are twelve new queue records, all **other**: seven source-confirmed issues and five investigated uncertainties.
The source issues concern warning wrapping, repeated host-menu keyboard navigation, a blocked visual capture and four
test-oracle gaps. Uncertainties concern very short host-rail reachability, another client's completed-only retry leaving
a warning, an omitted test-preference restoration's effective impact, desktop Remove retirement and a separate native
confirmation-paint ordering lead. The last is adjacent pre-existing code, with no established in-range regression or
unseen destructive activation. No new security or user-work-loss route was established. Two existing test-cleanup and
late-save records gain the Hosts-panel sort instances; they are extensions rather than new queue items.

Independent exclusions remain precise: text-only host tooltips and named character escaping, numeric width storage, sort
menus below destination disclosures, filtered replies lacking absence authority, captured destructive-answer
identities/tokens/preconditions, visibility separate from operation targets, and setup/uninstall modal siblings outside
concealed management fragments. Fleet Update-all's click-time eligibility follows its exact accepted specification.
Version-matched Dioxus dispatch source refutes the alleged retained older Rust callback; both its original claim and the
auditor's corrected verdict remain preserved. This is not a blanket safety verdict for those subsystems.

Private evidence is retained under run `bfd30ff4-8bd3-46a2-9101-56314a921992`. `completion.md` is the compact record;
`completion.json` preserves assignments, manifests, exact session identities, actual turns, replies and audits.
`finding-events.json` and `dispositions.json` preserve all 57 reviewer-local finding IDs and their
revisions/withdrawals, independent verdicts and queue mappings. The 26 latest open and 31 withdrawn identities include
duplicates and audit verdicts, not 57 distinct bugs. Reviewers used Codex `gpt-6.1-sol`, high reasoning, with at most 19
concurrent children. Rejected clipped reads earned no credit; complete supported packets supply all mandatory delivery.
The supplemental candidate text has separate complete delivery audits. No manual transcript fallback was needed.
Delivery proves neither attention nor understanding, correctness or exhaustiveness.

This was source-only. No product/runtime suite, browser/native experiment, vendor-agent turn or live-installation action
ran, and no historical runtime result was reused. Version-matched dependency source was checked statically. Validation
covers changed Markdown, whitespace, queue/index consistency, record fields, complete patch assignment and instruction
pointers; the pointer checker retains two unrelated existing warnings. No fixes, triage decisions or plan actions were
executed. This checkpoint proposal stays in a draft PR for separate manual merging; writing it does not advance main.

## Review through 98bb1585

Reviewed range: `a2c2f8861418f8222eca096c797b9f31585ecc1a..98bb15850f5f5ba1df6ed66873338261c45ff948`, 53 commits. The
saved exclusive base and inclusive main tip were fetched and pinned, with ancestry verified. This review starts after
the explicitly advanced marker; it does not resume or claim completion of the earlier 735-commit review.

The review is **complete** under the persistent-review protocol. Every individual commit patch, including intermediate
changes, deleted text, plans, reports and bookkeeping, was assigned to 50 bounded functional groups. The immutable
inventory reconstructs all 330 patch parts and 321 commit/path diffs exactly from Git. Eleven fresh auditors checked
possibly-highest exclusions and cross-group questions. Each required assignment stayed within 2,000 lines and 64 KiB;
supplemental auditor inputs have separate complete delivery audits. Surrounding source and coverage sections were read
selectively. No assigned patch text remains unread, and no recording or independent-exclusion step remains unresolved.

All 61 reviewer identities completed initial review, later synthesis and a credible final empty discovery search on the
same identities: 188 actual turns, including 63 synthesis turns and 64 discovery passes. The effort-catalog focus issue
was verified in discovery and received another search. Two auditors received further source clarification and separate
final searches. In particular, the backup-substitution and smoke child-survival allegations were disposed as unsupported
after focused producer/lifetime checks; missing universal absence proof is not presented as an unfinished investigation.
That disposition neither proves arbitrary interference impossible nor weakens the applicable preservation contracts.

There are nine new queue items, all `other`: four contrast problems, conditional link-refusal occlusion, catalog-arrival
focus loss, a delayed cross-page appearance notification, and two conditional trust/capture contract conflicts. The last
two retain their missing ordinary-producer or failure premises and ambiguous accepted-behavior coverage; they are not
claims of observed unauthorized trust or wrong-conversation continuation. One existing cleanup item gains the chrome
test's confirmation-preference instance, including its unestablished incoming-true contamination premise. No product
fixes, triage outcomes or existing-item removals are part of this result.

Independent exclusions remain narrow: exact historical installer decisions, occupied preservation names, the already
queued credential-origin issue, recorded same-run desktop PID reuse, template-selection and lost-reply exceptions,
repaired warning/hidden-control paths, captured host targets, canonical launch admission, fixed harnesses, generation
fences, and ordinary legacy-trash protection. Ambiguous whole-finding exclusions were recorded for triage. No generic
filesystem or same-account acceptance is treated as a blanket subsystem-safety verdict.

Evidence remains private under run `47edc805-f43c-4ef2-abb1-0bba27a41c2f/review-98bb1585`. `completion.md` is the
compact record; `completion.json` retains assignments, manifests, session identities, actual turns, audits, synthesis
and search passes, parent judgments and actual final replies. `dispositions.json` preserves all 83 reviewer-local
finding identities and their revisions/withdrawals, with nine new records and one extension after semantic
reconciliation. The 39 latest open and 44 withdrawn identities include audit verdicts and duplicates, not 83 distinct
bugs. Reviewers used Codex `gpt-6.1-sol`, high reasoning, with at most 19 concurrent children. Rejected clipped reads
earned no credit; smaller supported rereads supplied the mandatory text. Delivery proves neither attention,
understanding, correctness nor exhaustiveness.

Recording-time main remains the pinned tip, with unchanged checkpoint and coverage sources at the final fetch. No later
commit is claimed reviewed. This was source-only: no product/runtime, browser, native Mac, vendor-agent or
filesystem-fault test or reproduction ran, and no historical runtime pass was reused. Validation checks changed
Markdown, whitespace, queue/index consistency, required fields, exact assignments and instruction pointers. This
checkpoint proposal stays in a draft PR for separate manual merging; it has not advanced main merely by being written.

## Explicit checkpoint advance through a2c2f886

On 2026-10-27 the maintainer explicitly requested advancing the marker to the previous review session's pinned tip,
`a2c2f8861418f8222eca096c797b9f31585ecc1a`, and merging that advance. The next trailing review starts after that commit.
This is an authorized checkpoint advance despite an incomplete review, not a claim that the unresolved investigations
below completed. No additional review was performed for this advance, and no later commit is claimed reviewed.

The previous result, merged in PR #2734, recorded findings and complete mandatory patch delivery but left 90 reviewer
identities incomplete on source or causal premises. Its findings, uncertainty and retained evidence remain as recorded.
The historical notes below describe the checkpoint status when those results were written; they do not undo this
explicit advance.

## Incomplete review toward a2c2f886

Pinned range: `5c6e49937b1e779be2a5445059637aadf3757356..a2c2f8861418f8222eca096c797b9f31585ecc1a`, 735 commits. The
review is **incomplete**. `Last reviewed commit` remains unchanged; merging this result does not advance it.

The first 661 commits explicitly reuse private run `ef6e18fa-8ac0-4850-a557-d59b8af5efb9` and its referenced earlier
runs. All 2,908 prior individual patch parts were compared exactly with immutable Git history, and all 704 original
reviewer identities received fresh successful delivery audits. Their semantic completion remains 648 complete and 56
incomplete. Previously completed identities did not perform new searches, and existing source gaps remain open.

The additional 74 commits contain 400 patch parts covering 379 commit/path pairs, assigned to 99 bounded functional
groups. Seventeen fresh auditors inspect independent exclusions and cross-group source questions. The combined
inventories account for all 3,308 patch parts and 3,224 individual commit/path diffs, including intermediate changes and
deleted text. Mandatory groups remain within 2,000 lines and 64 KiB, including the complete 735-commit list.
Supplemental auditor inputs have separate complete delivery audits. Surrounding source and coverage sections were read
selectively.

All mandatory delivery is verified, but 34 new identities stop on substantive source or causal gaps:

- Installation/version-lock investigations lack a supported same-name executable replacement and harmful downstream
  caller, or a supported current-executable failure/rename premise. Ordinary reinstall does not supply those histories.
- Private real-folder substitution, inode-only legacy approval, mounted descendants, compatibility-folder replacement
  and fallback parent replacement lack their supported incidental producer, topology, admitted overlap or harmful route.
  Stable-symlink and held-root refutations remain narrow. Backup persistence and moved-app cleanup lack supported
  filesystem crash histories; historical shell durability also lacks authoritative utility/filesystem guarantees.
- Skipped-stage resurrection lacks a successful-uninstall, later-recognition and stale-updater history. The ordinary
  recognized/readable-stage route is repaired before this tip. Identical legacy expectation tuples and leading-hyphen
  CLI expectations retain separate missing updater/deployment premises. Malformed removing-record and older retry
  histories remain private unresolved leads.
- GUI investigations lack complete compatible late-write/delete, native eval/input/property-publication,
  authenticated-remount/seed or failure/teardown schedules. No additional affirmative queue finding was established by
  those empty logs. A distinct trust-question recurrence without an accepted reset snapshot also remains unestablished.
- The terminal-width leads lack concrete entries from the shipped compressed Unicode tables; neighboring parity and
  byte-buffer producer questions remain unresolved. Static pinned tmux source narrows those claims without proving a
  rendered failure.
- Claude failed-Restart pin clearing and unread parent-report displacement lack an ordinary hooked, unmarked nested
  reporter and complete consequential ordering. Oversized Stop rejection additionally lacks vendor payload/truncation
  and distinct needed-tracking premises. Stored-capture continuation has explicit partial acceptance. The refusal
  diagnostic lacks a compatible serving missing-identity or stale-row producer.
- Hidden-trash planning does not prescribe the successful skip result and new-name-only lookup needed for the alleged
  loss of tracking. Existing error results preserve records; no implementation regression is inferred from the plan.

These are missing premises, not skipped patches or merely unknown occurrence rates. Affected groups stop under the
stuck-investigation rule; nominal empty searches are not used to claim completion. Other groups completed inspected
later synthesis and separate credible empty discovery on their original identities. Verified new discoveries received
another search. Fresh auditors checked possibly-highest exclusions, including withdrawals and candidates mentioned only
in prose. Their agreements remain limited to the exact source mechanisms, decisions and partial coverage.

There are 34 new queue records: two highest, four high and 28 other. The highest items concern successful historical
rebuild deleting a foreign app that arrived after inspection, and public Terminal-command publication overwriting a late
foreign file. Both conditional source routes are established; actual occurrence and loss were not measured. The four
high items concern historical directory-destination false success, historical reuse of an already damaged program,
historical pruning of a live custom-state supervisor's needed executable, and automatic historical installation
overwriting a later Terminal choice. Their deployment and damaged-input assumptions remain explicit. The other items
include confirmed test-oracle and documentation conflicts alongside conditional source leads; stronger consequences are
not promoted without their missing route.

Three existing items are extended. The Claude abort-pin record now includes shipped reset, definitive-abort and fresh
report-anchoring evidence, preserving its missing nested-producer premise. The failed-response settings item gains
forwarded-save and unfenced-retry instances; version-matched Playwright 1.64 source establishes response, poll and
cleanup boundaries, while adverse scheduling remains unmeasured. Installer recovery advice gains the new marking-failure
and interruption case; the executable refusal remains accepted. No existing finding is fixed or triaged.

Evidence remains private under run `2ebdbeb7-c7fd-4154-9de5-6f1acd34683e`. `completion.md` is the compact record;
`completion.json` retains assignments, manifests, session identities, actual attempts and turns, audits, synthesis and
discovery passes, and exact stop reasons. `dispositions.json` preserves every original finding event, withdrawal,
retained mapping, scoped independent agreement and final-reply candidate reference, with explicit prior evidence reuse.
Each reviewer retains its append-only log, progress and actual replies. Reviewers used Codex `gpt-6.1-sol`, high
reasoning, with at most 19 concurrent children. Across reused and new evidence there are 820 distinct identities: 631
primary groups and 189 auditors. Of these, 730 meet the protocol and 90 remain incomplete. The new continuation has 82
complete and 34 incomplete identities, none pending, with 338 completed actual turns, including 125 synthesis turns and
97 discovery passes. Its logs contain 188 reviewer-local identities: 133 latest open and 55 withdrawn, including audit
verdicts and duplicates. These are not counts of distinct open bugs.

Nineteen attempts were interrupted when the parent's queue runner encountered a file-renaming race. Their exits were not
retained, so they earn no completed-turn credit. Exact recovery mappings preserve artifacts and continue the same
reviewer identities. The runner then serializes each identity's jobs. Rejected clipped packets remain in historical
audits, with complete smaller rereads supplying the missing delivery. Private bookkeeping-script failures remain
recorded; neither is a product test failure. Delivery establishes neither attention nor understanding, correctness or
exhaustiveness.

Recording-time main remains the pinned tip `a2c2f8861418f8222eca096c797b9f31585ecc1a`; a final fetch reported no
changes. The clean working copy was already based there. The checkpoint, queue, filters and coverage sources are
unchanged from the pinned versions. No later commit is claimed reviewed. Scope is unfiltered: bookkeeping-only commits
are reviewed as well as product changes; the queue filters apply to findings rather than excluding commits.

This review is source-only. No product/runtime, browser, native Mac, vendor-agent or filesystem-fault test or
reproduction ran, and no historical runtime pass was reused as current evidence. Published historical installer bytes
and version-matched dependency sources were checked statically; no downloaded installer was executed. No live
installation, plan, TODO, FLAKES, known-flakes or triage record changed. This result changes queue records, their index
and this incomplete-review note. Validation covers changed Markdown, whitespace, queue/index consistency, required
fields, bounded assignments and instruction pointers. Its PR stays a draft for separate manual review and merging.

## Incomplete review toward 463cac15

Pinned range: `5c6e49937b1e779be2a5445059637aadf3757356..463cac1528b5c5e259404975380d321a3fff0412`, 661 commits. The
review is **incomplete**. `Last reviewed commit` remains unchanged; merging this result does not advance it.

The first 341 commits explicitly reuse private run `4fae501c-3686-4822-aa6c-037266637632` and its referenced earlier
runs. All 1,551 prior individual commit/file patch parts were compared exactly with immutable Git history, and all 305
mandatory delivery audits were rerun successfully. The 293 previously completed identities did not perform new searches.
Twelve incomplete identities continued on their original threads. Exact newer decisions settle the old selector,
permanent-answer Cancel and loading-Cancel recording blockers without proving their disputed input routes impossible.
The pending-mint cleanup investigation now establishes an additional instance; the startup-whitespace investigation adds
no new queue instance after inspecting the identified Rust formatting tables.

The additional 320 commits contain 1,357 patch parts assigned to 318 bounded functional groups. Together the inventories
account for all 2,908 individual patch parts, including intermediate changes and deleted text. Mandatory manifests stay
within 2,000 lines and 64 KiB; new groups include the complete 661-commit list, and reused manifests retain their
original scope versions. Surrounding source and coverage sections were inspected selectively. Complete mandatory
delivery does not close these substantive source or causal gaps:

- Launcher source supersession still lacks a complete shipped input sequence and harmful admitted action after redraw.
  The earlier high duplicate-launch claim was withdrawn after tracing server reconciliation; the remaining single
  uncertainty marker concern lacks a compatible pre-admission ordering sequence.
- Restart with retains an edited conversation after source reseeding, but a shipped post-edit source-switch action and
  harmful resulting restart remain unestablished. The older Clone/Replace disposition does not cover this new surface.
- Trash alias publication can bypass movement detection, but supported font, viewport and scroll geometry transferring
  an enabled Delete under the old pointer remains unestablished. Narrow outage-card reachability has a separate sizing
  and geometry gap.
- Uninstall's post-scan mount change, newline-transformed identity and stopped-supervisor/live-tmux concerns lack their
  respective supported topology, complete guard-defeating layout or systemd/session history. Stable-layout repairs do
  not settle those remainders. The older unrelated-filesystem removal allegation also lacks a supported history.
- Older direct-Bun OMP, Bun option-value classification and wholly renamed Grok concerns lack supported vendor parsing,
  reporter or ancestry premises. The repeated SSH-marker parser concern lacks the incidental unrelated stanza and
  stale-selection history needed for configuration loss.
- A retained shortcut sequence after authentication/build remount lacks a compatible surviving execution gesture;
  ordinary credential input cancels or consumes arming. A retained refusal weakening Restart's Delete protection lacks a
  compatible supported validation-failure trigger.
- Legacy local-page rebinding lacks supported browser admission and an actual confidential served page. Omitted IPv6
  forms lack a supported route from their public classification to a local resource. No payload or translator was
  invented to fill those gaps.
- Surviving-tab startup adoption and alternative live-clone-pane protection lack ordinary supported producers. Equal
  schema-number concerns lack a concrete incompatible migration pair and harmful decoder route; whole-record removal
  remains a separate disposition ambiguity.
- Hidden-Unicode removal-copy warnings have an unresolved contract and harmful-paste premise. The native release-test
  app binding lacks exact provider-version launch-on-missing semantics. Claude's future capture plan has unresolved
  vendor callback ordering and native unmarked Stop prerequisites; its abort-related pin concern remains conditional.
- The earlier retained-menu publication and complete-row font-metric leads remain unresolved. Other stopped private
  leads concern same-row deferred dismissal, host-dialog deferred close and cached-document gesture preservation. They
  produced no independently actionable queue defect; their empty logs are not clean verdicts.

These are missing premises rather than skipped patches or merely unmeasured occurrence rates. Affected groups stop under
the stuck-investigation rule. Nominal empty searches are not used to claim completion. Other progressing groups received
later synthesis and separate discovery on the same identities; verified new findings received another search. Fresh
auditors checked possibly-highest proposed exclusions, including withdrawals and candidates mentioned only in prose.
Agreements remain limited to their exact source mechanisms, decisions and partial coverage. Ambiguous whole exclusions
remain recorded.

There are 70 new queue records: seven highest, three high and 60 other. These are records for triage, with conditional
mechanisms and unresolved leads distinguished in each file. The highest records concern live template Delete targets, an
undisclosed permanent Delete after Retry, lost-reply deletion without Undo, a concealed session Delete warning, custom
browser-origin credential reuse, replacement-folder workspace trust and a successful named restart retaining the
previous conversation. Their inputs, scope and recovery limits remain explicit; no reproduction or loss-frequency
measurement was performed. The high records concern older development archive displacement and two conditional
development-build authentication gaps. Maintainer-tooling harm is not promoted to catastrophic harm.

Three existing items are extended. Catalog cleanup gains the destination-authority test's pending-mint interval:
version-matched Playwright 1.64 source establishes live renderer work for a failure screenshot after route removal and
before fixture disposal. No successful allocation or adverse schedule was measured. The size-decision item corrects its
mixed-spelling plan/report attribution and adds approximate-size cases, preserving later approvals and authorization
uncertainty. The baseline-flake item adds committed template, host-action and sidebar Replace observations, retaining
the distinction between historical omission and the later pointer-race repair. Private runtime evidence and maintainer
conversations were not authenticated. No FLAKES, TODO, known-flakes or triage entry was changed.

Evidence remains private under run `ef6e18fa-8ac0-4850-a557-d59b8af5efb9`. `completion.md` is the compact record;
`completion.json` retains stable assignments, manifests, session identities, actual turn and attempt counts, delivery
audits, synthesis/discovery passes and exact stop reasons. `dispositions.json` preserves finding revisions and
withdrawals, queue mappings, scoped independent evidence and final-reply candidate references, including the reused
dispositions. Every group retains its append-only findings, progress, actual replies and audits. Reviewers used Codex
`gpt-6.1-sol`, high reasoning, with at most 19 concurrent children. Across reused and new evidence there are 704
distinct identities: 532 primary groups and 172 auditors. Of these, 648 meet the protocol and 56 remain incomplete. The
current continuation has 318 new primary groups, 81 fresh auditors and 12 resumed identities; 355 of those 411 groups
complete and 56 remain incomplete, with none pending. It contains 1,238 completed actual turns, including 438 synthesis
turns and 401 discovery passes. Current logs preserve 621 reviewer-local finding identities: 279 latest open and 342
withdrawn, including audit verdicts and duplicates; those raw counts are not counts of distinct open bugs.

Failed and superseded attempts remain preserved; a concurrent-resume writer conflict completed no reviewer turn and was
retried on the same identity after the writer ended. A separate interrupted discovery exited zero without a final reply
or completed turn; it earned no completion credit and finished on the same identity in a later pass. Delivery
establishes neither attention nor understanding, correctness or exhaustiveness.

Recording-time main is `11ce27e971f0892fe6d3e1840a1ca8a2b9bb42d4`. Its checkpoint, queue, filters, known bugs and ledger
were unchanged from the pinned tip. Later specification, plan and relevant source changes were checked selectively for
recording coverage. In particular, later commit `9a82acb9b536ed471027eb4d455f6063b9cb7074` repairs the proposed
failed-settings rollback baseline, so that concern is not recorded open. Generic UI redesign plans do not explicitly
remove the retained causes. The working copy moved to recording-time main before writing these records. Later commits
are outside the review and are not claimed reviewed.

The user explicitly prohibited bug reproduction. Reviewer prompts preserve that constraint: source inspection only; no
product/runtime tests, browser or vendor launches, servers, SSH, filesystem/process experiments or live-installation
actions. No such action ran, and no historical runtime result was reused as a current pass. The result changes only
queue records, their index and this incomplete-review note. Validation covers changed Markdown, whitespace, queue/index
consistency, required fields, bounded assignments and instruction pointers. The PR stays a draft for separate manual
review and merging; no fixes, triage or checkpoint advancement are proposed.

## Incomplete review toward 616d79f4

Pinned range: `5c6e49937b1e779be2a5445059637aadf3757356..616d79f45d6a1d817833291429d144a5c686bb4b`, 341 commits. The
review is **incomplete**. `Last reviewed commit` remains unchanged; merging this result does not advance it.

The first 258 commits explicitly reuse private run `30f46c42-a021-475f-96a8-eac06930471b` and its earlier run
`a7b93df6-ca17-4bff-8608-f443575ae5e6`. All 1,221 prior individual patch parts were compared with immutable Git history,
and all 213 delivery audits were rerun successfully. The 207 completed prior reviewer identities did not perform new
searches. Six incomplete identities continued on their original threads. New recorded decisions settle five of those
historical blockers; the sixth has a distinct same-opening Cancel lead below.

The additional 83 commits contain 330 patch parts assigned exactly once to 75 new bounded functional groups. Across both
inventories, all 1,551 individual commit/file patch parts are assigned, including intermediate changes and deleted text.
Mandatory groups remain within 2,000 lines and 64 KiB, including the complete commit list. Surrounding source and
coverage sections were inspected selectively, not exhaustively across the repository.

Twelve reviewer identities stop on these substantive source or causal gaps:

- Resumed `legacy-g125` and fresh `a010`: the same-opening permanent Replace answer can leave a Cancel callback able to
  clear admitted recovery identity. Locked framework source establishes the bridge/render boundary, but not trusted
  native Cancel delivery before the disabled edit. Partial creation could duplicate a replacement; work-loss impact is
  unproved. The old cross-opening ledger disposition does not cover this trigger.
- `g027`, `g041`, `g042` and `a012`: source reseeding retains a conversation selector, but no accessible shipped
  source-opening action after editing was established through modal barriers. Direct owner tests prove retention, not
  reachability. Narrow ordinary-route withdrawals do not settle the full conditional lead.
- `a017`: loading Cancel lacks the ordinary operation guard, but no shipped input/render route delivering it after
  admission was established. This removes a launcher rather than clearing the permanent-answer question's key, so it is
  a separate lead. Harmful duplication also remains unproved.
- `g060`: no shipped summary publication retaining the open template-number menu was established. `g066`: no supported
  font/glyph example established a complete untracked row-height change. Neither empty finding log means a clean review.
- `g036`: pre-POST key minting can still be pending at cleanup, but the exact Playwright route-removal-to-page-disposal
  ordering remains unestablished. Unlike the confirmed neighboring tests, this cleanup has no subsequent await providing
  a live-form interval. No additional verified cleanup instance is claimed.
- `g073`: manual startup advice visually collapses repeated path spaces; clipboard serialization and a supported harmful
  alternate-installation chain remain unestablished. The existing whitespace record retains the confirmed presentation
  mismatch and stronger conditional concern separately.
- `a001`: a custom-command disappearance route to unchecked termination of a still-active supervisor is established and
  extends the existing offline-uninstall item. The separate allegation of deleting unrelated filesystem work through an
  omitted binary check still lacks a supported history.

These groups have complete mandatory text delivery. Their gaps are substantive premises, not skipped patches or merely
unmeasured frequency. They stop under the stuck-investigation rule; nominal empty searches were not used to claim
completion. Other progressing groups finished later synthesis and separate credible empty discovery on their original
identities. Verified new discoveries received further searches. The final ledger distinguishes newly verified findings
from duplicates, refutations and the unresolved Cancel discovery.

There are 12 new queue records: eight provisionally highest, zero high and four other. The highest records concern two
conditional home-alias uninstall layouts, two shortcut-indication/dispatch mismatches, the permanent-answer Cancel lead,
retained conversation selector, loading Cancel lead, and a desktop recovery menu displaced by header wrapping. The
configured uninstall and shortcut mechanisms are source-established, but actual loss, harmful admitted template
configuration and consequential reliance remain unproved. Support scope and failed-save acceptance remain ambiguous. The
three source-incomplete launcher leads are not promoted into verified reachable defects by their conservative buckets.

The desktop recovery schedule was resolved using locked Dioxus 0.7.10 and reqwest 0.13.5 source: native recovery can
replace Err before equally ranked dirty rows rerender, retaining menu coordinates while the count heading changes. An
independent auditor could not approve whole-finding exclusion as a rare visual glitch because Stop has no second naming
confirmation. Actual wrapping and mistaken activation remain unmeasured. An intermediate local-remedy placement omission
was independently verified repaired by later commit `2f83c53ed5d3cab2637b847e9a788473e42e87eb`; its historical defect
and unresolved harmful-reliance interpretation remain in the private dispositions, without a new current-tip record.

The four other records concern a bypassed maintainer size-decision gate, a subscription-test oracle that masks missing
observers, repeated prefix work even with popovers closed, and failed held-reply cleanup blocking shared test-state
restoration. Material supported-scale latency is unmeasured; malicious-host native availability acceptance is kept
separate from ambiguous browser scope. No production subscription omission, catastrophic tooling harm or runtime fixture
escape was demonstrated.

Eleven existing items are extended or corrected. Additional evidence concerns baseline-flake bookkeeping, local
picker/triage-page trust, inherited Goose nonces, Grok's explicit no-change-on-refusal contract, tmux scope termination,
the stale retry takeover, macOS tunnel evidence, raw uninstall-path copying, pending-mint test cleanup, manual startup
whitespace, and offline uninstall. Stronger old claims were corrected rather than left definite beside new caveats.
Ordinary successful uninstall rejects line feeds/Cc controls before ForgetHost, while independent other-window removal
can expose an owed notice after failure. The takeover transaction still admits advanced generations, but active Restart
is locked and unpublished Restart-with failure alone does not prove loss of a newly stored launch.

Fresh auditors checked possibly-highest proposed exclusions, including withdrawn candidates and prose-only hypotheses.
Their agreements cover exact recorded decisions, source equivalence, matching-key/installation/opening admission,
generation-fenced refusal rollback, private launch-artifact retention, scoped marker payloads and raw-versus-displayed
identity separation. They do not establish general subsystem safety. Ambiguous exclusions remain recorded with their
possible coverage. No finding was fixed or triaged.

Reviewers used Codex `gpt-6.1-sol`, high reasoning, with at most 19 concurrent children. Across reused and new evidence
there are 305 distinct identities: 214 primary groups and 91 independent auditors. Of these, 293 meet the protocol and
12 remain incomplete. The current continuation has 75 new primary groups, 17 fresh auditors and six resumed identities.
The two affected delivery audits (`g007`, `g030`) encountered unsupported `function_call` records. The user explicitly
authorized targeted manual inspection; actual delivered output was matched to pinned text, preserving the original
failed helper audits. The helper was neither changed nor bypassed by sanitized transcripts. Other audits succeeded
through the launcher; incomplete packet audits, including a supplemental report's final provenance line, were repaired
on the same reviewer identities.

Evidence remains private under run `4fae501c-3686-4822-aa6c-037266637632`. `completion.md` is the compact record;
`completion.json` contains stable assignments, manifests, identities, actual turn/attempt counts, synthesis/discovery
passes, audit references and stop reasons. `dispositions.json` preserves latest finding identities, revision/withdrawal
history, retained records, exact scoped exclusion evidence and candidates from delivered final replies, with references
to both prior disposition sets. Each group retains its append-only findings, progress, reports and audits. Supplemental
auditor inputs have separate delivery audits. Delivery proves neither attention nor understanding, correctness or
exhaustiveness.

Recording-time main is `4fe949f08db9ad6824d864a318eec8e1e9fadaad`, one later plan-report commit. Its checkpoint, queue,
specifications, Planned bucket, known bugs and ledger were unchanged from the pinned tip. The clean working copy moved
to that main before recording. A later fetch found the same main and checkpoint. Later commits are outside this review
and are not claimed reviewed.

This continuation was source-only. No product runtime, browser, native Mac, vendor-agent or filesystem-fault test ran,
and no historical runtime pass was reused as current evidence. Private historical runtime reports and maintainer
conversations were not authenticated. This result changes only queue records, their index and this incomplete-review
note. Validation covers changed Markdown, whitespace, queue/index consistency, record fields, assignments and
instruction pointers. The result stays a draft PR for separate manual review and merging; no checkpoint advancement is
proposed.

## Incomplete review toward 2ea2826c

Pinned range: `5c6e49937b1e779be2a5445059637aadf3757356..2ea2826caa0eec867c4e2bddc01badbac7bbe6c7`, 258 commits. The
review is **incomplete**. `Last reviewed commit` remains unchanged; neither this result nor merging it advances the
checkpoint.

The first 216 commits reuse run `a7b93df6-ca17-4bff-8608-f443575ae5e6`'s immutable patch inventory and completed
synthesis/discovery evidence. Every one of its 983 patch parts was compared with the pinned Git history, and all 162
mandatory delivery audits were rerun successfully. This is explicit evidence reuse, not a claim that 154 completed
reviewers performed new searches. Eight incomplete reviewers continued on their original identities in the new run.

The additional 42 commits have 238 patch parts assigned to 34 new bounded functional groups. Across both inventories,
all 1,221 individual commit/file patch parts are assigned exactly once, including deleted and intermediate changes.
Mandatory manifests remain within 2,000 lines and 64 KiB per group; the regex continuation's combined original/runtime
inventory is 921 lines and 42,479 bytes. Surrounding source and coverage sections were read selectively, not
exhaustively across the repository.

Two old investigations now complete. The numeric-token reviewer received isolated measurements from Chromium 156 and
WebKit 27.2, establishing a bounded synthetic slowdown rather than an unverified engine premise. The start-command
reviewer established a concrete wrong-directory migration chain: another inactive schema-30 installation can be migrated
to 31 and then refused by its original program. The second installation and path pairing are conditional deployment
inputs, not missing source behavior. Both original records are extended, and both original reviewer identities completed
later synthesis and a separate empty discovery pass. Neither extension establishes a reproduced security exploit or
physical session-data loss.

Six old reviewer identities still stop on four unresolved concerns:

- `g044` and `g125`: no complete shipped route establishes or excludes delivery of an older trusted header answer across
  cancellation and reopening. Matching framework source and lifecycle checks refute narrower routes but do not settle
  the whole input sequence.
- `g046` and `g151`: a mounted launcher's captured replacement source is established, but ordinary input superseding
  that source before an old answer arrives remains unestablished. Modal and shortcut checks obstruct the naive route.
- `g138`: ambiguous repository labels are established; harmful human selection despite separate operation identity
  remains a missing causal premise.
- `g139`: the changed-host warning loses distinguishing information; consequential reliance on that warning remains a
  missing causal premise.

These groups have complete mandatory delivery. Their gap is substantive source or causal evidence, not skipped patches
or merely unmeasured frequency. Repeating nominal empty passes would not resolve it, so they stop under the persistent
review's stuck-investigation rule. Their existing queue records remain open. No unresolved concern is silently declared
fixed, accepted or harmless.

The result retains eleven new items: four provisionally highest, two conditional high and five other. These are triage
records, not eleven reproduced bugs. Three highest records concern ordinary ready-folder replacement gaining claim
cleanup authority, cleanup deleting an already detected building-folder replacement, and a home-alias uninstall plan
losing retained-state containment. The first has a source-established ordinary replacement sequence; the second
preserves an unestablished ordinary-use actor and a namespace-authority contract ambiguity; the third is a conditional
counterexample to a plan, not a claim about its later implementation PR. The fourth is an adjacent pre-existing race in
which a stale create retry's refusal can delete a concurrently restarted session. It was already present at the
exclusive base; the later launch-file cleanup patch is not claimed to introduce or worsen it. It remains recorded rather
than dropped on a unilateral attribution judgment.

One high record concerns deliberately forged pane facts hiding an active preparation from startup cleanup. Direct
private-tmux interference is explicitly unsupported; an independent auditor could not reconcile that acceptance with the
separate uncertain-claim protection. No accidental producer, security consequence or existing-user-work loss was
established. The other high record concerns a cancelled blocking startup sweep outliving state-directory ownership, then
using an old claim sample against a successor's new preparation. A second source-only example extends the same
ownership-lifetime record: a delayed failed-create unlink can remove a successor retry's new launch input after normal
runtime shutdown. Neither example needs a filesystem error. The record preserves their normal-stop overlap schedules and
does not assert existing-user-work loss. The five other records concern an unbounded test FIFO release, late
fixture-process cleanup registration, a final settings-test save overtaking restoration, caller cleanup skipping the new
switch restoration, and tunnel consent competing with Restart with isolation. Native manifestation of the last remains
untested; both test-setting records preserve their failure schedules and historical-coverage caveats.

The additional landing-report extension records a second test's recurring baseline-failure omission across two reports.
It relies on committed observations; the reports' private runs and diagnoses were not independently authenticated. No
FLAKES, TODO, known-flakes, triage or product changes are made by this review.

Independent exclusions preserve their exact scope. They cover source refutations for plan ownership fences, preparation
fallback, runtime claim retention, traversal extraction, modal extraction, serialized Rename data, Stop task ownership
and launch-file generation/settlement gates. Explicit acceptance covers bounded default-on background Git hooks, the
specific check/move interference windows, same-run tooling PID reuse, host-local unlink failures and the previously
recorded coincident-fault rollback. None establishes general cleanup, replacement, credential or modal safety.

Reviewers used Codex `gpt-6.1-sol` with high reasoning and at most 19 concurrent children. Across both runs there are
213 distinct reviewer identities: 139 primary groups and 74 auditors. The continuation adds 34 primary groups and 17
fresh auditors, and resumes eight old identities; 207 identities complete the protocol and six remain incomplete. All
new groups have parent-inspected initial review, later synthesis, audited delivery and credible final empty discovery on
their original identities. Verified new discoveries received another search; duplicate or refuted hypotheses did not
count as productive discoveries. Fresh auditors checked possibly-highest exclusions, including withdrawals and
candidates mentioned only in prose. No backend-failed turn occurred in this continuation; historical failed attempts
remain in the reused evidence.

Evidence remains private under run `30f46c42-a021-475f-96a8-eac06930471b`: `completion.md` is the compact record;
`completion.json` contains stable assignments, manifest versions, identities, actual turns, synthesis/discovery passes,
audit references and stop reasons. `dispositions.json` preserves every latest finding identity and its revision or
withdrawal history, with references to reused dispositions. Every group retains its own progress, append-only findings,
replies and audits. The regex runtime manifest has a separate delivery audit. Delivery proves neither attention nor
understanding, correctness or exhaustiveness.

Recording-time main is `73f2bb9007c2c6b9fa9eee7f67f1f79a881abaff`. The parent checked its checkpoint, queue and coverage
changes against the pinned tip before recording. Commits after the pinned tip are outside this review and are not
claimed reviewed.

Two recorder-wrapped isolated browser-engine experiments ran successfully, one engine at a time. At the maximum input
length, guard calls measured about 53–79 ms and full recognition about 85–125 ms; the older matcher contributes separate
cost. The experiments used the exact reviewed asset, no Farhelm server and no network. They do not establish ordinary
output frequency, a practical denial of service or production Mac timings. They preceded the user's explicit source-only
instruction; all remaining reviewer prompts prohibit reproductions, tests, browser launches, experiments and
live-instance interaction. No further reproduction is performed. No product suite, desktop integration, vendor-agent or
filesystem-fault test ran, and no historical runtime result was reused as a current pass. This documentation-only result
is checked for Markdown formatting, whitespace, queue/index consistency, required fields, assignments and instruction
pointers. Its PR stays a draft for separate manual review and merging.

## Incomplete review toward e7d3bb10

Pinned range: `5c6e49937b1e779be2a5445059637aadf3757356..e7d3bb107618dccd17b6a06ee807a72cb3f87ef0`, 216 commits. The tip
and its saved checkpoint came from fetched main, with ancestry verified. All 983 individual commit/file patch parts,
including deletions and intermediate versions, were assigned exactly once to 105 bounded functional groups. Fifty-seven
fresh auditors checked proposed exclusions and follow-up mechanisms. Every group's mandatory manifest stayed below 2,000
lines and 64 KiB, including the complete commit list. Surrounding source and coverage sections were read selectively,
not exhaustively across the repository.

The review is **incomplete**, and `Last reviewed commit` remains unchanged. Mandatory delivery is complete for every
group, but eight groups stop on unresolved source or causal premises:

- The header-answer primary and its auditor (`g044`, `g125`) could not establish or exclude delivery of an older trusted
  answer across cancellation, another admitted request and a reopened question. Matching Dioxus source refutes
  asynchronous retained-click transport, but same-scope task/render ordering alone does not settle the complete route.
- The guarded-launch primary and its auditor (`g046`, `g151`) retain the possible earlier replacement source after a
  mounted launcher is superseded. Modal barriers obstruct the naive interaction; no shipped normal input route through
  the complete sequence was established.
- The numeric-token auditor (`g122`) could not establish production browser regex traversal or optimization. Structural
  suffix overlap is confirmed, exponential repartitioning is refuted, and hostile-host-only availability impact is
  explicitly accepted. Ordinary bounded-output slowdown remains conditional.
- The repository-label auditor (`g138`), changed-host-warning auditor (`g139`) and start-command auditor (`g143`) could
  not settle their severe-impact causal chains. Their presentation or path-corruption mechanisms are established;
  harmful selection, consequential warning reliance and collateral damage to another inactive installation remain
  unestablished.

These are missing premises, not merely unmeasured occurrence rates. The affected investigations stopped under the
skill's stuck-investigation rule; nominal empty searches were not used to claim completion. The other 154 groups
completed parent-inspected later-turn synthesis and a separate credible empty discovery pass on their original
identities. Productive verified discoveries received further searches. Equivalent candidates and exclusions raised only
in prose were reconciled across groups; exact accepted behavior, source refutation and duplicate-only exclusions remain
scoped to the supplied mechanisms. Existing records remain open unless explicitly extended here.

The result retains 29 new items: eight provisionally highest, three high and 18 other. These are records for triage, not
29 reproduced bugs. The strongest consent finding is that a Guarded Replace-with preview wait can widen source deletion
permission after the affirmative click. A separate source-established startup-excerpt defect restores old terminal rows
into new history during tmux respawn; consequential confidentiality exposure remains unproved. The other highest records
preserve the unresolved premises above. Their conservative buckets do not turn conditional mechanisms into demonstrated
security or work-loss outcomes.

The high items concern a possibly duplicated uncertain launch when Guarded is offered “instead,” an untouched checkout
folder Save undoing a newer CLI edit, and a prepared checkout retaining history removed by an upstream rewind. The first
retains an explicit changed-request contract ambiguity. Other items concern convenience, diagnostics, test oracles,
fixture ownership, recording omissions and a planned downgrade disclosure. Pre-existing behavior is identified where
relevant. Two existing items are extended: failed shortcut-save overlays can overwrite agent changes completed before
the next fresh read, and the Clone-defaults fixture has another source-selection readiness gap.

The exact pinned tmux 3.7c archive was checksum-verified and inspected statically. Its command queue refutes the
proposed guard/capture interleaving, and its synchronous death path refutes the suspected one-row banner-readiness race.
Two reviewers independently found the different alternate-screen restoration defect; a third reconciled the source and
actual restart route, correcting its earlier broad attribution exclusion. No tmux execution was needed for those source
checks, and no runtime pass is inferred from inspected tests.

Reviewers used Codex `gpt-6.1-sol` with high reasoning and separate resumable identities, with at most 19 concurrent
children. Six backend capacity-failed attempts were retained and resumed with the same identities and configuration.
Evidence remains private under run `a7b93df6-ca17-4bff-8608-f443575ae5e6`: `completion.md` is the compact record;
`completion.json` contains stable assignments, manifest versions, session identities, attempted/successful actual turns,
synthesis and discovery passes, audit references and stopping reasons. `dispositions.json` reconciles every latest
finding identity with retained records, extensions or scoped exclusions, retaining withdrawn events' original line
references. Each group keeps its append-only findings, progress, replies and delivery audits. Delivery establishes
neither attention nor understanding, correctness or exhaustiveness.

A recording-time fetch found main at `47ccf5fbfcf323094bd2133a7e2b6771797bc98e`, eight commits beyond the pinned tip,
with the same checkpoint, queue, known bugs and triage ledger. Their specification changes and empty Planned bucket were
checked for coverage. Focused later-code inspection found the background askpass omission repaired; the successful
upstream-rewind concern remains. The clean working copy moved to that main before recording. Those eight commits are
outside this review and are not claimed reviewed.

No product runtime, browser, native Mac, vendor-agent or filesystem-fault tests ran, and no historical runtime results
were reused as current passes. Private historical reports were not independently authenticated. This result changes only
feedback records, their index and this incomplete-review note; no fixes or triage outcomes were executed. Validation
covers changed Markdown, whitespace, queue/index consistency, record fields, assignments and instruction pointers. The
PR remains a draft for separate manual review and merging and proposes no checkpoint advancement.

## Incomplete review toward fe0348ef

Pinned range: `5c6e49937b1e779be2a5445059637aadf3757356..fe0348ef8d4fabc3c6140a4fd89fb19dd34178b1`, 120 commits: 64
merged PRs and 56 direct commits. The checkpoint and included tip came from fetched main, with ancestry verified. Every
individual commit/file patch, including deletions and intermediate versions, belongs to exactly one of 62 bounded
functional groups: 517 patches in total. Each group stayed below 2,000 mandatory lines and 64 KiB. Necessary surrounding
source and coverage sections were inspected selectively; this is not an exhaustive review of those surrounding files.

The review is **incomplete**, and `Last reviewed commit` remains unchanged. The sequence auditor retained a conditional
FIFO-pairing concern: a refused Begin can leave a saved Enter projection unconsumed, potentially displacing later
presses. Its source mechanism depends on native input arriving between Rust admission changes and publication to the
webview. The auditor could neither establish that ordering nor exclude it within the pinned repository, which delegates
that transport to unvendored Dioxus dependencies. Its clarification identifies a missing source premise, not merely an
unmeasured runtime frequency. Its nominal second empty search therefore does not meet the stopping condition. The
`persistent-review` stuck-investigation rule stops this group incomplete; the conditional record preserves the gap.

All 62 primary groups completed inspected later-turn synthesis and separate empty discovery searches. Twenty-two fresh
independent auditors checked proposed exclusions with possible security or user-work consequences, including candidates
mentioned only in prose. Their agreements remain limited to the supplied mechanisms and exact acceptance decisions.
Ambiguous exclusions became retained records. The sequence auditor's incomplete discovery prevents overall completion
despite complete mandatory delivery; it is not a claim that a patch was skipped. Every other auditor's empty search and
later synthesis are preserved in the private completion record.

Reviewers used Codex `gpt-6.1-sol` with high reasoning, separate resumable identities and at most 19 concurrent external
reviewers. Initial passes, later synthesis and discovery were separate actual turns. Productive searches received
further searches; duplicate-only reports were not counted as new discoveries. Fifteen distinct records first emerged
during discovery, including the unresolved sequence lead. That lead is retained uncertainty, not a verified reachable
defect.

The result retains 36 new queue items: seven provisionally highest, two high and 27 other. These are records for triage,
not 36 reproduced bugs. The highest items concern disclosure occlusion, native address publication, retained gestures,
shortcut/template preservation, cross-agent Custom flags and conditional sequence pairing. Each preserves the missing
runtime, harmful-reliance or source premise and its possible coverage. The two high records concern pointer access to
outage recovery and planning-slot exhaustion; their browser/configuration premises remain unexecuted. Test-oracle,
fixture-ownership, convenience, diagnostic and tooling records retain their own limits and pre-existing attribution. The
existing notification handback item gains a second notification-list caller; it is extended rather than duplicated. No
unrelated existing record is removed, and no finding is fixed or triaged.

Evidence is retained privately under run `fe4ac841-f515-4f11-936d-6545c4d41f8c`: `completion.md` is the compact record;
`completion.json` holds stable assignments, session identities, successful and failed attempt turns, manifest ranges,
audit references and per-pass judgments. `dispositions.json` maps original log IDs to retained records, the extension or
scoped exclusion families. Each group retains its manifest, identity, append-only findings, progress, reports and
delivery audits. Historical host-destination inputs have a separate version manifest and audits. These references
identify session-private evidence, not files committed here. Delivery proves neither attention nor understanding,
correctness or exhaustiveness.

A second fetch found main at `efb32081eb73e24cdd5d33fe4ee433e83ad0fc60`, 62 commits beyond the pinned tip, with the same
checkpoint and unchanged queue, known-bug file and triage ledger. Its specification changes and empty Planned bucket
were checked for recording coverage; they add no exact acceptance for these findings. The clean working copy moved to
that main before recording. Those 62 later commits are outside this review and are not claimed reviewed. Finding paths,
line numbers and mechanisms refer to each record's explicit reviewed commit, not an assertion that later changes leave
every mechanism unchanged.

Two final reports needed format repairs, four backend-failed attempts resumed on their original threads, and one
historical-context addition arrived late from the parent and required another turn. Failed and superseded artifacts
remain retained. These are not demonstrated instances of a reviewer skipping assigned text. No product runtime, browser,
native Mac, vendor-agent or filesystem-fault tests were run, and no historical runtime results were reused as current
passes. This result changes only queue records, their index and this incomplete-review note. Its PR stays a draft for
manual review and merging; it proposes no checkpoint advancement.

## Review through 5c6e4993

Reviewed range: `738598601c142e9e184ee7f0427e8995b2d89e0f..5c6e49937b1e779be2a5445059637aadf3757356`, nine commits. The
tip and checkpoint came from fetched `origin/main`; the checkpoint was verified as an ancestor. A separate same-model
adversarial reviewer read every individual patch, including deletions and intermediate changes:

| Commit     | Content                                     |
| ---------- | ------------------------------------------- |
| `db4173ee` | Test-hygiene delivery report and plan state |
| `2b185f71` | Launcher-retry landing state                |
| `b38bb6f1` | Cleanup-on-quit implementation policy       |
| `dced7ab4` | Revised download-cleanup decision and state |
| `9dfd4674` | Menu-focus delivery report and plan state   |
| `ab2d2e02` | Download-cleanup claim                      |
| `18a544c1` | Previous trailing-review result             |
| `ce701878` | Download-cleanup delivery report and state  |
| `5c6e4993` | Session-selection delivery report and state |

One likely `other` finding was retained: the product specification's unqualified promise of no partial download after
interruption does not state the new implementation policy's explicit crash and force-quit exception. The record keeps
the interpretation caveat and the accepted policy; it asks for synchronized wording, not broader cleanup. No existing
finding was extended or removed. No proposed exclusion with possible security or user-work-loss consequences required an
independent audit.

All nine patches are accounted for, with no unread assigned patch content. Surrounding specification and coverage
sources were inspected selectively. The revised download decision supersedes the old sweep outline. The selection report
describes preserving the known upgrade selection, while its older plan finding remains queued until the draft fix lands.
The implementation PRs described by these reports are outside this main-branch review range. Historical private runtime
evidence and the previous review's provenance were not independently authenticated.

This was a static review. No product runtime, browser, native Mac or vendor-agent tests were run, and no prior runtime
results were reused as current passes. Validation covers changed Markdown formatting, whitespace, queue/index
consistency and instruction pointers. No fixes or triage outcomes were executed. The review-result PR stays a draft for
separate manual merging; this proposed checkpoint has not advanced on main.

## Review through 73859860

Reviewed range: `bf0935f02fc8fbfc26ab54e1b9fb8e7e6bf5c441..738598601c142e9e184ee7f0427e8995b2d89e0f`, 94 commits. The
tip and checkpoint came from fetched `origin/main`, and the checkpoint was verified as an ancestor. Fifteen separate
same-model adversarial reviewers read every assigned individual patch, including deletions and intermediate changes.
Large identity and planning patches were divided by path; their combined assignments cover the complete commits.

| Ordered commits         | Count | Main content                                                      |
| ----------------------- | ----: | ----------------------------------------------------------------- |
| 1–19, except 4          |    18 | Planning, triage, reports and previous review records             |
| 4 and 20                |     2 | Launch working directory and archive destination guard            |
| 21–41, except 32        |    20 | Triage, plan creation, instruction changes and reports            |
| 42–70                   |    29 | Plan claims and delivery reports                                  |
| 71–72                   |     2 | Host-entry identity and viewer-state migration                    |
| 73                      |     1 | Public session references, commands, UI, CLI and test adaptations |
| 74                      |     1 | Entry-local session cache and retirement of global ID collisions  |
| 32 and 75–94, except 78 |    20 | Summary, approval identities, menus, template labels and reports  |
| 78                      |     1 | Helm ownership through runtime shutdown                           |

All 94 commits are accounted for; no assigned patch content remains unread. Surrounding code and coverage sources were
inspected selectively, not exhaustively across the repository. Historical private test evidence, published screenshots,
original maintainer conversations and vendor behavior were not independently authenticated.

Four new records were retained. One is provisionally `highest`: overlapping archive recovery with the same journaled
destination can still change that destination after a late `AlreadyExists` response, leaving retained files outside the
trash listing. The conditional mechanism is confirmed; no affected supported filesystem or loss of file bytes was
established. The independent audit refuted the ordinary Linux v6.12 missing-source schedule but could not settle every
supported macOS/filesystem path. The accepted value guard does not explicitly accept this residual harm, so the record
preserves that uncertainty instead of declaring a reproduced product failure.

Three records are `other`: host removal strands local tunnel listeners behind a now-unresolvable entry reference;
session-menu focus return can immediately dismiss a newly opened notification list; and an unimplemented visit-history
plan requires empty upgrade history while relying on that history to restore an existing remembered selection. Tunnel
cleanup is confirmed by source inspection; notification event ordering is likely but unverified; the selection record is
a plan inconsistency, not an existing runtime regression. Each record keeps its possible coverage and verification
limits. No existing finding was extended or removed.

Four fresh independent auditors checked all proposed exclusions with possible security or user-work consequences. They
agreed to the narrow source refutations for entry-prefix spoofing, cross-entry routing, full-self protection,
removed/re-added entries, launch directory enforcement, changed-destination journal guards and runtime ownership. They
also agreed to exact recorded acceptance for same-entry adoption, identityless tunnel limitations, the queued-launch
pre-redraw residual, current-name template resolution and labels becoming stale while a template list stays open.
Observed-YOLO summaries and the reported approval-ID escape collisions are fixed in the inspected source; these are not
blanket permission-detection or universal visual-distinguishability guarantees.

The remaining exclusions preserve exact duplicates and instruction boundaries: introduction recovery wording, template
deletion artwork and release-review links remain in existing records; future download sweeps and background checkout
work have no implemented unsafe mechanism; planning port fallback and resource watchdogs do not authorize touching
unowned processes or the live installation. The uninstall exclusions rely on the exact recorded decisions. An old
installer receipt alone does not prove an intervening upgrade, so this review does not independently claim that every
legacy-receipt scenario matches the upgrade filter. None of these conclusions accepts a broader security, bricking or
user-work-loss consequence.

A second fetch found main at `2b185f712c06361cd55212ad28d9fa89979b52f5`, with the same checkpoint and no queue changes.
Its two intervening commits deliver a test-hygiene report and begin another plan's landing. Their complete changes were
inspected for interaction with these records, which rebased cleanly onto that main. They are outside the reviewed range;
this checkpoint advances only to the pinned tip.

This was a static review. No product runtime, browser, native Mac or vendor-agent tests were run, and no prior runtime
results were reused as current passes. The result changes only feedback records, their index and this checkpoint; no
fixes or triage outcomes were executed. Validation covers Markdown formatting, whitespace, queue/index consistency,
commit assignment and instruction pointers. The review-result PR stays a draft for separate manual merging; this
proposed checkpoint has not advanced on main.

## Review through bf0935f0

Reviewed range: `6a780e2ec502a9711eaa55cb16ab66fd5f1e46a4..bf0935f02fc8fbfc26ab54e1b9fb8e7e6bf5c441`, 78 commits. The
tip and saved checkpoint came from fetched `origin/main`; the checkpoint was verified as an ancestor. Six separate
same-model adversarial reviewers read every assigned individual patch, including intermediate changes and deletions:

| Ordered commits | Count | Main content                                                       |
| --------------- | ----: | ------------------------------------------------------------------ |
| 1–4             |     4 | Template naming, name kinds, CLI and managed-checkout numbering    |
| 5–15            |    11 | Release notes, docs, screenshot sources, plans and previous review |
| 16–42           |    27 | Prompt admission, specification decisions and lifecycle reports    |
| 43–47           |     5 | Link disclosure, refusal layering and download opening hints       |
| 48–51           |     4 | Inherited trust, approval wording and checkout identity            |
| 52–78           |    27 | Recovery focus, copy warnings, titles, queued launches and paths   |

All 78 commits are accounted for; no assigned patch lines remain unread. Surrounding source and coverage sources were
read selectively, not exhaustively across the repository. Historical reports' private runtime evidence, previous review
provenance, screenshot pixels and release deployment were not independently authenticated.

Three new records were retained and three existing records extended. One new record is provisionally `highest`: Enter
reads a live template-binding signal separately from the indicator's render, leaving an unverified possibility of
capturing a new binding before its name repaints. The original indefinitely stale asynchronous-resolution defect is
fixed. The generic subsecond-redraw acceptance and the user's earlier “IS covered” decision may cover this residual, but
the new specification also requires the shown snapshot. A fresh independent auditor could not approve exclusion. The
record calls for resolving that contract and establishing the scheduling premise; it does not claim a demonstrated
wrong-template launch or prescribe a broader design.

The other new records are `other`: a web-link redraw can lower its refusal explanation beneath a tunnel notice while
click admission stays safe, and three focus-regression cases create sessions before their cleanup scope. The extensions
add a repeated lexical/canonical path assertion, naming-test cleanup paths that can skip shared checkout restoration,
and the Update-confirmation claim's survival into finalized v0.30.0 notes and a screenshot callout. These have
individual confidence limits; browser geometry, macOS execution, failure injection and consequential reader reliance
remain unverified.

Five fresh independent auditors checked the proposed exclusions with possible security or user-work consequences. They
agreed to exact acceptance for same-entry host adoption, template-origin wrappers across agent overrides, prompt-card
snapshots, later out-of-band checkout replacement, stored Muse trust wording, pending trust choices and refusal-banner
overlap. They confirmed the scoped source refutations for blank prompts, target-connection fencing, launch validation,
checkout ancestry, link admission, hover opening hints, focused-question recovery, copied-value warnings, accessible
titles, colon-bearing program folders and disclosed tunnel-port reuse. They also agreed to duplicate-only exclusions for
the retained retry-key and payload-ownership findings, and prior-decision coverage for the five explicitly discarded
records. These conclusions neither close those retained items nor declare entire subsystems safe.

Invisible-only prompt input remains an unverified re-enable caveat in the existing landing report. The independent
auditor agreed that no current supported agent route establishes the alleged delivery consequence because production
prompt delivery is disabled before routing; direct full-authority supervisor access is within the accepted same-account
boundary. The dormant delivery path is not declared fixed or safe for every visually blank string.

A second fetch found main at `3f61bdb2f46dc7b1d7f9f0d5cff89030d999a8e6`, with the same checkpoint and no queue changes.
Its sole intervening change claims a plan. That complete patch was inspected for rebase interaction, and the review
records rebased cleanly onto it. It remains outside the reviewed range; this checkpoint advances only to the pinned tip.

This was a static review. No product runtime, browser, native Mac or vendor-agent tests were run, and no previous
runtime results were reused as current passes. The result changes only feedback records, their index and this
checkpoint; no fixes or triage outcomes were executed. Validation covers Markdown formatting, whitespace, queue/index
consistency, commit assignment and instruction pointers. The review-result PR stays a draft for separate manual merging;
this proposed checkpoint has not advanced on main.

## Review through 6a780e2e

Reviewed range: `c5fcfee8681e46b1d47718771b321488037d3f83..6a780e2ec502a9711eaa55cb16ab66fd5f1e46a4`, 15 commits. The
tip and saved checkpoint came from fetched `origin/main`; the checkpoint was verified as an ancestor. A second fetch
found the same tip and checkpoint. Four separate same-model adversarial reviewers read every individual patch, including
intermediate changes and deletions:

| Ordered commits | Count | Main content                                                           |
| --------------- | ----: | ---------------------------------------------------------------------- |
| 1–3             |     3 | Mac window dragging, top-band classification and brick-test coverage   |
| 4               |     1 | Landing-checkout cleanup instruction                                   |
| 5–10            |     6 | Host confirmations, progress rows and refusal dialogs                  |
| 11–15           |     5 | Landing report, prompt disablement, plan state and prior review result |

The host changes had separate UI/browser-test and backend/specification reviewers; their path assignments together cover
all six commits. All 15 commits are accounted for, with no unread assigned patch lines. Surrounding source and coverage
sources were read selectively, not exhaustively across the repository. Historical reports' private runtime evidence and
prior review provenance were not independently authenticated.

Two new records were retained, and two existing records were extended. A setup failure can enlarge an already-expanded
progress row without closing a fixed menu below it. The menu keeps its original target, labels and confirmation text,
but accidental destructive use remains unverified. The primary reviewer proposed excluding the demonstrated placement
error as a transient visual glitch. An independent auditor could not approve that exclusion: Stop and some Delete paths
need no second confirmation, and earlier triage treated the same coordinate mismatch as requiring a fix. The record is
conservatively in `highest` for that unresolved loss-of-work consequence, not as a demonstrated wrong-target dispatch.
Its possible coverage by the older host-row residual decision is preserved for triage.

The other new record concerns an unpublished release-note fragment that promises a numbered Update confirmation,
although Update starts when clicked. Release-time curation may correct it before publication. The two extensions add the
new refusal-dialog surface to existing modal-overlap and pinned-header clipping findings. These three concerns are in
`other`; browser geometry, mutual inertness and harmful reader reliance were not reproduced.

The independent auditor agreed to the narrow exclusions for bypassing the disabled prompt command, treating remote
diagnostic prose as a Remove remedy, and reusing consumed Add authority. Production helm prompt requests are refused
before routing, session-authenticated peers cannot invoke the direct supervisor control, and full-authority same-host
control remains within the specification's local trust boundary. The dormant prompt implementation's earlier hazards and
existing records are not declared fixed. Typed remedy handling and the consumed Add offer likewise refute only the
examined paths, not broader subsystem risks.

This was a static review. No product runtime, browser, native Mac or vendor-agent tests were run, and no previous
runtime results were reused as current passes. Actual AppKit click-count and drag behavior remain unverified here. The
result changes only feedback records, their index and this checkpoint; no fixes or triage outcomes were executed.
Validation of these records covers formatting, whitespace, queue/index consistency and instruction pointers. The
review-result PR stays a draft for separate manual merging; this proposed checkpoint has not advanced on main.

## Review through c5fcfee8

Reviewed range: `aeeda466fdaee55755a341046cb051e882495dcd..c5fcfee8681e46b1d47718771b321488037d3f83`, 41 commits. The
tip and saved checkpoint came from fetched `origin/main`; the checkpoint was verified as an ancestor. A second fetch
before recording the result found no newer checkpoint or main commits. Five separate same-model adversarial reviewers
read the complete individual patches, including intermediate changes and deletions:

| Ordered commits | Count | Main content                                                         |
| --------------- | ----: | -------------------------------------------------------------------- |
| 1–10            |    10 | Hover summaries, release-review page, readiness tests and menu focus |
| 11–19           |     9 | Template shortcut refactoring, launcher application and Cmd-J        |
| 20–28           |     9 | Plan state, landing reports, TODO and triage decisions               |
| 29–36           |     8 | Approved-plan deletions and shortcut documentation                   |
| 37–41           |     5 | Triage criteria and plan reports                                     |

All 41 commits are accounted for; no assigned patch lines remain unread. Surrounding code and coverage sources were read
selectively to assess candidates, not exhaustively across the repository. Historical private runtime evidence and
maintainer conversations quoted by reports were not independently authenticated.

Seven records were retained. Three are conservatively in `highest`: a main hover summary that omits observed YOLO, a
template-list row that can launch a template recreated under the same name, and a cached shortcut badge that can guide a
later launch to a different template. Their static mechanisms are established, but consequential reliance, complete
concurrent sequences and harmful launches remain unverified. The two template-list records preserve specification
ambiguities rather than claiming fresh resolution or preference caching is itself forbidden. The independent auditor
agreed that stale badge display alone is expressly accepted, but could not approve excluding the possible later
wrong-target gesture. Triage should resolve those contracts before commissioning broader designs.

One `high` record concerns reapplying an unchanged template after a lost reply, which clears the retained retry identity
and can duplicate a launch. Three `other` records concern inaccessible lower hover-summary rows, shortcut tests that
skip remaining cleanup after an earlier cleanup failure, and unsafe links in the release-review page generator. The last
has a confirmed attribute-escaping defect, but attacker exposure and consequential security impact are unverified; its
input is curated maintainer prose. Exact confidence, possible coverage and verification limits are in each record.

A separate fresh-context auditor checked every proposed security or user-work exclusion, including leads refuted by
source inspection. It agreed to duplicate-only exclusions for tunnel port reuse, armed-sequence binding drift and header
confirmation focus recovery, all of which remain recorded already. It confirmed the explicitly accepted same-entry host
retarget/adoption behavior, the scoped host-identity redesign criteria, DOM-only tooltip rendering, modal/opening
fences, inert historical template trust, missing-name refusal and whole-batch validation. These are narrow conclusions,
not clean verdicts for their subsystems. Ambiguous exclusions became the template-list and release-page records above.

The reported native shortcut desynchronization was narrowed: a refused Begin can leave an orphan press snapshot and drop
a later press, but a following press in a stable context can recover. The landing report's stronger claim that it
persists until reload was not substantiated. The recoverable narrow admission race matched the existing filter. No
runtime reproduction was run.

This was a static review. No product runtime, browser, native Mac or vendor-agent tests were run, and no prior runtime
results were reused as current passes. The result changes feedback records, the index and this checkpoint only. No fixes
or triage outcomes were executed. Documentation formatting, whitespace, queue/index consistency and instruction pointer
checks validate the result. The review-result PR stays a draft for separate manual merging; this proposed checkpoint has
not advanced on main.

## Review through aeeda466

Reviewed range: `afc828776596f2e6639d16d4203ccc8b3d0f5862..aeeda466fdaee55755a341046cb051e882495dcd`, 164 commits. The
tip and checkpoint came from fetched `origin/main`; the saved checkpoint was verified as an ancestor. Eight primary
reviewers covered contiguous slices of the ordered commit list. Three more reviewers took the large trust and wrapper
patches so every assigned patch, including intermediate changes and deletions, was read in bounded chunks. Their stated
coverage accounts for all 164 commits with no unread patch lines. Surrounding code, specifications, and coverage sources
were read for candidates, not exhaustively across the repository.

Twelve findings were retained: ten conservatively placed in `highest` for possible security, wrong-target or
authorization consequences, and two in `other` for shortcut persistence and false success. These are source-level
findings with their own confidence limits, not twelve reproduced bugs. The most consequential paths involve workspace
trust, launch and prompt approvals, localhost tunnels, and file opening. A separate fresh-context auditor checked the
proposed exclusions with possible security or user-work impact. It agreed with the exact duplicate, accepted-behavior
and code-refutation exclusions; four exclusions were ambiguous and became records with their possible cover stated. No
finding was fixed and no triage decision was made.

No runtime, browser, native Mac or vendor-agent test was run for this static review. The review-result change contains
feedback records, the index and this checkpoint. Its draft PR is for separate review and merging; the checkpoint does
not advance on `main` until that PR lands.

## Completed review

Reviewed range: `991835f826b25bc93eb088f6d3984477a9dc2fab..afc828776596f2e6639d16d4203ccc8b3d0f5862`, 139 commits. The
tip and its saved checkpoint were fetched and pinned before review; the checkpoint was verified as an ancestor. Eight
separate adversarial reviewers read every assigned commit's complete patch, including deleted plans, reports, findings
and release fragments. Assignment counts were checked against the complete pinned commit list:

| Scope                                                     | Commits |
| --------------------------------------------------------- | ------: |
| Earlier landed-plan approvals                             |      28 |
| Later landed-plan approvals                               |      13 |
| Plan creation, lifecycle, reports and review instructions |      59 |
| Documentation, release notes, specifications and triage   |      21 |
| Trash, menu focus, scrolling, IME, downloads and outages  |       7 |
| Registry retry namespace, Git policy and trust startup    |       4 |
| Agent deletion and initial-prompt backend                 |       2 |
| Prompt UI, template names and Replace retries             |       5 |

No assigned patch content remains unread. Unchanged surrounding implementations, specifications and coverage sources
were read selectively. This was not an exhaustive review of those surrounding modules. Private historical runtime
evidence was unavailable and was not authenticated. Installed OMP 18.10.4 argument parsing was inspected statically;
other vendor implementations and native input-method behavior were not independently verified.

Two records were retained. One likely `other` finding concerns outage cards whose unbounded vertical centering can hide
their explanation and remedy above the reachable area. Browser geometry was not reproduced. The other conservatively
retains a potentially highest-priority residual menu-focus case: independent focus during pending arrow navigation can
still be overridden before subsequent activation. The historical plan explicitly accepted this exact limitation, but the
named specification and triage coverage sources do not reflect that narrower acceptance. An independent auditor could
not unambiguously approve exclusion under the recording rules. Its record preserves the exact historical decision and
calls for reconciling it before commissioning a broader design; it does not claim the implementation ignored the
maintainer's direction. Destructive activation was not reproduced.

Three additional independent auditors checked proposed exclusions with possible security or user-work consequences. They
agreed to the scoped refutations for trash-answer identity, registry namespace separation, deletion consent and
connection fencing, prompt placement and replay, old-client prompt decoding, template-name validation, download reply
correlation, terminal recovery ownership, and IME target isolation. They also checked startup ownership across
cancellation, Git repository-environment scrubbing and trust-removal admission. These are static conclusions about the
named mechanisms, not general clean verdicts for their subsystems.

The exclusions for stalled Claude trust publication and residual trust after failed cleanup rest on exact accepted
limits and recorded decisions. A further audit rejected the blanket claim that every failed-create rollback confirms all
work stopped: a failed database confirmation plus a failed process sweep can still lose its session record after tmux
termination. A different independent auditor agreed to exclusion only because the existing ledger records that exact
case and SPEC.md accepts coinciding independent faults leaving work running beside a relaunch. The UI discards the retry
key; another user action is still needed to launch again. This does not accept false refusal proof after a single
ordinary failure, cross-host effects or database corruption.

Review and validation were static. No product runtime suite, browser reproduction, real agent turn or live-installation
action was run, and no previous product-suite results were reused as current passes. Formatting, whitespace, queue/index
consistency, complete commit assignment and instruction-pointer checks validated the records. No fixes or triage
outcomes were executed. The review-result change was prepared as a draft for manual merging.

## Astra high repeat review

The same range was reviewed again: `991835f826b25bc93eb088f6d3984477a9dc2fab..afc828776596f2e6639d16d4203ccc8b3d0f5862`,
139 commits. The first result landed as `78394ca6b42d698eb6566654371b27caf02dca54` in
[PR #2213](https://github.com/scode/farhelm/pull/2213/changes) before this repeat. The checkpoint remains at
`afc828776596f2e6639d16d4203ccc8b3d0f5862`; neither that result commit nor later main changes belong to this review.

Eight fresh reviewers used `gpt-6-astra` with high reasoning, the unchanged charter and test checklist, the same eight
commit assignments in the table above, and the same original checkout snapshot. They received no first-pass results. All
139 individual patches, including deletions and intermediate changes, were read. Five fresh Astra high auditors then
checked proposed exclusions and substantive follow-ups. Primary assignments matched; follow-up audit work depended on
the reported candidates. These results describe this one static-review sample.

The first pass retained two records. Astra independently reported both and retained six additional records after
coverage checks: four source-level issues and two unresolved questions. The table counts records, not reproduced bugs.

| Concern                                                    | First pass                                               | Astra high repeat                                                                              |
| ---------------------------------------------------------- | -------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Outage-card text outside reachable area                    | Retained, likely `other`                                 | Independently repeated; provenance added                                                       |
| Menu arrows overriding independent focus                   | Retained, acceptance gap                                 | Repeated; added indefinitely unacknowledged focus-request case                                 |
| Launcher retaining a settled failed key                    | Not recorded                                             | Added `high`; static mechanism independently confirmed                                         |
| Separate Replace YOLO questions                            | Not recorded                                             | Added `other`; static state/admission path, live sequence unverified                           |
| Archive recovery clearing replacement-path trust           | Not recorded                                             | Added `other`; sequential reuse path, vendor sequence unverified                               |
| File disclosure obscured by approval cards                 | Not recorded                                             | Added conservative `highest`; two source audits, overlap/transfer unverified                   |
| Refusal proof following incomplete process cleanup         | Excluded for the concrete accepted coincident-fault case | Retained conservative `highest` as unresolved coverage of the new signal                       |
| OSC filename visual distinction, especially trailing space | Not recorded                                             | Retained provisional `highest` as an unresolved lead; no concrete harmful transfer established |

The additional launcher and confirmation records concern omissions adjacent to the Replace fixes. The archive-recovery
record concerns a successful pending-archive reconciliation path that lacks the retired-record branch's reused-path
protection. The disclosure-occlusion record comes from independently investigating a suspected archival follow-up;
geometry-only admission does not check whether higher approval cards hide the disclosure. These are source findings with
individual confidence limits, not claims that all were introduced by commits in the reviewed range.

The two additional uncertainty records need separate interpretation. All concrete failed-cleanup examples found already
have ledger decisions, and SPEC.md accepts coinciding faults leaving work beside a relaunch. The first pass excluded a
specific combination on that basis; Astra's auditor did not establish that every route qualifying for the new signal
necessarily meets that exception. No uncovered single-fault execution was established. The filename lead has low
confidence as a security defect: no collision plus harmful transfer was demonstrated, and the escaping contract does not
promise universal Unicode distinguishability. Both remain recorded because the independent exclusion verdict was
ambiguous, not because their strongest security interpretation was proved.

Independent exclusions agreed to the precise repaired or accepted boundaries for registry scoping, deletion consent,
one-time prompt composition/replay/storage, old-client decoding, template-name rendering, trash confirmations,
non-displacing recovery, peer-text rendering, Git selectors and trust worker ownership. They also checked the retained
human release-publication fence, qualified guarded-mode wording and destructive preconditions under stale views.
Historical proxy, manually retargeted trash symlink, split-link heuristic and deliberate devbuild-environment cases
matched their exact recorded acceptances. A raw local desktop identity refusal remains a filtered diagnostic issue; that
conclusion does not accept a remote authorization bypass. None of these exclusions is a general subsystem verdict.

No assigned patch gaps remain. Surrounding modules and coverage sources were inspected selectively; the disclosure
follow-up additionally inspected the full terminal-file asset, relevant terminal/approval ancestors and click paths.
Browser/native behavior, vendor parsing and historical private runtime evidence remain unverified. No product runtime,
browser or vendor-TUI tests were run, and no earlier runtime result was reused as a current pass. The change contains
queue records, provenance and this comparison only; no fixes or triage decisions were executed. The repeat result is a
draft PR for separate review and merging.
