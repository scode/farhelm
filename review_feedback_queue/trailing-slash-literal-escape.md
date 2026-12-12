# Recalling literal escape notation can send a different agent command

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Recalling an escaped command name can send a different command with the same visible spelling.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l10`, log line 52, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:552-557`

TLDR: Two distinct command names can look identical in prompt history. Resubmitting the one spelled with literal escape
notation can send the other one.

Details: slash.rs:444 uses the raw name as a prompt. view.rs:1570-1574 and 2581-2586 use editor_spelling on recall and
recovery.

At tip view.rs:1814-1819 mixes raw prompt history with already displayed Ctrl+C drafts, and 1846 and 2979 use the same
conversion. slash.rs:552-557 leaves a literal ASCII escape opener alone if there are no unsafe characters.
crates/farhelm-proto/src/text.rs:134-149 explicitly escapes that opener to distinguish a literal from a real hidden
character. When both names are advertised, slash.rs:514-529 now maps that literal word to the other raw name, and
view.rs:1233-1242 sends it, even without changing metadata. Tip
crates/farhelm-supervisor/src/direct_agent/acp.rs:2753-2767 and transcript.rs:85-90 accept both. This is an untrusted
text presentation collision under CONTRACT/security.md:107-109,380-387 R-07RYQ and components/CONTRACT.md:167-170
R-3K9DF. No claim of execution beyond wrong command submission. Track which entries are raw vs already escaped, escape
raw names including literal openers once and keep original command identity.

Check round trips of both names and Ctrl+C drafts.

Bucket: highest.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: R-51AQN direct_agent/INTERNALS.md:311-314 says already escaped entries should not be escaped twice. Raw
literal names are not those entries. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: Both names must be supplied by ACP for this route. Distinct raw names survive
deduplication in slash.rs:258-269. A shipped click on the literal name (:770-781,823-826,444) produces its literal
prompt. It can be recalled while queued (view.rs:1814-1819) or delivered (supervisor acp.rs:1587-1598,
direct_agent/transcript.rs:379-387,673-679). Up at view.rs:1802-1805,1842-1855 closes the menu. The ASCII literal
contains no unsafe scalar so slash.rs:552-557 skips the disambiguating escape required by
crates/farhelm-proto/src/text.rs:132-144. A fresh Enter at view.rs:2951,1465-1499 invokes :514-529 of slash.rs and maps
to the other name. This is a security-relevant ambiguity and established wrong prompt, not a claim about a vendor's
handling of it. Does not rely on ready r8, a withdrawn command or a key race. Retain highest.
