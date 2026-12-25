# The docs send users to an unwritten page to learn what survives an update or reboot

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Before updating Farhelm or rebooting, a careful user wants to know whether their agents and shell tabs will survive. The
guide says "See What survives what for the full breakdown across disconnects, restarts, and reboots". They follow the
link and read that the page is planned but not written yet, followed by one long paragraph mostly about sandboxes,
containers and Antigravity (Farhelm). It does not say what happens to an ordinary session or a shell tab. They search
other pages, or do not dare to update.

## Details

`website/src/content/docs/docs/how-it-works/what-survives-what.md:10-16` holds the stub notice. The text under it calls
the page "the canonical statement of those guarantees; other pages link here rather than restating them".

Pages that link to it, all under `website/src/content/docs/docs/`: `index.mdx`, `get-started/first-session.mdx`,
`get-started/uninstall.md`, `using/work-in-a-session.mdx` (line 12 promises "the full breakdown"),
`using/stop-restart-resume.mdx` (line 186 promises "the full picture across app quits, updates, and reboots"),
`using/manage-hosts.mdx`, `using/tensorlake-sandboxes.md`, `using/update-and-uninstall.md`,
`agents/containerized-sessions.md` and `agents/antigravity.md`. Several of them give part of the answer themselves.

The facts for the table exist. `CONTRACT/durability-and-upgrades.md` and `CONTRACT/terminal-tabs.md` have the rules, and
R-RGH57 says that sessions depend only on their host staying up.

A fix writes the table for quitting the app, restarting or updating a host's service, and rebooting the host, with rows
for the agent, shell tabs, terminal contents and the conversation. Until then, the links could stop promising a full
answer. Docs pages change only in dedicated docs sessions (`website/AGENTS.md`).

Confidence: confirmed from source; the published site was not checked. Suggested bucket: `other`, because parts of the
answer are on other pages and the page itself loses nothing. Possible cover: `website/AGENTS.md` says that planned pages
are stubs "so that the shape of the site is visible and other pages can link to them already". That explains the stub,
but not sentences that promise it has the full answer.

This came from the whole-product user-experience review. It was read from source and not reproduced.
