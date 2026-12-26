# Files with brackets or parentheses in their path, such as app/[id]/page.tsx, can never be clicked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Next.js and SvelteKit projects, folders are named `[id]` or `(group)`. When an agent prints
`app/users/[id]/page.tsx`, hovering it does nothing, while `app/users/page.tsx` on the line above can be downloaded. The
same goes for names such as `report(1).pdf`. Nothing explains the difference, so file links look unreliable in those
projects.

## Details

`DELIMITERS` (`crates/gui/farhelm-grid-model/src/paths.rs:66`) contains every bracket and quote, and `path_tokens`
(143-173) splits a chunk at them. `app/users/[id]/page.tsx` becomes `app/users/`, `id` and `/page.tsx`: a folder, a
plain word, and an absolute path that does not exist. The host check fails silently for both paths.

Verify with `text_links("app/users/[id]/page.tsx")`.

Fix: keep a balanced pair of brackets inside a token when path characters touch it on both sides, or when it precedes
the extension, and trim only unbalanced outer brackets. Text such as `(see src/main.rs)` and Markdown's
`[name](src/main.rs)` must keep working. `parenthesis-cuts-printed-address.md` plans the same kind of trimming for web
addresses.

Confidence: confirmed from source.

Suggested bucket: `other`. A convenience is missing and nothing wrong happens.

Possible cover: the summary of R-E1B0S (`crates/gui/farhelm-grid-model/CONTRACT.md:21`) says "Accepted gap: whitespace,
quotes and brackets delimit printed paths, so a file name with spaces is never offered". Its detail section says nothing
about brackets and gives no reason, and R-9DENH accepts only whitespace. Triage should decide whether brackets were
meant.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
