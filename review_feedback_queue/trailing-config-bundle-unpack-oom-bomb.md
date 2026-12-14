# Unbounded gzip/tar extended-header decompression in config bundle unpack() allows OOM bomb

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6

## TLDR

Opening a crafted configuration bundle file to inspect or import it can exhaust the desktop app's memory and crash it
before any confirmation dialog appears, even though the file is well under Farhelm's 64 MiB bundle size limit.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Unbounded gzip/tar extended-header decompression in config bundle unpack() allows OOM bomb

Reviewer record `config-bundle-store-export-load/l1` (finding, log line 7); location:
`crates/farhelm-helm/src/store/config_bundle.rs:1508`.

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6 (also verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: highest (note uncertainty vs high: sessions survive a helm/desktop crash per R-X1JQC and this is
memory-exhaustion DoS rather than code execution or secret disclosure, but it directly bypasses the security-boundary
untrusted-input decompression caps specified in CONTRACT/security.md R-GTD84 and store/CONTRACT.md R-XQSR9; R-S4PS3's
DoS acceptance applies only to malicious/broken remote hosts, not untrusted configuration bundles) Confidence: confirmed
proposed_drop: none possible_cover: none TLDR: Opening a crafted configuration bundle file to inspect or import it can
exhaust the desktop app's memory and crash it before any confirmation dialog appears, even though the file is well under
Farhelm's 64 MiB bundle size limit. Details: At crates/farhelm-helm/src/store/config_bundle.rs:1505-1554
(eb65f30ac97ace103892d916d4adaabb1ef9858b; lines 1515-1564 in 29c9589e), unpack() constructs
`tar::Archive::new(flate2::read::GzDecoder::new(bytes))` without bounding the total number of bytes decompressed from
`GzDecoder`, and iterates `archive.entries()`. Per-entry size checks (`declared > cap` and `entry.take(cap + 1)`) only
execute after `Entries::next_entry()` yields a regular entry. However, in the pinned `tar` crate (0.4.46,
`src/archive.rs:411-442` and `src/entry.rs:297-302`), `Entries::next_entry()` silently consumes GNU longname (`'L'`),
GNU longlink (`'K'`), and PAX local extension (`'x'`) metadata entries by calling `EntryFields::read_all()`, which calls
`self.read_to_end(&mut v)` with no upper bound on allocation. Because gzip compresses repeated zero bytes at >1000:1, a
crafted `.tar.gz` of a few megabytes (well within `MAX_BUNDLE_BYTES = 64 MiB`) containing a single `'L'`, `'K'`, or
`'x'` header declaring a multi-gigabyte payload causes `tar::Archive::entries()` to decompress and allocate gigabytes in
memory inside `load_bundle` before `unpack()`'s loop body runs even once, OOM-crashing the embedded helm / desktop app
during `inspect_config_bundle` or `load_config_bundle`. (Separately, `entries()` also silently accepts archives carrying
PAX/GNU metadata headers instead of refusing non-regular tar members as R-GTD84/R-XQSR9 intend.) Validation basis:
confirmed by source inspection of `crates/farhelm-helm/src/store/config_bundle.rs:1505-1554` and
`tar-0.4.46/src/archive.rs:386-451`, `src/entry.rs:297-302` (not executed). How to verify: inspect `unpack()` vs
`tar::Entries::next_entry()`, or construct a small gzipped tar with an `'x'` or `'L'` header declaring >256 MiB of zero
bytes and pass it to `inspect_config_bundle`. Fix: Wrap `flate2::read::GzDecoder::new(bytes)` in a bounded `Read`
adapter that returns an `io::Error` if total decompressed bytes exceed
`MAX_MANIFEST_BYTES + MAX_DATABASE_BYTES + 16 * 1024` (a valid two-file ustar archive has at most a few KiB of
header/padding/EOF framing), and map that error to `ConfigBundleError::Malformed`. Optionally also reject entries with
`entry.pax_extensions()` present or validate that only bare ustar regular headers are used.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-store-export-load/l1` (finding), group `config-bundle-store-export-load`, findings log line 7
