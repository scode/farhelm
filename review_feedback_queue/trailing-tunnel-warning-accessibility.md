# Screen readers miss the security warning before enabling tunnels from the transcript

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

A screen reader can offer Allow without explaining the security risks of enabling tunnels on a Mac.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l42`, log line 123, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:768-771`

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f checked at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.

TLDR: When a Mac user enables tunnels from an agent reply, the dialog exposes the Allow and Cancel controls but leaves
the actual security warning out of the accessibility tree. The user can enable shared consent and open a remote page
without hearing about shared cookies, private-network checks or access by other programs.

Details: Under crates/gui/farhelm-gui/src the new Cmd-click at direct_agent/links.rs:768-771 enters
terminal/tunnels.rs:405-425. The first-use dialog at :764-785 supplies the risk summary and all three paragraphs as
string literals. prompt.rs:345-354,1165-1177,1462-1493 sends these through the centered DialogFrame with a title and
ordinary Line children. host_text.rs:1009-1013,1033-1038 converts static wording to Line::App and renders it as bare
SharedString. vendor/gpui-pre/src/elements/text.rs:330-336,380-385 gives that type no ID and element.rs:446-460 requires
ID and role for an accessibility node. components/dialog.rs:403,447-453 uses the title as the name and draws the summary
without a label. The Allow help at terminal/tunnels.rs:765-769 only mentions Settings. Allow still saves consent and
opens the URL (:677-719).

R-R6TZG CONTRACT/keyboard-focus.md:161-165 requires “All consent, warning and status text shown in the desktop app” to
be exposed.

R-NM54E and R-Z0J91 CONTRACT/open-url-and-tunnels.md:277-288 explain the security consequences of the required first
warning, R-4BWD2 :72-73 depends on accepting access by local programs. Expose the actual paragraphs with stable labeled
nodes or an accessible description and check the live accessibility tree before Allow. At the reviewed hash
direct_agent/tests.rs:2801 onward checks a raised prompt, saving and opening, without checking the risk text in that
tree.

Bucket highest.

Confidence confirmed from source about the missing consent text and available Allow action. No screen reader execution
or data loss observed. Shared warning is inherited by this new entry point, separate from l40 which concerns the
preceding link preview.

possible_cover: pre-existing centered prompt renderer. proposed_drop: false. Basis: no accessibility exception in
R-R6TZG, and R-4BWD2 accepts listener exposure with the warning, not withholding it. The centered frame itself sets only
role Dialog and aria_label(name) (components/dialog.rs:403,690-715). No accessible description includes the paragraphs.
The only separately labeled note (:594-613) is optional, and terminal/tunnels.rs:764-785 never sets one.

R-4BWD2 detail CONTRACT/open-url-and-tunnels.md:302-306 expressly ties the consequences to R-NM54E's warning. This
concerns missing disclosure of those consequences, not the accepted unauthenticated listener model itself.
