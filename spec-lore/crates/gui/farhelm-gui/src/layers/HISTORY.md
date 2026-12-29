# History: crates/gui/farhelm-gui/src/layers

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-28 (R-DBKX9) The maintainer kept immediate dismissal for Rename, including group and quick-launch naming, in
  plan `safe-approval-return`. Enter on the name saves it, so the field itself wouldn't be a safe place to return from
  an approval card after skipping Cancel.

- 2026-12-28 (R-MRDFC, R-7W585) The transcript web link menu stays at the pointer's opening position while its link
  remains live. A reply can disappear while the user is choosing a command. To keep Enter out of the draft in that case,
  extend the 2026-12-26 list of guarded menus to include this one. This follows from the maintainer's menu choices in
  plan `direct-agent-web-labels`.

- 2026-12-26 (R-X7RG1, R-MJM9P, R-7W585): a menu that closes itself gives no warning, so a key meant for it could reach
  the agent. Plan `menu-escape-focus-and-waiting-forms` (TODO `pf-019`) names only the session, group, marked-session
  and host menus, however opened. Other popups leave the next Enter alone.

- 2026-11-14 (R-6MZVY): the maintainer decided that the initial announcement batch, refused because the user typed or
  clicked first, stays unseen until a later window start or reset (dated in `layers.rs`'s module docs; the old spec gave
  no date); source: I0099.23.
- 2026-11-15 (R-GZTRS): the foundations owner chose to draw the launch pill above every dialog but the raised tunnel
  consent dialog (rung 3), departing from the old app's element-order split (dated in `layers.rs`'s ladder); source:
  I0101.9.
- 2026-11-15 (R-JTDP4): the foundations owner decided that the raised tunnel warning's veil stays under the approval
  cards (rung 4), so the product's "remain usable" wins over the old app's blocking backdrop (dated in `layers.rs`'s
  ladder); source: I0103.3.
- 2026-12-11 (R-X9JFN, R-PCNBW): added the direct agent's slash-command menu to the popovers that never take focus, and
  gave the layer manager a named placement above the anchor (`Anchor::above`) for it, with the same flip and clamp as
  the placement below, instead of an owner-computed `Placement::By`; source: executor decision in the
  `acp-slash-commands` plan.
- 2026-12-11 (R-X9JFN): `Placement::Above` also caps the layer's height to the room above its anchor, laying the layer
  out at prepaint as a width-matching one is, so the cap uses the anchor's bounds in the frame being drawn. A cap the
  owner computed from the last frame's bounds left one frame in which the old height met the new anchor; source:
  executor decision in the `acp-slash-commands` plan, answering an independent review's finding.
- 2026-12-11 (R-X9JFN): the height cap became the owner's opt-in (`Anchor::capped_to_room_above`), because capping every
  `Placement::Above` layer made every one fit and so took away the flip below the placement promises; the cap also no
  longer clips the layer, which had cut off the surface's own drop shadow, so content that must fit lets itself shrink;
  source: executor decision in the `acp-slash-commands` plan, answering an independent review's third round.
- 2026-12-11 (R-JARBF, R-X9JFN): the placement above an anchor and its opt-in cap moved out of R-X9JFN, whose subject is
  which popovers never take focus, into a rule of their own, R-JARBF. The cap also gained the opener's least room: below
  it the layer manager draws the popover not at all, deciding against the anchor in the frame being drawn, so the slash
  menu needs no frame of its own to re-measure (that frame had needed a lint exception outside the exception owners,
  R-6ZC3N); source: executor decision in the `acp-slash-commands` plan, answering the stack's spec-compliance review.
- 2026-12-13 (R-3EVZS, R-PKRA3): R-3EVZS, which recorded that a display-only surface over a link disclosure (the
  sequence pill, the launch pill, a tooltip) did not refuse the click, a known gap against R-7RPY1 and R-M5XPE, was
  removed when the layer manager began counting those surfaces' painted bounds as a cover; R-PKRA3 now states the cover
  check; source: triage outcome `trailing-tunnel-overlay.md`, executed in the `tunnels-and-transcript-links` plan.
- 2026-12-24 (R-X7RG1, R-MJM9P): a direct agent's editor keeps Escape whatever it holds, as do the buttons beside a
  form's line. The guard that swallows a quick second Escape after the slash menu (R-B6QNX) matters more since then:
  that press used to find a draft in the editor and do nothing, and would now stop the agent. Source: plan
  `stop-first-then-clear`.

retired: R-3EVZS

## The old app's z-order

- undated (R-GZTRS): each rung of the ladder names what the old app drew there and at what z-index, taken from the
  ladder comment at `.header-confirm` in the old `app.css` at reference commit `24bc0580`, which `layers.rs`'s module
  docs cite by line: row menus at 20, header questions at 30 and modal backdrops at 40 (rung 2); the progress pill at
  40, level with the dialogs (rung 3); the tunnel consent dialog and its backdrop at 50, over the cards (rungs 4 and 7);
  the approval cards at 45 (rung 5); `.launch-sequence-indicator` at 50 (rung 8); `.farhelm-tooltip` at 50 (rung 9);
  source: I0104.2, I0105.1 to I0113.1.
- undated (R-GZTRS, R-8WQ97): in the old app the dialogs sat at z-index 40 beside the old launch pills, except the
  tunnel consent dialog at 50, which was always above them. Among the 40s element order decided: the launcher, the quick
  switcher, the templates dialog, the checkout trash dialog and the Hosts panel's dialogs sat under the pills, and
  Delete, Stop, Rename and the app bar's dialogs (Settings and the help menu's) covered them; source: I0101.8.
- undated (R-4PRNS, R-JTDP4, R-XNZ0F): the old app drew the tunnel warning above the cards: its dialog sat at 50, above
  the cards at 45 (`.tunnel-consent-backdrop`); its backdrop sat at 50 with it and blocked every card while it was up;
  it would have drawn a dialog opened over the warning at 40, under it, and the old hosts dialog a card opened sat at
  40; source: I0103.2, I0103.6.

## How the port compared with the old app

- undated (R-AVV1M, R-VVCRW, R-GQFTN): short help and help in paragraphs are the old app's two hover help forms
  (paragraphs were its `data-tooltip-paragraphs`); card help is its `data-kind="card"`, at `min(310px, 100vw - 8px)`;
  source: I0115.1, I0115.2, I0115.3.
- undated (R-T05PQ): the launch pill's place copies the old `.launch-progress-pill`, fixed 20 pixels above the window's
  bottom; source: I0101.6.
- undated (R-8JZA6, R-D37B0): the old app landed focus quietly in a few host flows, keeping the ring but showing no
  help, and hid pointer help when the window lost focus; source: I0116.5, I0116.6.
- undated (R-T4VDT): the old app measured help from the border box and closed it on scroll; following the target is a
  deliberate difference; source: I0123.3.
- undated (R-B73XR): GPUI Kit Input's right-click menu was turned off because the old app's release builds had no
  right-click menu on text; source: I0124.4.

## Corrections at the spec split

- undated (R-MRDFC): the old spec said "SPEC.md has no menu opened at a pointer position"; the product does have one (a
  right press on a session row opens its actions menu at the pointer), still anchored to the row's ⋯ button; source:
  I0099.1.
- undated (R-3G09N): the old spec listed `DropdownMenu` among the Kit types banned by `disallowed-types`; it is banned
  through its `dropdown_menu` methods instead, and the clippy file bans more than the old spec listed; source: I0124.1.
- undated (R-48FS7): the old spec said the notice center was enforced only by the review gate; the clippy file also bans
  GPUI Kit's notification APIs; source: I0181.1.

## Popover dismissal hook

- 2026-12-22 (R-DBKX9, R-KB711, R-X7RG1): popovers take a dismissal hook as dialogs do, so that a direct agent's slash
  menu can tell Escape from every other close (R-51AQN). A close reason remembered by the layer manager was rejected:
  the hook already ran for exactly the closes the user aims at a layer.

## Presses on an approval card

- 2026-12-28 (R-EN4P4) In plan `safe-approval-return` the maintainer chose to keep Enter from either discarding or
  submitting edits when focus skips an exit that would lose them. The nearest button can be Save. On the page, Enter at
  home can submit a direct agent's optional answer once the pause expires. The maintainer accepted the extra navigation
  to get back to Cancel.

- 2026-12-24 (R-EN4P4, R-YNWCW): the maintainer decided "Ignore stray input everywhere" ("a press counts only for what
  it began on, the second half of a double-click never answers a question, a menu closes if its items change, and a held
  key counts only where it was first pressed"), and for the approval cards that "Clicking a card button leaves the
  keyboard where it was". Until then a press on Linux focused the card's button, and focus recovery moved to the nearest
  control of the question underneath once the card went, which could be Delete. A focus recovery that remembers the
  dialog's last control was not chosen: it is larger, and the keyboard would still be on the card while it is up. The
  card's scrolling text follows the same rule because a click there led to Delete the same way; source: the triage
  outcome `linux-card-answer-moves-focus-to-delete.md` and the `card-presses-hit-their-target` plan.
- 2026-12-24 (R-EN4P4): choosing a waiting request whose header holds focus became an exception to "a focused card
  control going away sends focus into the topmost dialog, or home" (R-613A0); source: the triage outcome
  `choosing-waiting-request-sends-focus-to-terminal.md`.
- 2026-12-26 (R-EN4P4, R-54J4H, R-613A0, R-P1QYF): the maintainer chose Shift+Cmd+A on a Mac and Ctrl+Shift+A on Linux
  to focus Copy ID and decided that keyboard focus follows the next waiting card even over an open dialog or menu.
  Escape or the last card going away then needs a safe way back. Remembering the dialog's last control replaces the
  2026-12-24 choice to do without it, since the closest control could be Delete. The decision that clicking a card
  button leaves the keyboard where it was stands. Source: plan `approval-card-focus-and-shortcut`.

## Help that comes and goes

- 2026-12-29 (R-EN0DJ, R-KYSGE, R-MJM9P) A press normally puts help away so it won't cover what the click opens. On a
  disabled or busy control that press could hide the only explanation for why nothing happened. Plan
  `shared-control-feedback` makes this the exception to the 2026-12-24 press rule. The pointer owns the explanation even
  when keyboard focus showed it first, so moving away is enough to dismiss it.

- 2026-12-24 (R-KYSGE): the maintainer decided that "a message is tied to what it is about and goes away with it". Until
  then a control kept a showing tooltip across every re-render, and one that had help only at times, such as a
  transcript line with the pointer on a link in it, never got it back while the pointer stayed on it; source: the triage
  outcome `transcript-help-gone-after-crossing-link.md` and the `direct-composer-keys` plan. That returning help stays
  down after a press without a pointer move was decided while the plan was built, in line with how a press already put a
  control's help away.
