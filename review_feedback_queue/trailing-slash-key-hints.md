# The prompt still advertises “Enter sends” and “Esc cancels” while the slash menu takes those keys

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

The editor says Enter sends and Escape cancels while the command menu uses those keys for other actions.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l50`, log line 116, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:2718-2724`

TLDR: During a turn the app can say Escape will cancel when it only closes the menu. It can also say Enter will send the
prompt while Enter actually runs the highlighted built-in.

Details: At the reviewed commit crates/gui/farhelm-gui/src/direct_agent/view.rs:2689-2724 retains the generic hints
whenever mode, model, effort and local queue are absent. The new slash behavior at :1233-1242 runs a highlighted row.

At tip view.rs:3083-3120,3780-3785 still renders the hints without checking the menu or draft. The editor help at
:2995-3002 also promises Enter sends the prompt. Direct_agent/tests.rs:3112-3133 checks hints without opening a menu.
The menu offers built-ins even without settings (slash.rs:250-258), Enter dispatches the highlighted built-in or refuses
it (view.rs:1465-1499,1974-1989), and Escape dismisses the menu (R-QHC43 CONTRACT/direct-agents.md:48-55, R-51AQN
direct_agent/INTERNALS.md:301-316). Supervisor acp.rs:893-925,1059-1073 under crates/farhelm-supervisor/src/direct_agent
allows an unguarded launch with no advertised modes or settings to reach ready. No particular vendor output assumed.

R-P8XKC direct_agent/CONTRACT.md:171-182 describes the generic hint and the alternate Enter meanings. This is a
misleading instruction, not proof the user triggers unintended loss. Keep hints consistent with the visible menu, e.g.
Enter runs selection and Escape closes, and check idle and active turns with empty metadata. No hidden selection or
stale frame needed.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: The normal prompt hint is described by R-P8XKC, which gives no reason for showing it for a slash
selection. The separate l9 concerns acting on an offscreen default.. proposed_drop: false. Basis: cited source and
contract above.
