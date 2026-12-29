//! Tests of the recent setups' rules without a window: which earlier launches the strip offers for a draft, in what
//! order, and the words a row says. Ported from the old app's `launch_composer.rs` recent-setup tests at reference commit
//! `24bc0580` (named in each test's docs).

use farhelm_proto::session_requests::{FolderHistoryEntry, LaunchHistoryEntry, LaunchHistoryReply};
use farhelm_proto::{
    GithubRepo, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, LaunchTarget, Place,
};

use super::recents::{
    Choice, DraftDestination, RecentFilter, append_choices, destination_label,
    explicit_before_permissions, merged, permission_value, ranked, remembered_folder,
    selection_summary, summary_before_permissions, summary_without_wrapper, uses_guarded_default,
    wrapper_summary,
};
use crate::host_text::HostSentence;
use crate::host_text::tests::paints_isolated;

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// Most ranking tests use a complete catalog and host registry.
fn strip<'a>(
    history: &'a LaunchHistoryReply,
    filter: &RecentFilter,
    destination: DraftDestination<'_>,
) -> Vec<&'a LaunchHistoryEntry> {
    super::recents::strip(history, filter, destination, |_| false)
}

/// A frequent unavailable setup must not push the third usable one off the strip.
/// The full ranking still puts the most frequent setup first for search.
#[test]
fn unavailable_setups_move_back_before_truncation() {
    use LaunchHarness::{Claude, Codex, GrokBuild, Muse};
    let history = history(
        [Codex, Claude, Muse, GrokBuild, Codex, Muse, Codex]
            .into_iter()
            .map(|agent| launch("/work", selection(agent)))
            .collect(),
    );
    let filter = RecentFilter::default();
    let rows = super::recents::strip(
        &history,
        &filter,
        DraftDestination::Folder("/work"),
        |entry| entry.selection.harness == Codex,
    );
    assert_eq!(harnesses(&rows), [Muse, Claude, GrokBuild]);
    assert_eq!(
        harnesses(&ranked(&history, &filter, None)),
        [Codex, Muse, Claude, GrokBuild]
    );
}

/// `harness` with every choice left to its default.
fn selection(harness: LaunchHarness) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness,
        model: None,
        effort: None,
        permissions: None,
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    }
}

/// A launch of `selection` in the folder `cwd`, whose canonical path is the same spelling.
fn launch(cwd: &str, selection: LaunchSelection) -> LaunchHistoryEntry {
    LaunchHistoryEntry {
        host: 1,
        target: None,
        github_repo: None,
        canonical_cwd: Some(cwd.to_owned()),
        cwd: cwd.to_owned(),
        selection,
        created_at: 0,
        creation_seq: None,
    }
}

/// The history holding `launches`, newest first, and no folders.
fn history(launches: Vec<LaunchHistoryEntry>) -> LaunchHistoryReply {
    LaunchHistoryReply {
        launches,
        folders: Vec::new(),
        checkout_config_revision: 1,
        needs_checkout_root: false,
    }
}

/// The harnesses of `rows`, in order.
fn harnesses(rows: &[&LaunchHistoryEntry]) -> Vec<LaunchHarness> {
    rows.iter().map(|row| row.selection.harness).collect()
}

fn repo(owner: &str, name: &str) -> GithubRepo {
    GithubRepo {
        owner: owner.into(),
        name: name.into(),
    }
}

// ---- Which setups, in what order -----------------------------------------------------------------------------------

/// A retired launch can still supply New's folder. Neither the search nor the strip may
/// offer its setup, even beside a new agent that runs the same program.
#[test]
fn a_retired_setup_keeps_its_folder_but_is_never_offered_again() {
    let retired = launch("/work", selection(LaunchHarness::Grok));
    let history = history(vec![
        retired.clone(),
        retired,
        launch("/work", selection(LaunchHarness::Cursor)),
        launch("/other", selection(LaunchHarness::Muse)),
        launch("/work", selection(LaunchHarness::GrokBuild)),
    ]);
    assert_eq!(remembered_folder(&history), "/work");
    let filter = RecentFilter::default();
    assert_eq!(
        harnesses(&ranked(&history, &filter, None)),
        [LaunchHarness::Muse, LaunchHarness::GrokBuild]
    );
    assert_eq!(
        harnesses(&strip(&history, &filter, DraftDestination::Folder("/work"))),
        [LaunchHarness::GrokBuild]
    );
}

/// A folder destination offers only the setups that launched there, one row per setup however often it launched.
/// Why: the strip offers what to launch here again, not every launch ever (old
/// `recents_are_unique_and_scoped_to_the_selected_folder`).
#[test]
fn recents_are_unique_and_scoped_to_the_folder() {
    let history = history(vec![
        launch("/work", selection(LaunchHarness::Codex)),
        launch("/other", selection(LaunchHarness::Muse)),
        launch("/work", selection(LaunchHarness::Claude)),
        launch("/work", selection(LaunchHarness::Codex)),
    ]);
    let rows = strip(
        &history,
        &RecentFilter::default(),
        DraftDestination::Folder("/work"),
    );
    assert_eq!(
        harnesses(&rows),
        [LaunchHarness::Codex, LaunchHarness::Claude]
    );
}

/// A setup launched more often outranks a newer one launched once; equally frequent setups go newest first; and the
/// strip shows three. Why: the setups the user keeps coming back to belong at the top (old
/// `frequent_setup_outranks_a_newer_one_off` and `recents_tie_break_defaults_and_keep_distinct_destinations_separate`).
#[test]
fn frequency_then_recency_and_three_at_most() {
    let history = history(vec![
        launch("/w", selection(LaunchHarness::Pi)),
        launch("/w", selection(LaunchHarness::Muse)),
        launch("/w", selection(LaunchHarness::Codex)),
        launch("/w", selection(LaunchHarness::Codex)),
        launch("/w", selection(LaunchHarness::Claude)),
    ]);
    let all = ranked(
        &history,
        &RecentFilter::default(),
        Some(DraftDestination::Folder("/w")),
    );
    assert_eq!(
        harnesses(&all),
        [
            LaunchHarness::Codex,
            LaunchHarness::Pi,
            LaunchHarness::Muse,
            LaunchHarness::Claude
        ]
    );
    let shown = strip(
        &history,
        &RecentFilter::default(),
        DraftDestination::Folder("/w"),
    );
    assert_eq!(harnesses(&shown), harnesses(&all[..3]));
}

/// A default model and an explicit one are different setups, and so are two folders. Why: each row must fill exactly
/// what it says (old `recents_tie_break_defaults_and_keep_distinct_destinations_separate`).
#[test]
fn default_and_explicit_models_and_two_folders_stay_apart() {
    let explicit = LaunchSelection {
        model: Some("gpt-5".into()),
        ..selection(LaunchHarness::Codex)
    };
    let history = history(vec![
        launch("/a", selection(LaunchHarness::Codex)),
        launch("/a", explicit),
        launch("/b", selection(LaunchHarness::Codex)),
    ]);
    assert_eq!(ranked(&history, &RecentFilter::default(), None).len(), 3);
}

/// A filter narrows only on what the draft has set: an agent type alone still offers a saved explicit model and
/// effort; a chosen model hides other models' setups. Why: the strip follows the draft without hiding setups for
/// choices the user has not made (old `absent_fields_do_not_filter_explicit_recent_choices`).
#[test]
fn only_set_choices_narrow_the_setups() {
    let saved = LaunchSelection {
        model: Some("gpt-5".into()),
        effort: Some(LaunchEffort::High.into()),
        ..selection(LaunchHarness::Codex)
    };
    let history = history(vec![
        launch("/w", saved),
        launch("/w", selection(LaunchHarness::Claude)),
    ]);
    let codex = RecentFilter {
        harness: Some(LaunchHarness::Codex),
        ..RecentFilter::default()
    };
    assert_eq!(
        harnesses(&ranked(&history, &codex, None)),
        [LaunchHarness::Codex]
    );
    let other_model = RecentFilter {
        model: Some("o3".into()),
        ..codex
    };
    assert!(ranked(&history, &other_model, None).is_empty());
}

/// The generic Custom harness spans many registrations, and a typed effort can be outside the built-in vocabulary.
/// Only the selected registration and effort may survive the filter once both choices are set.
#[test]
fn custom_recents_filter_by_registration_and_raw_effort() {
    let saved = LaunchSelection {
        custom_agent: Some("acme-code".into()),
        effort: Some(String::from("extra-deep").into()),
        ..selection(LaunchHarness::Custom)
    };
    let history = history(vec![
        launch("/w", saved.clone()),
        launch(
            "/w",
            LaunchSelection {
                custom_agent: Some("other-code".into()),
                ..saved.clone()
            },
        ),
        launch(
            "/w",
            LaunchSelection {
                effort: Some(LaunchEffort::High.into()),
                ..saved.clone()
            },
        ),
    ]);
    assert_eq!(ranked(&history, &RecentFilter::default(), None).len(), 3);
    let filter = RecentFilter {
        harness: Some(saved.harness),
        custom_agent: saved.custom_agent.clone(),
        effort: saved.effort.clone(),
        ..RecentFilter::default()
    };
    let matching = ranked(&history, &filter, None);
    assert_eq!(matching.len(), 1);
    assert_eq!(matching[0].selection, saved);
}

/// Pi's omitted permission is YOLO, so a launch that omitted it and one that chose YOLO are one setup, and a YOLO
/// filter finds it. Why: the helm launches both the same way (old `omitted_yolo_recents_group_and_filter_by_effective_mode`).
#[test]
fn an_omitted_default_and_its_explicit_value_are_one_setup() {
    let explicit = LaunchSelection {
        permissions: Some(LaunchPermission::Yolo),
        ..selection(LaunchHarness::Pi)
    };
    let history = history(vec![
        launch("/w", selection(LaunchHarness::Pi)),
        launch("/w", explicit),
    ]);
    let yolo = RecentFilter {
        permissions: Some(LaunchPermission::Yolo),
        ..RecentFilter::default()
    };
    assert_eq!(ranked(&history, &yolo, None).len(), 1);
}

/// Two spellings of one folder group by its canonical path, and either spelling in the draft finds them. Why: a
/// symlinked alias is the same folder (old `search_and_recents_group_aliases_by_canonical_destination`), and the
/// history's saved folder keeps only the newest spelling, so the setups of a folder reached both ways used to vanish
/// for whoever typed the other one.
///
/// Specified: the saved spelling finds the folder's one setup, and so does the other spelling, through the launch that
/// used it, also when a launch the helm never resolved left a saved folder that only names itself. A newer launch into
/// an environment that used the same spelling does not decide where it leads: its path is inside another machine. An
/// older launch without a canonical path stays offered for its own spelling, as a row of its own, even though a newer
/// launch shows where that spelling leads.
#[test]
fn aliases_group_by_canonical_folder() {
    let mut alias = launch("~/w", selection(LaunchHarness::Codex));
    alias.canonical_cwd = Some("/home/u/w".into());
    let mut real = launch("/home/u/w", selection(LaunchHarness::Codex));
    real.canonical_cwd = Some("/home/u/w".into());
    let mut history = history(vec![alias, real]);
    history.folders.push(FolderHistoryEntry {
        host: 1,
        canonical_cwd: "/home/u/w".into(),
        canonical_proven: true,
        display_cwd: "~/w".into(),
        created_at: 0,
        creation_seq: None,
    });
    let rows = strip(
        &history,
        &RecentFilter::default(),
        DraftDestination::Folder("~/w"),
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].cwd, "~/w", "the newest spelling is the row");

    // The reverse: `/link/w` is an earlier spelling of the folder now saved as `~/w`.
    let mut elsewhere = launch("/link/w", selection(LaunchHarness::Goose));
    elsewhere.canonical_cwd = Some("/root/w".into());
    elsewhere.target = Some(LaunchTarget::Environment {
        recipe: "web".into(),
        place: Place::PodmanHost(4),
    });
    let mut earlier = launch("/link/w", selection(LaunchHarness::Codex));
    earlier.canonical_cwd = Some("/home/u/w".into());
    let mut unresolved = launch("/link/w", selection(LaunchHarness::Codex));
    unresolved.canonical_cwd = None;
    let unrelated = launch("/other", selection(LaunchHarness::Claude));
    history.folders.push(FolderHistoryEntry {
        host: 1,
        canonical_cwd: "/link/w".into(),
        canonical_proven: false,
        display_cwd: "/link/w".into(),
        created_at: 0,
        creation_seq: None,
    });
    history.launches.insert(0, elsewhere);
    history.launches.extend([earlier, unresolved, unrelated]);
    let rows = ranked(
        &history,
        &RecentFilter::default(),
        Some(DraftDestination::Folder("/link/w")),
    );
    let mut on_the_host: Vec<_> = rows
        .iter()
        .filter(|row| row.target.is_none())
        .map(|row| (row.cwd.as_str(), row.canonical_cwd.as_deref()))
        .collect();
    on_the_host.sort_unstable();
    assert_eq!(
        on_the_host,
        [("/link/w", None), ("~/w", Some("/home/u/w"))],
        "the folder's own setup and the unresolved launch, apart, and nothing else"
    );
}

/// Repeated fresh checkouts of one repository are one setup; a folder destination still offers checkout setups; a
/// chosen repository offers only its own; a repository still being typed offers nothing. Why: a checkout setup is
/// the intent to check out that repository again, not the folder a past one happened to get (old
/// `repo_recents_group_intent_instead_of_previous_allocation_paths`).
#[test]
fn checkout_setups_group_by_repository() {
    let mut first = launch("/work/bar-1", selection(LaunchHarness::Codex));
    first.github_repo = Some(repo("acme", "bar"));
    let mut second = launch("/work/bar-2", selection(LaunchHarness::Codex));
    second.github_repo = Some(repo("acme", "bar"));
    let mut other = launch("/work/baz-1", selection(LaunchHarness::Codex));
    other.github_repo = Some(repo("acme", "baz"));
    let history = history(vec![
        first,
        second,
        other,
        launch("/w", selection(LaunchHarness::Claude)),
    ]);
    let bar = repo("acme", "bar");
    let rows = strip(
        &history,
        &RecentFilter::default(),
        DraftDestination::Repository(&bar),
    );
    assert_eq!(rows.len(), 1, "the two checkouts of acme/bar are one setup");
    assert_eq!(destination_label(rows[0]), "gh:acme/bar");
    let folder = strip(
        &history,
        &RecentFilter::default(),
        DraftDestination::Folder("/w"),
    );
    assert_eq!(
        folder.len(),
        3,
        "a folder still offers the checkout setups beside its own"
    );
    assert!(
        strip(
            &history,
            &RecentFilter::default(),
            DraftDestination::RepositoryInput
        )
        .is_empty()
    );
}

/// A Codex launch into a new container of `recipe` on host4, at `created_at`.
fn in_container(recipe: &str, created_at: i64) -> LaunchHistoryEntry {
    let mut entry = launch("~", selection(LaunchHarness::Codex));
    entry.target = Some(LaunchTarget::Environment {
        recipe: recipe.into(),
        place: Place::PodmanHost(4),
    });
    entry.created_at = created_at;
    entry
}

/// A launch into a new environment is offered whatever folder the draft holds, since it started in that environment's
/// own home, but under a chosen repository only with that repository; and its recipe and place group it as its choices
/// do, so the same choices in two recipes, or in a container and on a host, are separate setups. Why: R-RHA5A, recent
/// setups carry "the recipe and place together", and one row for two placements would launch one of them where the user
/// did not pick it (old `ranked_recents`, which let a target through the folder match and grouped by it).
#[test]
fn environment_launches_pass_the_folder_and_group_by_their_placement() {
    let mut checkout = in_container("rust", 0);
    checkout.github_repo = Some(repo("acme", "bar"));
    let history = history(vec![
        in_container("go", 0),
        in_container("rust", 0),
        in_container("rust", 0),
        launch("~", selection(LaunchHarness::Codex)),
        checkout,
    ]);
    let rows = |destination: DraftDestination<'_>| {
        ranked(&history, &RecentFilter::default(), Some(destination))
            .into_iter()
            .map(|row| {
                let recipe = row.target.as_ref().map(|target| target.recipe().to_owned());
                (recipe, row.github_repo.is_some())
            })
            .collect::<Vec<_>>()
    };
    let rust = || Some("rust".to_owned());
    assert_eq!(
        rows(DraftDestination::Folder("/elsewhere")),
        [
            (rust(), false),
            (Some("go".to_owned()), false),
            (rust(), true)
        ],
        "every environment setup, the more launched first; the host's `~` launch is another folder's"
    );
    assert_eq!(
        rows(DraftDestination::Folder("~")).len(),
        4,
        "the host's `~` launch is a setup of its own beside the environments'"
    );
    assert_eq!(
        rows(DraftDestination::Repository(&repo("acme", "bar"))),
        [(rust(), true)]
    );
    assert!(rows(DraftDestination::Repository(&repo("acme", "baz"))).is_empty());
}

/// The helm's launches into new environments merge into the chosen host's history by the time of each source's next
/// launch, a tie going to the host's, while each source keeps its own order; the host's saved folders stay its own, and
/// with no host's history the environments' launches stand alone, with no folders. Why: a newer environment setup must
/// not sink below every host setup because it came from another read, re-sorting either source by its clock would
/// reorder launches a clock jump made out of order, and an environment's home must never read as a host's folder (old
/// `merge_recent_launches` and `offered_recent_history`, with their tests).
#[test]
fn the_environments_launches_merge_by_each_sources_next_launch() {
    let mut ordinary = history(vec![
        launch("/a", selection(LaunchHarness::Claude)),
        launch("/b", selection(LaunchHarness::Claude)),
        launch("/c", selection(LaunchHarness::Claude)),
    ]);
    for (entry, at) in ordinary.launches.iter_mut().zip([10, 50, 5]) {
        entry.created_at = at;
    }
    ordinary.folders = vec![FolderHistoryEntry {
        host: 1,
        canonical_cwd: "/a".into(),
        canonical_proven: true,
        display_cwd: "/a".into(),
        created_at: 10,
        creation_seq: None,
    }];
    let environment = [
        in_container("x", 30),
        in_container("y", 5),
        in_container("z", 40),
    ];
    let both = merged(Some(&ordinary), &environment).expect("both histories");
    let order: Vec<String> = both
        .launches
        .iter()
        .map(|entry| match &entry.target {
            Some(target) => target.recipe().to_owned(),
            None => entry.cwd.clone(),
        })
        .collect();
    assert_eq!(order, ["x", "/a", "/b", "/c", "y", "z"]);
    assert_eq!(both.folders, ordinary.folders);

    let alone = merged(None, &environment).expect("the environments' launches");
    assert_eq!(alone.launches, environment);
    assert!(alone.folders.is_empty());
    assert_eq!(merged(None, &[]), None);
}

// ---- A row's words ------------------------------------------------------------------------------------------------

/// `selection`'s whole summary, as a recent row's accessible name and hover help say it.
fn summary(selection: &LaunchSelection, collections: &farhelm_helm_client::Collections) -> String {
    selection_summary(HostSentence::new("summary"), selection, collections)
        .accessible_name()
        .to_string()
}

/// `choices` as one line of words, the way the strip's selection cell lists them.
fn listed(choices: &[Choice]) -> String {
    append_choices(HostSentence::new("choices"), choices)
        .accessible_name()
        .to_string()
}

/// Why this matters: a recent row's drawn details are read only through its name, so a word the row draws and the name
/// leaves out reaches no screen reader. A shell's summary stops after its harness, and it used to drop the "container"
/// that a retired container setup draws.
///
/// Specified: a shell's summary names a container when the saved setup has one, as an agent's does, and not otherwise.
#[test]
fn a_shells_summary_names_a_retired_container() {
    let collections = Default::default();
    let mut shell = selection(LaunchHarness::Bash);
    assert_eq!(summary(&shell, &collections), "Bash shell");
    shell.container = Some(
        serde_json::from_value(
            serde_json::json!({ "engine": "podman", "image": "old", "api_proxy_port": 1 }),
        )
        .unwrap(),
    );
    assert_eq!(listed(&explicit_before_permissions(&shell)), "container");
    assert_eq!(summary(&shell, &collections), "Bash shell · container");
}

/// The full summary names every choice, defaults included, then Custom's flags; the strip's cell names only what was
/// set. Why: the accessible name and hover help say the whole setup, while the cell stays short (old
/// `selection_summary_without_harness_preserves_the_saved_tail` and `the_explicit_summary_names_only_what_the_selection_sets`).
#[test]
fn summaries_name_the_setup() {
    let collections = Default::default();
    let saved = LaunchSelection {
        model: Some("gpt-6-astra".into()),
        effort: Some(LaunchEffort::High.into()),
        permissions: Some(LaunchPermission::Yolo),
        ..selection(LaunchHarness::Codex)
    };
    assert_eq!(
        summary(&saved, &collections),
        "Codex · Model: gpt-6-astra · Effort: High · Permissions: YOLO"
    );
    assert_eq!(
        summary_before_permissions(HostSentence::new("before"), &saved).accessible_name(),
        "Model: gpt-6-astra · Effort: High"
    );
    assert_eq!(
        listed(&explicit_before_permissions(&saved)),
        "Model: gpt-6-astra · Effort: High"
    );
    assert!(explicit_before_permissions(&selection(LaunchHarness::Codex)).is_empty());
    let custom = LaunchSelection {
        permissions: Some(LaunchPermission::Custom),
        permission_flags: Some(vec!["--yolo".into(), "a b".into()]),
        ..selection(LaunchHarness::Codex)
    };
    assert_eq!(
        summary(&custom, &collections),
        "Codex · Model: Default · Effort: Default · Permissions: Custom · --yolo 'a b'"
    );
    // Two entries that restore different wrappers need distinct compact labels and complete hover names.
    for harness in [LaunchHarness::Codex, LaunchHarness::Bash] {
        for prefix in ["MODE=one", "MODE=two"] {
            let saved = LaunchSelection {
                wrapper_prefix: Some(vec!["env".into(), prefix.into()]),
                ..selection(harness)
            };
            let label = format!("Wrapper: env {prefix}");
            let wrapper = wrapper_summary(&saved).expect("a wrapper choice");
            assert_eq!(listed(std::slice::from_ref(&wrapper)), label);
            assert!(summary(&saved, &collections).ends_with(&label));
        }
    }
}

/// A right-to-left override, the spoofing character a host value can carry to reorder the words around it.
const RLO: char = '\u{202E}';

/// Every value a user or host supplied to a recent setup is drawn in a direction isolate of its own, apart from the
/// app's labels around it: the model, a custom effort, Custom's flags and the wrapper prefix in the full summary, the
/// model and effort in the strip's cell. Why this matters: R-V21EK gives each host value its own isolate and R-N9C6S
/// forbids folding host text into the app's words any other way; these summaries used to be one host part holding the
/// labels too, so a right-to-left model ID could reorder "Model:" and the words after it (R-07RYQ keeps it escaped
/// either way).
///
/// Specified, for a Codex setup with a model ID holding a right-to-left override, a custom effort, Custom flags and a
/// wrapper prefix: the summary's drawn text paints the escaped model ID, the effort, the joined flags and the prefix
/// each inside an isolate of its own, keeps every label outside them, and draws the override only escaped. The strip's
/// choices isolate the model and the custom effort alike.
#[test]
fn each_saved_value_is_isolated_from_the_summarys_words() {
    let collections = Default::default();
    let model = format!("gemini-{RLO}neon");
    let shown_model = "gemini-<U+202E>neon";
    let saved = LaunchSelection {
        model: Some(model.clone()),
        effort: Some(farhelm_proto::LaunchEffortValue::Custom("turbo".into())),
        permissions: Some(LaunchPermission::Custom),
        permission_flags: Some(vec!["--allow".into(), "a b".into()]),
        wrapper_prefix: Some(vec!["env".into(), "MODE=one".into()]),
        ..selection(LaunchHarness::Codex)
    };
    let whole = selection_summary(HostSentence::new("summary"), &saved, &collections);
    assert_eq!(
        whole.accessible_name(),
        format!(
            "Codex · Model: {shown_model} · Effort: turbo · Permissions: Custom · \
             --allow 'a b' · Wrapper: env MODE=one"
        ),
        "the premise: the summary names every choice"
    );
    let drawn = whole.drawn_text();
    for value in [shown_model, "turbo", "--allow 'a b'", "env MODE=one"] {
        assert!(
            paints_isolated(&drawn, value),
            "{value} is isolated in {drawn:?}"
        );
    }
    for words in [
        "Codex",
        "Model:",
        "Effort:",
        "Permissions: Custom",
        "Wrapper:",
    ] {
        assert!(
            !paints_isolated(&drawn, words),
            "{words} stays the app's own words in {drawn:?}"
        );
    }
    assert!(
        !drawn.contains(RLO),
        "the override is drawn escaped, never as itself: {drawn:?}"
    );
    let cell = append_choices(
        HostSentence::new("cell"),
        &explicit_before_permissions(&saved),
    )
    .drawn_text();
    for value in [shown_model, "turbo"] {
        assert!(
            paints_isolated(&cell, value),
            "{value} is isolated in {cell:?}"
        );
    }
}

/// The case the review feedback reported: an experimental integration's recent setup, whose words add
/// " · Experimental" after its name, isolates its model and wrapper apart from that word and the labels; and a
/// registered agent's setup isolates the agent's ID. Why this matters: "Experimental" is the warning the row's badge
/// shows, said in words for a screen reader and the hover help (R-X7A0R), so a right-to-left value must not be able
/// to reorder it; and a registered agent's ID is whatever its registration says, so it is host text like a model ID.
///
/// Specified: for an Antigravity (Farhelm) setup with a model ID holding a right-to-left override and a wrapper prefix,
/// the summary names "Antigravity (Farhelm) · Experimental", the escaped model and the wrapper, draws the model and the
/// prefix each inside an isolate of its own, and leaves "Experimental" outside every isolate. For a setup of a
/// registered agent that the collections no longer hold, whose ID holds a right-to-left override, the summary names
/// the escaped ID and draws it inside an isolate of its own.
#[test]
fn an_experimental_or_registered_agents_setup_isolates_its_values() {
    let collections = Default::default();
    let experimental = LaunchSelection {
        model: Some(format!("gemini-{RLO}neon")),
        wrapper_prefix: Some(vec!["env".into(), "MODE=one".into()]),
        ..selection(LaunchHarness::AntigravityAcp)
    };
    let whole = selection_summary(HostSentence::new("summary"), &experimental, &collections);
    let name = whole.accessible_name();
    assert!(
        name.starts_with("Antigravity (Farhelm) · Experimental · Model: gemini-<U+202E>neon · ")
            && name.ends_with(" · Wrapper: env MODE=one"),
        "the premise: the summary names the warning, the model and the wrapper: {name}"
    );
    let drawn = whole.drawn_text();
    for value in ["gemini-<U+202E>neon", "env MODE=one"] {
        assert!(
            paints_isolated(&drawn, value),
            "{value} is isolated in {drawn:?}"
        );
    }
    assert!(
        !paints_isolated(&drawn, "Experimental"),
        "Experimental stays the app's own word in {drawn:?}"
    );

    let registered = LaunchSelection {
        custom_agent: Some(format!("agent-{RLO}one")),
        ..selection(LaunchHarness::Custom)
    };
    let whole = selection_summary(HostSentence::new("summary"), &registered, &collections);
    assert!(
        whole
            .accessible_name()
            .starts_with("agent-<U+202E>one · Model: "),
        "the premise: the summary names the registration's ID: {}",
        whole.accessible_name()
    );
    assert!(
        paints_isolated(&whole.drawn_text(), "agent-<U+202E>one"),
        "the ID is isolated in {:?}",
        whole.drawn_text()
    );
}

/// A saved retired agent's line in Clone and Replace with, which shows its choices through the same summary, isolates
/// its model and Custom flags too. Why this matters: that line is drawn on its own (R-WQSFF) for the user to read
/// before choosing another agent, so a right-to-left model ID there would reorder words the user relies on.
///
/// Specified, for a saved Cursor launch with a model ID holding a right-to-left override and Custom flags: the line
/// before the wrapper names Cursor, the escaped model, the Custom permission and the flags, and draws the model and
/// the joined flags each inside an isolate of its own.
#[test]
fn a_saved_retired_agents_values_are_isolated() {
    let saved = LaunchSelection {
        model: Some(format!("composer-{RLO}2.5")),
        permissions: Some(LaunchPermission::Custom),
        permission_flags: Some(vec!["--force".into()]),
        ..selection(LaunchHarness::Cursor)
    };
    let line = summary_without_wrapper(HostSentence::new("saved"), &saved, &Default::default());
    assert_eq!(
        line.accessible_name(),
        "Cursor · Model: composer-<U+202E>2.5 · Effort: Default · Permissions: Custom · --force"
    );
    let drawn = line.drawn_text();
    for value in ["composer-<U+202E>2.5", "--force"] {
        assert!(
            paints_isolated(&drawn, value),
            "{value} is isolated in {drawn:?}"
        );
    }
}

/// A setup omits a Guarded default and shows YOLO explicitly. Clone uses the same summary to
/// show a saved Cursor launch whose omitted permission meant YOLO.
#[test]
fn the_guarded_default_goes_unsaid() {
    assert!(uses_guarded_default(&selection(LaunchHarness::Claude)));
    let omp = LaunchSelection {
        permissions: Some(LaunchPermission::Guarded),
        ..selection(LaunchHarness::Omp)
    };
    assert!(uses_guarded_default(&omp));
    assert!(!uses_guarded_default(&selection(LaunchHarness::Cursor)));
    assert_eq!(permission_value(&selection(LaunchHarness::Cursor)), "YOLO");
    assert_eq!(permission_value(&selection(LaunchHarness::Pi)), "YOLO");
}

/// A setup's past workspace trust neither splits it into two rows nor shows in its words. Why: R-QGM1Z, a recent
/// setup's "historical trust value is ignored" (old `recent_trust_is_ignored_for_grouping_display_and_application`).
#[test]
fn trust_neither_splits_nor_shows() {
    let trusted = LaunchSelection {
        workspace_trust: Some(true),
        ..selection(LaunchHarness::Codex)
    };
    let history = history(vec![
        launch("/w", trusted.clone()),
        launch("/w", selection(LaunchHarness::Codex)),
    ]);
    assert_eq!(ranked(&history, &RecentFilter::default(), None).len(), 1);
    assert!(
        !summary(&trusted, &Default::default())
            .to_lowercase()
            .contains("trust")
    );
}

// ---- New's folder default ------------------------------------------------------------------------------------------

/// The folder a host's history makes New's default is where its newest launch into a plain folder started: a newer
/// launch into a fresh managed checkout or a disposable environment does not count, and a history with neither, or
/// with no launches, gives `~`. Why: ordinary New starts where the user last worked on that host (R-FB2G4); old
/// `remembered_folder_is_the_newest_plain_folder_launch`.
#[test]
fn the_remembered_folder_is_the_newest_plain_folder_launch() {
    let mut checkout = launch("/srv/checkouts/repo-1", selection(LaunchHarness::Codex));
    checkout.github_repo = Some(repo("acme", "repo"));
    let mut environment = launch("/home/sandbox", selection(LaunchHarness::Codex));
    environment.target = Some(LaunchTarget::Environment {
        recipe: "rust".into(),
        place: Place::PodmanHost(4),
    });
    let plain = launch("/srv/remote-work", selection(LaunchHarness::Claude));
    let older = launch("/srv/older", selection(LaunchHarness::Claude));
    assert_eq!(
        remembered_folder(&history(vec![
            checkout.clone(),
            environment.clone(),
            plain,
            older
        ])),
        "/srv/remote-work"
    );
    assert_eq!(
        remembered_folder(&history(vec![checkout, environment])),
        "~"
    );
    assert_eq!(remembered_folder(&history(Vec::new())), "~");
}
