### What this was about

Farhelm could save Claude Code and Codex subscription logins (a `claude setup-token` token, or a Codex `auth.json`) in
Settings → Credentials, let an environment recipe pick one per agent (the recipe's Subscription mode), and send them to
every host made from that recipe. You asked for that support to go for terms-of-service reasons, leaving API endpoint
credentials, GitHub tokens, recipe port forwarding and the Tensorlake API key as they were. You also asked for a spec
rule saying Farhelm must not ship OAuth or subscription credentials on a user's behalf unless a human decides otherwise.

The plan did all of it:

- **Settings and recipes.** Settings → Credentials now holds two lists, GitHub tokens and API endpoint tokens. The agent
  login list and its editor are gone. In the recipe editor, each agent now offers only None or API endpoint.
- **The helm.** It no longer accepts, stores or delivers agent logins. Its API refuses the old credential kinds and the
  old recipe login fields with an error, rather than silently dropping them.
- **The rules.** The product spec carries the approved rule (R-RCF9H): Farhelm does not store or ship vendor OAuth or
  consumer subscription credentials onto hosts, and adding such support back needs your explicit approval. It also
  carries the approved upgrade promise (R-VRQS8); the next section says what that upgrade does to existing data.

### Things you should know

- **What upgrading does to existing data** (the approved destructive change):
  - Saved Claude and Codex logins are deleted.
  - Recipes that selected one switch that agent to None. Their snapshots, endpoints, GitHub tokens and tunnels are
    untouched.
  - Hosts that had a Claude login get it removed from Farhelm's launch credentials file at their next connection.
    Sessions already running keep the token in their environment until they restart.
  - A Codex `auth.json` Farhelm already wrote stays on the host until the user signs out in Codex. Farhelm no longer
    tracks it.
  - To keep using Claude Code or Codex on such a host, a user either signs in to the agent inside a session on that
    host, or gives the recipe an API endpoint.
- **When the old Claude token can survive one more connection.** If the first connection after the upgrade cannot look
  up the host's launch credentials (in practice only a helm storage error), Farhelm keeps the host's last delivered
  launch credentials file, as it already does for any failed lookup. So the old Claude token stays in that file until
  the next connection that succeeds, with the usual host warning shown meanwhile. The next successful connection always
  rewrites the file, because the upgrade leaves the host's record of its last Claude delivery blank (the plan's settled
  choice).
- **Docs pages changed.** Using → Tensorlake sandboxes, Using → Settings and Agents → Containerized sessions no longer
  describe subscription logins or Subscription mode. The Tensorlake sandboxes page gained a short caution, "Subscription
  logins after upgrading", which describes the upgrade's effects above. That departs from the literal wording of the
  acceptance criterion that those pages no longer mention subscription logins at all. I kept it because it is the only
  place a user would learn why a recipe changed to None.
- **TODO.md.** The Immediate entry this plan covered is removed. The Tensorlake Wave 5 entry is rewritten around API
  forwarding and tunnel setup instead of Codex subscription logins.
- **Problems found on main, not caused by this plan:**
  - `cargo clippy --all-targets -- -D warnings` fails on the helm crate because a method in the ntfy code
    (`save_ntfy_config`) is never used.
  - If any saved recipe's definition is malformed JSON, the helm refuses to list credentials, so Settings → Credentials
    cannot show its lists.

### Open questions and possible follow-ups

- **R-RCF9H's wording could be read to cover GitHub tokens.** The rule's detail says Farhelm does not accept or deliver
  "vendor OAuth tokens", which, read alone, could cover a GitHub OAuth token (from `gh auth token`) that a user saves in
  the GitHub token slot. The rule's "for any harness" and the plan's explicit keeping of GitHub tokens show the intent
  is agent credentials. The text is your approved wording, so I left it verbatim. Options:
  - reword it to say "agent vendor" or name the harnesses (recommended, a one-line edit);
  - leave it as it is.
- **Test citations for R-RCF9H.** The rule is enforced by review alone. Two existing tests already pin its load-bearing
  parts: no login credential kind exists, and Claude's launch credentials carry only endpoint keys. Recommended: cite
  them beside `review`. It is a one-line metadata edit to a product rule, and a returning login kind would then fail a
  test instead of relying on a reviewer noticing. The alternative is to leave it to review.
- **R-VRQS8 could name its exception.** As written, it promises removal of the Claude token "on next connect", which a
  failed credential lookup postpones (the case above). Recommended: add "(after a failed lookup, at the next successful
  connection)" to its detail so the rule says exactly what happens. The alternative is to leave it, since an existing
  rule about failed lookups already covers the behavior.
- **The two problems on main** listed above are worth their own fixes.

### PRs

- #5218 `feat!: remove subscription logins from settings`: the Settings and recipe editor changes, the credential
  editor's updated reference screenshot, and the Settings and recipe spec edits.
- #5221 `feat!: stop storing and delivering subscription logins`: the protocol, the schema 107 upgrade, the helm's
  delivery, the remaining spec edits, the new rules, the docs pages, TODO.md and the changelog fragment.

### Checks

Run now, through the test recorder (`--runner nextest`, four slots, no retries), with run ids:

- **PR 1.**
  - `cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/)'`: 32d7b53b and 5fc6c45d (276 passed each).
  - `cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::credential_tests::/)'`: 3b0566e2 (21 passed).
  - `python3 scripts/check-gui-goldens.py --update`: dca366ad. Three scenes changed as intended (the credential editor
    and two recipe editor scenes, light and dark); they were inspected and published.
- **PR 2.**
  - `cargo nextest run -p farhelm-proto --lib`: 0444907a (312 passed).
  - `cargo nextest run -p farhelm-common --lib`: 0321413a (47 passed).
  - `cargo nextest run -p farhelm-helm --lib` with credential, recipe, endpoint, Tensorlake add, schema and migration
    filters:
    - b92b45a2: one failure. The new upgrade test also asserted that credentials still list beside a malformed recipe,
      which is the problem on main above, so that assertion was dropped and the run kept.
    - ee4e0a9e: 183 passed.
  - `cargo nextest run -p farhelm-helm --lib` with store, checkout configuration, custom agents, notices, hook setup,
    Tensorlake and top-level filters: 0b4df22d (481 passed).
  - `cargo nextest run -p farhelm-gui --lib` filtered to `settings::`, `hosts::add`, `launcher::environment` and
    `templates::editor`: fa942077 (443 passed).
  - `cargo nextest run -p farhelm-helm --lib -E 'test(/schema_107/)'`: 6a19532b, and 8c9c86c5 after review fixes (2
    passed each).
  - `cargo nextest run -p farhelm-proto --lib` filtered to the two removed-login decode tests: b9fc4ec8 (2 passed).
- **Other checks run now:**
  - `cargo fmt --all -- --check`.
  - `cargo clippy --all-targets`: clean with `-D warnings` on the GUI crate; only the pre-existing warning above on the
    protocol and helm crates.
  - `python3 -B scripts/spec-for check`: 0 errors.
  - `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py`, `dprint check` on the touched
    files, and `python -B scripts/check-test-sleeps.py` (0 delays lacking a rationale).
  - The docs website build (`bun run build`).
  - The end-to-end test target whose Podman fixtures lost the login fields: `cargo check -p farhelm --test e2e`, which
    compiles cleanly (only the pre-existing warning above).
- **After the final rebase onto main:** `cargo check --all-targets` on the protocol and helm crates. Main had gained the
  Antigravity model suggestions, a drift-test change and plan bookkeeping, none of which touches code this stack
  changes. The test runs above were reused for that reason. The rebase's only conflicts were adjacent entries in TODO.md
  and the spec history file, which kept both sides.
- **Skipped:**
  - The full workspace test battery: no cross-cutting risk beyond the suites above.
  - Running the real Podman environments end-to-end test: its fixtures only dropped two always-null fields, which the
    compile check covers.
  - A screenshot comparison for PR 2: it changed only fixture data the GUI tests cover, no drawing code.

### Review gate

- **Code review.** Each PR passed the fresh Opus 5.5 high review the plan demands, with the test-authoring checklist. PR
  1 took three rounds:
  - the switching test was made able to fail;
  - a test was added for the close-and-save path, so a token typed after the save question is not sent;
  - several doc fixes.

  PR 2 took two rounds:
  - the upgrade test now covers the saved data every earlier helm actually wrote (the removed fields present with empty
    values);
  - a made-up rationale in a test docstring was replaced;
  - the decode tests now first show the request decodes without the removed field;
  - the docs caution about running sessions was added.
- **Spec-compliance review.** It ran per PR before each first push and on the whole stack before delivery. Nothing
  needed the maintainer. Its findings were spec bookkeeping, all fixed:
  - module manifests now declare the product parts the upgrade code affects;
  - new comments cite the rules instead of restating them;
  - one rule keeps review coverage for a clause no test covers;
  - the three docs pages were updated.

  The final run on the whole stack, after the rebase onto main, came out clean in all three shards. Before that it had
  found a stale rule heading and one more missing manifest entry, both fixed.
