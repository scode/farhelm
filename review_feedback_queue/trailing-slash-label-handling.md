# Slash rows keep agent-supplied labels as ordinary strings until rendering

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

The menu delays marking agent labels as untrusted until drawing them. No additional unsafe display was found.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l48`, log line 111, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:217-226`

TLDR: The command menu relies on each use of an agent label remembering to escape it. The desktop’s usual type check
cannot catch accidental display of the raw label.

Details: The new GUI-specific Entry type in crates/gui/farhelm-gui/src/direct_agent/slash.rs:217-226,258-268,294-300 at
review keeps the agent command name, description and displayed choice name as String after copying decoded metadata. The
conversions at :772-776,791-797 occur only while rendering.

At tip direct_agent/transcript.rs:211,289,497,682 and direct_agent/view.rs:1893-1897 pass protocol metadata into the
same menu projection.

R-7KPFS components/CONTRACT.md:138-144 requires HostText “from the moment the GUI decodes it”.

R-67S0N direct_agent/CONTRACT.md:142-153 and R-3K9DF components/CONTRACT.md:160-170 govern presentation and reading raw
values for operations. Neither exempts ordinary display labels. Convert at the GUI boundary and retain typed names and
descriptions through Entry, using explicit raw access only for comparison or dispatch.

Check the GUI projection types in addition to rendered escaping. The unchanged protocol container predates the patch.
Scope is the newly introduced UI projection. Existing row rendering wraps the strings, so this is an architectural
contract gap with no additional unescaped display alleged.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above.

Additional basis at pinned tip: crates/gui/farhelm-gui/src/host_text.rs:75-81,95-100 specifically calls out a model name
as a field to wrap on first read rather than drawing. direct_agent/view.rs:3152-3164 likewise wraps only at status
rendering. Retain other. No separate status issue or coverage drop.
