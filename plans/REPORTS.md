# Plan reports to review

One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is never rewrapped.

- [`experimental-agent-labels`](reports/experimental-agent-labels.report.md) landed 2026-12-14 in #5484, #5485, #5491, #5503, #5504, #5516, #5517: Fix experimental agent labels, tooltips, and model dropdown UX
- [`launcher-and-template-fixes`](reports/launcher-and-template-fixes.report.md) landed 2026-12-14 in #5467, #5473, #5475, #5479, #5481, #5487, #5506, #5522, #5525, #5528: Fix launcher recent setups, YOLO confirmations, and template editor
- [`terminal-tabs-menus-and-streams`](reports/terminal-tabs-menus-and-streams.report.md) landed 2026-12-14 in #5488, #5489, #5490, #5502, #5505, #5509, #5515, #5519, #5527: Fix terminal tab close state, session menus, file copy notices, and stream decode errors
- [`direct-agent-startup-and-replay`](reports/direct-agent-startup-and-replay.report.md) landed 2026-12-14 in #5532, #5533, #5534, #5535, #5536, #5538, #5539, #5540, #5541: Fix direct-agent Restart transcript carry, startup ordering, and replay notices
- [`settings-dialogs-and-focus`](reports/settings-dialogs-and-focus.report.md) landed 2026-12-14 in #5453, #5470, #5476, #5478, #5483, #5486, #5507, #5510, #5514, #5521, #5550: Fix Settings closing, dialogs, Wayland paste spec, and focus-return loose ends
- [`direct-agent-runtime-stability`](reports/direct-agent-runtime-stability.report.md) landed 2026-12-14 in #5526, #5530, #5542, #5543, #5545, #5547, #5549, #5551, #5556, #5558: Fix direct-agent ACP protocol parsing, stream sizing, link loss, and startup failures
- [`tunnels-and-transcript-links`](reports/tunnels-and-transcript-links.report.md) landed 2026-12-14 in #5520, #5529, #5531, #5537, #5555, #5561, #5570, #5573, #5580: Fix direct-agent link parity and tunnel error, overlay, hover, and consent handling
- [`core-regression-tests`](reports/core-regression-tests.report.md) landed 2026-12-14 in #5546, #5552, #5554, #5559, #5562, #5564, #5566, #5567, #5569, #5572, #5576, #5577, #5578, #5583: Close helm, supervisor, and desktop Settings/UI regression test gaps
- [`slash-command-selection`](reports/slash-command-selection.report.md) landed 2026-12-14 in #5459, #5469, #5477, #5508, #5560, #5581, #5584: Run only the command the user chose
- [`direct-agent-supervisor-lifecycle`](reports/direct-agent-supervisor-lifecycle.report.md) landed 2026-12-14 in #5548, #5553, #5557, #5563, #5565, #5571, #5574, #5579, #5585: Fix direct-agent Stop, Restart, Delete, reclaim, and pipe-inheritance lifecycle bugs
- [`config-export-import`](reports/config-export-import.report.md) landed 2026-12-14 in #5568, #5575, #5582: Export and import Farhelm configuration between laptops
- [`codex-profile-launches`](reports/codex-profile-launches.report.md) landed 2026-12-14 in #5402, #5406, #5411: Move Codex launches off the deprecated `-c` flag
- [`delete-leftover-agent-runs`](reports/delete-leftover-agent-runs.report.md) landed 2026-12-14 in #5586: Let Delete and Replace stop verified unreachable leftover earlier agent runs automatically
- [`direct-agent-test-gaps`](reports/direct-agent-test-gaps.report.md) landed 2026-12-14 in #5587, #5588, #5589, #5591, #5596, #5597, #5598: Close direct-agent, agent-host, and /clear test and fixture gaps
- [`maintainer-harness-tooling`](reports/maintainer-harness-tooling.report.md) landed 2026-12-14 in #5590, #5592, #5593, #5594, #5595, #5599, #5600, #5601, #5602, #5603, #5604, #5606: Fix maintainer drift, brick-test, boat, and screenshot harnesses
- [`acp-supervisor-prompt-queue`](reports/acp-supervisor-prompt-queue.report.md) landed 2026-12-14 in #5605, #5607, #5608: Move ACP prompt queueing into a single supervisor queue
- [`prompt-history-drafts`](reports/prompt-history-drafts.report.md) landed 2026-12-15 in #5615, #5617, #5620, #5630: Restore commands, drafts and uploads correctly
- [`direct-agent-clear-recovery`](reports/direct-agent-clear-recovery.report.md) landed 2026-12-15 in #5612, #5616, #5618, #5626, #5627, #5637, #5638, #5641, #5642, #5645: Fix direct-agent /clear recovery, checkpoints, and setting carry-over
- [`direct-agent-slash-menu-origin`](reports/direct-agent-slash-menu-origin.report.md) landed 2026-12-15 in #5614, #5619, #5621, #5622, #5624, #5625, #5628, #5631, #5632, #5634, #5636, #5639, #5640, #5643, #5646, #5649, #5650: Add ACP slash-menu origin labels, built-in precedence, and slash-menu polish
