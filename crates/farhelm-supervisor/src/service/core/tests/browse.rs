//! Browse has separate limits for the scan, the number of choices and the encoded reply.
//! A skipped name counts against the scan and the warning takes up room in the reply.

use super::*;

/// A cut can fall in the readable prefix, the bad bytes or the suffix. Keep a complete
/// escape for the first bad byte so the user can distinguish a skip from a long label.
#[farhelm_testtrace::test]
fn invalid_folder_examples_keep_the_first_bad_byte() {
    use std::os::unix::ffi::OsStrExt as _;
    for bytes in [
        vec![0xff; 32],
        [vec![b'a'; 120], vec![0xff], vec![b'b'; 120]].concat(),
        [vec![0xff], vec![b'b'; 120]].concat(),
    ] {
        let example = invalid_folder_example(std::ffi::OsStr::from_bytes(&bytes));
        assert!(example.len() <= InvalidFolderNames::MAX_EXAMPLE_BYTES);
        assert!(
            example.contains(r"\xFF") && example.ends_with('…'),
            "{example}"
        );
    }
}

/// APFS rejects these names at creation. On Linux, fill a directory
/// entirely with them so enumeration order can't hide an off-by-one
/// count of the entry that establishes the scan was cut.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
fn directory_browse_counts_only_scanned_invalid_folders() {
    use std::os::unix::ffi::OsStrExt as _;
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for i in 0..=DIRECTORY_BROWSE_SCAN_CAP {
        let mut name = format!("{i:04}-{}", "界".repeat(50)).into_bytes();
        name.push(0xfe);
        std::fs::create_dir(root.join(std::ffi::OsStr::from_bytes(&name))).unwrap();
    }
    assert_eq!(
        root.read_dir().unwrap().count(),
        DIRECTORY_BROWSE_SCAN_CAP + 1
    );
    let listing = Supervisor::browse_directory_blocking(root.to_str().unwrap()).unwrap();
    assert!(listing.truncated && listing.children.is_empty());
    let diagnostic = listing.invalid_utf8.unwrap();
    assert_eq!(diagnostic.count as usize, DIRECTORY_BROWSE_SCAN_CAP);
    assert_eq!(diagnostic.examples.len(), InvalidFolderNames::MAX_EXAMPLES);
    for example in diagnostic.examples {
        assert!(example.len() <= InvalidFolderNames::MAX_EXAMPLE_BYTES);
        assert!(example.ends_with(r"…\xFE"), "{example:?}");
    }
}

/// A warning consumes real wire space even if there are no children.
/// Use maximum-length child paths and examples that expand sixfold in JSON,
/// then verify that the warning leaves room for usable siblings and
/// shortens the reply when the next child would cross the limit.
#[farhelm_testtrace::test]
fn directory_browse_budgets_escaped_examples_with_children() {
    // Tune the number of quotes so a sixth child fits only when
    // there's no diagnostic. Keep each component under 255 bytes.
    let parent = format!("/{}", "\"".repeat(235)).repeat(17) + "/" + &"p".repeat(79);
    let cwd = format!("{parent}/a");
    let diagnostic = InvalidFolderNames {
        count: 1024,
        examples: vec![
            "\u{1}".repeat(InvalidFolderNames::MAX_EXAMPLE_BYTES);
            InvalidFolderNames::MAX_EXAMPLES
        ],
    };
    let select = |paths, warning| {
        Supervisor::select_directory_browse_children(paths, &cwd, Some(&parent), false, warning)
            .unwrap()
    };
    let warning = Some(&diagnostic);
    assert_eq!(select(Vec::new(), warning), (Vec::new(), false));
    let candidates: Vec<_> = ('a'..='z').map(|c| format!("{cwd}/{c}")).collect();
    assert_eq!(candidates[0].len(), DIRECTORY_BROWSE_FIELD_BYTES);
    let (children, truncated) = select(candidates.clone(), warning);
    assert!(truncated && !children.is_empty());
    assert_eq!(select(candidates.clone(), None).0.len(), 6);
    assert_eq!(children.len(), 5);
    let bytes = |children: &[String]| {
        let frame = Frame::control(&ControlMsg::DirectoryListing {
            req_id: u64::MAX,
            cwd: cwd.clone(),
            parent: Some(parent.clone()),
            children: children.to_vec(),
            truncated: false,
            managed_checkout: false,
            invalid_utf8: Some(diagnostic.clone()),
        });
        let mut wire = Vec::new();
        frame.encode(&mut wire).unwrap();
        wire.len()
    };
    assert!(bytes(&[]) <= DIRECTORY_BROWSE_RESPONSE_BYTES);
    assert!(bytes(&children) <= DIRECTORY_BROWSE_RESPONSE_BYTES);
    assert!(bytes(&candidates[..=children.len()]) > DIRECTORY_BROWSE_RESPONSE_BYTES);
}

/// Wire budgeting must count the representation sent to the helm, not the
/// raw UTF-8 in a path. Quotes and backslashes are legal directory-name
/// bytes but each needs a JSON escape, so this fixture would fit the old
/// raw-string arithmetic while overflowing a 64-KiB encoded reply.
#[farhelm_testtrace::test]
async fn directory_browse_bounds_escaped_directory_listing_reply() {
    let directory = tempfile::tempdir().expect("directory to browse");
    let escaped_name = r#"\\\""#.repeat(60);
    let mut child_names = Vec::new();
    for index in 0..DIRECTORY_BROWSE_CAP {
        let child_name = format!("{escaped_name}-{index:03}");
        let child = directory.path().join(&child_name);
        std::fs::create_dir(&child).expect("quote-heavy child directory");
        child_names.push(child_name);
    }
    let cwd = directory.path().to_str().expect("UTF-8 path");
    let first = Supervisor::browse_directory_blocking(cwd).expect("bounded browse");
    let canonical_cwd = Path::new(&first.cwd);
    let raw_string_total = first.cwd.len()
        + first.parent.as_ref().map_or(0, String::len)
        + child_names
            .iter()
            .map(|child_name| {
                canonical_cwd
                    .join(child_name)
                    .to_str()
                    .expect("canonical fixture paths are UTF-8")
                    .len()
                    + 4
            })
            .sum::<usize>();

    assert!(
        raw_string_total < DIRECTORY_BROWSE_RESPONSE_BYTES,
        "the old raw-text accounting would have accepted this fixture"
    );
    assert!(
        first.children.len() < DIRECTORY_BROWSE_CAP,
        "encoded escaping, not the entry cap, must truncate this reply"
    );
    assert!(first.truncated, "the omitted escaped names must be visible");
    let frame = Frame::control(&ControlMsg::DirectoryListing {
        req_id: u64::MAX,
        cwd: first.cwd.clone(),
        parent: first.parent.clone(),
        children: first.children.clone(),
        truncated: first.truncated,
        managed_checkout: first.managed_checkout,
        invalid_utf8: first.invalid_utf8,
    });
    let mut wire = Vec::new();
    frame
        .encode(&mut wire)
        .expect("the bounded directory listing must encode");
    assert!(
        wire.len() <= DIRECTORY_BROWSE_RESPONSE_BYTES,
        "the complete reply, including the frame prefix, must stay inside the browse budget"
    );
}

/// Dot names alone could fill either reply budget under byte ordering.
/// Both cuts must keep the visible children first, even under a hidden
/// parent. Reverse the same scanned set because `read_dir` can return
/// either order and the picker cannot recover an omitted folder.
#[farhelm_testtrace::test]
fn sorted_scanned_candidates_apply_item_and_byte_limits() {
    let cwd = "/.fixture";
    let escaped = r#"\\\""#.repeat(60);
    for component in ["item", escaped.as_str()] {
        let mut expected = vec![format!("{cwd}/Z"), format!("{cwd}/a.b")];
        expected.extend((0..DIRECTORY_BROWSE_CAP).map(|i| format!("{cwd}/.{component}-{i:03}")));

        let select = |paths| {
            Supervisor::select_directory_browse_children(paths, cwd, None, false, None).unwrap()
        };
        let (children, truncated) = select(expected.clone());
        let (reversed, reversed_truncated) = select(expected.iter().rev().cloned().collect());
        assert!(truncated && reversed_truncated);
        assert_eq!(children, reversed);
        assert_eq!(children, expected[..children.len()]);
        if component == "item" {
            assert_eq!(children.len(), DIRECTORY_BROWSE_CAP);
        } else {
            assert!(children.len() < DIRECTORY_BROWSE_CAP);
            assert!(
                Supervisor::directory_listing_wire_bytes(cwd, None, &children, None)
                    <= DIRECTORY_BROWSE_RESPONSE_BYTES
            );
            assert!(
                Supervisor::directory_listing_wire_bytes(
                    cwd,
                    None,
                    &expected[..=children.len()],
                    None
                ) > DIRECTORY_BROWSE_RESPONSE_BYTES,
                "the next hidden name must exceed the encoded reply budget"
            );
        }
    }
}
