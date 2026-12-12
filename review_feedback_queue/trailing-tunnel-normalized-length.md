# The transcript applies the tunnel size limit after URL normalization

Reviewed commit: dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f

## TLDR

A link that grows during URL normalization can open a service on the Mac instead of the remote host.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `link/l13`, log line 61, reviewed `dc85cbfa94dfcf70f84d07ac64f0e30f84d6358f`.

Location — `crates/gui/farhelm-gui/src/direct_agent/links.rs:109,255-256,315-319,757-774`

TLDR: The same remote loopback address can qualify for a tunnel in a shell tab but open on the Mac from the ACP
transcript, even with Cmd held and the remote host already known.

Details: crates/gui/farhelm-grid-model/src/links.rs:19-24,143-147,155-182 admit non-ASCII paths in a printed address
with ordinary host spelling. web_target at 84-102 returns a parsed Url. In
crates/gui/farhelm-gui/src/direct_agent/links.rs:109 only the serialized form is kept. A path whose raw UTF-8 keeps the
URL within 4096 bytes can exceed that after percent encoding. Lines 255-256,315-319 then check the expanded string, and
crates/gui/farhelm-grid-model/src/links.rs:104-123 returns no tunnel port. With no hint, even the Cmd gesture goes
straight to cx.open_url on the Mac (direct_agent/links.rs:665,757-774). The raw matched URI survives into a terminal
link (crates/gui/farhelm-grid-model/src/links.rs:447-452,497). The ACP recognizer accepts this length
(crates/gui/farhelm-grid-model/src/paths.rs:161-165), and LinkDisclosure::printed for disclosure uses the normalized
target (src/link_disclosure.rs:99-109). In contrast terminal/attached.rs:2751,2848-2852,2661-2663 checks and sends the
printed URI, as crates/farhelm-helm/src/tunnels.rs:35-37 and browser.rs:30-38 check the raw byte limit.

R-EAST9 and R-RN9SB (CONTRACT/open-url-and-tunnels.md:54-58), R-KJ5VF (CONTRACT/global.md:49-50) and R-99F5K
(direct_agent/CONTRACT.md:134-144) specify the same offer. Keep the raw spelling alongside the normalized target for
classification and submission, and check the two forms around the byte limit. Refuse a Cmd gesture if a loopback address
cannot be tunneled rather than silently changing hosts.

Bucket highest due to dispatch to the wrong machine in the browser. Confirmed by source for local opener invocation, no
assertion of successful loading or downstream harm. Caveat: unusually long encoded path, separate from missing metadata
l1.

possible_cover: 4096-byte cap but the printed URL is within that cap. proposed_drop: false. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: This is a raw-versus-serialized mismatch, not rejection of a raw URL exceeding
the limit. Cargo.lock:5517-5518,8282-8283 pins percent-encoding 2.3.2 and url 2.5.8. url/src/parser.rs:1196-1215
percent-encodes the path into serialization. percent-encoding/src/ascii_set.rs:52-53 and src/lib.rs:73-81,152-154 turn
each non-ASCII UTF-8 byte into three ASCII bytes. Thus an ordinary non-ASCII path can exceed 4096 serialized bytes while
the full raw address fits both 4096 bytes and the grid's 2048 UTF-16-unit neighboring search
(crates/gui/farhelm-grid-model/src/links.rs:530-576). Terminal uses the raw matched text for the offer and the request.
It may refuse a physically oversized display at terminal/attached.rs:2647-2655, but this does not cause direct dispatch
there. Helm browser.rs:30-34 checks before parsing. Helm tunnels.rs:60-65,469 rewrites after classification.

R-VNDSJ (CONTRACT/open-url-and-tunnels.md:17) specifies the agent CLI limit, not a serialized transcript limit. No
success opening the tunnel or rendering the full terminal panel is assumed. The wrong-host opener call from ACP is
established independently.
