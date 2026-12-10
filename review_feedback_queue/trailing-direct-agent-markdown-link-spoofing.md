# Per-span markdown link scanning enables pixel-identical URL spoofing and bypasses escape suppression

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

In a directly integrated agent's transcript, an untrusted agent can use markdown formatting boundaries to make a printed
URL look like a trusted domain (styled identically with no hover disclosure) while clicking it opens a different
attacker-controlled domain. The same per-span boundary also lets links stay clickable right next to hidden or
direction-changing Unicode escape characters.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Per-span markdown link detection in view.rs/links.rs enables pixel-identical URL spoofing without disclosure and bypasses adjacent-escape suppression

Reviewer record `g20/f14` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:1886-1906;
crates/gui/farhelm-gui/src/direct_agent/links.rs:80-120 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: highest (security: an untrusted
remote agent can spoof a clickable URL or file path seamlessly on screen with zero hover disclosure, opening
`https://evil.example/` when the rendered text reads `https://evil.example.trusted.example/docs`, and can bypass
`R-Z6HX9` / `R-TVR0D` adjacent-escape link suppression) **Confidence**: confirmed (confirms the `view.rs`/`links.rs`
half of `g21 f4`) **TLDR**: An untrusted agent can use markdown formatting boundaries to make a printed URL look like a
trusted domain (with identical styling and no hover warning) while clicking it opens a different attacker-controlled
domain, and can keep links clickable right next to hidden/direction-changing Unicode escape characters. **Details**: In
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1886-1906` (`sentence`), `RowText::Markdown(spans)` invokes
`links::linked(...)` (`crates/gui/farhelm-gui/src/direct_agent/links.rs:80-120`) **separately on each `Span`** rather
than running `text_links` and `plain_stretches` across the row's full rendered text. Because
`transcript.rs:980-981,1014-1051` strips markdown delimiters (`**`, `` ` ``, `# `) and splits adjacent spans without
inserting whitespace, two concrete attacks work:

1. **Pixel-identical URL/path spoofing with no hover disclosure (`CONTRACT/direct-agents.md` R-Z6HX9,
   `CONTRACT/terminal-links.md` R-2VP7A, `CONTRACT/global.md` R-BN9KY)**:
   - In a heading (`# **https://evil.example**.trusted.example/docs`), `view.rs:1899-1903` renders both
     `Span::Strong("https://evil.example")` and `Span::Plain(".trusted.example/docs")` with identical
     `Some(Emphasis::Strong)` and `Tone::Heading`.
   - Even in ordinary prose, adjacent bold spans ``**https://evil.example****.trusted.example/docs**`` or adjacent code
     spans
     `` `https://evil.example``.trusted.example/docs``` `` emit two consecutive spans with identical emphasis (```transcript.rs:1019-1031`).
   - On screen, the user sees one seamless string `https://evil.example.trusted.example/docs` with zero visual seam;
     `links::linked` runs `text_links` on the first span in isolation, producing
     `LinkTarget::Web("https://evil.example/")`, which opens with NO hover disclosure (R-2VP7A assumes printed URLs open
     exactly what is shown). The same split works on file paths (e.g. `**/tmp/evil****.txt**`).
2. **Bypass of adjacent-escape link suppression (`CONTRACT/direct-agents.md` R-Z6HX9, R-TVR0D, `components/CONTRACT.md`
   R-3K9DF)**:
   - Input like `**https://evil.example/**\u{202e}gro` (or `# **https://evil.example/**\u{202e}gro`) puts
     `https://evil.example/` in Span 1 and `\u{202e}gro` in Span 2. Because `links::linked` calls
     `HostText::plain_stretches` on Span 1's `HostText` alone (`links.rs:85`), `escaped.get(range.end)` sees end-of-span
     rather than the `<U+202E>` escape immediately adjacent on screen, so the URL remains clickable despite touching a
     visible escape. **How to verify**: Trace `transcript.rs:980-981,1014-1051`, `view.rs:1886-1906`, and
     `links.rs:80-120` on `# **https://evil.example**.trusted.example/docs`,
     `**https://evil.example****.trusted.example**`, and `**https://evil.example/**\u{202e}gro`. **Fix**: Run
     `text_links` and escape-adjacency filtering once across the row's complete concatenated rendered host text (mapping
     link byte ranges back across the row's spans, or disallowing a link that starts/ends inside a contiguous
     non-whitespace token spanning another span, and checking escape adjacency across span boundaries).
     **possible_cover**: none **proposed_drop**: none

### Per-span link detection on markdown rows enables invisible URL-target spoofing and bypasses adjacent-escape link suppression

Reviewer record `g21/f4` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:965-1052 (commit
25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: highest
- **Confidence**: confirmed
- **TLDR**: An untrusted agent can print a markdown heading like `# **https://evil.example**.trusted.example` that
  renders pixel-for-pixel identically to `# https://evil.example.trusted.example`, yet clicking it opens
  `https://evil.example/` in the user's browser with no destination disclosure and no confirmation. The same markdown
  span split also lets a link directly touch a `<U+202E>` escape and stay clickable.
- **Details**: `transcript.rs::reply_into` (lines 965-999) and `spans` (lines 1014-1052) strip `**` and `` ` `` markers
  even mid-token with no word-boundary check, turning `# **https://evil.example**.trusted.example` into `Block::Heading`
  with `RowText::Markdown([Span::Strong("https://evil.example"), Span::Plain(".trusted.example")])`. In
  `view.rs::sentence` (lines 1890-1897) and `links.rs::linked` (lines 80-120), each `Span` is converted into a separate
  `HostText::from_host` and passed independently to `HostText::plain_stretches` / `farhelm_grid_model::text_links`. Two
  security properties break:
  1. **Invisible URL spoofing (violates `R-2VP7A`, `R-Z6HX9`, `R-BN9KY`)**: In a heading
     (`row.block == Block::Heading`), `view.rs:1891-1895` draws both `Span::Plain` and `Span::Strong` with identical
     `Emphasis::Strong` and `Tone::Heading`, so the two spans are visually indistinguishable and
     `HostSentence::shown_text()` is `https://evil.example.trusted.example`. Because `text_links` only sees the first
     span `"https://evil.example"`, it registers a clickable `LinkTarget::Web("https://evil.example/")` covering the
     left half. Under `R-2VP7A`/`R-Z6HX9`, printed web addresses get no hover disclosure and open on click without
     confirmation because what is shown is supposed to be what opens. Even in ordinary prose,
     `**https://evil.example**.trusted.example` displays as one continuous URL whose domain looks like `trusted.example`
     while clicking the bold prefix opens `https://evil.example/`.
  2. **Bypass of adjacent-escape suppression (violates `R-Z6HX9`, `R-TVR0D`, `R-NFHM0`)**: On
     `# **https://evil.example/**\u{202e}gro` or `` `https://evil.example/`\u{202e}gro ``, `spans` separates
     `"https://evil.example/"` from `"\u{202e}gro"`. Because `HostText::plain_stretches` only inspects each span alone,
     it sees no escape inside or adjacent to `"https://evil.example/"` and makes it clickable even though on screen it
     directly touches `<U+202E>`.
  - **How to verify**: Feed
    `DirectAgentOutput::AssistantTextDelta { text: "# **https://evil.example**.trusted.example".into() }` and
    `"# **https://evil.example/**\u{202e}gro"` into `DirectAgentView` (as in
    `tests.rs::a_link_inside_escaped_text_stays_escaped_and_plain`). Observe that `links.link_point(0, 0)` exists for
    `https://evil.example/` in both cases and clicking it calls `open_url("https://evil.example/")` with no disclosure.
  - **Fix**: Run `text_links` and escape-adjacency checks over the row's full rendered host text (the whole concatenated
    presentation of all spans in the markdown line, tracking each byte's escape status across span boundaries) rather
    than per-`Span`, and map resulting ranges onto the sentence's spans — OR only recognize links in spans whose
    boundaries are delimited by whitespace/punctuation in the full rendered line and never touch an escape in an
    adjacent span. Also consider whether `transcript.rs::spans` should avoid stripping `**` inside a heading (where
    `Span::Strong` is a no-op anyway) or mid-word.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f14` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 24
- `g21/f4` (finding, duplicate), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 4
