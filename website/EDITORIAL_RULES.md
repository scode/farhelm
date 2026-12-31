# Editorial rules for the docs website

How the pages on this site should read: who they are written for, which words they may use, and how they hand the reader
from one page to the next. Reading this file is required before any change under `website/` (except dropping an internal
pointer note in `website/docs-notes.d/`); `AGENTS.md` says so too. Its "Every page is user facing", "Vocabulary", and
"Rules from feedback" sections are also the authoritative vocabulary source for in-application UI copy
(`.agents/user-facing-text-review.md`). The site's mechanics (link syntax, the sidebar, stub pages, formatting traps)
are in `AGENTS.md` beside this file.

The goal is documentation that agents can mostly write and that still reads as if someone who cared wrote it. That only
works if the maintainer's corrections stick, so this file is not a finished style guide. It grows from feedback on
drafts, and [Learning from feedback](#learning-from-feedback) at the end says how. Follow that section whenever the
maintainer comments on, or edits, wording you drafted for this site.

## What the site is not

NOTE: This is not reference documentation, and it is not a copy of the specs. The module spec tree (the product spec
under `CONTRACT/`, and each module's `CONTRACT.md` and `INTERNALS.md`) stays the authority on behavior. A page must
agree with it, but it explains what the behavior means for the person using Farhelm rather than restating the spec.
Complete reference material (every flag, every field) is out of scope for now.

## The Overview page is the maintainer's

The Overview page is the docs front page at `/docs/`, the sidebar's "Overview" entry, rendered from
`src/content/docs/docs/index.mdx`. `.agents/docs-media.md` and the README scripts call it "the landing page". Agents
edit it only when the maintainer asks for that specific edit, in conversation or in a TODO entry or plan of theirs that
names the Overview page. The maintainer edits its wording by hand, sentence by sentence, and an agent improving it on
its own initiative undoes that work.

That covers everything the page shows, including the words in its drawings: the pillar titles and the how-it-works text
are written in `scripts/render-svgs.mjs` and drawn into the SVGs under `src/assets/intro/`. Re-running that script after
a requested change to the brand mark is fine as long as the Overview's words stay as they are.

It holds even when another change seems to require touching the page: a link to a page you renamed or moved, prose its
own comment says to keep in step with the README's introduction, a term that changed in the vocabulary lists, or a stub
it points at that you just wrote. Do not edit it. Tell the maintainer what would need to change, show the exact edit you
propose, and leave the decision to them. When the rest of your change cannot work without that edit (the build fails on
a link the Overview page holds, for example), the change waits for the maintainer's answer; do not land it broken, and
do not route around the rule by keeping the old page alive under its old name. A request to rewrite "the docs" or "every
page" does not cover the Overview page either; ask.

One edit is exempt: "Refresh the README screenshot" in `.agents/docs-media.md` has `scripts/publish-readme-hero.sh`
rewrite the screenshot URL between the markers in this page, and committing that one-line change is part of the refresh.

## Who the pages are for

Someone running Farhelm, not someone working on it. Aim for a good experience before completeness: accessible,
pragmatic, organized around what the reader is trying to do. Lead with the effect on the user and keep mechanism to the
minimum needed to use the thing well. Write in the second person and in plain words, following the maintainer's voice.

The site is meant to go live when the README's "you probably should not use this" notice comes down. Write for that
reader; do not carry the notice, or notes about the documentation's migration from `docs/`, into the pages.

## Every page is user facing

This rule is not negotiable. Every sentence on this site is written for a person using Farhelm, in the words that person
would use. The specs, the code, and the development history all have their own vocabulary, and it leaks into drafts
easily, because it is the vocabulary an agent reads while researching a page. Do not let it through.

Never use internal jargon unless the page cannot do its job without it. When a term really is unavoidable, do not assume
the reader knows it: say what it means in plain words where it first appears on the page, and link its canonical page if
it has one. Describe what the user sees and does ("the session's status changes to waiting") rather than the mechanism
that causes it. Name things the way the UI names them, and when in doubt, write the sentence the way you would say it to
someone sitting next to you who has never read the source.

Before finishing a page, reread it as that reader and check every term against the vocabulary lists below.

## Vocabulary

This section is how the site learns its own vocabulary. It has two lists: jargon that should not appear on the site, and
terms that are settled as user-facing concepts. Each entry carries a short note: for jargon, what to say instead; for a
user-facing term, how a page introduces it. A term on neither list that sounds like it came from the specs or the code
is jargon until decided; if a page needs it, ask the maintainer and record the answer here. Terms the maintainer rules
on while reviewing a draft are recorded the same way, per [Learning from feedback](#learning-from-feedback).

### User-facing concepts

- **session**: one agent running in one working directory on one host, with its terminal. The central unit of the whole
  product.
- **host**: a machine that runs sessions, your Mac or a Linux machine.
- **helm**: the one program that shows you every host's sessions and serves the UI. Introduce it in Get started or on
  [The pieces](/docs/how-it-works/the-pieces/); on other pages, just link it without repeating a parenthetical
  definition. (Updated by the maintainer, 2026-12-16.)
- **supervisor**: the program on each host that keeps that host's sessions running. Introduce it in Get started or on
  [The pieces](/docs/how-it-works/the-pieces/); on other pages, just link it without repeating a parenthetical
  definition. (Updated by the maintainer, 2026-12-16.)
- **agent**: the coding agent a session runs (Claude, Codex, and so on).
- **harness**: the agent program a session runs, as the UI names it ("choose a harness"). Use it where the reader is
  looking at those UI labels; plain prose can say "agent".
- **session launcher**: what you start a session from. Use this name, not "launch dialog" or "launch composer".
- **status**: what the session list says an agent is doing: running, waiting (it needs you), idle, exited, interrupted,
  or error. Use these words, the ones the UI shows.
- **a terminal**, **shell command**: say "run this shell command" or "in a terminal", never "in Terminal": readers use
  whatever terminal app they like, and the macOS app called Terminal is only one of them. (Stated by the maintainer,
  2026-10-04, on Add a remote host's "has to work in Terminal".)
- **login shell**: the shell your account starts with on a machine. Use it as is where a page needs it. (Approved by the
  maintainer, 2026-12-23.)
- **reboot**: a machine (your Mac, a host) shutting down and starting again. Say reboot, never "restart", which is kept
  for software: a session, Farhelm, an agent. (Stated by the maintainer, 2026-10-04, on Your first session, where "your
  Mac restarts" could be read as restarting a program.)
- **folder**: a file system directory, in prose, callouts, and alt text alike; use "folder" consistently everywhere
  rather than "directory". (Updated by the maintainer, 2026-12-16, replacing the earlier "directory" rule.)
- **navigation rail**: the column of icons down the left edge of the sidebar: your hosts' marks, then **Add host**, the
  bell (**Notifications**), **Hosts**, the gear for Settings, **?** and **»** (Expand navigation rail) at its foot.
  Introduce it once in Get started or on [Manage hosts](/docs/using/manage-hosts/); on other pages, just name or link it
  without repeating the parenthetical definition. Not "host rail", the spec's name: the rail is not specific to hosts
  and may hold more later. (Stated by the maintainer, 2026-10-30; repetition dropped, 2026-12-16.)
- **+ (New session)**: the button that opens the session launcher, now an icon. Quote it as **+** (New session), not
  **New**. (Chosen by the maintainer, 2026-10-30.)
- **host and environment names**: use **your Mac** (or **local host**), **remote host** (or **SSH host** when talking
  specifically about SSH), **Tensorlake sandbox** and **sandbox session**, and **container host** and **container
  session**. Introduce a **sandbox session** as a session in a Tensorlake sandbox of its own, created from a recipe when
  the session starts, and link
  [Give each session its own sandbox](/docs/using/tensorlake-sandboxes/#give-each-session-its-own-sandbox). (Updated by
  the maintainer, 2026-12-16; incorporates the 2026-11-13 **sandbox session** / **container session** decision.)
- **managed checkout**: a fresh clone of a GitHub repository that Farhelm creates and manages for a session. (Confirmed
  by the maintainer, 2026-12-16.)
- **trash**: where Farhelm moves a managed checkout when you delete its last session on a local or remote host, so you
  can clean it up from the session list. Say **trash** / **trashed**, never **archive** / **archived**. (Confirmed by
  the maintainer, 2026-12-16.)
- **folder trust**: letting an agent automatically trust a folder (running its repository hooks, settings, and commands)
  without prompting. Say **folder trust** consistently rather than mixing "workspace trust" and "folder trust". (Settled
  by the maintainer during the in-app wording pass, 2026-12-16.)
- **approval dialog**: the prompt Farhelm shows when an agent asks to create, change, or delete sessions, edit launch
  templates, manage hosts, or open a link. Say "approval dialog", never "approval card" or "card". (Stated by the
  maintainer, 2026-12-16.)
- **Antigravity (Farhelm)**, **Claude (Farhelm)**, and **Codex (Farhelm)**: the experimental ways to run Antigravity,
  Claude Code, or Codex inside a Farhelm-drawn transcript and prompt editor rather than their terminal UIs. Never call
  them "direct agents". Their names on the command line stay `antigravity-acp` (`--agent antigravity-acp`),
  `claude-direct` (`--agent claude-direct`), and `codex-direct` (`--agent codex-direct`). (Confirmed by the maintainer,
  2026-12-16; renamed from Antigravity (ACP), 2026-12-22; Codex (Farhelm) added, 2026-12-27; Claude (Farhelm) added,
  2027-01-01.)
- **session actions**: **Restart** restarts the agent and resumes its conversation; **Replace** starts a fresh session
  in the same folder; **Clone** opens the session launcher pre-filled with the session's choices; **Stop** ends the
  running agent while keeping the session in the list; **Delete** removes the session. Keep **Restart** (the UI action)
  distinct from "resume" (what Restart does to the conversation). (Confirmed by the maintainer, 2026-12-16.)

### Jargon

- **provisioning**: say "setting up Farhelm on the host" or "adding a host".
- **registry**, **host registry**: say "your list of hosts".
- **install identity**, **registry row**: rephrase around the host the user added; readers never need these.
- **launch composer**, **structured launch**: say "the session launcher" or "starting a session".
- **agent kind**: rephrase as "which agent this is" until the maintainer settles a UI name.
- **conversation identity**, **conversation capture**, **conversation reporter**: say what the user gets ("Resume opens
  the conversation you were in").
- **hook injection**: describe the effect, not the mechanism.
- **pane**, **socket**: say "the session's terminal".
- **approval card**, **card**: say "approval dialog". (Stated by the maintainer, 2026-12-16.)
- **direct agent**: say **Antigravity (Farhelm)**, **Claude (Farhelm)**, or **Codex (Farhelm)**, or describe it plainly
  (a session Farhelm draws itself with a transcript and prompt editor). "Direct agent" is internal terminology. (Stated
  by the maintainer, 2026-12-16; Claude (Farhelm) added, 2027-01-01.)
- **prepared checkout**, **spare checkout**: do not name this as a concept; describe what it does for the user — Farhelm
  keeps a cached copy of the repository in the background to make starting the next managed checkout faster. (Stated by
  the maintainer, 2026-12-16.)
- **ordinary host**, **ordinary session host**, **persistent host**, **recipe host**, **disposable environment**,
  **session-owned sandbox**, **session-owned environment**: use the specific user-facing name instead (**your Mac** /
  **local host**, **remote host** / **SSH host**, **Tensorlake sandbox** / **sandbox session**, **container host** /
  **container session**). (Agreed by the maintainer, 2026-12-16.)
- **archive**, **archived** (for Trash): say **trash** / **trashed**. (Settled by the maintainer, 2026-12-16.)
- **workspace trust**: say **folder trust** consistently (except for Pi, which approves project settings and
  extensions). (Settled by the maintainer, 2026-12-16.)
- **before launch kinds**, **connection actor**, **host installation**, **in this helm's state**, **conversation
  reporting**, **recorded permission**: internal implementation/spec terms; describe what happened for the user in plain
  words (e.g. "created with an older version of Farhelm", "disconnected", "saved in Farhelm", "can't resume
  conversations"). (Established during the in-app wording pass, 2026-12-16.)

## Cross-reference liberally

Every fact has one canonical page, and every other page that touches it links there instead of restating it. What
survives a restart, for example, lives in `how-it-works/what-survives-what.md`; a guide that mentions a restart links to
it rather than paraphrasing it. Link a concept on its first mention in a section whenever it has a page of its own, and
end a page by pointing to where the reader goes next. When in doubt, add the link: a redundant link costs a reader
nothing, a missing one sends them searching. How to write the link is in `AGENTS.md`.

## Rules from feedback

Rules the maintainer has stated or approved while reviewing drafts, recorded per
[Learning from feedback](#learning-from-feedback). They bind as much as the sections above. Each one gives the guidance
and the example that prompted it, with the date.

- Show the UI with real screenshots, annotated with red arrows and callouts, instead of narrating it in prose. The
  screenshots are captured from the real UI and can be refreshed against the latest main, the way the README screenshot
  is; they are never drawn or edited by hand. (Prompted by the first draft of
  [Start a session](/docs/using/start-a-session/), which walked through the session launcher's buttons in words only,
  2026-10-03.)
- Tell as much as possible with the annotated screenshot alone, starting with what matters most; where possible it
  stands on its own. A callout may take a sentence or two to explain what a control does, not just point at it: the
  permissions callout says what default and yolo each mean, not only "No approval prompts". The text then fills in what
  the image does not carry: things outside it, and detail about something it calls out that is too much to keep in a
  callout. Assume the reader can see the screenshots. Do not spend a run of sentences or bullets on what the screenshot
  already shows; naming a control in the text is fine where plain readability calls for it, as a judgement call rather
  than a ban. (Prompted by the second draft of Start a session, whose harness screenshot had terse callouts and was
  followed by bullets restating the controls it showed, 2026-10-03.)

- When a screenshot demonstrates something, use it the way a person actually would. Show the common case first, and
  demonstrate an option (a prefix, a flag) with a case that needs it, not one where it is redundant. (Prompted by the
  search shot on Start a session, which typed `harness:` when plain `claude` finds the same thing; it became two shots,
  `claude` and `name: fix login bug`, 2026-10-03.)

- Leave out guarantees about edge cases the reader never acts on, internal implementation details, and PR-by-PR
  enumerations of caveats. Users do not care about internal storage layouts, cache naming, historical migration details,
  or long lists of rare corner cases. A few concrete examples or a genuinely critical caveat are fine; a wall of
  exhaustive qualifications means the prose is copying the spec instead of helping a user. (Originally prompted by
  Approve what agents do, 2026-10-11; strengthened by the maintainer, 2026-12-16.)
- Never mention the Linux desktop app anywhere on the site — no Linux shortcuts, no Linux UI caveats, no "on a Mac"
  qualifiers that imply a supported Linux desktop app — except in the specific context of stating that a Linux desktop
  app is not yet supported. Linux as a remote host is supported and documented as usual. (Stated by the maintainer,
  2026-12-16.)
- Apply these same editorial rules to screenshot callouts in `scripts/docs-shots/*.py`: keep every callout user-facing,
  didactic, and focused on what matters to the person using Farhelm. (Stated by the maintainer, 2026-12-16.)
- State current limitations plainly without repeating internal spec rationales ("Why:" notes) as if they were permanent
  design constraints. Explain _why_ a limitation exists only when the reason genuinely helps the reader understand what
  to do or expect. (Prompted by [Antigravity](/docs/agents/antigravity/), which repeated an internal hook rationale for
  why terminal Antigravity lacks automatic `farhelm agent` instructions, 2026-12-16.)
- Keep hardware and architecture qualifiers (such as "Apple-silicon") on install and setup requirement pages rather than
  repeating them in overview or general prose. (Prompted by the Overview intro's "remote Linux machines and
  Apple-silicon Macs" → "remote Linux machines and Macs", 2026-12-17.)

## Learning from feedback

This applies whenever the maintainer reviews wording an agent drafted for this site, interactively or in a later
session: a comment in conversation, a rewrite they dictate, or an edit they make to the page themselves (diff the page
against your draft to see what they changed; their edits are feedback even when they say nothing about them).

First apply the feedback to the draft. Apply exactly what was asked; a correction to one sentence is not permission to
rework the paragraph around it.

Then ask whether the correction would apply beyond the sentence it was given on. The useful signals are a word called
jargon or approved for users, a shape of sentence the maintainer rewrites, a kind of detail they cut or add, an ordering
they change, or a tone they push back on. A correction that only fixes one fact on one page is applied and not recorded.
A correction an existing rule already covers means that rule was missed or is unclear; say which, and offer to sharpen
it if it is unclear.

A rule gets into this file two ways, and only two:

- The maintainer states it as a rule in so many words ("X is jargon, say Y", "never open a page with a definition").
  Record it.
- The agent sees a generalization in the feedback. OFFER it: at the end of the reply that applies the correction, quote
  the exact rule you would add and where it would go, and record it only on a yes. Never record an inferred rule on your
  own judgment. This file is the maintainer's opinions, and a guessed one would steer every future draft.

Offer when the generalization looks useful, even if you are not sure; a declined offer costs one line. Do not hold
offers back for a batch at the end of the session: by then the example that prompted it is cold.

Recording a rule:

- Terms go in the [Vocabulary](#vocabulary) lists with their note. Everything else goes in
  [Rules from feedback](#rules-from-feedback) as one bullet: the guidance first, then the example that prompted it
  (before and after, when the maintainer rewrote a sentence), then the date.
- When a new rule refines or contradicts an existing one, rewrite or remove the existing rule rather than adding a
  second one beside it, and say in the offer that you are doing so.
- Record the rule in the same change as the page edit that prompted it, so the two land together.
- If the rule would also apply to release notes, say so when offering it. `releasing/EDITORIAL_GUIDANCE.md` is the
  equivalent file for changelog wording, and the maintainer decides whether the rule goes there too.
