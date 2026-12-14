# decode_repositories() validates via parse_github_repo() without canonicalizing to lowercase, allowing duplicate case-variant repository history rows

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6

## TLDR

Importing a configuration bundle containing mixed-case GitHub repository names (or both `Owner/Repo` and `owner/repo`)
stores non-canonical spellings in repository history, producing duplicate suggestions in the launcher and preventing
later launches from deduplicating them.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### decode_repositories() validates via parse_github_repo() without canonicalizing to lowercase, allowing duplicate case-variant repository history rows

Reviewer record `config-bundle-store-export-load/f3` (finding, log line 11); location:
`crates/farhelm-helm/src/store/config_bundle.rs:2487`.

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6 (also verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: Importing a configuration
bundle containing mixed-case GitHub repository names (or both `Owner/Repo` and `owner/repo`) stores non-canonical
spellings in repository history, producing duplicate suggestions in the launcher and preventing later launches from
deduplicating them. Details: In `crates/farhelm-proto/src/github_checkout.rs:214-234`, `parse_github_repo()` accepts
mixed-case input and normalizes `owner` and `name` to lowercase (`R-V4HG8`: 'identity is lowercase'). The live table
`github_repository_history` (`crates/farhelm-helm/src/store/repository_history.rs:16-19,88-93`) enforces case-sensitive
`github_repo TEXT NOT NULL UNIQUE`, relying on writers storing canonical lowercase `owner/name` so
`ON CONFLICT (github_repo)` deduplicates and `GET /api/github-repositories` returns distinct repositories (`R-HZ6W7`).
However, `decode_repositories()` (`crates/farhelm-helm/src/store/config_bundle.rs:2473-2497` at eb65f30a; lines
2483-2507 in 29c9589e) only checks `parse_github_repo(repo).is_err()`, discards the normalized `GithubRepo`, and returns
the raw `String` rows to `apply_contents()` (`REPOSITORY_INSERT`, line 2888). If a bundle holds `Owner/Repo` (or both
`Owner/Repo` and `owner/repo`), both rows are valid under SQLite's case-sensitive UNIQUE constraint, both are imported
verbatim, `repository_history::list()` (`repository_history.rs:106-116`) parses both into identical `owner/repo` entries
returning duplicate suggestions, and future `record("owner/repo")` upserts never update or replace the `Owner/Repo` row.
Validation basis: confirmed by source inspection of `config_bundle.rs:2473-2497,2886-2889`,
`github_checkout.rs:214-234`, and `repository_history.rs:16-19,88-116` (not executed). How to verify: inspect
`decode_repositories()` vs `parse_github_repo()` and `repository_history::record()`/`list()`. Fix: Either refuse any
repository string not already equal to `parsed.canonical()`, or normalize to `parsed.canonical()` and deduplicate
newest-first before reversing in `decode_repositories()`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-store-export-load/f3` (finding), group `config-bundle-store-export-load`, findings log line 11
