# History: crates/farhelm-helm/src/launches

History behind the rules of the helm's launch side: checkout configuration, trust switches, the launch compiler, the
custom agent and templates catalogs, and composer and repository history. Read before changing or removing a cited rule;
nothing here is a current rule.

## Checkout configuration and trust switches

- undated (R-0ME9H): helm schema 27 added the global checkout settings, per-host overrides and the monotonically
  increasing revision; source: I0462.1.
- undated (R-AWZFT, R-RFSYZ): protocol 51 added the `claude_trust` bool beside `post_clone` in `ResolvedGithubCheckout`;
  supervisors older than 51 read its absence as no post-clone trust; source: I0382.1, I0382.2.
- undated (R-VGJG0): helm schema 53 added `checkout_config.claude_trust` and the nullable
  `preferences.claude_trust_hint_dismissed`; source: I0382.3.
- undated (R-F6ZGS, R-P8B0C, R-RPWDP): helm schema 57 added the independent `codex_trust`, `muse_trust` and `pi_trust`
  checkout settings; helm schema 93 added `antigravity_trust` and its nullable hint dismissal beside the existing
  per-agent preferences; source: I0390.4.
- undated (R-HZ6W7, R-MN0BY): protocol 91 removed the supervisor's repository search request and reply; the repository
  list is served from the helm's own history since; source: I0466.3.
- 2026-12-24 (R-RPWDP): the rule described the previous app's save order and its preference queue, which showed a
  pending dismissal. The current app uses neither for these saves: it sends one at a time and refuses another meanwhile
  (R-8WHZV). No behavior changed; source: triage outcome `unsaved-setting-rules-disagree.md`.

## Launch compilation

- 2026-12-27 (R-5JQT6): The `direct-agent-codex` plan limited named starts to roots Farhelm captured on the target.
  Keeping that check on the supervisor let the compiler stay independent of the host's session records.

- 2026-12-27 (R-HZQNR, R-Q3STY, R-ZH1FF): The app server takes the trust override directly, so the terminal profile
  change in protocol 106 does not apply to Codex (Farhelm). With no override, starting a writable thread with an
  explicit cwd saved a previously unset trust choice in isolated homes on Codex 0.177.4 through 0.180.0. The maintainer
  accepted that behavior in the direct-agent-codex plan. Forcing an untrusted override would also suppress project
  instructions in folders the user already trusted.

- undated (R-1BHCK, R-1HHAJ, R-4HZX0, R-BW4QS, R-QVD9Y, R-DN4FH, R-EQPCN, R-JB7V7, R-KAHKF, R-RW6WD, R-S3SEB, R-S701A,
  R-Y5W0R, R-YC8TH, R-YPZ4N, R-Z7D9B): helm schema 36 dropped the `profiles` catalog and its remembered default with no
  conversion; helm schema 37 converted every cached session for launch kinds; source: I0512.1.
- undated (R-1BHCK, R-1HHAJ, R-4HZX0, R-BW4QS, R-QVD9Y, R-DN4FH, R-EQPCN, R-JB7V7, R-KAHKF, R-RW6WD, R-S3SEB, R-S701A,
  R-Y5W0R, R-YC8TH, R-YPZ4N, R-Z7D9B): protocol milestones for structured harnesses: protocol 27 added the Cursor
  harness variant (not a new runtime integration kind); protocol 29 added Grok as both a structured harness and a
  durable agent kind; protocol 39 ended resume-command derivation; protocol 81 added the Bash and Zsh harness variants
  on the Generic kind; protocol 82 introduced the whole-argument Antigravity trust placeholder. Grok's compiler once
  emitted a different form of its flags; source: I0512.4.
- undated (R-7PZ55, R-9YE65, R-B4ZCE, R-DHX8N, R-DQ8F0, R-FJ9PW, R-JXPGW, R-K84W7, R-KXBBT, R-NQHRB, R-V7NRR, R-Y307A):
  launch kinds removed the command-line YOLO classifier, resume derivation (`default_resume_template`, the
  ambiguous-selector refusals, the selector strippers) and agent-kind derivation from the program's basename; source:
  I0855.13.
- undated (R-0BF8P, R-5JQT6, R-96WEK, R-DV4XK, R-XZ82Q): protocol 50 added `NamedConversationStart`; source: I0847.6.
- 2026-12-11 (R-XAPXM): reworded from "trust is resolved before compilation" to what the code does: a draft can be
  compiled before its destination is known, trust is resolved before the trust arguments are compiled, and only a newly
  composed launch must match a fresh compile, since saved copies of older launches keep their arguments. No behavior
  changed; source: plan `codex-guarded-review` and its landing spec review.
- 2026-12-12 (R-72T7N): the `grok-build` plan extended Antigravity (TUI)'s end-of-options handling to Grok Build 2.x. A
  Custom field ending in `--` could otherwise turn the conversation selector into prompt text.
- 2026-12-13 (R-HZQNR, R-Q3STY, R-416A7, R-XAPXM): from protocol 106 the compiler no longer writes Codex's reasoning
  effort (`-c model_reasoning_effort=...`) or trust (`-c {codex:trusted-cwd}`, `-c {codex:untrusted-cwd}`) into a
  launch's commands, because Codex deprecated `-c`; the supervisor carries both in the launch's per-session profile.
  Saved launches keep their words. Changing a saved Codex launch's trust removes the old marker, which would otherwise
  outrank the profile, and the rules now say trust override where they said trust argument; source: PR 2 of the approved
  `codex-profile-launches` plan.
- 2026-12-22 (R-72T7N, R-DHX8N, R-KXBBT, R-B6R2W): the `helm-hosts-and-launch-gaps` plan extended the end-of-options
  handling from Antigravity (TUI) and Grok Build 2.x to every harness that offers Custom, and moved `{farhelm_args}`
  ahead of the bare `--` as well. Until then Claude, Codex, Muse and OMP got the selector and Farhelm's own arguments as
  operands. Launches already saved were not migrated. A saved command records what the user launched, and a new launch,
  Clone, Replace with or a changed Restart with composes a correct one; source: the TODO entry on gaps in how the helm
  handles hosts and launches, item 9 of `lore/2026-12-22-structural-improvement-assessment.md`
- 2026-12-24 (R-DHX8N): the maintainer accepted that words after a bare `--` in Custom flags are sent again on every
  Restart; source: triage outcome `trailing-restart-resends-custom-operands.md`.

## Custom agents

- undated (R-128QJ, R-6YCB0, R-BRQ2H, R-H36J6): helm schema 100 introduced the `custom_agents` table; schema 103 rekeyed
  it on `registration_seq`; source: I0851.6.
- undated (R-1V5XT, R-5F6K3, R-AM9K5, R-68J0J): helm schema 103 moved a custom agent's remembered wrapper prefix from
  the `remembered_wrapper_prefixes` map, whose one `custom` key every registration shared, onto the agent's catalog row;
  the migration rebuilt the catalog with an `AUTOINCREMENT` `registration_seq`, numbering existing rows in ID order with
  none remembering a prefix; source: I0479.1, I0479.3.
- undated (R-8B4V6, R-CMJ6R, R-D2NYC, R-K6R66, R-VFZYM, R-W4EKP): protocol 88 introduced the custom launch and report
  types; protocol 89 added the named selector to the agent create request so an older peer could not silently drop the
  selector and start the wrong conversation; source: I0852.7.
- 2026-12-09 (R-128QJ, R-7K330): a save of an existing registration stopped checking its ID's reservation, which only a
  create still does, so a registration saved before `antigravity-acp` became a built-in word stays editable; source: PR
  2 of the `directly-integrated-harnesses-acp` plan, settled in its review.

## Templates

- undated (R-ZRHPM): helm schema 38 added the `launch_templates` table; source: I0863.1.
- undated (R-2ZF2Q, R-4X5BZ, R-5ETNV, R-E1FN4, R-HQ281, R-MDN9D, R-N5PTQ, R-QWZHF, R-TQZ9Q, R-Y9CTY, R-ZRHPM): protocol
  61 added the strict `name_kind` field: an older same-protocol supervisor would have refused a fixed-template reply
  while decoding the control frame and dropped its helm connection, so the bump refuses it at hello instead, with the
  normal update path still available; source: I0863.4.
- 2026-12-12 (R-MDN9D, R-QWZHF): the `grok-build` plan applied Cursor's repair requirement to templates that select or
  declare old Grok. Even an agent's shortcut-only edit saves the whole template.
- 2026-12-13 (R-MDN9D): the shared save check began refusing a command template (explicit Command kind or any command
  field set) that declares a shell or a directly integrated agent such as Antigravity (ACP), which application already
  refused on every use. Stored templates of that shape stay readable and repairable; the maintainer accepted that their
  editor now offers Delete permanently with no Undo (R-95N90). Source: triage outcome
  trailing-acp-command-template-allows-direct-agent, planned in the launcher-and-template-fixes plan.
- 2026-12-24 (R-HQ281, R-Y9CTY): stored template names holding `/` or `\` got the query form of the template routes,
  because the UI channel refuses an encoded separator in a path segment (R-B39R9). Relaxing that check was rejected.
  Source: triage outcome `template-name-with-slash-stuck.md`.
- 2026-12-26 (R-MDN9D): the `template-validation-and-stacking` plan left the store's shape check alone. Undo writes
  through the same route, so checking models and folders there would have made more stored templates require Delete
  permanently.
- 2026-12-26 (R-MDN9D, R-QWZHF): under the `template-validation-and-stacking` plan even an agent's shortcut-only edit
  must pass the value check before approval, since it saves the whole template. The store still accepts the previous
  values so Undo can restore them.
- 2026-12-26 (R-HQ281, R-Y9CTY): template renames got one atomic route, `POST /api/template-rename`, with both names in
  the JSON body, so a stored name holding `/` or `\` needs no query form. A fixed `rename` segment under
  `/api/templates/` would shadow `PUT` and `DELETE` of a template named `rename`. The change follows the maintainer's
  TODO entry from plan `templates-apply-what-they-show`, planned in `atomic-template-rename`.

## Composer and repository history

- undated (R-MBK41, R-P31HZ): helm schema 24 dropped schema-23 composer history during the upgrade. Schema 23 kept
  neither the cutoff timestamp a truthful fallback switch needs nor whether a folder's canonical path came from an
  accepted create rather than later browsing; composer history is convenience data, so an empty, coherent window was
  judged safer than inventing either fact; source: I0495.1.
- undated (R-2BTA1): helm schema 25 reset schema-24 composer history. Schema 24 kept only the timestamp attached to its
  sequence eviction cutoff, which cannot be turned into a safe timestamp/ID frontier when sequence and clock order
  disagree; resetting bounded suggestion data was the only honest upgrade, because the missing eviction history cannot
  be reconstructed; source: I0507.1.
- undated (R-FHEFS, R-S3MJX, R-SDCQG): helm schema 28 introduced repository provenance in the bounded create-admission
  transaction; source: I0496.4.
- undated (R-8RHAP, R-V97RC): helm schema 102 added the helm-wide repository history. Its migration seeded it from
  preserved ordinary and environment launch intent, using the stored timestamps across installations and, for a launch
  represented in both tables, the helm's admission time; source: I0497.3.
- 2026-12-24 (R-6AHDZ): the maintainer decided that Farhelm never takes away what the user chose last, so the user's own
  recent launches got a bound of their own. Until then they shared the window of 100 creates with command launches and
  agents' sessions, which pushed them out by design. Saying so in the rule was the alternative not taken. Source: triage
  outcome `agent-creates-evict-recent-setups.md`, plan `replies-match-session-changes`.
- 2027-01-02 (R-6AHDZ, R-VBKH2, R-2BTA1): Replace with keeps the session. Its place in history can be old enough to fall
  outside the window, so using it would teach the launcher nothing. Give each new agent its own place after the latest
  launch, leaving the host's sequence for the next create. See plan `keep-session-on-replace`.
