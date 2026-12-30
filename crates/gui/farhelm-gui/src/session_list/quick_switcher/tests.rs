//! Tests of the quick switcher: the matcher and ranking as pure functions, and everything else in the real main view
//! over the helm client's fake, which hands the test the switcher's read to answer, fail or hold.
//!
//! The switcher is opened the way the user opens it, with the chord, mostly from the open session's terminal; the
//! tests reach the open switcher through [`layers::last_opened`] (test builds only). Its rows are found by
//! their ids, `quick-switcher-row-<key>`, and its field by the `quick-switcher-field` selector. Every step ends in one
//! of the shared harness's step helpers, so the focus and layer invariants are checked after each.
//!
//! After opening, the read and picking, Tab's walk of the card is tested under the Mac's Tab rules, for the template
//! list too (the same card in its templates-only mode, otherwise tested in `template_list_tests`). Later tests pick
//! sessions the sidebar's host and status filters hide, to pin the reset of both filters, which the session list makes
//! once the pick has opened the session (`filters.rs`). Then come the `tl:` templates section and the Quick launch
//! row, over a fleet that adds the helm's own host and three templates ([`template_fleet`]); what a pick then does
//! inside New (the catalog wait, refusals) is the templates area's, tested in `templates::rows_tests`, so these stop at
//! New opening with the template applied. The last ones pin the host mark a session row draws, over a registry with a
//! host that chose its own mark ([`marked_hosts`]).
//!
//! The tests of the empty switcher's hints and path truncation use real glyph widths. For the others the
//! simulated platform's fake text system is enough: the scroll test needs only the rows' heights,
//! which come from the line height.

use std::cell::Cell;
use std::rc::Rc;

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeCommand;
use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, KeyedEntry,
    Preferences, SESSION_QUERY_PATH, SessionRow,
};
use gpui::{DriverNode, Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::{
    CAP_NOTICE, Destination, NEW_ROW_HELP, NEW_ROW_ID, QUICK_ROW_HELP, QUICK_ROW_ID, QuickSwitcher,
    Read, Selected, TEMPLATE_ROW_HELP, TEMPLATE_ROW_ID, Tier, best_match, mark_positions,
    matching_positions, ranked, title_marks,
};
use crate::actions::{QUICK_SWITCHER_CHORD, TEMPLATE_LIST_CHORD};
use crate::agent_startup::StagedValues;
use crate::focus::{self, TabReach};
use crate::hosts::identity::{LOCAL_NAME, row_host_name};
use crate::launcher::launch_tests::{HostChange, creates_answering, start_host_change};
use crate::launcher::view_tests::fixture_hosts;
use crate::layers;
use crate::local_state;
use crate::session_list::environment::host_name;
use crate::session_list::host_rail::tests::{
    filtered, hosts, hover_help, local, node, pressed, remote, texts_within,
};
use crate::session_list::tests::{
    Fixture, carrying, change, launcher_drawn, listing, painted, preferences, preferences_state,
    selected, session,
};
use crate::session_pane::details::BAR_ID;
use crate::test_support::{
    self, any_open, click, focused_id, frame, keys, open_main, settle, terminal_focused,
};

/// The chord on this platform (R-WTM2M).
const CHORD: &str = QUICK_SWITCHER_CHORD;

/// The path of the switcher's read.
const READ: &str = "/api/sessions?sort=activity";

// ---- Pure functions ------------------------------------------------------------------------------------------------

/// The matcher is the old one exactly, and the old unit cases pin it: which characters it takes when several would do
/// decides what a later highlight marks, and a matcher that took query characters out of order would find sessions the
/// user did not type. Specified: a greedy, in-order, case-insensitive subsequence over original character positions
/// (`İ`, which lowercases to two characters, counted once; `É` matching `é`), `None` for characters out of order, and
/// an empty query matching at no positions.
#[test]
fn subsequences_keep_the_original_character_positions() {
    assert_eq!(
        matching_positions("API-refactor", "apr"),
        Some(vec![0, 1, 4])
    );
    assert_eq!(matching_positions("İstanbul", "İS"), Some(vec![0, 1]));
    assert_eq!(matching_positions("café", "FÉ"), Some(vec![2, 3]));
    assert_eq!(matching_positions("api", "pa"), None);
    assert_eq!(matching_positions("any title", ""), Some(vec![]));
}

/// A row as the helm's listing serves it: `fixture`'s, on the host the helm names `host`.
fn row(fixture: Fixture, host: &str) -> SessionRow {
    let mut value = fixture.entry().value;
    value["host_name"] = json!(host);
    serde_json::from_value(value).unwrap()
}

/// The tier decides where a row ranks within its group and which characters it marks, so the boundaries between the
/// tiers are the spec's rules (R-6HPXC), not tuning. A word start that took camelCase into account,
/// or that looked at lowered rather than original characters, would rank rows the rules put lower. Specified:
/// - word starts: at the start of the value, after a space, after punctuation (`/`), after a combining accent written
///   as its own character, and the first word-start occurrence even when an earlier mid-word one exists (`xapi api`
///   marks the second `api`);
/// - substring only: mid-word (`rapid`), at a camelCase boundary (`refactorTool`), after `İ`, whose last lowered
///   character is a combining dot that is not a letter, and an occurrence starting partway through `İ`'s lowering;
/// - scattered: the old leftmost alignment;
/// - an empty query matches at a word start at no positions, and characters out of order match in no tier.
#[test]
fn tiers_split_word_starts_from_substrings_from_scattered_matches() {
    let best = best_match;
    assert_eq!(best("api", "api"), Some((Tier::WordStart, vec![0, 1, 2])));
    assert_eq!(
        best("fix the API", "api"),
        Some((Tier::WordStart, vec![8, 9, 10]))
    );
    assert_eq!(
        best("/work/api", "api"),
        Some((Tier::WordStart, vec![6, 7, 8]))
    );
    assert_eq!(
        best("xapi api", "api"),
        Some((Tier::WordStart, vec![5, 6, 7]))
    );
    // A combining accent written as its own character is not a letter, so the rule taken literally starts a word
    // after it; `Tier::WordStart` documents this reading.
    assert_eq!(
        best("cafe\u{301}bar", "bar"),
        Some((Tier::WordStart, vec![5, 6, 7]))
    );

    assert_eq!(best("rapid", "api"), Some((Tier::Substring, vec![1, 2, 3])));
    assert_eq!(
        best("refactorTool", "tool"),
        Some((Tier::Substring, vec![8, 9, 10, 11]))
    );
    assert_eq!(best("İx", "x"), Some((Tier::Substring, vec![1])));
    // ` İx` lowers to space, `i`, a combining dot, `x`: the query begins at the dot, inside `İ`'s lowering, and the
    // character before `İ` is a space, so only the "begins its character" rule keeps this out of the word-start tier.
    assert_eq!(best(" İx", "\u{307}x"), Some((Tier::Substring, vec![1, 2])));

    assert_eq!(
        best("a project implementation", "api"),
        Some((Tier::Scattered, vec![0, 2, 10]))
    );

    assert_eq!(best("api", ""), Some((Tier::WordStart, vec![])));
    assert_eq!(best("api", "pa"), None);
}

/// R-6HPXC: title matches come before matches only in host name or directory, and within each group a word-start
/// match before a substring match before a scattered one, with most recent activity first among equals. Without the
/// tiers a scattered title match from a newer session is listed above a title holding exactly the query, which is
/// what the user typed it to find. Specified: over host (its host named `api-host`), scattered, contiguous and folder
/// (its directory `/api`), in that activity order, `api` lists contiguous, scattered, host, folder (the group still
/// beats the tier, so a scattered title stays above an exact host); an empty query (and one of spaces, which is
/// trimmed) lists all in the helm's order; a query nothing has lists nothing; an empty title does not match its own
/// key.
#[test]
fn title_matches_come_first_and_each_group_ranks_by_tier() {
    let sessions = [
        row(session("host").title("first").cwd("/work"), "api-host"),
        row(
            session("scattered")
                .title("a project implementation")
                .cwd("/work"),
            "build",
        ),
        row(session("contiguous").title("api").cwd("/work"), "build"),
        row(session("folder").title("last").cwd("/api"), "build"),
    ];
    let keys = |query| -> Vec<&str> {
        ranked(&sessions, None, query)
            .into_iter()
            .map(|index| sessions[index].info.id.as_str())
            .collect()
    };
    assert_eq!(keys("api"), ["contiguous", "scattered", "host", "folder"]);
    assert_eq!(keys(""), ["host", "scattered", "contiguous", "folder"]);
    assert_eq!(keys("   "), ["host", "scattered", "contiguous", "folder"]);
    assert_eq!(keys("absent"), Vec::<&str>::new());
    let empty = [row(session("empty").title("").cwd("/work"), "build")];
    assert_eq!(ranked(&empty, None, "empty"), Vec::<usize>::new());
}

/// Ties within a tier must keep the helm's activity order, or two equally good matches would swap places for no reason
/// the user can see; and in the second group the better of host and directory must count, or a session whose host
/// starts with the query would rank by its folder's weaker match. Both directions are pinned, so neither value is
/// merely a fallback for the other. Specified: over, in activity order, a mid-word title (`rapid fix`), a scattered
/// title, two word-start titles, a folder-only substring match (`/work/rapid`), a session matching at a word start in
/// its host (`api-host`) but only mid-word in its folder (`/work/rapid`), and one matching only mid-word in its host
/// (`rapid-host`) but at a word start in its folder (`/srv/api`), `api` lists the two word starts in activity order,
/// then the mid-word title, the scattered title, the two sessions whose better value is a word start, and the
/// folder-only substring match last.
#[test]
fn ties_keep_activity_order_and_the_second_group_takes_the_better_value() {
    let sessions = [
        row(session("mid").title("rapid fix").cwd("/work"), "build"),
        row(
            session("scattered")
                .title("a project implementation")
                .cwd("/work"),
            "build",
        ),
        row(session("start").title("fix the api").cwd("/work"), "build"),
        row(session("start2").title("api docs").cwd("/work"), "build"),
        row(session("folder").title("x").cwd("/work/rapid"), "build"),
        row(session("host").title("y").cwd("/work/rapid"), "api-host"),
        row(session("dir").title("z").cwd("/srv/api"), "rapid-host"),
    ];
    let keys: Vec<&str> = ranked(&sessions, None, "api")
        .into_iter()
        .map(|index| sessions[index].info.id.as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "start",
            "start2",
            "mid",
            "scattered",
            "host",
            "dir",
            "folder"
        ]
    );
}

/// Matching must read the host's raw value, never its escaped spelling: otherwise a session whose title hides a
/// zero-width character could not be found by pasting that character, and typing the escape notation would find a
/// session whose title does not contain it. Specified: a title holding U+200B is found by a query of U+200B and not
/// by the text `<U+200B>`.
#[test]
fn matching_reads_raw_values_not_their_escaped_spelling() {
    let sessions = [row(
        session("peer").title("left\u{200B}right").cwd("/work"),
        "build",
    )];
    assert_eq!(ranked(&sessions, None, "\u{200B}"), [0]);
    assert_eq!(ranked(&sessions, None, "<U+200B>"), Vec::<usize>::new());
}

/// The frame records the text but not its accent color. Check the character offsets handed to the
/// host-text renderer, including any shifts caused by escaping.
fn title_positions(raw: &str, shown: &str, query: &str) -> Vec<usize> {
    mark_positions(raw, shown, title_marks(raw, query))
}

/// Translate each match in the raw value to its position in the escaped spelling. Using raw offsets would land
/// beside or inside an escape, and searching the escaped spelling could invent a match. Specified: a
/// title found only through an invisible character, shown as its escape, marks nothing; a title that did not match
/// marks nothing even when its escape spells the query (`xd` in `x` followed by U+200D, shown `x<U+200D>`); a matched
/// value marks the query's positions in its shown spelling; an empty query marks nothing.
#[test]
fn marks_are_found_on_the_shown_spelling_of_a_matched_value() {
    // The spelling the host-text element shows, made the way it makes it.
    let hidden = "left\u{200B}right";
    let shown = farhelm_proto::text::escaped(hidden);
    assert_eq!(
        shown, "left<U+200B>right",
        "the premise: the character shows as its escape"
    );
    assert!(
        matching_positions(hidden, "\u{200B}").is_some(),
        "the premise: the raw title matches"
    );
    assert_eq!(
        title_positions(hidden, &shown, "\u{200B}"),
        Vec::<usize>::new()
    );

    let joined = "x\u{200D}";
    let shown = farhelm_proto::text::escaped(joined);
    assert_eq!(
        shown, "x<U+200D>",
        "the premise: the joiner shows as its escape"
    );
    assert!(
        matching_positions(joined, "xd").is_none(),
        "the premise: the raw title does not match"
    );
    assert!(
        matching_positions(&shown, "xd").is_some(),
        "the premise: its shown spelling would"
    );
    assert_eq!(title_positions(joined, &shown, "xd"), Vec::<usize>::new());

    let shown = farhelm_proto::text::escaped("left\u{200B}right");
    assert_eq!(title_positions("left\u{200B}right", &shown, "lr"), [0, 12]);
    assert_eq!(
        title_positions("anything", "anything", ""),
        Vec::<usize>::new()
    );
}

/// The marks tell the user why a row ranks where it does, so they must be the occurrence that earned the row's tier
/// rather than the leftmost alignment, and the tier must come from the raw value: an escape is text with word starts
/// of its own, and taking the best match on the shown spelling would mark inside an escape, which draws nothing.
/// Specified: `xapi api` marks the word-start `api` at 5 to 7, not the earlier mid-word one; `rapid` marks its
/// substring; a scattered title marks the leftmost alignment; and `v2` followed by U+200B, shown `v2<U+200B>`, marks
/// the `2` at index 1 for the query `2` although the shown spelling's best match is the word start inside the escape.
#[test]
fn marks_show_the_occurrence_that_earned_the_tier() {
    assert_eq!(title_positions("xapi api", "xapi api", "api"), [5, 6, 7]);
    assert_eq!(title_positions("rapid", "rapid", "api"), [1, 2, 3]);
    let scattered = "a project implementation";
    assert_eq!(title_positions(scattered, scattered, "api"), [0, 2, 10]);

    let raw = "v2\u{200B}";
    let shown = farhelm_proto::text::escaped(raw);
    assert_eq!(
        shown, "v2<U+200B>",
        "the premise: the character shows as its escape"
    );
    assert_eq!(
        best_match(raw, "2"),
        Some((Tier::Substring, vec![1])),
        "the premise: the raw title matches mid-word"
    );
    assert_eq!(
        best_match(&shown, "2"),
        Some((Tier::WordStart, vec![5])),
        "the premise: the shown spelling's best match is inside the escape"
    );
    assert_eq!(title_positions(raw, &shown, "2"), [1]);
}

/// Check the marks in both halves of the destination as the row draws them. The separator is a
/// separate, unmarked element, so folder offsets start at zero.
fn destination_positions(dest: &Destination<'_>, query: &str) -> (Vec<usize>, Vec<usize>) {
    let marks = dest.marks(query);
    let shown =
        |text: &str, marks| mark_positions(text, &farhelm_proto::text::escaped(text), marks);
    (
        shown(dest.host.raw(), marks.host),
        shown(&dest.folder, marks.folder),
    )
}

/// Ordinary words can only mark a visible occurrence. A slash opts into full paths too, but on
/// a tie the visible occurrence wins. A better full-path match still marks its visible suffix.
#[test]
fn abbreviating_home_keeps_the_selected_path_occurrence() {
    let marks = |path: &str, query: &str| {
        let session = row(session("a").cwd(path), "build");
        destination_positions(&Destination::of(&session, None), query).1
    };
    assert_eq!(marks("/home/acct/src/acct", "acct"), [6, 7, 8, 9]);
    assert!(marks("/home/acct/src/work", "tw").is_empty());
    assert_eq!(marks("/home/acct/home", "/home"), [1, 2, 3, 4, 5]);
    assert_eq!(marks("/home/acct/src/work", "/tw"), [6]);
    assert_eq!(marks("~/work", "work"), [2, 3, 4, 5]);
}

/// R-6HPXC and R-5Z8ZW, for the spelling of a folder that the rows show (R-KBCWJ). Every row under a home folder reads
/// `~/…`, so a user copies that spelling into the field; matched only against the full path it found nothing at all.
///
/// Specified, over sessions in `/srv/src`, `/home/acct/src/farhelm`, `/home/acct` and `/home/acct/work/src`, in that
/// activity order: `~/src` lists the folder shown as `~/src/farhelm` before the one it matches only scattered
/// (`~/work/src`), and marks its first five characters; `~` lists the two abbreviated folders and not the bare home,
/// which is shown in full; `/src`, which starts no word in the full paths but does right after the `~`, lists the
/// folder below the home first and marks it there. Only the bare home matches the ordinary word `acct`.
#[test]
fn a_folder_is_found_and_marked_as_it_is_shown() {
    let folders = [
        "/srv/src",
        "/home/acct/src/farhelm",
        "/home/acct",
        "/home/acct/work/src",
    ];
    let sessions: Vec<SessionRow> = folders
        .iter()
        .enumerate()
        .map(|(index, cwd)| {
            let key = ["a", "b", "c", "d"][index];
            row(session(key).title("untitled").cwd(cwd), "build")
        })
        .collect();
    let found = |query| -> Vec<&str> {
        ranked(&sessions, None, query)
            .into_iter()
            .map(|index| folders[index])
            .collect()
    };
    assert_eq!(
        found("~/src"),
        ["/home/acct/src/farhelm", "/home/acct/work/src"]
    );
    assert_eq!(
        found("~"),
        ["/home/acct/src/farhelm", "/home/acct/work/src"]
    );
    assert_eq!(
        found("/src"),
        ["/home/acct/src/farhelm", "/srv/src", "/home/acct/work/src"]
    );

    assert_eq!(found("acct"), ["/home/acct"]);
    assert_eq!(found("/home/acct/src"), [folders[1], folders[3]]);
    let dest = Destination::of(&sessions[1], None);
    let marks = |query| destination_positions(&dest, query).1;
    assert_eq!(marks("~/src"), [0, 1, 2, 3, 4]);
    assert_eq!(marks("/src"), [1, 2, 3, 4]);
    assert_eq!(marks("~x"), Vec::<usize>::new());
}

/// An exact phrase breaks a tie between equally good title matches. A better folder match
/// can't rescue a scattered title word, and a partial title match beats a destination-only hit.
#[test]
fn every_word_counts_and_the_weakest_word_sets_the_tier() {
    let sessions = [
        row(session("elsewhere").title("x").cwd("/api"), "fix"),
        row(session("scattered").title("fix a-p-i").cwd("/api"), "build"),
        row(session("reversed").title("api fix").cwd("/w"), "build"),
        row(session("some").title("fix").cwd("/api"), "build"),
        row(session("phrase").title("Fix API").cwd("/w"), "build"),
        row(session("missing").title("fix").cwd("/w"), "build"),
        row(session("mid").title("fix rapid").cwd("/w"), "build"),
        row(session("also").title("fix old api").cwd("/w"), "build"),
    ];
    assert_eq!(ranked(&sessions, None, " fix api "), [4, 2, 7, 6, 1, 3, 0]);
    assert_eq!(ranked(&sessions, None, "api fix"), [2, 4, 7, 6, 1, 3, 0]);
    assert_eq!(
        ranked(&sessions, None, "fix\t  api build"),
        [2, 3, 4, 7, 6, 1]
    );
    assert_eq!(
        title_positions("Fix API", "Fix API", "api fi fix"),
        [0, 1, 2, 4, 5, 6]
    );
}

/// A pasted destination can narrow a title search. Only an explicit slash reaches the hidden
/// home. Overlapping words mark a character once, at its position after escaping and abbreviation.
#[test]
fn joined_words_mark_the_host_and_folder_separately() {
    let sessions = [row(
        session("a").title("login").cwd("/Users/acct/src/app"),
        "dévbox",
    )];
    let dest = Destination::of(&sessions[0], None);
    for query in [
        "login dévbox:~/src/app",
        "DÉVBOX:/Users/acct/src/app",
        "login box app",
        "db:app",
    ] {
        assert_eq!(ranked(&sessions, None, query), [0], "{query}");
    }
    for query in ["dévbox:acct", "login acct", "dévboxapp", "dévbox:home"] {
        assert!(ranked(&sessions, None, query).is_empty(), "{query}");
    }
    assert_eq!(
        destination_positions(&dest, "db:app box src app"),
        (vec![0, 3, 4, 5], vec![2, 3, 4, 6, 7, 8])
    );
    assert_eq!(
        destination_positions(&dest, "dévbox:/Users/acct/src"),
        ((0..6).collect(), (1..5).collect())
    );
    let escaped = row(session("b").cwd("/home/acct/x\u{200B}app"), "dé\u{200B}v");
    let dest = Destination::of(&escaped, None);
    assert_eq!(
        destination_positions(&dest, "dv:app"),
        (vec![0, 10], vec![11, 12, 13])
    );
}

// ---- The window ----------------------------------------------------------------------------------------------------

/// The real main view over the fake helm ([`test_support::MainWindow`]), with this module's steps.
pub(super) type Main<'a> = test_support::MainWindow<'a>;

/// Sessions a, b and c, in that order, with a the last visited, so a is open at startup.
fn fleet() -> Vec<CollectionState> {
    vec![
        listing(
            &["a", "b", "c"],
            &[session("a"), session("b"), session("c")],
        ),
        preferences(&["a"], None),
    ]
}

/// The host registry holding the helm's own host, as host 1, and one session-owned environment for each provider and
/// alias of `owned`, as hosts 2, 3 and so on. All run the recipe `dev`.
fn environments<const N: usize>(
    owned: [(
        crate::session_list::environment_tests::Provider,
        Option<&str>,
    ); N],
) -> CollectionState {
    use crate::session_list::environment_tests::{connected, environment_host, registry};
    let mut hosts = owned.into_iter().zip(2..).map(|((provider, alias), id)| {
        let mut host = environment_host(provider, connected());
        host.id = id;
        host.alias = alias.map(str::to_owned);
        host
    });
    let mut state = registry(&hosts.next().expect("at least one environment"));
    for host in hosts {
        let key = farhelm_proto::ui_channel::HostView::key(host.id);
        state.meta.order.push(key.clone());
        state.entries.push(KeyedEntry {
            key,
            value: serde_json::to_value(host).unwrap(),
        });
    }
    state
}

impl Main<'_> {
    /// The reads of the session list sent since the last call. Every other command (the selection remembered, a seen
    /// mark) is answered at once, as the helm answers in order.
    fn reads(&mut self) -> Vec<FakeCommand> {
        let mut reads = Vec::new();
        for command in self.helm.commands() {
            if command.method == Method::Get && command.path == READ {
                reads.push(command);
            } else {
                self.helm.reply(command.id, 200, None);
            }
        }
        reads
    }

    /// Press the chord, which must send one read; its id, to answer it by.
    fn open_switcher(&mut self) -> u64 {
        self.reads();
        keys(self.cx, CHORD);
        let reads = self.reads();
        assert_eq!(reads.len(), 1, "one read per opening: {reads:?}");
        assert_eq!(reads[0].body, None);
        reads[0].id
    }

    /// Answer read `id` with a listing of `rows` (on the host the fixture names), cut at the cap when `truncated`.
    fn answer(&mut self, id: u64, rows: &[Fixture], truncated: bool) {
        let sessions: Vec<Value> = rows.iter().map(|row| row.entry().value).collect();
        let total = sessions.len();
        self.helm.reply(
            id,
            200,
            Some(json!({ "sessions": sessions, "total": total, "truncated": truncated })),
        );
        settle(self.cx);
    }
}

/// The switcher opened last, which must still be open.
pub(super) fn switcher(cx: &mut VisualTestContext) -> Entity<QuickSwitcher> {
    let switcher = cx.update(|_, cx| layers::last_opened::<QuickSwitcher>(cx));
    switcher.expect("the premise: a switcher is open")
}

/// Whether the switcher's search field holds focus.
pub(super) fn field_focused(cx: &mut VisualTestContext) -> bool {
    let switcher = switcher(cx);
    cx.update(|window, cx| switcher.read(cx).input.focus_handle(cx).is_focused(window))
}

/// The keys of the switcher's session rows in the order they are listed, and the key of the selected row: a session's
/// key, [`NEW_ROW_ID`] for the New row, [`QUICK_ROW_ID`] for the Quick launch row, or a template's name.
fn listed(cx: &mut VisualTestContext) -> (Vec<String>, Option<String>) {
    let switcher = switcher(cx);
    cx.update(|_, cx| {
        let switcher = switcher.read(cx);
        let rows = switcher.rows(cx);
        let key = |index: usize| match &switcher.read {
            Read::Loaded(list) => list.sessions[index].info.id.clone(),
            Read::Loading | Read::Failed(_) => unreachable!("only a loaded read has matches"),
        };
        let keys: Vec<String> = rows.matches.iter().map(|&index| key(index)).collect();
        let selected = switcher.selection(&rows).map(|row| match row {
            Selected::Session(index) => key(index),
            Selected::New => NEW_ROW_ID.to_owned(),
            Selected::QuickLaunch => QUICK_ROW_ID.to_owned(),
            Selected::Template(position) => match &rows.templates {
                Some(Ok(templates)) => templates[position].name.clone(),
                Some(Err(_)) | None => unreachable!("only listed templates are selected"),
            },
        });
        (keys, selected)
    })
}

/// Type `text` into the switcher's field, which holds focus.
pub(super) fn type_query(cx: &mut VisualTestContext, text: &str) {
    let keystrokes: Vec<String> = text.chars().map(|ch| ch.to_string()).collect();
    keys(cx, &keystrokes.join(" "));
}

/// The rows the frame drew, top to bottom, by key.
fn drawn_rows(nodes: &[DriverNode]) -> Vec<String> {
    let mut rows: Vec<_> = nodes
        .iter()
        .filter_map(|node| {
            let key = node
                .element_id
                .as_deref()?
                .strip_prefix("quick-switcher-row-")?;
            Some((node.bounds.origin.y, key.to_owned()))
        })
        .collect();
    rows.sort_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)));
    rows.into_iter().map(|(_, key)| key).collect()
}

// ---- Opening -------------------------------------------------------------------------------------------------------

/// R-WTM2M: the chord opens the quick switcher "even from a terminal", and R-QHKAV: the chord never reaches the
/// terminal's program. The terminal is where focus usually is when the user reaches for the switcher, so this is its
/// common case. Specified: with a's terminal live and focused, the chord opens the switcher with focus in its search
/// field, sends exactly one `GET /api/sessions?sort=activity` with no body, says "Loading sessions…" under "Recent
/// sessions", and the program receives nothing; pressing the chord again inside it opens no second switcher and sends
/// no second read.
#[gpui::test]
fn the_chord_from_a_terminal_opens_the_switcher_and_never_reaches_the_program(
    cx: &mut TestAppContext,
) {
    let mut main = open_main(cx, fleet());
    main.terminal_live();

    main.open_switcher();
    assert!(any_open(main.cx));
    assert!(field_focused(main.cx), "focus starts in the search field");
    assert_eq!(
        main.program_input(),
        0,
        "the chord never reached the program"
    );
    let text = painted(&frame(main.cx));
    assert!(
        text.iter().any(|line| line == "RECENT SESSIONS"),
        "{text:?}"
    );
    assert!(
        text.iter().any(|line| line == "Loading sessions…"),
        "{text:?}"
    );

    let first = switcher(main.cx);
    keys(main.cx, CHORD);
    assert_eq!(
        switcher(main.cx),
        first,
        "no second switcher over the first"
    );
    assert_eq!(main.reads(), [], "and no second read");
}

/// Fill a's terminal with a program's hyperlink across its whole screen, so the pointer anywhere over it rests on the
/// link, and return a point over the terminal.
fn link_screen(main: &mut Main<'_>) -> gpui::Point<gpui::Pixels> {
    {
        let mut terminals = main.terminals.borrow_mut();
        let terminal = &mut terminals[0];
        let asked = terminal.attach();
        let text = "x".repeat(usize::from(asked.cols));
        let rows: Vec<Value> = (0..asked.rows)
            .map(|y| json!([y, {"w":false,"r":[[0,asked.cols,text,[0,-1,-1],0]]}]))
            .collect();
        let mut replay = test_support::blank_screen(asked.cols, asked.rows);
        replay.insert(
            2,
            serde_json::from_value(
                json!({"t":"rows","rows":rows,"links":[["1","https://example.com/"]]}),
            )
            .unwrap(),
        );
        for message in replay {
            terminal.output(message);
        }
        terminal.replay_complete();
    }
    settle(main.cx);
    let size = main.cx.update(|window, _| window.viewport_size());
    gpui::point(size.width * 0.75, size.height * 0.5)
}

/// A terminal link's destination display is a popover that never takes focus, not a modal: the switcher's chord still
/// opens the switcher while one shows, as Rename's and Delete's do (they share the rule, asking whether a layer that
/// holds focus is open rather than whether any layer is). And the display closing beneath the switcher, as it does
/// once the switcher's veil ends the hover, must not take the switcher with it: closing a layer once closed every layer
/// above it. Specified: with the pointer resting on a hyperlink in a's terminal, a layer is open but none holds focus;
/// the chord opens the switcher, which stays open through redraws and a press in its search field; after Escape the
/// display shows again for the link under the pointer.
#[gpui::test]
fn the_chord_opens_the_switcher_while_a_link_display_shows(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let over = link_screen(&mut main);
    main.cx
        .simulate_mouse_move(over, None, gpui::Modifiers::none());
    settle(main.cx);
    test_support::redraw(main.cx);
    assert!(
        main.cx.update(
            |window, cx| layers::any_open(window, cx) && !layers::focus_layer_open(window, cx)
        ),
        "the premise: the link's display shows, holding no focus"
    );
    main.open_switcher();
    settle(main.cx);
    test_support::redraw(main.cx);
    settle(main.cx);
    let _ = switcher(main.cx);
    assert!(
        main.cx
            .update(|window, cx| layers::focus_layer_open(window, cx)),
        "the switcher opened and stays open"
    );
    let field = main
        .cx
        .debug_bounds("quick-switcher-field")
        .expect("the premise: the search field is drawn")
        .center();
    main.cx
        .simulate_mouse_down(field, gpui::MouseButton::Left, gpui::Modifiers::none());
    main.cx
        .simulate_mouse_up(field, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(main.cx);
    test_support::redraw(main.cx);
    assert!(
        main.cx
            .update(|window, cx| layers::focus_layer_open(window, cx)),
        "a press inside the switcher leaves it open"
    );
    test_support::keys(main.cx, "escape");
    settle(main.cx);
    test_support::redraw(main.cx);
    settle(main.cx);
    test_support::redraw(main.cx);
    assert!(
        !main
            .cx
            .update(|window, cx| layers::focus_layer_open(window, cx)),
        "the premise: Escape closed the switcher"
    );
    assert!(
        main.cx.debug_bounds("terminal-link-disclosure").is_some(),
        "and the display shows for the link under the pointer"
    );
}

/// A menu has no veil, so the terminal keeps getting hover while one is open, but no destination display may open
/// above the menu; once the menu closes, the link the pointer rests on must get its display, or a click on it is
/// refused. Once, the display asked for under the menu stayed pending and nothing showed until the pointer left the
/// link. Specified: with b's row menu open, resting on a's hyperlink shows no display; after Escape closes the menu,
/// the display shows without the pointer moving.
#[gpui::test]
fn a_link_hovered_under_a_menu_shows_its_display_once_the_menu_closes(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let over = link_screen(&mut main);
    click(main.cx, "session-menu-b");
    assert!(
        main.cx
            .update(|window, cx| layers::focus_layer_open(window, cx)),
        "the premise: b's menu is open"
    );
    main.cx
        .simulate_mouse_move(over, None, gpui::Modifiers::none());
    settle(main.cx);
    test_support::redraw(main.cx);
    settle(main.cx);
    assert!(
        main.cx
            .update(|_, cx| crate::terminal::attached::any_hovered_link(cx)),
        "the premise: with no veil, the terminal sees the link under the pointer"
    );
    assert!(
        main.cx.debug_bounds("terminal-link-disclosure").is_none(),
        "no display above the menu"
    );
    test_support::keys(main.cx, "escape");
    settle(main.cx);
    test_support::redraw(main.cx);
    settle(main.cx);
    test_support::redraw(main.cx);
    assert!(
        !main
            .cx
            .update(|window, cx| layers::focus_layer_open(window, cx)),
        "the premise: Escape closed the menu"
    );
    assert!(
        main.cx.debug_bounds("terminal-link-disclosure").is_some(),
        "the display shows once the menu is gone"
    );
}

/// R-WTM2M: the switcher does not open "while another modal is open". Opening over a menu would leave two layers
/// fighting over the keyboard, and the old app refused it the same way. Specified: with b's row menu open, the chord
/// leaves the menu the only layer, opens no switcher and reads nothing.
#[gpui::test]
fn the_chord_does_nothing_over_a_menu(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    click(main.cx, "session-menu-b");
    assert!(any_open(main.cx), "the premise: b's menu is open");
    main.reads();
    keys(main.cx, CHORD);
    assert!(any_open(main.cx), "the menu is still open");
    assert_eq!(main.reads(), [], "nothing was read");
    assert!(
        main.cx
            .update(|_, cx| layers::last_opened_weak::<QuickSwitcher>(cx).is_none()),
        "and no switcher opened"
    );
}

/// R-WTM2M: the switcher does not open "before preferences load"; here that is a snapshot without the
/// preferences entry, the state the old app's preferences gate covered. Specified: with sessions listed but no
/// preferences entry, the chord opens nothing and reads nothing.
#[gpui::test]
fn the_chord_does_nothing_before_the_preferences_arrive(cx: &mut TestAppContext) {
    let mut main = open_main(cx, vec![listing(&["a"], &[session("a")])]);
    main.reads();
    keys(main.cx, CHORD);
    assert!(!any_open(main.cx), "nothing opens before the preferences");
    assert_eq!(main.reads(), [], "and nothing was read");
}

// ---- The read ------------------------------------------------------------------------------------------------------

/// R-WWYEG: "A loading quick switcher says loading (not no matches) and Enter picks nothing until a reply arrives; a
/// failed read says so." Picking from a list that has not arrived would open whatever happened to be first. Specified:
/// while the read is unanswered, typing and Enter leave the switcher open, the selection unchanged and nothing sent;
/// a refusal then shows "Couldn't load sessions: " with the helm's words, and no "No sessions match".
#[gpui::test]
fn loading_picks_nothing_and_a_failed_read_says_so(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    type_query(main.cx, "b");
    keys(main.cx, "enter");
    assert!(any_open(main.cx), "Enter picked nothing while loading");
    assert_eq!(
        main.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("a")
    );
    assert_eq!(main.reads(), []);

    main.helm.reply(read, 503, Some(json!("the helm is busy")));
    settle(main.cx);
    let nodes = frame(main.cx);
    let failure = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("quick-switcher-failure"))
        .and_then(|node| node.label.clone());
    assert_eq!(
        failure.as_deref(),
        Some("Couldn't load sessions: the helm is busy")
    );
    assert!(
        !painted(&nodes)
            .iter()
            .any(|line| line == "No sessions match")
    );
    assert!(
        !painted(&nodes)
            .iter()
            .any(|line| line == "Loading sessions…")
    );
}

/// The switcher searches its own listing, not the sidebar's, and lists it in the ranking order; a listing the helm's
/// cap cut must say so, or a session past the cap would look as if it did not exist. Specified: over a reply of a, b,
/// c (b on the host `api-box`, c titled `api work`), an empty query lists a, b, c under "Recent sessions" with no cap
/// notice; `api` lists c then b under "Sessions"; a query nothing matches says "No sessions match"; a reply cut at the
/// cap shows the cap notice.
#[gpui::test]
fn a_reply_is_listed_in_ranking_order_and_a_cut_reply_says_so(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    let mut b = session("b").entry().value;
    b["host_name"] = json!("api-box");
    let rows = [session("a"), session("c").title("api work")];
    let mut sessions: Vec<Value> = rows.iter().map(|row| row.entry().value).collect();
    sessions.insert(1, b);
    main.helm.reply(
        read,
        200,
        Some(json!({ "sessions": sessions, "total": 3, "truncated": false })),
    );
    settle(main.cx);
    let nodes = frame(main.cx);
    assert_eq!(drawn_rows(&nodes), ["a", "b", "c"]);
    assert!(painted(&nodes).iter().any(|line| line == "RECENT SESSIONS"));
    assert!(!painted(&nodes).iter().any(|line| line == CAP_NOTICE));

    type_query(main.cx, "api");
    let nodes = frame(main.cx);
    assert_eq!(drawn_rows(&nodes), ["c", "b"], "the title match first");
    assert!(painted(&nodes).iter().any(|line| line == "SESSIONS"));

    type_query(main.cx, "zzz");
    assert!(
        painted(&frame(main.cx))
            .iter()
            .any(|line| line == "No sessions match")
    );

    keys(main.cx, "escape");
    let read = main.open_switcher();
    main.answer(read, &[session("a")], true);
    assert!(
        painted(&frame(main.cx))
            .iter()
            .any(|line| line == CAP_NOTICE)
    );
}

/// A different query cannot help with an empty fleet. Only a complete reply proves that, even when the switcher's
/// own unfiltered read returns no rows (R-WWYEG, R-JM7BE).
#[gpui::test]
fn only_a_complete_empty_reply_says_no_sessions_yet(cx: &mut TestAppContext) {
    let mut main = open_main(cx, vec![listing(&[], &[]), preferences(&[], None)]);
    for truncated in [false, true] {
        let read = main.open_switcher();
        main.answer(read, &[], truncated);
        assert!(field_focused(main.cx));
        for query in ["", "build"] {
            set_query(main.cx, query);
            let expected = if truncated {
                "No sessions match"
            } else {
                "No sessions yet"
            };
            assert_eq!(
                test_support::label(main.cx, "quick-switcher-empty").as_deref(),
                Some(expected)
            );
            let words = painted(&frame(main.cx));
            assert_eq!(words.iter().any(|line| line == CAP_NOTICE), truncated);
            assert_eq!(
                words.iter().any(|line| line == "No sessions yet"),
                !truncated
            );
        }
        keys(main.cx, "escape");
    }
}

/// A capture must hide the scratch folders in the switcher's own helm reply. Each named row draws and matches its
/// staged folder, a row absent from the scenario draws its original folder, and the listing keeps the helm's order
/// even when the staged ages differ from that order.
#[gpui::test]
fn a_staged_reply_draws_and_matches_the_scenarios_folders(cx: &mut TestAppContext) {
    let file = r#"{"sessions": [
        {"title": "First", "age": 240, "cwd": "/demo/quartz"},
        {"title": "Second", "age": 120, "cwd": "/demo/opal"}
    ], "hosts": []}"#;
    let rows = [
        session("a").title("First").cwd("/scratch/one"),
        session("b").title("Second").cwd("/scratch/two"),
        session("c").title("Third").cwd("/work/three"),
    ];
    let real = rows.clone().map(|fixture| row(fixture, "buildbox"));
    assert!(
        ranked(&real, None, "quartz").is_empty(),
        "the real rows do not match"
    );
    let mut main = open_main(cx, fleet());
    main.cx.update(|_, cx| {
        cx.set_global(StagedValues::parse(file, 1_800_000_000).unwrap());
    });
    let read = main.open_switcher();
    main.answer(read, &rows, false);

    let nodes = frame(main.cx);
    assert_eq!(drawn_rows(&nodes), ["a", "b", "c"]);
    for (key, folder) in [
        ("a", "/demo/quartz"),
        ("b", "/demo/opal"),
        ("c", "/work/three"),
    ] {
        let texts = texts_within(&nodes, &format!("quick-switcher-row-{key}"));
        assert!(
            texts.iter().any(|line| line.text == folder),
            "{key} draws {folder}"
        );
        assert!(texts.iter().all(|line| !line.text.contains("/scratch/")));
    }
    assert!(field_focused(main.cx));
    type_query(main.cx, "quartz");
    assert_eq!(drawn_rows(&frame(main.cx)), ["a"]);
}

/// A reply belongs to the opening that asked for it: one that landed in a switcher opened since would replace the
/// listing the user is searching with an older one. Each opening is a switcher entity of its own and the reply holds
/// only its own switcher, so this pins that separation even while the earlier switcher is kept alive (here by the
/// test's own handle). Specified: with the first switcher held, closed and a second one opened, answering the first
/// read leaves the second loading; answering the second read lists its rows.
#[gpui::test]
fn a_reply_to_an_earlier_opening_never_reaches_a_later_switcher(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let first = main.open_switcher();
    let held = switcher(main.cx);
    keys(main.cx, "escape");
    assert!(!any_open(main.cx), "the premise: the first switcher closed");
    let second = main.open_switcher();
    let reopened = switcher(main.cx);
    assert_ne!(
        reopened, held,
        "the premise: the reopening is a new switcher"
    );
    main.answer(first, &[session("a"), session("b")], false);
    assert!(
        main.cx
            .update(|_, cx| matches!(reopened.read(cx).read, Read::Loading)),
        "the first opening's reply did not land in the second"
    );
    main.answer(second, &[session("c")], false);
    assert_eq!(listed(main.cx).0, ["c"]);
}

// ---- Choosing and picking -----------------------------------------------------------------------------------------

/// R-4F4BY: "Arrow keys choose and Enter opens the selected session ...; the first match starts selected." The
/// arrows must not move the field's caret, and the selection must stop at both ends rather than wrap. Specified: over
/// a, b, c with nothing typed the first row is selected; Down twice reaches c, a third time the Quick launch row that
/// follows the matches, and a fourth stays there; Up four times stops at a; typing resets the selection to the first
/// match; focus stays in the field throughout.
#[gpui::test]
fn the_arrows_move_the_selection_and_stop_at_both_ends(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    assert_eq!(listed(main.cx).1.as_deref(), Some("a"));
    keys(main.cx, "down down");
    assert_eq!(listed(main.cx).1.as_deref(), Some("c"));
    keys(main.cx, "down down");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some(QUICK_ROW_ID),
        "Down stops at the last"
    );
    keys(main.cx, "up up up up");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some("a"),
        "Up stops at the first"
    );
    keys(main.cx, "down");
    // c's title matches; a and b match only in their folders (`/home/user/src/...`), so they follow it.
    type_query(main.cx, "c");
    let (keys, selected) = listed(main.cx);
    assert_eq!(keys, ["c", "a", "b"]);
    assert_eq!(
        selected.as_deref(),
        Some("c"),
        "an edit selected the first match again"
    );
    assert!(field_focused(main.cx), "focus never left the field");
}

/// Every match is reachable from the keyboard (R-SXMET: "Every quick switcher match is reachable by scrolling"), and
/// the selected row must stay in view while the arrows walk past the visible part of the list, or the user picks blind.
/// The old case used 41 matches. Specified: with 41 sessions, 40 presses of Down select the last, and that row is drawn
/// inside the results list's visible area, with the field, Quick launch and key strip still in view.
#[gpui::test]
fn the_selected_row_stays_in_view(cx: &mut TestAppContext) {
    const KEYS: [&str; 41] = [
        "s00", "s01", "s02", "s03", "s04", "s05", "s06", "s07", "s08", "s09", "s10", "s11", "s12",
        "s13", "s14", "s15", "s16", "s17", "s18", "s19", "s20", "s21", "s22", "s23", "s24", "s25",
        "s26", "s27", "s28", "s29", "s30", "s31", "s32", "s33", "s34", "s35", "s36", "s37", "s38",
        "s39", "s40",
    ];
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    let rows: Vec<Fixture> = KEYS.iter().map(|key| session(key)).collect();
    main.answer(read, &rows, false);
    let before = frame(main.cx);
    let fixed_bounds = |nodes: &[DriverNode]| {
        [
            "quick-switcher-close",
            QUICK_ROW_ID,
            "quick-switcher-footer-keys",
        ]
        .map(|id| {
            let part = node(nodes, id).unwrap_or_else(|| panic!("{id} is drawn"));
            assert_eq!(part.visible_bounds, part.bounds, "{id} is fully visible");
            part.bounds
        })
    };
    let fixed = fixed_bounds(&before);
    keys(main.cx, &["down"; 40].join(" "));
    assert_eq!(listed(main.cx).1.as_deref(), Some("s40"));
    let nodes = frame(main.cx);
    let results = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("quick-switcher-results"))
        .map(|node| node.visible_bounds)
        .expect("the results list was drawn");
    let last = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("quick-switcher-row-s40"))
        .map(|node| node.bounds)
        .expect("the last row was drawn");
    assert!(
        last.top() >= results.top() && last.bottom() <= results.bottom() + gpui::px(0.5),
        "the last row {last:?} is inside the list's visible area {results:?}"
    );
    let first = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("quick-switcher-row-s00"))
        .map(|node| node.bounds)
        .expect("the first row was drawn");
    assert!(
        first.bottom() <= results.top(),
        "the premise: the list scrolled, so the first row is above its visible area"
    );
    assert_eq!(fixed_bounds(&nodes), fixed, "only the results scrolled");
}

/// Picking is the switcher's whole point, and it must open the session exactly as a click on its row does: selected,
/// remembered with the helm, and with its terminal focused, the already open one included (R-CAC7H:
/// "Choosing a session, including the one already selected, focuses its terminal"). Specified: typing `c` and
/// Enter closes the switcher, selects c, writes c as the `last_selected` preference and focuses its terminal; opened
/// again from c's row actions button, with `c` typed so that c is listed first though the read lists it second, a click
/// on c's row, the open session, closes it with focus in c's terminal (not back on the button) and nothing written.
#[gpui::test]
fn a_pick_opens_the_session_remembers_it_and_focuses_its_terminal(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    type_query(main.cx, "c");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some("c"),
        "the premise: c is selected"
    );
    keys(main.cx, "enter");
    assert!(!any_open(main.cx), "the pick closed the switcher");
    assert_eq!(
        main.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("c")
    );
    let mut sent: Vec<(String, Value)> = Vec::new();
    for command in main.helm.commands() {
        main.helm.reply(command.id, 200, None);
        sent.push((command.path, command.body.unwrap_or_default()));
    }
    settle(main.cx);
    assert!(
        sent.contains(&("/api/preferences".into(), json!({ "last_selected": "c" }))),
        "{sent:?}"
    );
    // The pane shows only the selected session's terminal, so with c selected a focused terminal is c's.
    assert!(terminal_focused(main.cx), "c's terminal took focus");

    // Opened from c's row actions button this time, so that returning focus to the opener (the old app's rule) and
    // focusing the chosen session's terminal (R-CAC7H's) end in different places.
    click(main.cx, "session-menu-c");
    keys(main.cx, "escape");
    assert_eq!(
        focused_id(main.cx).as_deref(),
        Some("session-menu-c"),
        "the premise: c's actions button holds focus"
    );
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("c")], false);
    // Typed first, so c is listed first though it is second in the read: a click must pick by the read's index, not
    // by the row's place in the list.
    type_query(main.cx, "c");
    click(main.cx, "quick-switcher-row-c");
    assert!(!any_open(main.cx));
    assert_eq!(
        main.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("c")
    );
    assert!(
        terminal_focused(main.cx),
        "picking the open session focused its terminal, not the button it was opened from"
    );
    assert!(
        !main
            .helm
            .commands()
            .iter()
            .any(|command| command.path == "/api/preferences"),
        "choosing the open session writes nothing"
    );
}

/// R-3Q5QY: "Escape, Close (×) or a click on the backdrop closes the quick switcher and restores the previous focus"; the Close
/// is the old footer's. Focus going home instead would be wrong whenever the user opened the switcher from somewhere
/// else. Specified: opened from a's focused terminal, Escape (after moving the selection) closes it with focus back on
/// the terminal and nothing picked; opened again, a click on Close does the same.
#[gpui::test]
fn escape_and_close_return_focus_to_where_it_was(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    assert!(
        terminal_focused(main.cx),
        "the premise: a's terminal has focus"
    );
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b")], false);
    keys(main.cx, "down escape");
    assert!(!any_open(main.cx));
    assert!(terminal_focused(main.cx), "Escape gave focus back");
    assert_eq!(
        main.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("a"),
        "and picked nothing"
    );

    main.open_switcher();
    click(main.cx, "quick-switcher-close");
    assert!(!any_open(main.cx));
    assert!(terminal_focused(main.cx), "Close gave focus back");
}

/// R-3Q5QY: "Escape, Close (×) or a click on the backdrop closes the quick switcher and restores the previous focus." A press
/// on the backdrop is the pointer's way out, and it must not pass through to what lies under it: the veil takes it, so
/// the session row under the pointer is not opened. Specified: opened from a's focused terminal, a press on b's sidebar
/// row, outside the card, closes the switcher with focus back on a's terminal and a, not b, still the open session.
#[gpui::test]
fn a_press_outside_closes_it_and_returns_focus(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    assert!(
        terminal_focused(main.cx),
        "the premise: a's terminal has focus"
    );
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b")], false);
    let card = test_support::bounds(main.cx, "quick-switcher");
    // Near the row's left edge, which the card's side margin always leaves uncovered; the row's center may be under
    // the card in a narrow window.
    let row = test_support::bounds(main.cx, "session-row-b");
    let outside = gpui::point(row.left() + gpui::px(8.), row.center().y);
    assert!(
        row.contains(&outside) && !card.contains(&outside),
        "the premise: {outside:?} is on b's row {row:?} and outside the card {card:?}"
    );
    main.cx.simulate_click(outside, gpui::Modifiers::none());
    settle(main.cx);
    assert!(!any_open(main.cx), "the press closed the switcher");
    assert!(
        terminal_focused(main.cx),
        "and focus went back to the terminal"
    );
    assert_eq!(
        main.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("a")
    );
}

// ---- Tab -----------------------------------------------------------------------------------------------------------

/// The old `modal-trap.spec.ts` case "the ${mode} switcher wraps search and close, excluding result options", for the
/// switcher and the template list, which are one card in two modes. Its rows are chosen with the arrows while focus
/// stays in the search field, so a row that Tab also reached would take the keyboard away from the field, and Tab must
/// not leave the card. On macOS, Tab skips this card's Close button unless the system's Keyboard navigation setting
/// is on (R-HHRNV), so the test runs under both answers of that setting. Specified, for the switcher (its read answered with a, b and c) and then the
/// template list, each opened from a's focused terminal with its result rows drawn and focus in its search field: where
/// Tab reaches every control, Tab moves to Close and Tab again back to the field, as Shift+Tab does; where Tab skips
/// buttons, Tab and Shift+Tab each leave focus in the field; Escape then closes the card with focus back on the
/// terminal.
#[gpui::test]
fn tab_walks_the_search_field_and_close_and_skips_the_rows_in_either_mode(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    let reach = Rc::new(Cell::new(TabReach::EveryControl));
    let source = reach.clone();
    main.cx
        .update(|_, cx| focus::follow_tab_reach(Rc::new(move || source.get()), cx));
    for template_list in [false, true] {
        let mode = if template_list {
            "the template list"
        } else {
            "the switcher"
        };
        for setting in [TabReach::EveryControl, TabReach::TextFieldsAndPopups] {
            reach.set(setting);
            assert!(
                terminal_focused(main.cx),
                "the premise: a's terminal has focus"
            );
            let rows = if template_list {
                keys(main.cx, TEMPLATE_LIST_CHORD);
                drawn_templates(main.cx).0
            } else {
                let read = main.open_switcher();
                main.answer(read, &[session("a"), session("b"), session("c")], false);
                drawn_rows(&frame(main.cx))
            };
            assert!(!rows.is_empty(), "the premise: {mode} draws result rows");
            assert!(
                field_focused(main.cx),
                "the premise: {mode} starts in its field"
            );
            for key in ["tab", "shift-tab"] {
                keys(main.cx, key);
                if setting == TabReach::EveryControl {
                    assert_eq!(
                        focused_id(main.cx).as_deref(),
                        Some("quick-switcher-close"),
                        "{key} from {mode}'s field reached Close, past the rows"
                    );
                    keys(main.cx, key);
                }
                assert!(
                    field_focused(main.cx),
                    "{key} in {mode} came back to the field ({setting:?})"
                );
            }
            keys(main.cx, "escape");
            assert!(!any_open(main.cx), "Escape closed {mode}");
            assert!(
                terminal_focused(main.cx),
                "and gave focus back to the terminal"
            );
        }
    }
}

// ---- A pick the sidebar's filters hide -----------------------------------------------------------------------------

/// The sessions of the filter tests: a running on host 2 (open), b idle on host 2, c idle on host 3, over the rail's
/// local host, host 3 and host 2.
fn filtered_fleet() -> Vec<CollectionState> {
    let idle = || json!({ "state": "idle" });
    vec![
        listing(
            &["a", "b", "c"],
            &[
                session("a").host(2),
                session("b").host(2).status(idle()),
                session("c").host(3).status(idle()),
            ],
        ),
        preferences(&["a"], None),
        hosts(&[
            local(),
            remote(3, "ops@build.example.invalid"),
            remote(2, "ops@render.example.invalid"),
        ]),
    ]
}

impl Main<'_> {
    /// Choose host 2 on the rail and Idle in the segments, and have the helm accept both, with the listing it then
    /// serves: b alone, 1 of the fleet's 3, and the open session carried outside the list when it is not b, as the
    /// helm carries the session its query names. Leaving the open session out would tell the list it was deleted.
    fn filter_to_idle_on_host_2(&mut self) {
        self.reads();
        click(self.cx, "host-rail-host-2");
        click(self.cx, "session-status-Idle");
        let open = selected(self.cx).expect("the premise: a session is open");
        let meta = filtered(&["b"], 3, 1);
        let meta = if open == "b" {
            meta
        } else {
            carrying(meta, &open)
        };
        let gone: Vec<&str> = ["a", "c"].into_iter().filter(|key| *key != open).collect();
        self.helm.push(change(meta, &[], &gone));
        self.accept_commands();
        let nodes = frame(self.cx);
        assert!(
            pressed(&nodes, "host-rail-host-2") && pressed(&nodes, "session-status-Idle"),
            "the premise: host 2 and Idle are chosen"
        );
    }

    /// Accept every command the window sent since the last look, and return the session queries among them, by body.
    fn accept_commands(&mut self) -> Vec<Value> {
        let mut queries = Vec::new();
        for command in self.helm.commands() {
            if command.path == SESSION_QUERY_PATH {
                queries.push(command.body.clone().unwrap_or_default());
            }
            self.helm.reply(command.id, 204, None);
        }
        settle(self.cx);
        queries
    }

    /// Open the switcher, answer its read with a, b and c as the helm lists them, type `query` and press Enter.
    fn pick(&mut self, query: &str) {
        let read = self.open_switcher();
        self.answer(
            read,
            &[
                session("a").host(2),
                session("b").host(2).status(json!({ "state": "idle" })),
                session("c").host(3).status(json!({ "state": "idle" })),
            ],
            false,
        );
        type_query(self.cx, query);
        keys(self.cx, "enter");
        assert!(!any_open(self.cx), "the pick closed the switcher");
    }
}

/// R-N0X7F: "Opening a session hidden by the host choice or status filter resets both to All once the open is
/// accepted; a refused pick or a visible pick leaves them" (the old `status-filter.spec.ts` cases), so
/// the user sees what they opened in the list without losing filters that already show it. Every pick changes the open
/// session, which the query names. Specified, with host 2 and Idle chosen and answered (b listed): picking b, which the
/// list shows, opens it and sends one query, the filters in force naming b, with host 2 and Idle still chosen; picking
/// c, idle but on host 3, opens it and sends one query, `{"selected": "c"}`, pressing All on the rail and checking All
/// in the segments; with the filters chosen again, picking a, on host 2 but running, does the same with a.
#[gpui::test]
fn a_pick_the_filters_hide_resets_both_and_a_shown_pick_keeps_them(cx: &mut TestAppContext) {
    let mut main = open_main(cx, filtered_fleet());
    main.filter_to_idle_on_host_2();

    main.pick("b");
    assert_eq!(selected(main.cx).as_deref(), Some("b"));
    assert_eq!(
        main.accept_commands(),
        [json!({ "host": 2, "status": "idle", "selected": "b" })],
        "a shown pick keeps the filters"
    );
    let nodes = frame(main.cx);
    assert!(pressed(&nodes, "host-rail-host-2") && pressed(&nodes, "session-status-Idle"));

    for (pick, hidden_by) in [("c", "its host"), ("a", "its status")] {
        main.pick(pick);
        assert_eq!(selected(main.cx).as_deref(), Some(pick));
        assert_eq!(
            main.accept_commands(),
            [json!({ "selected": pick })],
            "{pick}, hidden by {hidden_by}"
        );
        let nodes = frame(main.cx);
        assert!(pressed(&nodes, "host-rail-all"), "{pick}: the rail's All");
        assert!(
            pressed(&nodes, "session-status-All"),
            "{pick}: the segments' All"
        );
        main.helm
            .push(change(filtered(&["a", "b", "c"], 3, 3), &[], &[]));
        settle(main.cx);
        main.filter_to_idle_on_host_2();
    }
}

/// R-WEFH2. The switcher searches a listing read when it opened, so it can offer a session deleted since. A pick of one
/// used to close the switcher and open nothing: the list then selected some other session, and any filters were reset.
///
/// Specified, with a open and the switcher listing a, b and c: after b's deletion is pushed, the rows stay as they are
/// until b is picked, by Enter and by a click alike. The pick keeps the switcher with its text, says "That session is
/// no longer available", drops b's row and counts one session less; a stays open and no session query is sent. An edit
/// clears the words. A second Enter waits for Down to select c.
#[gpui::test]
fn a_pick_of_a_deleted_session_stays_open_and_drops_its_row(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    for clicked in [false, true] {
        let case = if clicked { "click" } else { "Enter" };
        main.helm.push(change(
            listing(
                &["a", "b", "c"],
                &[session("a"), session("b"), session("c")],
            )
            .meta,
            &[session("b")],
            &[],
        ));
        settle(main.cx);
        let read = main.open_switcher();
        main.answer(read, &[session("a"), session("b"), session("c")], false);
        let count = |cx: &mut VisualTestContext| -> Vec<String> {
            texts_within(&frame(cx), "quick-switcher-heading")
                .into_iter()
                .map(|text| text.text.to_string())
                .filter(|text| text.contains("every host"))
                .collect()
        };
        assert_eq!(count(main.cx), ["3 · every host"], "{case}");
        main.helm.push(change(
            listing(&["a", "c"], &[session("a"), session("c")]).meta,
            &[],
            &["b"],
        ));
        settle(main.cx);
        assert_eq!(
            listed(main.cx).0,
            ["a", "b", "c"],
            "{case}: the switcher's listing does not follow pushes"
        );
        main.accept_commands();
        if clicked {
            click(main.cx, "quick-switcher-row-b");
        } else {
            keys(main.cx, "down enter");
        }
        assert!(switcher_drawn(main.cx), "{case}: the switcher stayed");
        assert_eq!(
            refusal(main.cx).as_deref(),
            Some("That session is no longer available"),
            "{case}"
        );
        assert_eq!(drawn_rows(&frame(main.cx)), ["a", "c"], "{case}");
        assert_eq!(count(main.cx), ["2 · every host"], "{case}");
        assert_eq!(selected(main.cx).as_deref(), Some("a"), "{case}");
        assert!(
            main.accept_commands().is_empty(),
            "{case}: the filters were not touched"
        );
        type_query(main.cx, "c");
        assert_eq!(refusal(main.cx), None, "{case}: an edit clears the words");
        if clicked {
            keys(main.cx, "backspace enter");
            assert_eq!(selected(main.cx).as_deref(), Some("a"), "{case}");
        } else {
            keys(main.cx, "escape");
        }
        assert!(!switcher_drawn(main.cx), "{case}: closed");
    }

    // A distinct second press after repaint must wait for an explicit choice.
    main.helm.push(change(
        listing(
            &["a", "b", "c"],
            &[session("a"), session("b"), session("c")],
        )
        .meta,
        &[session("b")],
        &[],
    ));
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    main.helm.push(change(
        listing(&["a", "c"], &[session("a"), session("c")]).meta,
        &[],
        &["b"],
    ));
    settle(main.cx);
    keys(main.cx, "down enter");
    assert_eq!(listed(main.cx).1, None);
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx));
    assert_eq!(refusal(main.cx).as_deref(), Some(super::SESSION_GONE));
    keys(main.cx, "down");
    assert_eq!(listed(main.cx).1.as_deref(), Some("c"));
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx));
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
}

/// R-WEFH2. Dropping a row moves the rows below it, and the highlight is a place, so without care the next Enter would
/// open another session than the highlighted one, or start a template through the Quick launch row. Specified, with b
/// deleted since the switcher read its listing:
///
/// - listed last and highlighted, b is picked by Enter: neither c nor Quick launch is highlighted;
/// - listed between a and c, with c highlighted, b is clicked: c stays highlighted and Enter opens it.
///
/// The refused pick also leaves the Hosts panel shown, which an accepted one closes (R-84SW3).
#[gpui::test]
fn dropping_a_gone_session_keeps_the_highlight_off_other_rows(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.helm.push(change(
        listing(&["a", "c"], &[session("a"), session("c")]).meta,
        &[],
        &["b"],
    ));
    settle(main.cx);
    click(main.cx, "hosts-panel-toggle");
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("c"), session("b")], false);
    keys(main.cx, "down down");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some("b"),
        "the premise: the last match is highlighted"
    );
    keys(main.cx, "enter");
    assert_eq!(listed(main.cx), (vec!["a".into(), "c".into()], None));
    keys(main.cx, "enter");
    assert_eq!(listed(main.cx).1, None);
    keys(main.cx, "up");
    assert_eq!(listed(main.cx).1.as_deref(), Some("c"));
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "the refused pick left the Hosts panel"
    );
    keys(main.cx, "escape");

    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    keys(main.cx, "down down");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some("c"),
        "the premise: the row below b is highlighted"
    );
    click(main.cx, "quick-switcher-row-b");
    assert_eq!(
        listed(main.cx),
        (vec!["a".into(), "c".into()], Some("c".into()))
    );
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx));
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
}

/// A vanished last match must not turn a second Enter into New or Quick launch.
/// An edit can choose afresh and a click can still open a different row.
#[gpui::test]
fn losing_the_only_match_never_starts_a_launch(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.helm.push(change(
        listing(&["a", "c"], &[session("a"), session("c")]).meta,
        &[],
        &["b"],
    ));
    settle(main.cx);
    let read = main.open_switcher();
    main.answer(read, &[session("b")], false);
    assert_eq!(listed(main.cx).1.as_deref(), Some("b"));
    keys(main.cx, "enter");
    keys(main.cx, "enter");
    assert_eq!(listed(main.cx).1, None);
    assert_eq!(refusal(main.cx).as_deref(), Some(super::SESSION_GONE));
    keys(main.cx, "escape");

    let read = main.open_switcher();
    main.answer(read, &[session("b").title("unique"), session("c")], false);
    type_query(main.cx, "unique");
    assert_eq!(listed(main.cx), (vec!["b".into()], Some("b".into())));
    keys(main.cx, "enter");
    keys(main.cx, "enter");
    assert_eq!(listed(main.cx).1, None);
    assert_eq!(refusal(main.cx).as_deref(), Some(super::SESSION_GONE));
    assert!(new_row_label(main.cx).unwrap().contains("unique"));
    keys(main.cx, "backspace");
    assert_eq!(listed(main.cx).1.as_deref(), Some(NEW_ROW_ID));
    assert_eq!(refusal(main.cx), None);
    keys(main.cx, "escape");

    let read = main.open_switcher();
    main.answer(read, &[session("b"), session("c")], false);
    keys(main.cx, "enter");
    assert_eq!(listed(main.cx).1, None);
    click(main.cx, "quick-switcher-row-c");
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
}

/// Simulate the read reply and two separate submissions inside one window update.
/// Waiting for a frame here would let rendering hide a missing Enter latch. Once b is
/// refused, the second press must leave a in the list and the highlight empty.
#[gpui::test]
fn a_refusal_before_the_first_loaded_frame_disarms_enter(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.helm.push(change(
        listing(&["c"], &[session("c")]).meta,
        &[],
        &["a", "b"],
    ));
    settle(main.cx);
    main.open_switcher();
    assert!(field_focused(main.cx));
    let dialog = switcher(main.cx);
    let rows = [session("b"), session("a"), session("c")].map(|row| row.entry().value);
    let list =
        serde_json::from_value(json!({"sessions": rows, "total":3, "truncated":false})).unwrap();
    main.cx.update(|window, cx| {
        dialog.update(cx, |view, cx| {
            assert!(matches!(view.read, Read::Loading));
            view.answered(Read::Loaded(list), cx);
            assert_eq!(view.selection(&view.rows(cx)), Some(Selected::Session(0)));
            view.pick_selected(window, cx);
            assert_eq!(view.refused, Some(super::Refused::SessionGone));
            view.pick_selected(window, cx);
            assert!(view.layer.is_some());
            assert_eq!(view.selection(&view.rows(cx)), None);
        });
    });
    assert_eq!(listed(main.cx), (vec!["a".into(), "c".into()], None));
    keys(main.cx, "down down enter");
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
}

/// The gap follows surviving neighbors. A second refused click above it must
/// not shift Down onto Quick launch when a real session follows the gap.
#[gpui::test]
fn another_gone_row_above_the_gap_does_not_skip_a_session(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.helm.push(change(
        listing(&["c"], &[session("c")]).meta,
        &[],
        &["a", "b"],
    ));
    settle(main.cx);
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    keys(main.cx, "down enter");
    assert_eq!(listed(main.cx), (vec!["a".into(), "c".into()], None));
    click(main.cx, "quick-switcher-row-a");
    assert_eq!(listed(main.cx), (vec!["c".into()], None));
    keys(main.cx, "down");
    assert_eq!(listed(main.cx).1.as_deref(), Some("c"));
}

/// R-WEFH2's accepted gap. A filtered listing leaves out sessions that exist, so a row's absence from it is no proof,
/// and refusing on it would keep the user from every session the filters hide. Specified: with host 2 and Idle chosen
/// and c, which they hide, deleted, a pick of c goes ahead as for any hidden session: the switcher closes, and the
/// query for every session is sent.
#[gpui::test]
fn a_filtered_listing_does_not_refuse_a_pick(cx: &mut TestAppContext) {
    let mut main = open_main(cx, filtered_fleet());
    main.filter_to_idle_on_host_2();
    let read = main.open_switcher();
    main.answer(
        read,
        &[
            session("a").host(2),
            session("b").host(2).status(json!({ "state": "idle" })),
            session("c").host(3).status(json!({ "state": "idle" })),
        ],
        false,
    );
    main.helm
        .push(change(carrying(filtered(&["b"], 2, 1), "a"), &[], &[]));
    settle(main.cx);
    type_query(main.cx, "c");
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the pick went ahead");
    assert_eq!(main.accept_commands(), [json!({ "selected": "c" })]);
}

/// R-269TH lets the open session's absence from a filtered listing mean it was deleted, but only once the helm has
/// answered a query naming it (decided by the maintainer on 2026-11-15). Until then a pick the filters hide has no row,
/// so a rule built on absence alone would undo the pick at once and open another session in its place. Specified, with
/// host 2 and Idle answered naming a (b listed, a carried): a pick of c, hidden by its host, keeps c open with no
/// details bar (the store holds no row for it yet) and sends `{"selected": "c"}`; once the helm pushes its unfiltered
/// listing of a, b and c and accepts the query, c is still open, listed and named by the details bar.
#[gpui::test]
fn a_fresh_pick_of_a_hidden_session_stays_open_until_its_query_is_answered(
    cx: &mut TestAppContext,
) {
    let mut main = open_main(cx, filtered_fleet());
    main.filter_to_idle_on_host_2();

    main.pick("c");
    assert_eq!(
        selected(main.cx).as_deref(),
        Some("c"),
        "the pick stays open"
    );
    assert!(
        node(&frame(main.cx), BAR_ID).is_none(),
        "the premise: the store holds no row for c yet"
    );
    let commands = main.helm.commands();
    let queries: Vec<_> = commands
        .iter()
        .filter(|command| command.path == SESSION_QUERY_PATH)
        .map(|command| command.body.clone().unwrap_or_default())
        .collect();
    assert_eq!(queries, [json!({ "selected": "c" })]);

    main.helm.push(change(
        filtered(&["a", "b", "c"], 3, 3),
        &[session("c").host(3).status(json!({ "state": "idle" }))],
        &[],
    ));
    for command in &commands {
        main.helm.reply(command.id, 204, None);
    }
    settle(main.cx);
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
    let nodes = frame(main.cx);
    assert!(node(&nodes, "session-row-c").is_some(), "c is listed");
    assert!(
        node(&nodes, BAR_ID).is_some(),
        "and the details bar names it"
    );
}

/// The quick switcher can open a session before the sidebar has its row. The tab list from the widened query is
/// the first chance to show the remembered tab, provided the user is still waiting.
#[gpui::test]
fn a_hidden_picks_first_row_restores_the_remembered_tab(cx: &mut TestAppContext) {
    restore_a_hidden_picks_tab(cx, false);
}

/// The same late row cannot redirect the user's next input once they have started typing into Agent.
#[gpui::test]
fn a_hidden_picks_late_row_keeps_agent_after_the_user_types(cx: &mut TestAppContext) {
    restore_a_hidden_picks_tab(cx, true);
}

/// Start with a remembered shell, then hide its session and use the actual quick switcher to reopen it. Keep
/// the query unanswered until the test has observed Agent as the only available terminal in that visit.
fn restore_a_hidden_picks_tab(cx: &mut TestAppContext, moved_on: bool) {
    const TAB: &str = "session-terminal-tab-tab-0";
    let c = session("c")
        .host(3)
        .status(json!({ "state": "idle" }))
        .tabs(1);
    let mut snapshot = filtered_fleet();
    snapshot[0].entries[2] = c.entry();
    let mut main = open_main(cx, snapshot);
    click(main.cx, "session-row-c");
    click(main.cx, TAB);
    assert!(pressed(&frame(main.cx), TAB), "the shell was chosen");
    click(main.cx, "session-row-b");
    main.filter_to_idle_on_host_2();
    main.pick("c");
    let nodes = frame(main.cx);
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
    assert!(node(&nodes, BAR_ID).is_none(), "the pushed row is missing");
    assert!(node(&nodes, TAB).is_none(), "the tab list has not arrived");
    assert!(
        terminal_focused(main.cx),
        "Agent is available while the row is pending"
    );
    if moved_on {
        keys(main.cx, "x");
    }

    main.helm
        .push(change(filtered(&["a", "b", "c"], 3, 3), &[c], &[]));
    assert_eq!(main.accept_commands(), [json!({ "selected": "c" })]);
    let nodes = frame(main.cx);
    assert!(node(&nodes, BAR_ID).is_some(), "the real row arrived");
    assert_eq!(pressed(&nodes, TAB), !moved_on);
    assert!(terminal_focused(main.cx));
}

/// R-84SW3: "All or a host avatar returns to Sessions, as does an accepted quick-switcher pick". The pick here is
/// accepted; one of a session proven gone is refused in the switcher and never reaches the filters (R-WEFH2). What is
/// refused here is the query that widens the list, and then both choices must come back, as for any refused query.
/// Specified: with a open, host 2 and Idle chosen and answered and the Hosts panel shown, picking c (hidden by its
/// host) opens c, shows Sessions again and sends `{"selected": "c"}`; when the helm refuses it, host 2 and Idle are
/// chosen again, and the query is sent once more as host 2 and Idle naming c, since the helm still serves the query
/// that named a and would otherwise not carry the session now open, with the refusal's words still shown under the
/// heading.
#[gpui::test]
fn a_pick_leaves_the_hosts_panel_and_a_refused_widening_keeps_both_choices(
    cx: &mut TestAppContext,
) {
    let mut main = open_main(cx, filtered_fleet());
    main.filter_to_idle_on_host_2();
    click(main.cx, "hosts-panel-toggle");
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "the premise: the Hosts panel shows"
    );

    main.pick("c");
    assert_eq!(selected(main.cx).as_deref(), Some("c"));
    assert!(
        node(&frame(main.cx), "session-list").is_some(),
        "the pick showed Sessions again"
    );
    for command in main.helm.commands() {
        let refused =
            command.path == SESSION_QUERY_PATH && command.body == Some(json!({ "selected": "c" }));
        let status = if refused { 400 } else { 204 };
        main.helm.reply(command.id, status, None);
    }
    settle(main.cx);
    let nodes = frame(main.cx);
    assert!(
        pressed(&nodes, "host-rail-host-2") && pressed(&nodes, "session-status-Idle"),
        "the refused widening put both choices back"
    );
    assert_eq!(
        main.accept_commands(),
        [json!({ "host": 2, "status": "idle", "selected": "c" })],
        "the filters the helm serves are sent again, naming the picked c"
    );
    assert!(
        node(&frame(main.cx), "filter-refusal").is_some(),
        "the re-send leaves the refusal's words shown"
    );
}

// ---- New session named X -------------------------------------------------------------------------------------------

/// A name none of the fixture sessions match: no title, host or folder (`/home/user/src/<key>`) holds an `n`.
const NAME: &str = "nightly";

/// Whether the switcher's card is drawn.
pub(super) fn switcher_drawn(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("quick-switcher").is_some()
}

/// The text the launcher's Name field paints.
fn launcher_name(cx: &mut VisualTestContext) -> Vec<String> {
    texts_within(&frame(cx), "launcher-name")
        .into_iter()
        .map(|text| text.text.to_string())
        .collect()
}

/// Replace the open switcher's query with `text` and settle, for a query the test's keystrokes cannot type (spaces and
/// capitals): the field's text set, then the edit the field reports for typing ([`QuickSwitcher::edited`]), since
/// setting the text reports none.
pub(super) fn set_query(cx: &mut VisualTestContext, text: &str) {
    let switcher = switcher(cx);
    cx.update(|window, cx| {
        switcher.update(cx, |switcher, cx| {
            switcher.input.set_text(text.to_owned(), window, cx);
            switcher.edited(cx);
        })
    });
    test_support::settle(cx);
}

/// The New row's accessible name as the frame drew it, `None` when it is not drawn.
fn new_row_label(cx: &mut VisualTestContext) -> Option<String> {
    node(&frame(cx), NEW_ROW_ID).and_then(|row| row.label.as_deref().map(str::to_owned))
}

/// A fresh query with no matches starts on New (R-S1SXV). The row is how a user who typed a name nothing has gets to New without leaving
/// the keyboard, so it must be reachable after the matches and never in the way of the first match. Specified, over a,
/// b and c: with nothing typed there is no New row; with `c` typed (matching c's title and a's and b's folders) the New
/// row is drawn below the scrolling matches, named `New session named "c"` and helped "Open New with this name; nothing
/// launches yet", c is selected, three presses of Down select the New row (drawn selected, with b not) and a fourth
/// stays there, and Up selects b again; with a query nothing matches, "No sessions match" shows and the New row is
/// selected; a query with spaces around it names the row by the trimmed text.
#[gpui::test]
fn the_new_row_follows_the_matches_and_is_selected_when_nothing_matches(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    assert_eq!(new_row_label(main.cx), None, "no New row without a query");

    type_query(main.cx, "c");
    assert_eq!(
        listed(main.cx),
        (vec!["c".into(), "a".into(), "b".into()], Some("c".into()))
    );
    let nodes = frame(main.cx);
    let row = node(&nodes, NEW_ROW_ID).expect("the New row is drawn");
    assert_eq!(row.label.as_deref(), Some("New session named \"c\""));
    assert_eq!(
        row.selected,
        Some(false),
        "the first match is selected, not New"
    );
    let results = node(&nodes, "quick-switcher-results").expect("the matches are drawn");
    assert!(
        row.bounds.top() >= results.bounds.bottom(),
        "the New row {:?} is pinned below the matches {:?}",
        row.bounds,
        results.bounds
    );
    assert_eq!(
        hover_help(main.cx, NEW_ROW_ID).as_deref(),
        Some(NEW_ROW_HELP)
    );

    keys(main.cx, "down down down");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some(NEW_ROW_ID),
        "the New row follows the matches"
    );
    let nodes = frame(main.cx);
    assert_eq!(
        node(&nodes, NEW_ROW_ID).and_then(|row| row.selected),
        Some(true)
    );
    assert_eq!(
        node(&nodes, "quick-switcher-row-b").and_then(|row| row.selected),
        Some(false)
    );
    keys(main.cx, "down");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some(NEW_ROW_ID),
        "Down stops at the New row"
    );
    keys(main.cx, "up");
    assert_eq!(listed(main.cx).1.as_deref(), Some("b"));

    type_query(main.cx, "zzz");
    assert!(
        painted(&frame(main.cx))
            .iter()
            .any(|line| line == "No sessions match")
    );
    assert_eq!(listed(main.cx), (Vec::new(), Some(NEW_ROW_ID.into())));

    set_query(main.cx, "  two words  ");
    assert_eq!(
        new_row_label(main.cx).as_deref(),
        Some("New session named \"two words\"")
    );
}

/// A home prefix used to put unrelated sessions ahead of New. Both supported home spellings
/// must leave New selected for a hidden word. An explicit path still picks the right session.
#[gpui::test]
fn hidden_home_words_leave_new_selected(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(
        read,
        &[
            session("a")
                .title("fix login")
                .host_name("devbox")
                .cwd("/home/acct/src"),
            session("b")
                .title("fix login")
                .host_name("build")
                .cwd("/Users/acct/src"),
        ],
        false,
    );
    assert_eq!(drawn_rows(&frame(main.cx)), ["a", "b"]);
    for word in ["home", "users", "acct"] {
        set_query(main.cx, word);
        assert_eq!(
            listed(main.cx),
            (Vec::new(), Some(NEW_ROW_ID.into())),
            "{word}"
        );
    }
    for query in ["login devbox", "devbox:~/src", "/home/acct/src"] {
        set_query(main.cx, query);
        assert_eq!(
            listed(main.cx),
            (vec!["a".into()], Some("a".into())),
            "{query}"
        );
    }
}

/// A host called tl must never take over the template prefix, even when the rest of the
/// query is a folder on that very host.
#[gpui::test]
fn a_leading_tl_still_searches_templates_on_a_host_named_tl(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    let read = main.open_switcher();
    main.answer(
        read,
        &[session("a").host_name("tl").cwd("/home/acct/src")],
        false,
    );
    set_query(main.cx, "l:~/src");
    assert_eq!(drawn_rows(&frame(main.cx)), ["a"]);
    set_query(main.cx, "tl:~/src");
    let nodes = frame(main.cx);
    assert!(drawn_rows(&nodes).is_empty());
    assert!(node(&nodes, NEW_ROW_ID).is_none());
    assert!(node(&nodes, "quick-switcher-templates-empty").is_some());
}

/// R-3MAZA: "A leading `tl:` (case-insensitive) replaces sessions and the New row with matching templates".
/// Offered there, the New row would name a session after a template search. Specified, with no template collection:
/// with `tl:claude`, `TL:claude` and `  Tl:` (spaces around) as the query there is no New row, and Enter opens
/// nothing; `tlx` and `t:l` still offer it.
#[gpui::test]
fn a_template_query_offers_no_new_row(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    for query in ["tl:claude", "TL:claude", "  Tl:  "] {
        set_query(main.cx, query);
        assert_eq!(new_row_label(main.cx), None, "{query:?} offers no New row");
        assert_ne!(listed(main.cx).1.as_deref(), Some(NEW_ROW_ID), "{query:?}");
    }
    keys(main.cx, "enter");
    assert!(
        switcher_drawn(main.cx) && !launcher_drawn(main.cx),
        "Enter opened nothing"
    );
    for query in ["tlx", "t:l"] {
        set_query(main.cx, query);
        assert!(
            new_row_label(main.cx).is_some(),
            "{query:?} still offers the New row"
        );
    }
}

/// R-S1SXV: a fresh search starts on New when no session matches, except while the session list is still loading, when
/// "arrow keys cannot reach it", and R-08XQZ: "After a failed session read, the switcher's New row and template search
/// remain usable". Enter on a list that has not arrived must not act on a guess, but a failed read must not strand a
/// user who only wanted New. Specified: with the read unanswered and a name typed, the New row is drawn but not
/// selected, and Down then Enter leave the switcher open with nothing opened; once the read fails, the New row is
/// selected, and Enter closes the switcher and opens New.
#[gpui::test]
fn loading_keeps_the_new_row_from_the_keys_and_a_failed_read_leaves_it_usable(
    cx: &mut TestAppContext,
) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    type_query(main.cx, NAME);
    let row = node(&frame(main.cx), NEW_ROW_ID)
        .cloned()
        .expect("the New row is drawn");
    assert_eq!(
        row.selected,
        Some(false),
        "nothing is selected while loading"
    );
    keys(main.cx, "down enter");
    assert!(
        switcher_drawn(main.cx),
        "Enter picked nothing while loading"
    );
    assert!(!launcher_drawn(main.cx));

    main.helm.reply(read, 503, Some(json!("the helm is busy")));
    test_support::settle(main.cx);
    assert_eq!(listed(main.cx).1.as_deref(), Some(NEW_ROW_ID));
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the pick closed the switcher");
    assert!(launcher_drawn(main.cx), "and opened New");
}

/// R-NS099: picking it "opens New with that name", and R-DK175: "Closing something the user opened returns focus to
/// where it was before it opened". New refuses while any dialog is open, so the switcher must close before New opens,
/// and New then returns focus to where the switcher found it. The name is the query trimmed, as the row shows it.
/// Specified: from a's focused terminal, with `"  nightly  "` (two spaces each side) as the query and its row
/// selected, Enter closes the switcher and opens New with focus inside it and `nightly` in its Name field; Escape
/// closes New with focus back in a's terminal.
#[gpui::test]
fn enter_on_the_new_row_opens_new_named_and_closing_it_returns_focus(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.terminal_live();
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    set_query(main.cx, "  nightly  ");
    assert_eq!(
        listed(main.cx).1.as_deref(),
        Some(NEW_ROW_ID),
        "the premise: the New row is selected"
    );

    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the switcher closed");
    assert!(launcher_drawn(main.cx), "New opened");
    assert!(
        main.cx
            .update(|window, cx| layers::focus_layer_open(window, cx))
            && !terminal_focused(main.cx),
        "focus is inside New"
    );
    assert_eq!(
        launcher_name(main.cx),
        [NAME],
        "the name is the trimmed query"
    );

    keys(main.cx, "escape");
    assert!(!any_open(main.cx));
    assert!(
        terminal_focused(main.cx),
        "focus went back to where the switcher found it"
    );
}

/// The pointer's way to the same row: the old row took clicks, and R-84SW3 has an accepted New return the sidebar to
/// Sessions ("All or a host avatar returns to Sessions, as does an accepted quick-switcher pick or New handoff"). The
/// Hosts panel is what tells a click that goes through the list's New from one that opens the launcher directly.
/// Specified: with the Hosts panel shown, a click on the New row for `nightly` closes the switcher, opens New, and
/// shows the list's column again in place of the panel.
#[gpui::test]
fn a_click_on_the_new_row_opens_new_and_returns_from_the_hosts_panel(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    click(main.cx, "hosts-panel-toggle");
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "the premise: the Hosts panel shows"
    );
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    type_query(main.cx, NAME);
    click(main.cx, NEW_ROW_ID);
    assert!(!switcher_drawn(main.cx));
    assert!(launcher_drawn(main.cx));
    let nodes = frame(main.cx);
    assert!(node(&nodes, "hosts-panel").is_none(), "the panel went");
    assert!(
        node(&nodes, "session-list").is_some(),
        "Sessions shows again"
    );
}

/// The refusal line under the field, `None` while none shows.
pub(super) fn refusal(cx: &mut VisualTestContext) -> Option<String> {
    test_support::label(cx, "quick-switcher-refusal")
}

/// The words of a host change in flight, which stands in for every wait: all make New unavailable through one answer.
pub(super) const HOST_CHANGE: &str = "Wait for the host change to finish";

/// R-SETXJ and R-NS099. New cannot open while a launch or host change is under way. The switcher used to close on Enter
/// all the same, so the typed name was lost and nothing said that nothing had started (R-0GZCQ).
///
/// Specified, with a host probe in flight and an unmatched name typed: the New row's help is the wait and a click on it
/// does nothing; Enter opens nothing and keeps the switcher, its text and the wait's words under the field, which an
/// edit and an arrow key each clear. When the probe is answered the words go, the row has its own help again, and Enter
/// opens New with the name.
#[gpui::test]
fn a_new_pick_while_the_launcher_is_busy_stays_open_and_says_why(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    // Started once the switcher is open: opening answers every other command the window sent, which would settle it.
    start_host_change(main.cx, HostChange::Probe);
    type_query(main.cx, NAME);
    assert_eq!(
        hover_help(main.cx, NEW_ROW_ID).as_deref(),
        Some(HOST_CHANGE)
    );
    click(main.cx, NEW_ROW_ID);
    assert!(switcher_drawn(main.cx) && !launcher_drawn(main.cx));
    assert_eq!(
        refusal(main.cx),
        None,
        "the row takes no click to be refused"
    );

    for clears in ["backspace", "up"] {
        keys(main.cx, "enter");
        assert!(switcher_drawn(main.cx) && !launcher_drawn(main.cx));
        assert_eq!(refusal(main.cx).as_deref(), Some(HOST_CHANGE));
        keys(main.cx, clears);
        assert_eq!(refusal(main.cx), None, "{clears} answers the refusal");
    }
    assert_eq!(
        new_row_label(main.cx).as_deref(),
        Some("New session named \"nightl\""),
        "the typed name stayed"
    );

    keys(main.cx, "enter");
    assert_eq!(refusal(main.cx).as_deref(), Some(HOST_CHANGE));
    // Answers the probe, along with everything else the window sent.
    main.reads();
    settle(main.cx);
    assert_eq!(refusal(main.cx), None, "the wait is over");
    assert_eq!(
        hover_help(main.cx, NEW_ROW_ID).as_deref(),
        Some(NEW_ROW_HELP)
    );
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx) && launcher_drawn(main.cx));
    assert!(
        launcher_name(main.cx).iter().any(|line| line == "nightl"),
        "New has the name"
    );
}

/// A New form that waits for the user is no reason to refuse: the pick brings that form back (R-G2CDR), which is how
/// the user gets to see its error. Drawing the rows unavailable for it would hold back the one press that helps.
/// Specified: with a refused New waiting, the Quick launch, template and New rows have their usual help, and Enter on
/// the New row closes the switcher and shows the form.
#[gpui::test]
fn a_waiting_new_form_leaves_the_launch_rows_usable(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    crate::launcher::entry_tests::a_new_form_waits(&mut main.helm, main.cx);
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    assert_eq!(
        hover_help(main.cx, QUICK_ROW_ID).as_deref(),
        Some(QUICK_ROW_HELP)
    );
    set_query(main.cx, "tl:");
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-go").as_deref(),
        Some(TEMPLATE_ROW_HELP)
    );
    set_query(main.cx, NAME);
    assert_eq!(
        hover_help(main.cx, NEW_ROW_ID).as_deref(),
        Some(NEW_ROW_HELP)
    );
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the pick was accepted");
    crate::launcher::entry_tests::assert_new_form_is_back(main.cx);
}

// ---- Templates and Quick launch ------------------------------------------------------------------------------------

/// The templates collection of these tests, in the helm's order: `go` launches on its own (a command of `true`,
/// answered not YOLO), `partial` only sets a folder and so needs more choices, and `Nightly Build` sets nothing.
fn templates_state(availability: Availability) -> CollectionState {
    let all = [
        LaunchTemplate {
            name: "go".into(),
            fields: TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("true".into()),
                yolo: Some(false),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "partial".into(),
            fields: TemplateFields {
                destination: Some(TemplateDestination::Folder("/srv/partial".into())),
                ..TemplateFields::default()
            },
        },
        LaunchTemplate {
            name: "Nightly Build".into(),
            fields: TemplateFields::default(),
        },
    ];
    let names: Vec<&str> = all.iter().map(|template| template.name.as_str()).collect();
    CollectionState {
        collection: Collection::Templates,
        meta: CollectionMeta {
            availability,
            ..test_support::meta(&names)
        },
        entries: all
            .iter()
            .map(|template| KeyedEntry {
                key: template.name.clone(),
                value: serde_json::to_value(template).unwrap(),
            })
            .collect(),
    }
}

/// [`fleet`]'s preferences with ⚡ on `marked`, if anything.
fn marked(marked: Option<&str>) -> CollectionState {
    preferences_state(Preferences {
        visit_history: vec!["a".into()],
        quick_launch_template: marked.map(str::to_owned),
        welcome_seen: Some(true),
        ..Preferences::default()
    })
}

/// Push ⚡ onto the template `name`, as the helm pushes a preferences change, and settle.
fn push_mark(main: &mut Main<'_>, name: &str) {
    let state = marked(Some(name));
    main.helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(main.cx);
}

/// [`fleet`] with ⚡ on `mark`, the helm's own host (host1, connected, which New's prefill takes since the sessions
/// name none) and [`templates_state`].
fn template_fleet(mark: Option<&str>) -> Vec<CollectionState> {
    vec![
        listing(
            &["a", "b", "c"],
            &[session("a"), session("b"), session("c")],
        ),
        marked(mark),
        fixture_hosts(&[0]),
        templates_state(Availability::Available),
    ]
}

/// The template rows the frame drew, top to bottom, by name, and the one drawn selected.
pub(super) fn drawn_templates(cx: &mut VisualTestContext) -> (Vec<String>, Option<String>) {
    let mut rows: Vec<_> = frame(cx)
        .into_iter()
        .filter_map(|node| {
            let name = node.element_id.as_deref()?.strip_prefix(TEMPLATE_ROW_ID)?;
            Some((node.bounds.origin.y, name.to_owned(), node.selected))
        })
        .collect();
    rows.sort_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)));
    let selected = rows
        .iter()
        .find(|row| row.2 == Some(true))
        .map(|row| row.1.clone());
    (rows.into_iter().map(|row| row.1).collect(), selected)
}

/// The creates the window sent since the last call, every other command answered at once and the catalog read with an
/// empty catalog (the launcher's own helper).
pub(super) fn creates(main: &mut Main<'_>) -> Vec<FakeCommand> {
    creates_answering(&mut main.helm, main.cx, &json!([]))
}

/// R-3MAZA: "A leading `tl:` (case-insensitive) replaces sessions and the New row with matching templates via the
/// launcher's template search; `tl:` alone lists all", and R-08XQZ: "After a failed session read, the switcher's New
/// row and template search remain usable". The section is how a user reaches a template without leaving the
/// keyboard, so it must not wait on the session read it replaces. Specified, with the read still unanswered: `tl:`
/// draws "Templates" over go, partial and Nightly Build in the helm's order with go selected, each row named by its
/// template and helped "Open New with this template applied; nothing launches yet", partial's and Nightly Build's
/// summaries "/srv/partial" and "Sets nothing yet" drawn, no session, New or Quick launch row, and the hint "Picking a
/// template opens New with it applied; nothing launches yet."; `TL: build` lists Nightly Build alone; `tl:zzz` says "No
/// templates match", selects nothing, and Enter opens nothing.
#[gpui::test]
fn a_tl_query_lists_templates_in_the_helms_order_without_waiting_for_the_read(
    cx: &mut TestAppContext,
) {
    let mut main = open_main(cx, template_fleet(None));
    main.open_switcher();
    set_query(main.cx, "tl:");
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec!["go".into(), "partial".into(), "Nightly Build".into()],
            Some("go".into())
        )
    );
    let nodes = frame(main.cx);
    let shown = painted(&nodes);
    assert_eq!(
        test_support::label(main.cx, "quick-switcher-summary-partial").as_deref(),
        Some("/srv/partial")
    );
    for words in ["TEMPLATES", "Sets nothing yet"] {
        assert!(
            shown.iter().any(|line| line == words),
            "{words:?} in {shown:?}"
        );
    }
    assert!(
        !shown.iter().any(|line| line == "Loading sessions…"),
        "the read's state gives way to the section"
    );
    assert!(node(&nodes, "quick-switcher-hints").is_none());
    assert_eq!(
        node(&nodes, "quick-switcher-template-partial").and_then(|row| row.label.as_deref()),
        Some("partial")
    );
    assert!(drawn_rows(&nodes).is_empty(), "no session rows");
    assert!(node(&nodes, NEW_ROW_ID).is_none() && node(&nodes, QUICK_ROW_ID).is_none());
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-go").as_deref(),
        Some(TEMPLATE_ROW_HELP)
    );

    set_query(main.cx, "TL: build");
    assert_eq!(
        drawn_templates(main.cx),
        (vec!["Nightly Build".into()], Some("Nightly Build".into()))
    );
    set_query(main.cx, "tl:zzz");
    assert_eq!(drawn_templates(main.cx), (Vec::new(), None));
    assert_eq!(
        test_support::label(main.cx, "quick-switcher-templates-empty").as_deref(),
        Some("No templates match")
    );
    assert!(node(&frame(main.cx), "quick-switcher-open-templates").is_none());
    keys(main.cx, "enter");
    assert!(
        switcher_drawn(main.cx) && !launcher_drawn(main.cx),
        "Enter opened nothing"
    );
}

/// R-0GZCQ has a failed template read shown where `tl:` shows its rows; listing what the store last held would look
/// current when it is not. Specified: with the templates unavailable ("busy"), `tl:` draws the alert "Couldn't load
/// templates: busy" and no template row, and Enter opens nothing.
#[gpui::test]
fn a_failed_template_read_shows_its_reason_in_place_of_the_rows(cx: &mut TestAppContext) {
    let mut fleet = template_fleet(None);
    fleet[3] = templates_state(Availability::Unavailable {
        error: "busy".into(),
    });
    let mut main = open_main(cx, fleet);
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    set_query(main.cx, "tl:");
    assert_eq!(
        test_support::label(main.cx, "quick-switcher-templates-failure").as_deref(),
        Some("Couldn't load templates: busy")
    );
    assert_eq!(drawn_templates(main.cx), (Vec::new(), None));
    keys(main.cx, "enter");
    assert!(
        switcher_drawn(main.cx) && !launcher_drawn(main.cx),
        "Enter opened nothing"
    );
}

/// R-5Q8F9: picking a template opens New and applies the template's edits, and R-C13SA: "Neither a name pick nor a
/// template pick ... launches a session", and closing what the user opened returns focus to where it was. New refuses
/// while any dialog is open, so the switcher must close first. Specified: from a's focused terminal, `tl:` and Down
/// select partial; Enter closes the switcher and opens New with focus inside it, its folder `/srv/partial` and the
/// banner "partial needs a few more settings before it can launch. Fill them in above.", sending no create. Escape closes New
/// with focus back in a's terminal.
#[gpui::test]
fn enter_on_a_template_opens_new_with_it_applied_and_closing_returns_focus(
    cx: &mut TestAppContext,
) {
    let mut main = open_main(cx, template_fleet(None));
    main.terminal_live();
    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    set_query(main.cx, "tl:");
    keys(main.cx, "down");
    assert_eq!(listed(main.cx).1.as_deref(), Some("partial"));

    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the switcher closed");
    assert!(creates(&mut main).is_empty(), "nothing launched");
    assert!(launcher_drawn(main.cx), "New opened");
    assert!(
        main.cx
            .update(|window, cx| layers::focus_layer_open(window, cx))
            && !terminal_focused(main.cx),
        "focus is inside New"
    );
    assert_eq!(
        crate::launcher::view_tests::shown_draft(main.cx)
            .folder
            .value(),
        "/srv/partial"
    );
    assert_eq!(
        test_support::label(main.cx, "launcher-banner").as_deref(),
        Some("partial needs a few more settings before it can launch. Fill them in above.")
    );

    keys(main.cx, "escape");
    assert!(!any_open(main.cx));
    assert!(
        terminal_focused(main.cx),
        "focus went back to where the switcher found it"
    );
}

/// The pointer's way to a template, and a New handoff like the New row's, so it returns the sidebar from the Hosts
/// panel (R-84SW3: "All or a host avatar returns to Sessions, as does an accepted quick-switcher pick or New handoff";
/// the old pick hid the panel the same way). Specified: with the Hosts panel shown, a click on go's row closes the
/// switcher, opens New with go's command `true`, sends no create, and shows the list's column in place of the panel.
#[gpui::test]
fn a_click_on_a_template_opens_new_and_returns_from_the_hosts_panel(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    click(main.cx, "hosts-panel-toggle");
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "the premise: the Hosts panel shows"
    );
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    set_query(main.cx, "tl:");
    click(main.cx, "quick-switcher-template-go");
    assert!(!switcher_drawn(main.cx));
    assert!(creates(&mut main).is_empty(), "nothing launched");
    assert!(launcher_drawn(main.cx));
    let nodes = frame(main.cx);
    assert!(
        painted(&nodes).iter().any(|line| line == "true"),
        "go's command"
    );
    assert!(node(&nodes, "hosts-panel").is_none(), "the panel went");
    assert!(
        node(&nodes, "session-list").is_some(),
        "Sessions shows again"
    );
}

/// The first recent session starts selected if present (R-DMFYA). Its label is what tells the user which template the row starts.
/// Specified: while the read is loading the row is drawn, labelled "Quick launch: Mark a template" with the ⚡ chord
/// and helped "Quick launch: start the marked template directly, or open Templates to mark one", but not selected;
/// once a, b and c arrive, a is selected and the row is drawn below the matches, with the empty field named "Search
/// sessions or templates". An empty field shows example commands and the fleet count. Typing `a` hides the examples
/// and trades the row for the New row. With ⚡ pushed onto go and the query cleared, it reads "Quick launch: go".
#[gpui::test]
fn the_quick_launch_row_follows_the_matches_and_names_the_mark(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    let read = main.open_switcher();
    let nodes = frame(main.cx);
    let row = node(&nodes, QUICK_ROW_ID).expect("the Quick launch row is drawn");
    assert_eq!(row.label.as_deref(), Some("Quick launch: Mark a template"));
    assert_eq!(
        row.selected,
        Some(false),
        "nothing is selected while loading"
    );
    let texts: Vec<String> = texts_within(&nodes, QUICK_ROW_ID)
        .into_iter()
        .map(|text| text.text.to_string())
        .collect();
    assert!(
        texts
            .iter()
            .any(|text| text == crate::templates::QUICK_LAUNCH_SHORTCUT_NAME),
        "the ⚡ chord is drawn whole in the row: {texts:?}"
    );
    assert_eq!(
        hover_help(main.cx, QUICK_ROW_ID).as_deref(),
        Some(QUICK_ROW_HELP)
    );

    main.answer(read, &[session("a"), session("b"), session("c")], false);
    assert_eq!(
        listed(main.cx),
        (vec!["a".into(), "b".into(), "c".into()], Some("a".into()))
    );
    let nodes = frame(main.cx);
    let row = node(&nodes, QUICK_ROW_ID).expect("the Quick launch row is drawn");
    let results = node(&nodes, "quick-switcher-results").expect("the matches are drawn");
    assert!(
        row.bounds.top() >= results.bounds.bottom(),
        "the Quick launch row {:?} is pinned below the matches {:?}",
        row.bounds,
        results.bounds
    );
    // The name sits on the Kit input inside the field's wrapper, which carries the id.
    assert!(
        nodes
            .iter()
            .any(|node| node.label.as_deref() == Some("Search sessions or templates")),
        "the field is named for sessions and templates"
    );
    let shown = painted(&nodes);
    for words in [
        "Jump to a session, or type a name for a new one…",
        "RECENT SESSIONS",
        "3 · every host",
        "tl:",
        "search templates",
        "fix login bug",
    ] {
        assert!(
            shown.iter().any(|line| line == words),
            "{words:?} in {shown:?}"
        );
    }

    type_query(main.cx, "a");
    let nodes = frame(main.cx);
    assert!(node(&nodes, QUICK_ROW_ID).is_none() && node(&nodes, NEW_ROW_ID).is_some());
    assert!(node(&nodes, "quick-switcher-hints").is_none());

    push_mark(&mut main, "go");
    set_query(main.cx, "");
    assert_eq!(
        node(&frame(main.cx), QUICK_ROW_ID).and_then(|row| row.label.as_deref().map(str::to_owned)),
        Some("Quick launch: go".into())
    );
}

/// Why this matters: the empty switcher's two sentences say what Enter does with a name that matches nothing, in a card
/// whose width is capped. A field text cut short, or a hint that ran past the card, would lose the very words that say
/// no session starts yet, and a hint wrapped beside its key chips is hard to read. Whether they fit is a matter of text
/// layout, hence the real text system (R-VE9DD).
///
/// Specified: in the smallest window the app allows, with the switcher open on an empty field, the field paints its
/// whole placeholder, and the hint strip paints the whole sentence about a new name inside the strip, as high as the
/// two words "search templates" beside it, so on one line. (A wrapped text is recorded as one text with its full string,
/// so only its height tells.)
#[test]
fn the_empty_switchers_words_fit_the_smallest_window() {
    use crate::launcher::view_tests::{paints_words_whole, with_real_text_system};
    with_real_text_system(|cx| {
        let mut main = open_main(cx, fleet());
        main.cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(main.cx);
        let read = main.open_switcher();
        main.answer(read, &[session("a")], false);
        assert!(
            paints_words_whole(
                main.cx,
                "quick-switcher",
                "Jump to a session, or type a name for a new one…"
            ),
            "the field's words are cut short"
        );
        let hint = "if nothing matches, opens the session launcher with that name";
        assert!(
            paints_words_whole(main.cx, "quick-switcher-hints", hint),
            "the hint is cut short"
        );
        let nodes = frame(main.cx);
        let strip = node(&nodes, "quick-switcher-hints")
            .expect("the strip is drawn")
            .bounds;
        let texts = texts_within(&nodes, "quick-switcher-hints");
        let drawn_as = |words: &str| {
            texts
                .iter()
                .find(|text| text.text.as_ref() == words)
                .unwrap_or_else(|| panic!("{words:?} is not drawn"))
        };
        let drawn = drawn_as(hint);
        assert_eq!(
            drawn.bounds.size.height,
            drawn_as("search templates").bounds.size.height,
            "the hint wraps"
        );
        assert!(
            drawn.bounds.left() >= strip.left() && drawn.bounds.right() <= strip.right(),
            "{:?} runs past the strip {strip:?}",
            drawn.bounds
        );
    });
}

/// The hint strips teach commands the result rows never show (`tl:`, opening New on no match, the ⚡ chord, the
/// number keys) and the keys that move through them. Drawn as key chips, words and a glyph, each strip reads as
/// fragments to a screen reader unless it carries one sentence of its own, which is how instruction text in the
/// dialog reaches assistive technology alongside the status lines R-R6TZG covers.
///
/// Specified, as the text a screen reader gets: with the switcher open on an empty field, the header hints are a label
/// reading "Type tl: to search templates, or press Enter on a new name to open the session launcher." and the footer
/// keys one reading "Up and Down to move, Enter to open, Escape to close". In the template list, the header hints read
/// "⌘P to quick launch; number keys ⌘1 to ⌘0 start their templates" on macOS (Ctrl+Shift+P, Ctrl+Shift+1 and
/// Ctrl+Shift+0 elsewhere) and the footer keys "Up and Down to move, Enter to start, Escape to close". The words the
/// switcher's header hint draws agree with its sentence: Enter "if nothing matches, opens the session launcher with
/// that name", since a name pick never starts a session (R-C13SA).
#[gpui::test]
fn each_hint_strip_reads_as_one_sentence(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    let strip = |cx: &mut VisualTestContext, id: &str| {
        let nodes = frame(cx);
        let strip = node(&nodes, id).unwrap_or_else(|| panic!("{id} is drawn"));
        (
            strip.role,
            crate::test_support::spoken(strip).map(str::to_owned),
        )
    };
    let label = |text: &str| (Some(gpui::Role::Label), Some(text.to_owned()));

    let read = main.open_switcher();
    main.answer(read, &[session("a"), session("b"), session("c")], false);
    assert!(
        !drawn_rows(&frame(main.cx)).is_empty(),
        "the premise: the switcher lists sessions"
    );
    assert_eq!(
        strip(main.cx, "quick-switcher-hints"),
        label(
            "Type tl: to search templates, or press Enter on a new name to open the session launcher."
        )
    );
    assert!(
        texts_within(&frame(main.cx), "quick-switcher-hints")
            .iter()
            .any(|text| text.text.as_ref()
                == "if nothing matches, opens the session launcher with that name"),
        "the drawn words promise no launch either"
    );
    assert_eq!(
        strip(main.cx, "quick-switcher-footer-keys"),
        label("Up and Down to move, Enter to open, Escape to close")
    );

    keys(main.cx, "escape");
    assert!(!any_open(main.cx), "the premise: the switcher closed");
    keys(main.cx, TEMPLATE_LIST_CHORD);
    assert!(
        !drawn_templates(main.cx).0.is_empty(),
        "the premise: the template list lists templates"
    );
    assert_eq!(
        strip(main.cx, "quick-switcher-hints"),
        // Spelled out per platform rather than built from the code's own chord names, so a wrong chord is caught.
        label(if cfg!(target_os = "macos") {
            "⌘P to quick launch; number keys ⌘1 to ⌘0 start their templates"
        } else {
            "Ctrl+Shift+P to quick launch; number keys Ctrl+Shift+1 to Ctrl+Shift+0 start their templates"
        })
    );
    assert_eq!(
        strip(main.cx, "quick-switcher-footer-keys"),
        label("Up and Down to move, Enter to start, Escape to close")
    );
}

/// R-DMFYA: the row "uses the direct quick-launch path, or opens Templates to mark one", the ⚡ chord's own, which does
/// nothing while a dialog holds the keyboard, so the switcher closes first. Specified: from a's focused terminal with
/// nothing marked, Enter on the Quick launch row closes the switcher and opens Templates with its "Mark a template with
/// ⚡" hint, sending no create, and Escape closes Templates with focus back in a's terminal; with ⚡ on go, a click on
/// the row closes the switcher and sends one create with no dialog open and focus still in a's terminal.
#[gpui::test]
fn the_quick_launch_row_opens_templates_or_launches_the_mark(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    main.terminal_live();
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    keys(main.cx, "down");
    assert_eq!(listed(main.cx).1.as_deref(), Some(QUICK_ROW_ID));
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the switcher closed");
    assert!(
        creates(&mut main).is_empty(),
        "nothing marked: nothing launched"
    );
    assert!(
        painted(&frame(main.cx))
            .iter()
            .any(|line| line.contains("Mark a template with ⚡")),
        "Templates with its hint"
    );
    keys(main.cx, "escape");
    assert!(!any_open(main.cx));
    assert!(
        terminal_focused(main.cx),
        "Templates gave focus back to the terminal"
    );

    push_mark(&mut main, "go");
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    click(main.cx, QUICK_ROW_ID);
    assert!(!switcher_drawn(main.cx), "the switcher closed");
    assert_eq!(creates(&mut main).len(), 1, "go launched");
    assert!(!any_open(main.cx), "unseen");
    assert!(terminal_focused(main.cx), "focus stayed in a's terminal");
}

/// R-SETXJ for the switcher's other two launch rows, over the two waits a launch brings: being prepared out of sight
/// and waiting for its reply. The first shows nothing on the page, so the rows are the only place that can say why
/// another launch must wait. Specified: with the ⚡ chord's launch of go waiting for the model catalog, the Quick launch
/// and template rows have the wait as their help, and Enter on a `tl:` template keeps the switcher with its text and
/// says it. Once the catalog is answered, go's create is sent and the same words stay until that is answered too.
#[gpui::test]
fn the_launch_rows_wait_for_a_launch_under_way(cx: &mut TestAppContext) {
    const PENDING: &str = crate::session_list::menu::LAUNCH_PENDING;
    let mut main = open_main(cx, template_fleet(Some("go")));
    main.reads();
    keys(main.cx, crate::actions::QUICK_LAUNCH_CHORD);
    // The helm answers in order, so the catalog and what follows it wait together.
    let sent = main.helm.commands();
    let catalog = sent
        .iter()
        .position(|command| command.path == "/api/launch-catalog")
        .expect("the premise: the quick launch reads the catalog");
    for command in &sent[..catalog] {
        main.helm.reply(command.id, 200, None);
    }
    keys(main.cx, CHORD);
    assert!(switcher_drawn(main.cx), "the switcher opens meanwhile");
    assert_eq!(hover_help(main.cx, QUICK_ROW_ID).as_deref(), Some(PENDING));
    set_query(main.cx, "tl:");
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-go").as_deref(),
        Some(PENDING)
    );
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx) && !launcher_drawn(main.cx));
    assert_eq!(refusal(main.cx).as_deref(), Some(PENDING));
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("go"),
        "the query and the highlight stayed"
    );

    main.helm.reply(sent[catalog].id, 200, Some(json!([])));
    for command in &sent[catalog + 1..] {
        main.helm.reply(command.id, 200, None);
    }
    let sent = creates(&mut main);
    let [create] = &sent[..] else {
        panic!("one create, not {sent:?}");
    };
    assert_eq!(refusal(main.cx).as_deref(), Some(PENDING), "still pending");
    main.helm
        .reply(create.id, 409, Some(json!({ "error": "refused" })));
    settle(main.cx);
    assert_eq!(refusal(main.cx), None, "the launch is over");
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-go").as_deref(),
        Some(TEMPLATE_ROW_HELP)
    );
}

/// A busy launcher holds back only what needs it (R-4F4BY: Enter opens the selected session whatever else is pending).
/// Specified, with a host probe in flight: Enter on the Quick launch row keeps the switcher, says the wait and sends no
/// create; Up then selects b's session and clears the words, and Enter opens it.
#[gpui::test]
fn a_refused_quick_launch_leaves_the_sessions_usable(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(Some("go")));
    let read = main.open_switcher();
    main.answer(read, &[session("b")], false);
    start_host_change(main.cx, HostChange::Probe);
    keys(main.cx, "down");
    assert_eq!(listed(main.cx).1.as_deref(), Some(QUICK_ROW_ID));
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx), "the switcher stayed");
    assert_eq!(refusal(main.cx).as_deref(), Some(HOST_CHANGE));
    keys(main.cx, "up");
    assert_eq!(refusal(main.cx), None);
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the session pick went ahead");
    assert_eq!(selected(main.cx).as_deref(), Some("b"));
    assert!(creates(&mut main).is_empty(), "nothing was launched");
}

/// R-4F4BY: a refused pick leaves the dialog open, so an Enter still held from it must not act again when the reason is
/// over, or on the row that took the place of the refused one. Specified: an auto-repeated Enter leaves the switcher
/// open on b's session and the template list open on go; a fresh Enter in each picks the row.
#[gpui::test]
fn a_held_enter_picks_nothing(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    let read = main.open_switcher();
    main.answer(read, &[session("b")], false);
    test_support::press(main.cx, "enter", true);
    assert!(switcher_drawn(main.cx), "a repeat opened no session");
    test_support::press(main.cx, "enter", false);
    assert!(!switcher_drawn(main.cx));
    assert_eq!(selected(main.cx).as_deref(), Some("b"));

    main.reads();
    keys(main.cx, TEMPLATE_LIST_CHORD);
    test_support::press(main.cx, "enter", true);
    assert!(switcher_drawn(main.cx), "a repeat started no template");
    test_support::press(main.cx, "enter", false);
    assert!(!switcher_drawn(main.cx));
    assert_eq!(creates(&mut main).len(), 1, "the fresh press started go");
}

/// R-DMFYA: "If the mark moves or is cleared after the row was drawn, the row starts the template it named". The press
/// and the push can meet between two frames, when the row on screen still shows the old name. Specified: with the row
/// drawn as "Quick launch: go", ⚡ cleared and the row clicked before the next frame, `go`'s one create is sent, and
/// Templates does not open, as it would for a press that read the mark afresh.
#[gpui::test]
fn a_click_on_the_quick_launch_row_starts_the_template_it_shows(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(Some("go")));
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    test_support::show_next_frame(main.cx);
    assert_eq!(
        node(&frame(main.cx), QUICK_ROW_ID).and_then(|row| row.label.as_deref().map(str::to_owned)),
        Some("Quick launch: go".into()),
        "the premise"
    );
    let row = test_support::center(main.cx, QUICK_ROW_ID);
    let state = marked(None);
    let cleared = farhelm_helm_client::collections::decode_changes(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    })
    .unwrap();
    // One update, so that no frame is drawn between the push and the click.
    main.cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&cleared, cx));
        assert_eq!(
            crate::templates::rows::quick_launch_row_name(cx),
            None,
            "the premise: the mark is gone"
        );
        test_support::click_before_redraw(row, window, cx);
    });
    settle(main.cx);
    assert!(!switcher_drawn(main.cx), "the switcher closed");
    assert_eq!(creates(&mut main).len(), 1, "go launched");
    assert!(!any_open(main.cx), "unseen");
}

/// R-84SW3: "All or a host avatar returns to Sessions, as does an accepted quick-switcher pick or New handoff", and the
/// old switcher's Quick launch went through the list's New, which left the Hosts panel; opening Templates to mark one
/// did not. A launch started from the panel would otherwise leave its new session out of sight. Specified: with the
/// Hosts panel shown and nothing marked, a click on the Quick launch row opens Templates and the panel still shows;
/// after Escape and with ⚡ pushed onto go, a click on the row sends one create and the list's column shows in place of
/// the panel.
#[gpui::test]
fn the_quick_launch_row_leaves_the_hosts_panel_only_for_a_launch(cx: &mut TestAppContext) {
    let mut main = open_main(cx, template_fleet(None));
    click(main.cx, "hosts-panel-toggle");
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "the premise: the Hosts panel shows"
    );
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    click(main.cx, QUICK_ROW_ID);
    assert!(
        creates(&mut main).is_empty(),
        "nothing marked: nothing launched"
    );
    assert!(
        painted(&frame(main.cx))
            .iter()
            .any(|line| line.contains("Mark a template with ⚡")),
        "the premise: Templates opened"
    );
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "Templates kept the panel"
    );
    keys(main.cx, "escape");

    push_mark(&mut main, "go");
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    click(main.cx, QUICK_ROW_ID);
    assert_eq!(creates(&mut main).len(), 1, "go launched");
    let nodes = frame(main.cx);
    assert!(node(&nodes, "hosts-panel").is_none(), "the panel went");
    assert!(
        node(&nodes, "session-list").is_some(),
        "Sessions shows again"
    );
}

// ---- Host marks ----------------------------------------------------------------------------------------------------

/// The registry of the host-mark tests: the helm's own host (registry id 1, the red laptop) and host 3, which chose a
/// teal rocket.
fn marked_hosts() -> CollectionState {
    hosts(&[
        local(),
        remote(3, "deploy@builder-east.example.invalid").mark("rocket", "teal"),
    ])
}

/// Two checkouts can differ only in their last component. Exercise the marked text in a real layout, since
/// clipping the right edge would hide the very folder the user searched for (R-KBCWJ).
#[test]
fn a_long_folder_keeps_its_matching_tail() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut main = open_main(cx, fleet());
        let read = main.open_switcher();
        let path = format!("/home/dev/{}checkout", "shared/".repeat(30));
        main.answer(read, &[session("a").cwd(&path)], false);
        assert!(field_focused(main.cx));
        type_query(main.cx, "checkout");
        let nodes = frame(main.cx);
        let texts = texts_within(&nodes, "quick-switcher-row-a");
        assert!(
            texts
                .iter()
                .any(|text| text.text.starts_with('…') && text.text.ends_with("/checkout"))
        );
    });
}

/// Hover recovers the destination even when home is abbreviated. Neither the host nor the folder can hide
/// characters or change the reading direction of the surrounding words (R-KBCWJ, R-07RYQ).
#[gpui::test]
fn row_help_gives_the_escaped_host_and_full_folder(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    let row = session("a")
        .host_name("build\u{202e}box")
        .cwd("/home/dev/work\nrepo");
    main.answer(read, &[row], false);
    assert_eq!(drawn_rows(&frame(main.cx)), ["a"]);
    let help = hover_help(main.cx, "quick-switcher-row-a").expect("the row has hover help");
    for detail in [
        "Agent: ",
        "Host: build<U+202E>box",
        "Folder: /home/dev/work<U+000A>repo",
        "Open this session",
    ] {
        assert!(help.contains(detail), "{detail:?} missing from {help:?}");
    }
}

/// The old `host-picker.spec.ts` case: the switcher shows where each session runs with its host's chosen mark, the same
/// one the sidebar row draws, so a host the user marked can be told apart while searching every host. The frame's
/// record carries no colors, so this pins what it can show; the inks (the host's tint, and the selected row's
/// `--on-fill`) are the shared mark decision's, pinned in `row_marks_tests.rs`. Specified: over the local host and host
/// 3's teal rocket, a reply of a on the local host and b on host 3 (named `builder-east`) draws a's mark as the laptop
/// and b's as the rocket. Its accessible name is `Remote`, and the mark is drawn to the right of the host name.
#[gpui::test]
fn a_row_draws_its_hosts_chosen_mark_to_the_right_of_the_destination(cx: &mut TestAppContext) {
    let mut fleet = fleet();
    fleet.push(marked_hosts());
    let mut main = open_main(cx, fleet);
    let read = main.open_switcher();
    main.answer(
        read,
        &[
            session("a").host(1),
            session("b").host(3).host_name("builder-east"),
        ],
        false,
    );
    assert!(
        main.cx
            .debug_bounds("quick-switcher-session-a-host:laptop")
            .is_some()
    );
    let mark = main
        .cx
        .debug_bounds("quick-switcher-session-b-host:rocket")
        .expect("b's row draws its host's rocket");
    let nodes = frame(main.cx);
    let image = node(&nodes, "quick-switcher-session-b-host").expect("b's mark is a node");
    assert_eq!(
        (image.role, image.label.as_deref()),
        (Some(gpui::Role::Image), Some("Remote"))
    );
    let name = texts_within(&nodes, "quick-switcher-row-b")
        .into_iter()
        .find(|text| text.text.as_ref() == "builder-east")
        .expect("b's row paints its host's name")
        .bounds;
    assert!(
        mark.left() > name.right(),
        "the mark {mark:?} sits to the right of the destination {name:?}"
    );
}

/// The switcher draws a session's host mark even for a session in a container, and the old switcher named that mark
/// `Remote`, though a container is not reached over SSH; it now names the provider, as the Hosts row and the session
/// row do (decided by the GPUI migration's orchestrator on 2026-11-16). `Remote` stays for an SSH host, which
/// [`a_row_draws_its_hosts_chosen_mark_to_the_right_of_the_destination`] pins. Specified: over the local host and host 2
/// described as a container, a reply of c on host 2 draws c's host mark as an image named `Container`.
#[gpui::test]
fn an_environment_sessions_host_mark_names_its_provider(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::{Provider, connected, environment_host, registry};
    let mut fleet = fleet();
    fleet.push(registry(&environment_host(
        Provider::Container,
        connected(),
    )));
    let mut main = open_main(cx, fleet);
    let read = main.open_switcher();
    main.answer(
        read,
        &[session("c").host(2).host_name("owned-environment")],
        false,
    );
    let nodes = frame(main.cx);
    let image = node(&nodes, "quick-switcher-session-c-host").expect("c's mark is a node");
    assert_eq!(
        (image.role, image.label.as_deref()),
        (Some(gpui::Role::Image), Some("Container"))
    );
}

/// R-9V9W1 and R-G5AX6 name a sandbox or container session's host by its label, and the switcher drew and searched the
/// generated resource name instead: a user who typed the "dev sandbox" they saw in the sidebar found nothing
/// (R-6HPXC, R-GKGJR). The name that the label replaces stays searchable, since a user may have copied it from the
/// provider's console or given it as an alias. The row does not show it, so nothing there can be marked (R-5Z8ZW).
///
/// Specified, over a sandbox, a sandbox with the alias `scratchpad`, a container and sessions on ordinary hosts: each
/// environment's row draws its label, and an ordinary row the helm's host name. `dev sandbox` finds both sandboxes.
/// The generated name finds its own session and the alias the aliased one, and the drawn label then has no marks, while
/// `dev sandbox` marks both words. A joined word can use either name, but only the visible parts get marks.
/// A match by the replaced name ranks as any host match: after a title match, and level
/// with equally good directory matches, so activity alone orders it among them, a more recent one before it and an
/// older one after.
#[gpui::test]
fn an_environment_session_is_found_by_its_label_and_by_the_name_it_replaces(
    cx: &mut TestAppContext,
) {
    use crate::session_list::environment_tests::Provider;
    let mut fleet = fleet();
    fleet.push(environments([
        (Provider::Sandbox, None),
        (Provider::Sandbox, Some("scratchpad")),
        (Provider::Container, None),
    ]));
    let mut main = open_main(cx, fleet);
    let read = main.open_switcher();
    main.answer(
        read,
        &[
            session("own").host(2).host_name("fh-7c2e").cwd("/work"),
            session("recent").host(1).cwd("/work/scratchpad"),
            session("aliased")
                .host(3)
                .host_name("scratchpad")
                .cwd("/work"),
            session("box").host(4).host_name("fh-9d41").cwd("/work"),
            session("folder").host(1).cwd("/work/scratchpad"),
            session("titled")
                .host(1)
                .title("scratchpad notes")
                .cwd("/work"),
        ],
        false,
    );
    let nodes = frame(main.cx);
    for (row, name) in [
        ("quick-switcher-row-own", "dev sandbox"),
        ("quick-switcher-row-aliased", "dev sandbox"),
        ("quick-switcher-row-box", "dev container on Build machine"),
        ("quick-switcher-row-titled", "buildbox"),
    ] {
        let drawn = texts_within(&nodes, row);
        assert!(
            // A long name ends in an ellipsis where the row has no room for more.
            drawn.iter().any(|text| {
                text.text.as_ref() == name
                    || text.text.strip_suffix('…').is_some_and(|start| {
                        start.len() > "dev container".len() && name.starts_with(start)
                    })
            }),
            "{row} draws {name}: {drawn:?}"
        );
    }
    let mut found = |query: &str| {
        keys(main.cx, query);
        let rows = drawn_rows(&frame(main.cx));
        let clear = vec!["backspace"; query.split(' ').count()].join(" ");
        keys(main.cx, &clear);
        rows
    };
    assert_eq!(found("d e v space s a n d b o x"), ["own", "aliased"]);
    assert_eq!(found("7 c 2 e"), ["own"]);
    assert_eq!(found("9 d 4 1"), ["box"]);
    assert_eq!(
        found("s c r a t c h p a d"),
        ["titled", "recent", "aliased", "folder"]
    );
    for (query, expected) in [
        ("sandbox:/work", vec!["own", "aliased"]),
        ("scratchpad:/work", vec!["aliased"]),
        ("fh-9d41:/work", vec!["box"]),
    ] {
        set_query(main.cx, query);
        assert_eq!(drawn_rows(&frame(main.cx)), expected, "{query}");
    }
    let switcher = switcher(main.cx);
    main.cx.update(|_, cx| {
        let Read::Loaded(list) = &switcher.read(cx).read else {
            unreachable!("the premise: the read was answered")
        };
        let store = crate::session::current_store(cx).expect("the premise: a store");
        let collections = store.read(cx).collections();
        let whole: Vec<usize> = (0..3).chain(4..11).collect();
        for (key, query, expected) in [
            ("own", "dev sandbox", whole.clone()),
            ("own", "7c2e", vec![]),
            ("aliased", "dev sandbox", whole),
            ("aliased", "scratchpad", vec![]),
        ] {
            let row = list.sessions.iter().find(|row| row.info.id == key);
            let row = row.expect("listed");
            let name = host_name(row, Some(collections)).expect("a name");
            assert_eq!(name.raw(), "dev sandbox", "{key}");
            let dest = Destination::of(row, Some(collections));
            let marks = destination_positions(&dest, query).0;
            assert_eq!(marks, expected, "{key} for {query}");
            assert_eq!(
                destination_positions(&dest, &format!("{}:/work", row.host_name)),
                (vec![], (0..5).collect())
            );
        }
    });
}

/// A pushed host registry changes which sessions match a sandbox's label (R-GKGJR), and rows are drawn by position, so
/// without holding the selected row (R-4F4BY) a sandbox deleted elsewhere would move the highlight to the next session
/// between the user's look and their Enter, and open the wrong one. Specified, for `dev sandbox` over sessions a, b
/// and c, each in a sandbox of its own: with b chosen by Down, b stays selected when a's host leaves the registry and a
/// no longer matches, and when that host returns above it. Losing b leaves a gap even when it
/// returns. Up and Down resume around that gap. No registry change invents a refusal.
/// New also stays selected through a push, and Enter on b opens b.
#[gpui::test]
fn a_pushed_registry_never_moves_the_selection_to_another_session(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::Provider;
    let hosts = environments([
        (Provider::Sandbox, None),
        (Provider::Sandbox, None),
        (Provider::Sandbox, None),
    ]);
    let mut fleet = fleet();
    fleet.push(hosts.clone());
    let mut main = open_main(cx, fleet);
    let read = main.open_switcher();
    main.answer(
        read,
        &[
            session("a").host(2).host_name("fh-1"),
            session("b").host(3).host_name("fh-2"),
            session("c").host(4).host_name("fh-3"),
        ],
        false,
    );
    // The registry without host `gone`, or whole again.
    let push = |main: &mut Main<'_>, gone: Option<i64>| {
        let gone = gone.map(farhelm_proto::ui_channel::HostView::key);
        let mut state = hosts.clone();
        state.meta.order.retain(|key| Some(key) != gone.as_ref());
        state
            .entries
            .retain(|entry| Some(&entry.key) != gone.as_ref());
        main.helm.push(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: gone.into_iter().collect(),
        });
        settle(main.cx);
    };
    let expect = |main: &mut Main<'_>, rows: &[&str], selected: &str| {
        let (keys, now) = listed(main.cx);
        assert_eq!(keys, rows);
        assert_eq!(now.as_deref(), Some(selected));
    };

    keys(main.cx, "d e v space s a n d b o x down");
    expect(&mut main, &["a", "b", "c"], "b");
    push(&mut main, Some(2));
    expect(&mut main, &["b", "c"], "b");
    push(&mut main, None);
    expect(&mut main, &["a", "b", "c"], "b");
    push(&mut main, Some(3));
    assert_eq!(listed(main.cx), (vec!["a".into(), "c".into()], None));
    push(&mut main, None);
    keys(main.cx, "enter");
    assert_eq!(listed(main.cx).1, None);
    assert_eq!(refusal(main.cx), None);
    keys(main.cx, "up");
    expect(&mut main, &["a", "b", "c"], "a");
    keys(main.cx, "down");
    push(&mut main, Some(3));
    keys(main.cx, "down");
    expect(&mut main, &["a", "c"], "c");
    push(&mut main, None);
    push(&mut main, Some(4));
    assert_eq!(listed(main.cx).1, None);
    keys(main.cx, "up");
    expect(&mut main, &["a", "b"], "b");
    push(&mut main, None);

    keys(main.cx, "down down");
    expect(&mut main, &["a", "b", "c"], NEW_ROW_ID);
    push(&mut main, Some(2));
    expect(&mut main, &["b", "c"], NEW_ROW_ID);

    keys(main.cx, "up up");
    expect(&mut main, &["b", "c"], "b");
    push(&mut main, None);
    keys(main.cx, "enter");
    assert_eq!(selected(main.cx).as_deref(), Some("b"));
}

/// Two matches disappear with one sandbox label. Apply the registry change
/// and Enter before the same repaint, then restore it. A transient loss must
/// still disarm Enter, and Down must follow the remaining match order.
#[gpui::test]
fn losing_two_host_matches_keeps_enter_off_new(cx: &mut TestAppContext) {
    use crate::session_list::environment_tests::Provider;
    let hosts = environments([(Provider::Sandbox, None), (Provider::Sandbox, None)]);
    let mut state = fleet();
    state.push(hosts.clone());
    let mut main = open_main(cx, state);
    let read = main.open_switcher();
    main.answer(
        read,
        &[
            session("a").host(2),
            session("b").host(2),
            session("c").host(3),
        ],
        false,
    );
    keys(main.cx, "d e v space s a n d b o x down");
    assert_eq!(listed(main.cx).1.as_deref(), Some("b"));
    let dialog = switcher(main.cx);
    let gone = farhelm_proto::ui_channel::HostView::key(2);
    let registry = |remove: bool| {
        let mut state = hosts.clone();
        if remove {
            state.meta.order.retain(|key| *key != gone);
            state.entries.retain(|entry| entry.key != gone);
        }
        farhelm_helm_client::collections::decode_changes(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: remove.then(|| gone.clone()).into_iter().collect(),
        })
        .unwrap()
    };
    main.cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&registry(true), cx));
        dialog.update(cx, |view, cx| {
            assert_eq!(view.rows(cx).matches, [2]);
            view.pick_selected(window, cx);
            assert!(view.layer.is_some());
        });
        store.update(cx, |store, cx| store.apply(&registry(false), cx));
    });
    settle(main.cx);
    assert_eq!(
        listed(main.cx),
        (vec!["a".into(), "b".into(), "c".into()], None)
    );
    main.cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&registry(true), cx));
    });
    settle(main.cx);
    assert_eq!(listed(main.cx), (vec!["c".into()], None));
    keys(main.cx, "down");
    assert_eq!(listed(main.cx).1.as_deref(), Some("c"));
}

/// The unplaced case drawn: the row keeps the host's name without a mark, as the sidebar keeps its, so a session is
/// never shown without where it runs. Specified: with no host list in the store (checked first), a's row draws no host
/// mark and still paints its host's name, `buildbox`.
#[gpui::test]
fn an_unplaced_host_draws_no_mark_and_keeps_its_name(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    let read = main.open_switcher();
    main.answer(read, &[session("a")], false);
    assert!(
        main.cx.update(
            |_, cx| crate::session::current_store(cx).is_some_and(|store| store
                .read(cx)
                .collections()
                .meta(Collection::Hosts)
                .is_none())
        ),
        "the premise: the store holds no host list, so a's host cannot be placed"
    );
    let nodes = frame(main.cx);
    assert!(node(&nodes, "quick-switcher-session-a-host").is_none());
    assert!(
        texts_within(&nodes, "quick-switcher-row-a")
            .iter()
            .any(|text| text.text.as_ref() == "buildbox"),
        "a's row still names its host"
    );
}

/// R-TNNA4 and R-KBCWJ: the rest of the app calls the helm's own machine "Local (this machine)", so someone looking for a
/// session there types "local", which the name the helm sends ("this machine") does not hold. Matching and drawing must
/// use the same name, or the row would list a session without showing why. Specified: over a on the local host, b on a
/// remote host whose own name is `this machine` and c on another remote, with no titles or folders that match:
/// - `local` lists a alone, whose row draws "Local (this machine)";
/// - `machine` lists a and b, and b's row draws the name as sent;
/// - with the local host aliased `workbench`, `workbench` lists a, whose row draws the alias, and `local` nothing.
#[gpui::test]
fn the_local_host_is_found_by_the_name_its_rows_draw(cx: &mut TestAppContext) {
    let mut plain = fleet();
    plain.push(hosts(&[
        local(),
        remote(3, "this machine"),
        remote(4, "builder"),
    ]));
    let on = |key, host, name: &str| session(key).title("x").cwd("/w").host(host).host_name(name);
    let rows = |local: &str| {
        [
            on("a", 1, local),
            on("b", 3, "this machine"),
            on("c", 4, "builder"),
        ]
    };
    let draws = |main: &mut Main<'_>, key: &str, name: &str| {
        texts_within(&frame(main.cx), &format!("quick-switcher-row-{key}"))
            .iter()
            .any(|text| text.text.as_ref() == name)
    };
    let search = |main: &mut Main<'_>, query: &str| {
        test_support::select_all_text(main.cx);
        type_query(main.cx, query);
    };
    let mut main = open_main(cx, plain);
    let read = main.open_switcher();
    main.answer(read, &rows(LOCAL_NAME), false);
    search(&mut main, "local");
    assert_eq!(drawn_rows(&frame(main.cx)), ["a"]);
    assert!(draws(&mut main, "a", "Local (this machine)"));
    search(&mut main, "machine");
    assert_eq!(drawn_rows(&frame(main.cx)), ["a", "b"]);
    assert!(draws(&mut main, "b", "this machine"));

    let mut cx = main.cx.new_app();
    let mut aliased = fleet();
    aliased.push(hosts(&[local().alias("workbench"), remote(4, "builder")]));
    let mut main = open_main(&mut cx, aliased);
    let read = main.open_switcher();
    main.answer(read, &rows("workbench"), false);
    search(&mut main, "workbench");
    assert_eq!(drawn_rows(&frame(main.cx)), ["a"]);
    assert!(draws(&mut main, "a", "workbench"));
    search(&mut main, "local");
    assert_eq!(drawn_rows(&frame(main.cx)), Vec::<&str>::new());
}

/// R-5Z8ZW: the marked letters are those that matched, so they must be found in the display name rather than in the one
/// the helm sent, where `local` has none. Colors are not in the frame's record, so this checks the positions; the row
/// takes them from the same value it draws. Specified: in the local host's name `local` marks "Local" and `this
/// machine` marks the words in the parentheses.
#[test]
fn the_local_hosts_name_is_marked_where_it_matched() {
    let row = row(session("a").host(1), LOCAL_NAME);
    let store = crate::session_list::tests::collections(vec![hosts(&[local()])]);
    let name = row_host_name(&row, Some(&store)).expect("the row names its host");
    let dest = Destination::of(&row, Some(&store));
    assert_eq!(dest.host.raw(), name.raw());
    let marked = |query| destination_positions(&dest, query).0;
    assert_eq!(marked("local"), (0..5).collect::<Vec<_>>());
    assert_eq!(
        marked("this machine"),
        (7..11).chain(12..19).collect::<Vec<_>>()
    );
}
