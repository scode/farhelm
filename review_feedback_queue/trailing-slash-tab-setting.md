# An agent command completed with Tab can set a model or effort without a selected setting

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

If an agent command includes a model or effort choice in its name, Tab then Enter can change the setting instead of
sending the command.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l68`, log line 159, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:459-465`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
Tab followed by Enter can change the session’s model or effort even though the user chose an agent command. The settings
list can still be open with no highlighted choice.

Details: An advertised multiword command whose first word is model or effort and whose remaining words name an offered
non-current choice is accepted at tip crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2767 and
direct_agent/transcript.rs:85-90. Reviewed crates/gui/farhelm-gui/src/direct_agent/slash.rs:250-269,444 would send this
row as an agent prompt. But :459-465 adds a space after the entire name. Reviewed view.rs:1761-1774 and tip :2075-2089
remember the agent row. With the unchanged agent still advertising both entries, slash.rs:186-197,272-301 now shows the
matching setting choices. The menu stays open (tip view.rs:1926-1935) but the stored agent key cannot match any choice
key (slash.rs:751-756, view.rs:1893-1908). Enter takes the unhighlighted fallback (reviewed view.rs:1233-1242, tip
:1465-1499), protecting only clear. slash.rs:484-507 converts the argument to SetConfig, forwarded via tip
view.rs:1990-1992,2049 and acp.rs:2351-2365. The advertised command did not disappear, yet the completed pick no longer
runs as a prompt as required by R-51AQN direct_agent/INTERNALS.md:301-307,325-326 at tip. Preserve the completed command
identity through this query transition and check Tab then Enter against clicking the same agent command with unchanged
metadata.

Bucket: other.

Confidence: confirmed by source, no execution or particular vendor behavior assumed. No change to permission mode
established.

possible_cover: l2 involves closing the menu and dropping the key, l24 sends display escapes as prompt text, l21
requires a setting withdrawal. This path keeps the menu and key, uses ordinary spaces, needs no withdrawal and sends a
configuration request. A shared completion fix may address l2 as well. proposed_drop: false. Basis: R-51AQN and cited
code.

Verification: reviewed view.rs:1619-1634,1652-1662,1770-1774 and slash.rs:752-757 show the retained key lookup and
separate key spaces.

At tip an arrow selects the agent entry while filtering the command prefix (view.rs:1781-1786). No edit intervenes to
reset the pick (:1863-1870). The known ID itself can be the exact filter, with no escape or alias needed.
crates/farhelm-proto/src/direct_agent.rs:637-655,816-832 permits a short command with an internal ordinary space.
Reviewed direct_agent/INTERNALS.md:214-220 binds the completed agent pick. The typed fallback exception for withdrawal
does not require treating a still-advertised command as withdrawn. Source only.
