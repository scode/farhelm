//! Tests of New sandbox in the real main view over the helm client's fake: the Tensorlake account the launcher reads as
//! it opens, the segment it shows, the recipe its segment enters on, its recipes listed with their mark, size and
//! refusals, the setup line, the footer's words when no recipe can be chosen (New container's too, from the
//! same window), and "Create a sandbox for this session?": a press asking it, its answers, the setting that skips it,
//! an edit retiring it, and a quick launch prepared out of sight waiting for the account and coming back to ask it.
//! Then the buttons that lead from a refusal and from the setup line to the setting they name (R-9BKQW). R-W2PMD,
//! `CONTRACT/environments-sandbox-sessions.md` and `CONTRACT/keyboard-focus.md`.
//!
//! The fleet is the helm's pinned fixture's first three hosts, as in `environment_view_tests`; the catalog holds
//! `plain`, with no snapshot, then `ready`, with one, both on managed Ubuntu at 2 CPUs, 4 GB memory and 20 GB disk,
//! except where a test pushes an empty one. The account read is answered with each test's [`Settings`] (`answer_with`).

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ProviderKind;
use farhelm_proto::tensorlake::{Settings, SshKeyStatus};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, KeyedEntry,
};
use gpui::accesskit::Live;
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::draft::{LaunchDraft, RunsOn};
use super::environment_launch_tests::{
    NEW_HOST, RUN, answer_with, hold_account_read, plain_preferences, push_run, window_with_more,
    window_with_only,
};
use super::environment_tests::{
    account, built_json, ready_key, recipe_json, sandbox, sandbox_place,
};
use super::launch_tests::{command_draft, is_status};
use super::view_tests::{self, draft, fixture_hosts, name_of, pick_host_menu_row, shown_refusal};
use crate::focus::Mark;
use crate::host_text::tests::{painted_words, paints_isolated};
use crate::notices;
use crate::session_list::host_rail::tests::hover_help;
use crate::session_list::tests::painted;
use crate::test_support::{self, any_open, focus_in, focused_id, meta, settle};
use crate::theme;

/// The registration command the ready key in these tests carries. Settings shows it and the launcher never does.
const COMMAND: &str = "tl sbx ssh keys add --name fixture 'ssh-ed25519 AAAA fixture'";

/// The pushed catalog: `plain` with no snapshot, then `ready` with one.
pub(super) fn catalog() -> CollectionState {
    CollectionState {
        collection: Collection::Recipes,
        meta: meta(&["plain", "ready"]),
        entries: vec![
            KeyedEntry {
                key: "plain".into(),
                value: recipe_json("plain", json!({ "kind": "tensorlake_ubuntu" })),
            },
            KeyedEntry {
                key: "ready".into(),
                value: built_json("ready"),
            },
        ],
    }
}

/// The launch tests' window (`window_with_more`) on [`command_draft`] with [`catalog`], every command answered with
/// `account`.
fn opened<'a>(
    cx: &'a mut TestAppContext,
    account: &Settings,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        hosts,
        plain_preferences(),
        vec![
            catalog(),
            sandbox_place("ready", 2, account.create_without_asking),
        ],
    );
    answer_with(&mut helm, cx, Some(account), |_| false);
    (helm, cx)
}

/// The account every press here can launch with: an API key and Farhelm's SSH key made.
pub(super) fn usable() -> Settings {
    account(true, ready_key(COMMAND))
}

/// R-W2PMD, R-X40DV: New sandbox can be chosen before any setup, so that choice must be safe: it loses nothing the user
/// typed, says why nothing can launch yet, and never starts work that bills. Specified: with no API key, picking the
/// tagged row chooses `ready`, the built recipe, and keeps the command and the session name; the open Recipe list
/// disables it for the missing key; and a press is refused with the same words and sends nothing.
#[gpui::test]
fn new_sandbox_before_setup_keeps_the_draft_and_sends_nothing(cx: &mut TestAppContext) {
    const KEY: &str = "Save a Tensorlake API key in Settings → Tensorlake";
    let unset = account(false, SshKeyStatus::NotCreated);
    let (mut helm, cx) = opened(cx, &unset);
    test_support::click(cx, "launcher-name");
    cx.simulate_input("kept");
    settle(cx);
    let before = draft(cx);
    assert_eq!(before.name.value(), "kept", "the premise");
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    let entered = draft(cx);
    assert_eq!(entered.target, Some(sandbox("ready")));
    assert_eq!(entered.name.value(), before.name.value());
    assert_eq!(entered.command.command, before.command.command);
    test_support::click(cx, "launcher-recipe");
    // The row's painted words are cut short, so the whole reason is in its help.
    let ready = hover_help(cx, "launcher-recipe-option-ready").unwrap_or_default();
    assert!(ready.contains(KEY), "{ready}");
    test_support::keys(cx, "escape");
    test_support::click(cx, "launcher-launch");
    let sent = answer_with(&mut helm, cx, Some(&unset), |command| {
        command.method != farhelm_helm_client::Method::Get
            && !command.path.ends_with("/podman-probe")
    });
    assert_eq!(sent, [], "nothing that bills or creates is sent");
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {KEY}")));
}

/// R-X40DV: "an absent or unreadable local Farhelm SSH key, also disables" a recipe; the old switch still entered
/// New sandbox on the first recipe with a snapshot, so the user sees which key to create rather than an empty choice
/// (kept by the launcher area on 2026-11-16). Specified: with an API key and no SSH key, New sandbox shows; entering it
/// chooses `ready`, the first built recipe, over the unbuilt `plain`; Folder is the sandbox's home; a press sends
/// nothing and says "Create Farhelm's SSH key in Settings → Tensorlake" after "Not launched."; and the setup line says
/// the same.
#[gpui::test]
fn entering_new_sandbox_chooses_the_first_built_recipe_and_names_the_missing_key(
    cx: &mut TestAppContext,
) {
    let keyless = account(true, SshKeyStatus::NotCreated);
    let (mut helm, cx) = opened(cx, &keyless);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    let entered = draft(cx);
    assert_eq!(entered.target, Some(sandbox("ready")));
    assert_eq!(entered.folder.value(), "~");
    test_support::click(cx, "launcher-launch");
    let sent = answer_with(&mut helm, cx, Some(&keyless), |command| {
        command.path == "/api/environment-sessions"
    });
    assert_eq!(sent, [], "nothing is sent");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Create Farhelm's SSH key in Settings → Tensorlake")
    );
    assert_eq!(
        name_of(cx, "launcher-setup-words").as_deref(),
        Some("Create Farhelm's SSH key in Settings → Tensorlake")
    );
}

/// The Host picker must show both idle timers and the closing deletion warning even when the user skips the
/// creation question. Short help reports the full accessible text even when it cuts off the last few sentences,
/// so check that the drawn paragraph uses the wider, unclamped form and fits inside the card.
#[test]
fn new_sandbox_help_keeps_both_timeouts_and_deletion_visible() {
    super::view_tests::with_real_text_system(|cx| {
        let (_helm, cx) = opened(cx, &usable());
        pick_host_menu_row(cx, "launcher-host-option-New sandbox");
        assert_eq!(draft(cx).target, Some(sandbox("ready")));
        let host = test_support::center(cx, "launcher-host");
        cx.simulate_mouse_move(host, None, gpui::Modifiers::none());
        test_support::advance(cx, crate::layers::HOVER_DELAY);
        let help = test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("launcher-environment-help"))
            .expect("hovering Host shows the environment help paragraph");
        let words = help.label.as_deref().unwrap();
        for part in [
            "30 minutes by default",
            "30 minutes without a Farhelm connection",
            "Deleting the last session removes the sandbox and its files.",
        ] {
            assert!(words.contains(part), "{words}");
        }
        assert!(help.bounds.size.width > crate::theme::metrics::TOOLTIP_MAX_WIDTH);
        assert_eq!(help.visible_bounds, help.bounds);
    });
}

/// R-X40DV. This recipe supports Tensorlake but has no snapshot yet. Letting the user choose it would only lead
/// to a refused press. In New sandbox with a usable account, the open Recipe list shows `plain` as
/// "plain · 2 CPUs · 4 GB memory · No snapshot yet", unavailable, and with the mark (how the select draws a mark and
/// refuses an unavailable option is the component's, `components::tests::select`).
#[gpui::test]
fn sandbox_recipes_are_listed_with_their_mark_size_and_refusal(cx: &mut TestAppContext) {
    let (_helm, cx) = opened(cx, &usable());
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    test_support::click(cx, "launcher-recipe");
    let lines = painted(&test_support::frame(cx));
    assert!(
        lines
            .iter()
            .any(|line| line.contains("plain · 2 CPUs · 4 GB memory · No snapshot yet")),
        "{lines:?}"
    );
    assert!(
        cx.debug_bounds("launcher-recipe-option-plain-mark")
            .is_some()
    );
}

/// A label only describes a recipe: two may share one, and it can be right-to-left text. Choosing by it must still
/// launch the recipe whose row was pressed, and it must not reorder the name before it or the size after it. Specified:
/// with `ready` and `spare`, both built and both labeled in Hebrew, each row shows its name, then the label isolated in
/// parentheses, then the size, and its help repeats all of that, since a long label can push the size out of view;
/// choosing `spare` targets `spare`; the closed control then shows the same words; and a push that changes only the
/// label redraws them with the target unchanged.
#[gpui::test]
fn labeled_recipes_are_chosen_by_name(cx: &mut TestAppContext) {
    const LABEL: &str = "כלי פיתוח";
    let (mut helm, cx) = opened(cx, &usable());
    let push = |helm: &mut FakeHelm, label: &str| {
        let upsert = ["ready", "spare"]
            .map(|name| {
                let mut value = built_json(name);
                value["label"] = json!(label);
                KeyedEntry {
                    key: name.into(),
                    value,
                }
            })
            .into();
        helm.push(CollectionChanges {
            collection: Collection::Recipes,
            meta: meta(&["ready", "spare"]),
            upsert,
            remove: vec!["plain".into()],
        });
    };
    push(&mut helm, LABEL);
    settle(cx);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    test_support::click(cx, "launcher-recipe");
    // The raw lines, not `painted`, which leaves out the isolates this test is about.
    let lines: Vec<String> = test_support::frame(cx)
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
        .collect();
    for (name, option) in [
        ("ready", "launcher-recipe-option-ready"),
        ("spare", "launcher-recipe-option-spare"),
    ] {
        let row = format!("{name} ({LABEL}) · 2 CPUs · 4 GB memory");
        assert!(
            lines
                .iter()
                .any(|line| painted_words(line) == row && paints_isolated(line, LABEL)),
            "{row} in {lines:?}"
        );
        let help = hover_help(cx, option).unwrap_or_default();
        assert!(painted_words(&help).starts_with(&row), "{row} in {help:?}");
    }
    test_support::click(cx, "launcher-recipe-option-spare");
    assert_eq!(draft(cx).target, Some(sandbox("spare")));
    let value = |cx: &mut VisualTestContext| {
        test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("launcher-recipe"))
            .and_then(|node| node.value.map(|value| value.to_string()))
    };
    assert_eq!(
        value(cx),
        Some(format!("spare ({LABEL}) · 2 CPUs · 4 GB memory"))
    );
    push(&mut helm, "Renamed");
    settle(cx);
    assert_eq!(
        value(cx).as_deref(),
        Some("spare (Renamed) · 2 CPUs · 4 GB memory")
    );
    assert_eq!(draft(cx).target, Some(sandbox("spare")));
}

/// The size affects cost even when a recipe has neither a label nor a refusal. Both the closed field and the
/// list row must give the name, CPUs and memory on hover for a recipe the user can launch.
#[gpui::test]
fn an_unlabelled_sandbox_recipe_keeps_its_size_in_both_tooltips(cx: &mut TestAppContext) {
    let (_helm, cx) = opened(cx, &usable());
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    assert_eq!(shown_refusal(cx), None);
    let check_help = |cx: &mut VisualTestContext, selector| {
        let help = hover_help(cx, selector).expect("recipe help");
        assert!(
            painted_words(&help).starts_with("ready · 2 CPUs · 4 GB memory"),
            "{selector}: {help:?}"
        );
    };
    check_help(cx, "launcher-recipe");
    test_support::click(cx, "launcher-recipe");
    check_help(cx, "launcher-recipe-option-ready");
}

/// The closed Recipe field cuts a long label too, and what it loses first is the size, which decides what the sandbox
/// costs. Specified: with `ready` and `spare` both built and given the longest labels a recipe can have, the closed
/// field's help starts with the chosen recipe's name, its whole label and its size, and keeps the general line. Choosing
/// `spare` makes the help say the same of `spare`.
#[gpui::test]
fn the_closed_recipe_fields_help_says_what_a_long_label_pushes_out(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    let label = |name: &str| {
        let label = format!("{name} toolchain and the compilers for the nightly benchmark runs");
        let cap = farhelm_proto::recipes::RECIPE_LABEL_CAP;
        assert_eq!(label.chars().count(), cap, "the premise: a longest label");
        label
    };
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: meta(&["ready", "spare"]),
        upsert: ["ready", "spare"]
            .map(|name| {
                let mut value = built_json(name);
                value["label"] = json!(label(name));
                KeyedEntry {
                    key: name.into(),
                    value,
                }
            })
            .into(),
        remove: vec!["plain".into()],
    });
    settle(cx);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    let says_all = |cx: &mut VisualTestContext, name: &str| {
        let help = hover_help(cx, "launcher-recipe").unwrap_or_default();
        let shown = format!("{name} ({}) · 2 CPUs · 4 GB memory", label(name));
        assert!(
            painted_words(&help).starts_with(&shown),
            "{shown} in {help:?}"
        );
        assert!(help.ends_with("Software and credentials for the new container or sandbox."));
    };
    says_all(cx, "ready");
    test_support::click(cx, "launcher-recipe");
    test_support::click(cx, "launcher-recipe-option-spare");
    assert_eq!(draft(cx).target, Some(sandbox("spare")));
    // A press hides the hover help until the pointer enters the control again.
    let away = test_support::center(cx, "launcher-launch");
    cx.simulate_mouse_move(away, None, gpui::Modifiers::none());
    settle(cx);
    says_all(cx, "spare");
}

/// How the account read of [`the_setup_line_names_the_first_missing_step`] is answered.
#[derive(Clone, Debug)]
enum Read {
    Out,
    Fails,
    Answers(Settings),
}

/// R-DHHS2: one line leads the user through a sandbox's setup, a step at a time, and goes away once there is nothing
/// left to say. A key made but never registered fails only at launch, minutes later, and Farhelm cannot check it, so
/// the reminder is the one place the user learns of that step. It must also not come back for someone who has built a
/// snapshot, which a catalog that has not arrived would otherwise look like. Specified, in New sandbox: a failed
/// account read gives its reason, even with no recipes; a missing API key comes before anything about the SSH key; then
/// a missing or unreadable SSH key, the helm's reason escaped; then, while the catalog lists no snapshot (or no
/// recipe), the reminder; and nothing with a snapshot, or while the account or the catalog is out or the catalog is
/// unreadable. What is wrong is in the warning color (R-QXVGM), and the reminder is not. The button is there exactly
/// with the words, and the registration command never is.
#[gpui::test]
fn the_setup_line_names_the_first_missing_step(cx: &mut TestAppContext) {
    const REMINDER: &str = "Register Farhelm's SSH key with Tensorlake if you haven't yet. The command is in Settings, \
                            and Farhelm can't check whether the key is registered.";
    const API_KEY: &str = "Save a Tensorlake API key in Settings → Tensorlake";
    const SSH_KEY: &str = "Create Farhelm's SSH key in Settings → Tensorlake";
    let recipes = |names: &[&str]| {
        let mut state = catalog();
        state.meta = meta(names);
        state
            .entries
            .retain(|entry| names.contains(&entry.key.as_str()));
        Some(state)
    };
    let mut unreadable = catalog();
    unreadable.meta.availability = Availability::Unavailable {
        error: "the recipes are locked".into(),
    };
    let unusable = SshKeyStatus::Unavailable {
        reason: "disk \u{202e}full".into(),
    };
    let (warning, reminder) = (true, false);
    let refused = |words| Some((words, warning));
    let cases = [
        (Read::Out, recipes(&["plain"]), None),
        (
            Read::Fails,
            recipes(&[]),
            refused("the settings are locked"),
        ),
        (
            Read::Answers(account(false, SshKeyStatus::NotCreated)),
            recipes(&[]),
            refused(API_KEY),
        ),
        (
            Read::Answers(account(false, ready_key(COMMAND))),
            recipes(&["plain", "ready"]),
            refused(API_KEY),
        ),
        (
            Read::Answers(account(true, SshKeyStatus::NotCreated)),
            recipes(&["plain", "ready"]),
            refused(SSH_KEY),
        ),
        (
            Read::Answers(account(true, unusable)),
            recipes(&["plain"]),
            refused("Farhelm's local SSH key is unavailable: disk <U+202E>full"),
        ),
        (
            Read::Answers(usable()),
            recipes(&["plain"]),
            Some((REMINDER, reminder)),
        ),
        (
            Read::Answers(usable()),
            recipes(&[]),
            Some((REMINDER, reminder)),
        ),
        (Read::Answers(usable()), recipes(&["plain", "ready"]), None),
        (Read::Answers(usable()), None, None),
        (Read::Answers(usable()), Some(unreadable), None),
    ];
    for (read, recipes, expected) in cases {
        let case = format!(
            "{read:?} with {:?}",
            recipes.as_ref().map(|state| &state.meta)
        );
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with_only(
            &mut app,
            command_draft(),
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
            recipes.into_iter().collect(),
        );
        match &read {
            Read::Answers(settings) => {
                answer_with(&mut helm, cx, Some(settings), |_| false);
            }
            Read::Out => {
                hold_account_read(&mut helm, cx);
            }
            Read::Fails => {
                let read = hold_account_read(&mut helm, cx);
                helm.reply(read.id, 500, Some(json!("the settings are locked")));
                settle(cx);
            }
        }
        pick_host_menu_row(cx, "launcher-host-option-New sandbox");
        assert_eq!(
            name_of(cx, "launcher-setup-words").as_deref(),
            expected.map(|(words, _)| words),
            "{case}"
        );
        assert_eq!(
            name_of(cx, "launcher-open-setup").as_deref(),
            expected.map(|_| "Open Settings → Tensorlake"),
            "{case}"
        );
        let ink = view_tests::read(cx, |launcher, _, cx| {
            let palette = theme::palette(cx);
            launcher.setup_needed(palette, cx).map(|(_, _, ink)| {
                (
                    ink == theme::color(palette.warn_bright),
                    ink == theme::color(palette.fg_1),
                )
            })
        });
        assert_eq!(
            ink,
            expected.map(|(_, warning)| (warning, !warning)),
            "{case}: the ink"
        );
        let shown = painted(&test_support::frame(cx)).join(" ");
        assert!(!shown.contains("tl sbx"), "{case}: {shown}");
    }
}

/// With no recipe in the catalog, entering New sandbox or New container chooses none (an empty name), and the footer
/// and Launch's name used to say "new  sandbox", with two spaces around the missing recipe, as the old footer did too.
/// R-84YN8 and R-HD03Q: Launch's accessible name describes the target. With no recipe chosen it names only the
/// environment, its host when known, and the path.
/// New sandbox also shows its setup line with no recipe chosen (R-DHHS2), and New container has none. Neither says
/// anything about a build, since there is no recipe to build (R-2D97P).
#[gpui::test]
fn a_new_environment_without_a_recipe_is_named_without_one(cx: &mut TestAppContext) {
    let empty = CollectionState {
        collection: Collection::Recipes,
        meta: meta(&[]),
        entries: Vec::new(),
    };
    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) =
        window_with_more(cx, command_draft(), hosts, plain_preferences(), vec![empty]);
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    for (segment, named) in [
        ("launcher-host-option-New sandbox", "new sandbox"),
        (
            "launcher-host-option-New container",
            "new container on host1",
        ),
    ] {
        pick_host_menu_row(cx, segment);
        let recipe = draft(cx).target.map(|target| target.recipe().to_owned());
        assert_eq!(
            recipe.as_deref(),
            Some(""),
            "the premise: {segment} with no recipe"
        );
        let words = format!("Command · {named} · ~");
        assert_eq!(
            name_of(cx, "launcher-launch"),
            Some(format!("Launch {words}"))
        );
        // A user who has set nothing up may have no recipe either, so the line can't wait for one. A container has no
        // account to set up.
        let line = cx.debug_bounds("launcher-setup-line").is_some();
        assert_eq!(
            line,
            segment == "launcher-host-option-New sandbox",
            "{segment}: the setup line"
        );
        assert_eq!(name_of(cx, "launcher-place-note"), None, "{segment}");
    }
}

// ---- "Create a sandbox for this session?" ---------------------------------------------------------------------------

/// The pricing page the question links to, the old question's.
const PRICING: &str = "https://www.tensorlake.ai/pricing";

/// Enter New sandbox (on `ready`, the first built recipe) and verify the form discloses billing and deletion before
/// pressing Launch. Return what was sent, which is nothing while the confirmation is open.
fn press_in_new_sandbox(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    account: &Settings,
) -> Vec<FakeCommand> {
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert_eq!(
        draft(cx).target,
        Some(sandbox("ready")),
        "the premise: New sandbox on `ready`"
    );
    assert_eq!(
        name_of(cx, "launcher-environment-notice").as_deref(),
        Some(
            "This session's sandbox bills while running. Suspend stops CPU and memory billing. Deleting its last session removes the sandbox and its files."
        ),
        "the form shows the notice even if the confirmation will be skipped"
    );
    test_support::click(cx, "launcher-launch");
    environment_creates(helm, cx, account)
}

/// The environment creates sent since the last call, every other command answered (the account read with `account`).
fn environment_creates(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    account: &Settings,
) -> Vec<FakeCommand> {
    answer_with(helm, cx, Some(account), |command| {
        command.path == "/api/environment-sessions"
    })
}

/// The one environment create in `sent`, and its body.
fn the_create(sent: &[FakeCommand]) -> (&FakeCommand, Value) {
    let [create] = sent else {
        panic!("one environment create, not {sent:?}");
    };
    let body = create.body.clone().expect("a create carries a body");
    (create, body)
}

/// R-1FQYB and R-4PAGG. A sandbox bills from the moment it exists, so nothing may be sent before
/// the user answers. Specified: a press in New sandbox on `ready` sends nothing and asks the question in the launcher,
/// titled "Create a sandbox for this session?", naming "Recipe ready" and "2 CPUs · 4 GB memory · 20 GB disk", with the
/// billing terms, both idle timeouts and how to delete a sandbox left without sessions. Its answers are Cancel and
/// "Create and launch", focus on Cancel. The pricing link opens the pricing page and leaves the question up. So does the
/// second click of a double-click on Launch, on whichever answer it lands: the question opens around where Launch was,
/// so without R-45WFZ's guard a double-click could start a billed sandbox before anyone read what it costs.
#[gpui::test]
fn a_press_asks_before_creating_a_sandbox_with_cancel_focused(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    let sent = press_in_new_sandbox(&mut helm, cx, &usable());
    assert_eq!(sent, [], "nothing is sent before the answer");
    assert!(any_open(cx), "the launcher stays open");
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
    assert_eq!(
        name_of(cx, "sandbox-question-recipe").as_deref(),
        Some("Recipe ready")
    );
    assert_eq!(
        name_of(cx, "sandbox-question-size").as_deref(),
        Some("2 CPUs · 4 GB memory · 20 GB disk")
    );
    assert_eq!(
        name_of(cx, "sandbox-question-work").as_deref(),
        Some(
            "If Farhelm needs to prepare a snapshot, Tensorlake bills for a temporary sandbox using \
             2 CPUs, 4 GB memory and up to 20 GB disk. Farhelm won't build a missing snapshot."
        )
    );
    assert_eq!(
        name_of(cx, "sandbox-question-consequence").as_deref(),
        Some(
            "The sandbox bills while running. Suspend preserves its processes and files, and only snapshot storage \
             bills while suspended. While Farhelm is connected, it suspends idle sandboxes after 30 minutes by \
             default (you can change the delay or turn auto-suspend off in Settings → Hosts). Tensorlake suspends \
             the idle sandbox after 30 minutes without a Farhelm connection. Farhelm never resumes a sandbox on \
             its own. Deleting its last session irreversibly removes the sandbox, every process, its files and \
             snapshots, except any snapshot that a recipe on this helm \
             uses as its base. If the sandbox has no sessions, delete it in Hosts."
        )
    );
    assert_eq!(name_of(cx, "prompt-cancel").as_deref(), Some("Cancel"));
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Create and launch")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        name_of(cx, "prompt-link").as_deref(),
        Some("Tensorlake pricing")
    );
    test_support::click(cx, "prompt-link");
    assert_eq!(cx.opened_url().as_deref(), Some(PRICING));
    assert_eq!(
        environment_creates(&mut helm, cx, &usable()),
        [],
        "the link sends nothing"
    );
    assert!(
        cx.debug_bounds("prompt-confirm").is_some(),
        "and leaves the question up"
    );
    for answer in ["prompt-confirm", "prompt-cancel"] {
        let at = test_support::center(cx, answer);
        let focus = focused_id(cx);
        test_support::click_again(cx, at);
        assert_eq!(
            environment_creates(&mut helm, cx, &usable()),
            [],
            "a double-click's second click on {answer} creates nothing"
        );
        assert!(
            cx.debug_bounds(answer).is_some(),
            "and leaves the question up"
        );
        assert_eq!(
            focused_id(cx),
            focus,
            "and moves focus to no answer, so the next Enter creates nothing either"
        );
    }
}

/// A delayed host write still needs to disclose its effect when the user has moved on to a billed sandbox. Moving the
/// draft to New sandbox retires the YOLO question, but the launcher holds Launch until the write's reply (R-JGR7C):
/// a launch that went ahead could close the launcher before the reply said that the host's setting changed
/// (R-Y0FQK). Specified: while the write is out, Launch on New sandbox asks nothing and sends nothing; the reply shows
/// the saved setting and sends neither the old launch nor a new one; only a Launch after it asks the sandbox question.
#[gpui::test]
fn a_new_sandbox_launch_waits_for_the_saved_yolo_setting(cx: &mut TestAppContext) {
    let account = usable();
    let (mut helm, cx) = window_with_more(
        cx,
        super::yolo_tests::yolo_command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![catalog(), sandbox_place("ready", 2, false)],
    );
    answer_with(&mut helm, cx, Some(&account), |_| false);
    let keep_create = |command: &FakeCommand| {
        matches!(
            command.path.as_str(),
            "/api/sessions" | "/api/environment-sessions"
        )
    };
    test_support::click(cx, "launcher-launch");
    let creates = answer_with(&mut helm, cx, Some(&account), keep_create);
    let [create] = creates.as_slice() else {
        panic!("expected one host launch, got {creates:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, create.id);
    test_support::click(cx, "prompt-alternative-0");
    let writes = answer_with(&mut helm, cx, Some(&account), |command| {
        command.path == "/api/hosts/1/yolo-without-asking"
    });
    let [write] = writes.as_slice() else {
        panic!("expected one pending host write, got {writes:?}");
    };

    assert!(press_in_new_sandbox(&mut helm, cx, &account).is_empty());
    assert_eq!(
        name_of(cx, "prompt"),
        None,
        "Launch asked nothing while the write is out"
    );
    assert_eq!(
        name_of(cx, "launcher-refusal"),
        None,
        "nothing refused the press: the write's hold is what kept it from asking"
    );
    helm.reply(write.id, 200, Some(json!({})));
    settle(cx);

    assert!(
        name_of(cx, "launcher-yolo-setting-saved")
            .is_some_and(|words| words.contains("will now start YOLO sessions without asking"))
    );
    assert!(
        answer_with(&mut helm, cx, Some(&account), keep_create).is_empty(),
        "the reply sent neither the old launch nor a new one"
    );
    test_support::click(cx, "launcher-launch");
    assert!(environment_creates(&mut helm, cx, &account).is_empty());
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?"),
        "once the write settled, Launch asked the sandbox question"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// Cancel starts at the bottom of a question taller than the notices area.
/// At the minimum window size, Home must reveal the recipe and End must
/// return to the answers without sending a create or moving focus.
#[test]
fn the_creation_question_scrolls_from_cancel_in_a_small_window() {
    use super::view_tests::{paints_words_whole, with_real_text_system};

    with_real_text_system(|cx| {
        let (mut helm, cx) = opened(cx, &usable());
        pick_host_menu_row(cx, "launcher-host-option-New sandbox");
        assert_eq!(draft(cx).target, Some(sandbox("ready")));
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        test_support::click(cx, "launcher-launch");
        assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert!(paints_words_whole(cx, "prompt-cancel", "Cancel"));
        assert!(!paints_words_whole(cx, "sandbox-question-recipe", "ready"));

        test_support::keys(cx, "home");
        assert!(paints_words_whole(cx, "sandbox-question-recipe", "ready"));
        assert!(paints_words_whole(
            cx,
            "sandbox-question-size",
            "20 GB disk"
        ));
        test_support::keys(cx, "end");
        assert!(paints_words_whole(
            cx,
            "prompt-confirm",
            "Create and launch"
        ));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    });
}

/// A user can leave focus on Create and launch and scroll back to read
/// the terms. A fresh Enter must not authorize billing with the answer
/// out of view, even though the question itself is still on screen.
#[test]
fn enter_cannot_confirm_a_sandbox_after_scrolling_the_answer_out_of_view() {
    check_hidden_creation_answer("enter");
}

/// Space activates a focused button too. It must honor the same visible
/// target as Enter, including after a scroll that doesn't move focus.
#[test]
fn space_cannot_confirm_a_sandbox_after_scrolling_the_answer_out_of_view() {
    check_hidden_creation_answer("space");
}

/// Pin the clipping premise on the button itself. A clipped label alone
/// doesn't establish that the control is entirely out of view. Then show
/// that the first press reveals the answer and a fresh press can send
/// a confirmed create.
fn check_hidden_creation_answer(key: &str) {
    use super::view_tests::{paints_words_whole, with_real_text_system};

    with_real_text_system(|cx| {
        let (mut helm, cx) = opened(cx, &usable());
        pick_host_menu_row(cx, "launcher-host-option-New sandbox");
        assert_eq!(draft(cx).target, Some(sandbox("ready")));
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        test_support::click(cx, "launcher-launch");
        assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        test_support::keys(cx, "tab");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        assert!(paints_words_whole(
            cx,
            "prompt-confirm",
            "Create and launch"
        ));

        test_support::keys(cx, "home");
        assert!(paints_words_whole(cx, "sandbox-question-recipe", "ready"));
        let button = test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("prompt-confirm"))
            .expect("the answer stays mounted");
        assert!(!button.bounds.is_empty());
        assert!(
            button.visible_bounds.is_empty(),
            "the answer is clipped: {:?}",
            button.visible_bounds
        );
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
        test_support::keys(cx, key);
        assert_eq!(
            environment_creates(&mut helm, cx, &usable()),
            [],
            "{key} on a hidden answer"
        );

        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        assert!(paints_words_whole(
            cx,
            "prompt-confirm",
            "Create and launch"
        ));
        // Raw input: the reveal is drawn to handle this second press, but no frame has shown it yet.
        cx.simulate_keystrokes(key);
        assert_eq!(
            environment_creates(&mut helm, cx, &usable()),
            [],
            "{key} before the revealed answer was on screen"
        );

        // Scroll up by a few pixels at a time until the answer's lower edge alone is hidden.
        let partly = |cx: &mut VisualTestContext| {
            test_support::frame(cx)
                .into_iter()
                .find(|node| node.element_id.as_deref() == Some("prompt-confirm"))
                .map(|node| (node.bounds.size.height, node.visible_bounds.size.height))
                .expect("the answer stays mounted")
        };
        let over = test_support::center(cx, "prompt-confirm");
        for _ in 0..20 {
            let (whole, visible) = partly(cx);
            if visible < whole - gpui::px(2.) {
                break;
            }
            cx.simulate_event(gpui::ScrollEvent {
                position: over,
                delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(4.))),
                ..Default::default()
            });
            settle(cx);
        }
        let (whole, visible) = partly(cx);
        assert!(
            visible > gpui::px(0.) && visible < whole - gpui::px(2.),
            "the premise: the answer is partly in view, {visible:?} of {whole:?}"
        );
        test_support::keys(cx, key);
        assert_eq!(
            environment_creates(&mut helm, cx, &usable()),
            [],
            "{key} on a partly hidden answer"
        );
        let (whole, visible) = partly(cx);
        assert_eq!(visible, whole, "the press brought the answer into view");

        test_support::keys(cx, key);
        let sent = environment_creates(&mut helm, cx, &usable());
        let (_, body) = the_create(&sent);
        assert_eq!(body["confirmed"], json!(true));
        assert_eq!(body["recipe"], json!("ready"));
    });
}

/// R-1FQYB: "Cancel creates nothing"; the old Cancel's help, "create no sandbox and keep the
/// launcher open", is the promise. Specified: Cancel sends nothing, takes the question away and leaves the launcher
/// open on its draft, still New sandbox on `ready`, with no refusal shown.
#[gpui::test]
fn cancel_creates_nothing_and_keeps_the_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    press_in_new_sandbox(&mut helm, cx, &usable());
    assert!(
        cx.debug_bounds("prompt-cancel").is_some(),
        "the premise: the question is up"
    );
    test_support::click(cx, "prompt-cancel");
    assert_eq!(environment_creates(&mut helm, cx, &usable()), []);
    assert_eq!(cx.debug_bounds("prompt-cancel"), None, "the question went");
    assert!(any_open(cx), "the launcher stays open");
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    assert_eq!(shown_refusal(cx), None);
}

/// An answered question draws nothing, and a notices region kept for it would be a Tab stop with nothing to scroll:
/// one press of Tab that seems to do nothing, and a name for a screen reader about a question that is gone (R-E3V4R).
/// Specified: the notices region holds the question while it is open. After Cancel no notices region is drawn, and Tab
/// goes all the way around the launcher without stopping on one.
#[gpui::test]
fn a_canceled_creation_question_leaves_no_tab_stop(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    press_in_new_sandbox(&mut helm, cx, &usable());
    assert!(
        cx.debug_bounds("launcher-notices").is_some(),
        "the premise: the open question's region"
    );
    test_support::click(cx, "prompt-cancel");
    assert!(any_open(cx), "the premise: the launcher stays open");
    assert_eq!(
        cx.debug_bounds("launcher-notices"),
        None,
        "the region went with the question"
    );

    let start = focused_id(cx).expect("focus rests on a control");
    let mut stops = Vec::new();
    for _ in 0..60 {
        test_support::keys(cx, "tab");
        stops.push(focused_id(cx).expect("every stop is a drawn control"));
        if stops.last() == Some(&start) {
            break;
        }
    }
    assert_eq!(stops.last(), Some(&start), "Tab came around: {stops:?}");
    assert!(
        !stops.iter().any(|stop| stop.contains("notices")),
        "no stop on an empty region: {stops:?}"
    );
}

/// A recipe can be edited elsewhere while its confirmation is open. The answer must send the size shown in the
/// question, even if the catalog already holds a new one. A refusal restores the same launch draft, and the next
/// press asks about the new size without sending a request.
#[gpui::test]
fn create_and_launch_sends_the_size_shown_before_a_catalog_edit(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    press_in_new_sandbox(&mut helm, cx, &usable());
    let original_size = "2 CPUs · 4 GB memory · 20 GB disk";
    assert_eq!(
        name_of(cx, "sandbox-question-size").as_deref(),
        Some(original_size)
    );
    let title = draft(cx).name.value().clone();
    refresh_proposal(&mut helm, 4, false);
    push_catalog_edit(&mut helm);
    settle(cx);
    let live_size = cx.update(|_, cx| {
        crate::session::current_store(cx)
            .unwrap()
            .read(cx)
            .collections()
            .get::<farhelm_proto::recipes::RecipeView>("ready")
            .unwrap()
            .size
    });
    assert_eq!(
        live_size.unwrap().cpus,
        4,
        "the pushed edit has reached the live catalog"
    );
    assert_eq!(
        name_of(cx, "sandbox-question-size").as_deref(),
        Some(original_size)
    );
    test_support::click(cx, "prompt-confirm");
    let sent = environment_creates(&mut helm, cx, &usable());
    let (create, body) = the_create(&sent);
    assert_eq!(body["recipe"], json!("ready"));
    assert_eq!(body["place"], json!({ "kind": "tensorlake_account" }));
    assert_eq!(body["confirmed"], json!(true));
    assert_eq!(
        body["confirmed_size"],
        json!({"cpus": 2, "memory_gb": 4, "disk_gb": 20})
    );
    assert_eq!(
        body["confirmed_scope"],
        json!({
            "recipe": "ready", "place": {"kind": "tensorlake_account"}, "ownership": "session",
            "size": {"cpus": 2, "memory_gb": 4, "disk_gb": 20},
            "billed": true, "allow_build": false, "allow_prepare": true,
        })
    );
    assert!(!any_open(cx), "the launcher hid while its create is out");
    let refusal = "The recipe's size or setup details changed. Review them before launching.";
    helm.reply(create.id, 409, Some(json!(refusal)));
    settle(cx);
    assert!(any_open(cx), "the refusal brought the launcher back");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(format!("Not launched. {refusal}").as_str())
    );
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    assert_eq!(draft(cx).name.value(), &title);
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        environment_creates(&mut helm, cx, &usable()),
        [],
        "the consent went with the create it sent"
    );
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?"),
        "the press asks again"
    );
    assert_eq!(
        name_of(cx, "sandbox-question-size").as_deref(),
        Some("4 CPUs · 4 GB memory · 20 GB disk")
    );
}

/// R-H5QV0: "Only "Create Tensorlake sandboxes without asking" skips the sandbox question". The create then
/// goes unconfirmed, as the old launcher sent it, and the helm checks the setting again, so a setting turned off since
/// the launcher read it is refused there rather than billed (accepted by the launcher area on 2026-11-16 in place of
/// the old re-read at the press). Specified: with the account read saying the setting is on, a press sends one
/// environment create for `ready` with `confirmed` false and asks nothing; the helm's refusal of it comes back as any
/// refused launch does, "Not launched." and its words, the draft kept.
#[gpui::test]
fn the_setting_skips_the_question_with_an_unconfirmed_create(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = opened(cx, &skipping);
    let sent = press_in_new_sandbox(&mut helm, cx, &skipping);
    let (create, body) = the_create(&sent);
    assert_eq!(body["recipe"], json!("ready"));
    assert_eq!(body["confirmed"], json!(false));
    assert!(body.get("confirmed_size").is_none());
    assert!(body.get("confirmed_scope").is_none());
    assert!(!any_open(cx), "the launcher hid, asking nothing");
    helm.reply(
        create.id,
        400,
        Some(json!("Confirm the charges before launching.")),
    );
    settle(cx);
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Confirm the charges before launching.")
    );
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
}

/// Change the recipe from two CPUs to four independently of the proposal
/// so tests can put a launch press between the two pushes.
fn push_catalog_edit(helm: &mut FakeHelm) {
    let mut edited = built_json("ready");
    edited["size"]["cpus"] = json!(4);
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: meta(&["plain", "ready"]),
        upsert: vec![KeyedEntry {
            key: "ready".into(),
            value: edited,
        }],
        remove: Vec::new(),
    });
}

/// Refresh the provider's estimate separately from the account read and recipe catalog.
/// Changing the estimate must never renew a skip or update an outstanding answer.
fn refresh_proposal(helm: &mut FakeHelm, cpus: u32, skip: bool) {
    let mut places = sandbox_place("ready", cpus, skip);
    places.entries[0].value["creation"][0]["needs_prepare"] = json!(false);
    helm.push(CollectionChanges {
        collection: places.collection,
        meta: places.meta,
        upsert: places.entries,
        remove: Vec::new(),
    });
}

/// Clone carries the original recipe and place but needs its own approval.
/// A fresher proposal can withdraw an opening skip. Even with a fresh snapshot,
/// the question must disclose the cost of renewing it before the launch starts.
/// After a refusal the next press must ask about the new size, even if
/// a refresh restored the skip while the answer was in flight (R-NHF77).
#[gpui::test]
fn clone_asks_when_the_proposal_withdraws_the_opening_skip(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let mut cloned = command_draft();
    let clone = super::draft::Mode::Clone { source: "a".into() };
    cloned.mode = clone.clone();
    cloned.choose_runs_on(
        RunsOn::New(ProviderKind::Tensorlake),
        Some(sandbox("ready")),
    );
    let (mut helm, cx) = window_with_more(
        cx,
        cloned,
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![catalog(), sandbox_place("ready", 2, true)],
    );
    answer_with(&mut helm, cx, Some(&skipping), |_| false);
    refresh_proposal(&mut helm, 2, false);
    settle(cx);
    assert_eq!(draft(cx).mode, clone);
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        assert!(!session_offer(store.read(cx).collections()).skip_authorized);
    });
    test_support::click(cx, "launcher-launch");
    assert!(environment_creates(&mut helm, cx, &skipping).is_empty());
    assert!(
        name_of(cx, "sandbox-question-work")
            .is_some_and(|words| words.contains("up to 20 GB disk"))
    );
    test_support::click(cx, "prompt-confirm");
    let sent = environment_creates(&mut helm, cx, &skipping);
    let (create, body) = the_create(&sent);
    assert_eq!(body["confirmed"], true);
    assert_eq!(body["confirmed_scope"]["recipe"], "ready");
    assert_eq!(body["confirmed_scope"]["size"]["cpus"], 2);
    assert_eq!(body["confirmed_scope"]["allow_prepare"], true);
    assert_eq!(body["confirmed_scope"]["allow_build"], false);

    refresh_proposal(&mut helm, 4, true);
    push_catalog_edit(&mut helm);
    let refusal = "The recipe's size or setup details changed. Review them before launching.";
    helm.reply(create.id, 409, Some(json!(refusal)));
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(format!("Not launched. {refusal}").as_str())
    );
    assert_eq!(draft(cx).mode, clone);
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let offer = session_offer(store.read(cx).collections());
        assert!(offer.skip_authorized);
        assert_eq!(offer.scope.size.unwrap().cpus, 4);
    });
    test_support::click(cx, "launcher-launch");
    assert!(environment_creates(&mut helm, cx, &skipping).is_empty());
    assert_eq!(
        name_of(cx, "sandbox-question-size").as_deref(),
        Some("4 CPUs · 4 GB memory · 20 GB disk")
    );
}

/// A proposal can arrive before the catalog edit it describes. Refuse that
/// press without suggesting a recipe repair. Only a fresh press after the
/// catalog catches up may ask for the new allocation.
#[gpui::test]
fn a_proposal_ahead_of_the_catalog_needs_a_fresh_press(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    refresh_proposal(&mut helm, 4, false);
    settle(cx);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        let recipe = collections
            .get::<farhelm_proto::recipes::RecipeView>("ready")
            .unwrap();
        assert_eq!(recipe.applicable_size().unwrap().cpus, 2);
        assert_eq!(session_offer(collections).scope.size.unwrap().cpus, 4);
    });
    assert!(press_in_new_sandbox(&mut helm, cx, &usable()).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. Recipe setup details are still updating. Press Launch again in a moment."
        )
    );
    push_catalog_edit(&mut helm);
    settle(cx);
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
    assert_eq!(name_of(cx, "prompt"), None, "a refresh cannot submit");
    test_support::click(cx, "launcher-launch");
    assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    assert_eq!(
        name_of(cx, "sandbox-question-size").as_deref(),
        Some("4 CPUs · 4 GB memory · 20 GB disk")
    );
}

/// Check the offer the launcher will actually read, including an entry
/// retained despite a failed refresh of the collection.
fn session_offer(
    collections: &farhelm_helm_client::Collections,
) -> &farhelm_proto::environment::CreationProposal {
    use farhelm_proto::{Place, RecipePlaceView};
    let key = RecipePlaceView::key("ready", Place::TensorlakeAccount);
    collections
        .get::<RecipePlaceView>(&key)
        .unwrap()
        .proposal(farhelm_proto::environment::CreationOwnership::Session)
        .unwrap()
}

/// The account read can finish before the launcher has any place metadata.
/// Until it arrives, a saved skip must leave the draft open with retry advice.
#[gpui::test]
fn loading_creation_details_cannot_spend_a_skip(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![catalog()],
    );
    answer_with(&mut helm, cx, Some(&skipping), |_| false);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        assert!(
            store
                .read(cx)
                .collections()
                .meta(Collection::RecipePlaces)
                .is_none()
        );
    });
    assert!(press_in_new_sandbox(&mut helm, cx, &skipping).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. Recipe setup details are still updating. Press Launch again in a moment."
        )
    );
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
}

/// A failed read leaves a usable-looking offer behind. Launch must show the
/// escaped error and keep the draft instead of trusting the stale skip.
#[gpui::test]
fn failed_creation_refresh_refuses_a_retained_skip(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = opened(cx, &skipping);
    let error = "Read failed on host \u{202e}test";
    let mut metadata = sandbox_place("ready", 2, true).meta;
    metadata.availability = Availability::Unavailable {
        error: error.into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::RecipePlaces,
        meta: metadata.clone(),
        upsert: vec![],
        remove: vec![],
    });
    settle(cx);
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        assert_eq!(
            collections
                .meta(Collection::RecipePlaces)
                .unwrap()
                .availability,
            metadata.availability
        );
        assert!(session_offer(collections).skip_authorized);
    });
    assert!(press_in_new_sandbox(&mut helm, cx, &skipping).is_empty());
    let escaped = farhelm_proto::text::escaped(error);
    assert_ne!(escaped, error);
    assert_eq!(
        shown_refusal(cx),
        Some(format!(
            "Not launched. Couldn't load recipe setup details: {escaped}"
        ))
    );
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
}

/// A complete recipe and a saved skip still need a matching session proposal.
/// An available but empty collection has no offer even after loading finishes.
#[gpui::test]
fn missing_creation_proposal_never_skips(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![
            catalog(),
            CollectionState {
                collection: Collection::RecipePlaces,
                meta: meta(&[]),
                entries: vec![],
            },
        ],
    );
    answer_with(&mut helm, cx, Some(&skipping), |_| false);
    assert!(press_in_new_sandbox(&mut helm, cx, &skipping).is_empty());
    assert!(
        shown_refusal(cx)
            .is_some_and(|reason| reason.contains("Recipe setup details are unavailable"))
    );
    assert_eq!(draft(cx).target, Some(sandbox("ready")));
}

/// The launcher reads the skip setting once, as it opens; turned off since, the helm refuses the unconfirmed create,
/// and a launcher that trusted its copy again would send the same create into the same refusal at every press, a dead
/// end short of closing it and losing the draft (found by the gate review, 2026-11-16). Specified: with the setting on
/// as read, the first press sends one unconfirmed create; after the helm refuses it, a press in the same launcher sends
/// nothing, reads the account no more, and asks the question; its Create and launch then sends one confirmed create.
#[gpui::test]
fn a_press_after_a_create_on_the_skip_setting_asks(cx: &mut TestAppContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = opened(cx, &skipping);
    let sent = press_in_new_sandbox(&mut helm, cx, &skipping);
    let (create, body) = the_create(&sent);
    assert_eq!(
        body["confirmed"],
        json!(false),
        "the premise: sent on the skip"
    );
    helm.reply(
        create.id,
        400,
        Some(json!("Confirm the charges before launching.")),
    );
    settle(cx);
    assert!(
        any_open(cx),
        "the premise: the refusal brought the launcher back"
    );
    refresh_proposal(&mut helm, 2, true);
    settle(cx);
    test_support::click(cx, "launcher-launch");
    let sent = answer_with(&mut helm, cx, Some(&skipping), |command| {
        command.path == "/api/environment-sessions" || command.path == "/api/tensorlake"
    });
    assert_eq!(
        sent,
        [],
        "nothing is sent, and the account is not read again"
    );
    assert!(
        name_of(cx, "sandbox-question-work")
            .is_some_and(|words| words.contains("up to 20 GB disk"))
    );
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
    test_support::click(cx, "prompt-confirm");
    let sent = environment_creates(&mut helm, cx, &skipping);
    let (_, body) = the_create(&sent);
    assert_eq!(body["confirmed"], json!(true));
}

/// The question asks about the draft as it was pressed; answering it after an edit would create a sandbox for a launch
/// the user never confirmed, as the YOLO question's own retirement guards against. Specified: with the question up,
/// choosing Existing host takes it away and sends nothing; back in New sandbox, a press asks again rather than sending.
#[gpui::test]
fn an_edit_retires_the_question(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    press_in_new_sandbox(&mut helm, cx, &usable());
    assert!(
        cx.debug_bounds("prompt-confirm").is_some(),
        "the premise: the question is up"
    );
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert_eq!(
        cx.debug_bounds("prompt-confirm"),
        None,
        "the edit retired it"
    );
    assert_eq!(environment_creates(&mut helm, cx, &usable()), []);
    let sent = press_in_new_sandbox(&mut helm, cx, &usable());
    assert_eq!(sent, [], "a new press asks first again");
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
}

/// Close the open launcher and prepare a quick launch into a sandbox of `ready` out of sight, as a template's shortcut
/// does.
fn prepare_sandbox_unseen(cx: &mut VisualTestContext) {
    test_support::click(cx, "launcher-cancel");
    assert!(!any_open(cx), "the premise: the opened launcher is gone");
    let mut prepared = command_draft();
    prepared.choose_runs_on(
        RunsOn::New(ProviderKind::Tensorlake),
        Some(sandbox("ready")),
    );
    cx.update(|window, cx| {
        let finish = |_: &mut LaunchDraft, _: super::draft::Catalog<'_>, _: &gpui::App| {
            super::view::Prepared::Launch { notice: None }
        };
        assert!(super::view::prepare_unseen(
            prepared,
            Mark::take(cx),
            finish,
            window,
            cx
        ));
    });
}

/// A recipe's proposal can be ahead of the catalog or unavailable after a failed read. Neither
/// leaves billing consent for the user to give, even though the saved setting calls for asking.
#[gpui::test]
fn a_stale_proposal_posts_a_refusal(cx: &mut TestAppContext) {
    for failed in [true, false] {
        let mut app = cx.new_app();
        let account = usable();
        let (mut helm, cx) = opened(&mut app, &account);
        let expected = if failed {
            let mut meta = sandbox_place("ready", 2, false).meta;
            meta.availability = Availability::Unavailable {
                error: "failed refresh".into(),
            };
            helm.push(CollectionChanges {
                collection: Collection::RecipePlaces,
                meta,
                upsert: vec![],
                remove: vec![],
            });
            "Couldn't load recipe setup details"
        } else {
            refresh_proposal(&mut helm, 4, false);
            "Recipe setup details are still updating"
        };
        settle(cx);
        prepare_sandbox_unseen(cx);
        test_support::keys(cx, "x");
        assert_eq!(environment_creates(&mut helm, cx, &account), []);
        assert!(!any_open(cx));
        assert_eq!(
            cx.update(|_, cx| notices::waiting_launch(cx).unwrap().reason),
            notices::WaitingReason::Refused
        );
        test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
        let reason = shown_refusal(cx).expect("the proposal was refused");
        assert!(reason.contains(expected), "{reason}");
        assert_eq!(name_of(cx, "prompt"), None);
    }
}

/// The shortcut didn't create a sandbox because billing still needs confirmation. A failure notice
/// would send the user looking for a problem with the recipe.
#[gpui::test]
fn a_waiting_sandbox_confirmation_asks_for_an_answer(cx: &mut TestAppContext) {
    let account = usable();
    assert!(!account.create_without_asking);
    let (mut helm, cx) = opened(cx, &account);
    prepare_sandbox_unseen(cx);
    test_support::keys(cx, "x");
    assert_eq!(environment_creates(&mut helm, cx, &account), []);
    assert!(!any_open(cx));
    assert_eq!(
        cx.update(|_, cx| notices::waiting_launch(cx).unwrap().reason),
        notices::WaitingReason::Question
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
}

/// Leave a quick launch waiting for permission to create a sandbox. A waiting New holds back another New,
/// so start a Clone and bring New back through its notice after the helm accepts the Clone's create.
/// At that point the operation key is free but its sandbox is still being prepared.
fn waiting_beside_accepted_create(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, Value) {
    let (mut helm, cx) = opened(cx, &usable());
    prepare_sandbox_unseen(cx);
    test_support::keys(cx, "x");
    assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    assert!(!any_open(cx));
    assert!(name_of(cx, "notice-open-launcher-LaunchNotStarted").is_some());

    let mut cloned = command_draft();
    cloned.mode = super::draft::Mode::Clone { source: "a".into() };
    cx.update(|window, cx| {
        assert!(super::view::open(cloned, &Mark::take(cx), window, cx).is_some());
    });
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    assert!(press_in_new_sandbox(&mut helm, cx, &usable()).is_empty());
    test_support::click(cx, "prompt-confirm");
    let sent = environment_creates(&mut helm, cx, &usable());
    let (create, _) = the_create(&sent);
    let run = sandbox_run(
        "prepare-snapshot",
        "Preparing ready for sessions…",
        None,
        None,
    );
    push_run(&mut helm, cx, run.clone());
    helm.reply(
        create.id,
        202,
        Some(json!({"host_id": NEW_HOST, "run_id": RUN})),
    );
    settle(cx);
    assert!(cx.update(|_, cx| super::launch::environment_create_running(cx)));
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert_eq!(draft(cx).mode, super::draft::Mode::New);
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
    (helm, cx, run)
}

/// While the Clone's sandbox starts, neither Create and launch nor Launch can dismiss New's confirmation.
/// Launch must bring its reason into view even from the bottom of a tall question. The user can scroll
/// back and cancel without sending another billed request.
#[test]
fn the_waiting_sandbox_question_stays_cancellable() {
    use super::view_tests::{paints_words_whole, with_real_text_system};

    with_real_text_system(|cx| {
        let (mut helm, cx, _) = waiting_beside_accepted_create(cx);
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        // Click focus varies by platform, so scroll with the pointer over the notices themselves.
        let to_answers = |cx: &mut VisualTestContext| {
            let position = test_support::center(cx, "launcher-notices");
            cx.simulate_mouse_move(position, None, gpui::Modifiers::none());
            cx.simulate_event(gpui::ScrollEvent {
                position,
                delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(-1000.))),
                ..Default::default()
            });
            settle(cx);
            assert!(paints_words_whole(cx, "prompt-cancel", "Cancel"));
            assert!(!paints_words_whole(cx, "sandbox-question-recipe", "ready"));
        };
        to_answers(cx);
        super::pending_tests::check_waiting_answer(cx, "prompt-confirm", "Create and launch");
        test_support::click(cx, "launcher-launch");
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some("Not launched. Wait for the pending launch to finish")
        );
        assert!(paints_words_whole(
            cx,
            "launcher-refusal",
            "Wait for the pending launch to finish"
        ));
        assert!(name_of(cx, "prompt-confirm").is_some());
        to_answers(cx);
        test_support::click(cx, "prompt-cancel");
        assert!(name_of(cx, "prompt-confirm").is_none());
        assert_eq!(draft(cx).target, Some(sandbox("ready")));
        assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    });
}

/// A run ending changes no words in the sandbox question. A click aimed at the disabled answer must still
/// be ignored, even when released after the new frame appears. Only a fresh click may start the billed work.
#[gpui::test]
fn the_waiting_sandbox_answer_needs_a_frame_after_a_run_ends(cx: &mut TestAppContext) {
    let (mut helm, cx, mut run) = waiting_beside_accepted_create(cx);
    super::pending_tests::check_waiting_answer(cx, "prompt-confirm", "Create and launch");
    test_support::show_next_frame(cx);
    run["status"] = json!("failed");
    run["steps"][0]["status"] = json!("failed");
    run["message"] = json!("Preparation failed");
    push_run(&mut helm, cx, run);
    assert!(!cx.update(|_, cx| super::launch::busy(cx)));
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Create and launch")
    );
    assert!(environment_creates(&mut helm, cx, &usable()).is_empty());

    // The answer is drawn enabled. Keep the presentation callback pending for one whole click and the
    // start of another. The click helper would present a frame before pressing.
    let at = test_support::center(cx, "prompt-confirm");
    cx.simulate_click(at, gpui::Modifiers::none());
    assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    test_support::show_next_frame(cx);
    assert!(test_support::bounds(cx, "prompt-confirm").contains(&at));
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    test_support::click(cx, "prompt-confirm");
    let sent = environment_creates(&mut helm, cx, &usable());
    let (_, body) = the_create(&sent);
    assert_eq!(body["confirmed"], true);
    assert_eq!(body["confirmed_scope"]["recipe"], "ready");
}

/// The old app's rule for a quick launch that would create a sandbox without the launcher on screen: reveal the
/// launcher with the question instead of creating (`create_form.rs` at the reference commit). A quick launch decides
/// out of sight whether to launch or show New, and a sandbox template's draft is decided against the account, so it
/// also waits for the account read, as a decision before it would show New saying "Loading Tensorlake settings…".
/// Specified: a launcher prepared out of sight on a sandbox draft of `ready`, with everything but its account read
/// answered, sends nothing and shows nothing; once the read answers with a usable account, it still sends nothing, and
/// the launcher is shown with the question, focus on Cancel; Create and launch then sends one confirmed environment
/// create for `ready`.
#[gpui::test]
fn a_hidden_quick_launch_waits_for_the_account_and_comes_back_to_ask(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened(cx, &usable());
    prepare_sandbox_unseen(cx);
    let held = answer_with(&mut helm, cx, Some(&usable()), |command| {
        command.path == "/api/tensorlake" || command.path == "/api/environment-sessions"
    });
    let paths: Vec<&str> = held.iter().map(|command| command.path.as_str()).collect();
    assert_eq!(paths, ["/api/tensorlake"], "only the account read is out");
    assert!(!any_open(cx), "nothing is shown while it is out");
    helm.reply(
        held[0].id,
        200,
        Some(serde_json::to_value(usable()).unwrap()),
    );
    settle(cx);
    assert_eq!(
        environment_creates(&mut helm, cx, &usable()),
        [],
        "nothing is created before the answer"
    );
    assert!(any_open(cx), "the launcher came back to ask");
    assert_eq!(
        name_of(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::click(cx, "prompt-confirm");
    let sent = environment_creates(&mut helm, cx, &usable());
    let (_, body) = the_create(&sent);
    assert_eq!(body["recipe"], json!("ready"));
    assert_eq!(body["confirmed"], json!(true));
}

/// A shortcut launches without showing New, so a recipe that can no longer start a sandbox has to bring New back with the
/// reason; asking the creation question first would have the user approve a create the helm then refuses. Specified:
/// with `ready`'s disk now 10 GB under its 20 GB snapshot and creation set to ask, a launch prepared out of sight on it
/// shows the launcher with the reason, without the creation question and with no create sent; and the Recipe list gives
/// the same reason in `ready`'s help.
#[gpui::test]
fn a_hidden_quick_launch_on_a_too_small_disk_shows_why(cx: &mut TestAppContext) {
    const REASON: &str = "Snapshot needs 20 GB of disk. In Settings → Recipes, choose Rebuild snapshot or increase the disk size.";
    let account = usable();
    assert!(
        !account.create_without_asking,
        "the premise: a create would be asked about"
    );
    let (mut helm, cx) = opened(cx, &account);
    let mut short = built_json("ready");
    short["size"]["disk_gb"] = json!(10);
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: meta(&["plain", "ready"]),
        upsert: vec![KeyedEntry {
            key: "ready".into(),
            value: short,
        }],
        remove: Vec::new(),
    });
    settle(cx);
    prepare_sandbox_unseen(cx);
    assert_eq!(
        environment_creates(&mut helm, cx, &account),
        [],
        "nothing is created"
    );
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(name_of(cx, "prompt"), None, "nothing is asked");
    let lines = painted(&test_support::frame(cx));
    assert!(lines.iter().any(|line| line.contains(REASON)), "{lines:?}");
    test_support::click(cx, "launcher-recipe");
    // The painted line is cut short in the list, so the option's help is where the whole reason is.
    let help = hover_help(cx, "launcher-recipe-option-ready").unwrap_or_default();
    assert!(help.contains(REASON), "{help:?}");
}

// ---- Buttons to the setting a message names (R-9BKQW) ---------------------------------------------------------------

/// The button beside the launcher's refusal.
const FIX: &str = "launcher-refusal-fix";

/// Creating a first recipe can remove the button that opened Settings.
/// A second Return must not create an environment or start a billed snapshot.
#[gpui::test]
fn first_recipe_returns_to_safe_control(cx: &mut TestAppContext) {
    for (provider, expected) in [
        ("launcher-host-option-New container", "launcher-cancel"),
        ("launcher-host-option-New sandbox", "launcher-open-recipes"),
    ] {
        let mut app = cx.new_app();
        let empty = CollectionState {
            collection: Collection::Recipes,
            meta: meta(&[]),
            entries: vec![],
        };
        let (mut helm, cx) = window_with_more(
            &mut app,
            command_draft(),
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
            vec![empty],
        );
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        pick_host_menu_row(cx, provider);
        test_support::click(cx, "launcher-open-recipes");
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert!(name_of(cx, "settings-heading").is_some());
        push_and_close_settings(
            cx,
            CollectionChanges {
                collection: Collection::Recipes,
                meta: meta(&["ready"]),
                upsert: vec![KeyedEntry {
                    key: "ready".into(),
                    value: built_json("ready"),
                }],
                remove: vec![],
            },
        );
        assert_eq!(focused_id(cx).as_deref(), Some(expected), "{provider}");
        if expected == "launcher-open-recipes" {
            // Removing the newly created recipe must move the shared button
            // back to the guidance line without duplicating the focus target.
            helm.push(CollectionChanges {
                collection: Collection::Recipes,
                meta: meta(&[]),
                upsert: vec![],
                remove: vec!["ready".into()],
            });
            settle(cx);
            assert_eq!(
                test_support::frame(cx)
                    .iter()
                    .filter(|node| node.element_id.as_deref() == Some(expected))
                    .count(),
                1
            );
            assert_eq!(focused_id(cx).as_deref(), Some(expected));
        }
    }
}

/// The refusal when a press finds no setup details for the recipe.
const NO_DETAILS: &str = "Not launched. Recipe setup details are unavailable. Check the recipe in Settings and try again.";

/// [`opened`], with the recipe places as `places`, moved to New sandbox with a session name typed, and then `ready`
/// changed to `recipe`. The change comes last because New sandbox only chooses a recipe that can start a sandbox by
/// itself. Returns the draft so a test can show that nothing changed it.
fn ready_to_press<'a>(
    cx: &'a mut TestAppContext,
    account: &Settings,
    recipe: Value,
    places: CollectionState,
) -> (FakeHelm, &'a mut VisualTestContext, LaunchDraft) {
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![catalog(), places],
    );
    answer_with(&mut helm, cx, Some(account), |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    test_support::click(cx, "launcher-name");
    cx.simulate_input("kept");
    helm.push(CollectionChanges {
        collection: Collection::Recipes,
        meta: meta(&["plain", "ready"]),
        upsert: vec![KeyedEntry {
            key: "ready".into(),
            value: recipe,
        }],
        remove: Vec::new(),
    });
    settle(cx);
    let before = draft(cx);
    assert_eq!(before.target, Some(sandbox("ready")), "the premise");
    assert_eq!(before.name.value(), "kept", "the premise");
    (helm, cx, before)
}

/// The recipe places before the helm has any setup details.
fn no_places() -> CollectionState {
    CollectionState {
        collection: Collection::RecipePlaces,
        meta: meta(&[]),
        entries: Vec::new(),
    }
}

/// `ready` with `size` in place of its own.
fn ready_sized(cpus: u32, disk_gb: u32) -> Value {
    let mut recipe = built_json("ready");
    recipe["size"] = json!({ "cpus": cpus, "memory_gb": 4, "disk_gb": disk_gb });
    recipe
}

/// R-9BKQW, R-DK175: a refusal that names a setting has to take the user there and back for the cost of one press. A
/// button that led to the wrong page, to the top of the right one, or back to a launcher that still showed the old
/// reason would send them looking again. Specified, for each reason that names a setting: after a press, the alert's
/// button names the page; pressing it opens Settings on that page with focus on the control; Escape returns to the
/// launcher, on the button while it is still there, with the draft as it was and nothing billed; and once the setting is
/// right the refusal is gone, without the launcher being reopened. Whether closing Settings itself, the account read
/// or a recipe push removes the button, another Enter must be safe.
#[gpui::test]
fn a_refusals_button_opens_the_setting_it_names(cx: &mut TestAppContext) {
    let ready = || sandbox_place("ready", 2, false);
    let keyless = account(true, SshKeyStatus::NotCreated);
    let cases = [
        (
            account(false, SshKeyStatus::NotCreated),
            built_json("ready"),
            ready(),
            "Not launched. Save a Tensorlake API key in Settings → Tensorlake",
            "Tensorlake",
            "tensorlake-key",
        ),
        (
            keyless,
            built_json("ready"),
            ready(),
            "Not launched. Create Farhelm's SSH key in Settings → Tensorlake",
            "Tensorlake",
            "tensorlake-ssh-key-create",
        ),
        (
            usable(),
            ready_sized(0, 20),
            ready(),
            "Not launched. Set a valid sandbox size in Settings → Recipes",
            "Recipes",
            "recipe-edit-ready",
        ),
        (
            usable(),
            ready_sized(2, 10),
            ready(),
            "Not launched. Snapshot needs 20 GB of disk. In Settings → Recipes, choose Rebuild snapshot or increase the disk size.",
            "Recipes",
            "recipe-edit-ready",
        ),
        (
            usable(),
            built_json("ready"),
            no_places(),
            NO_DETAILS,
            "Recipes",
            "recipe-edit-ready",
        ),
    ];
    for (account, recipe, places, words, page, control) in cases {
        let mut app = cx.new_app();
        let (mut helm, cx, before) = ready_to_press(&mut app, &account, recipe, places);
        assert_eq!(cx.debug_bounds(FIX), None, "{words}: not before a press");
        test_support::click(cx, "launcher-launch");
        assert_eq!(environment_creates(&mut helm, cx, &account), [], "{words}");
        assert_eq!(shown_refusal(cx).as_deref(), Some(words));
        assert_eq!(
            name_of(cx, FIX),
            Some(format!("Open Settings → {page}")),
            "{words}"
        );

        test_support::click(cx, FIX);
        answer_with(&mut helm, cx, Some(&account), |_| false);
        assert_eq!(
            name_of(cx, "settings-heading").as_deref(),
            Some(page),
            "{words}"
        );
        assert!(
            focus_in(cx, control),
            "{words}: focus is on {:?}, not {control}",
            focused_id(cx)
        );

        test_support::keys(cx, "escape");
        assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
        assert!(any_open(cx), "{words}: the launcher is still open");
        if words == NO_DETAILS {
            // Nothing rechecks this one, so closing Settings drops it, button and all.
            assert_eq!(shown_refusal(cx), None, "{words}");
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-open-recipes"));
        } else {
            // Nothing is fixed yet, and the account's new read is still out.
            assert_eq!(shown_refusal(cx).as_deref(), Some(words));
            assert_eq!(focused_id(cx).as_deref(), Some(FIX), "{words}");
        }
        assert_eq!(draft(cx), before, "{words}: the draft is untouched");

        assert_eq!(environment_creates(&mut helm, cx, &usable()), []);
        helm.push(CollectionChanges {
            collection: Collection::Recipes,
            meta: meta(&["plain", "ready"]),
            upsert: vec![KeyedEntry {
                key: "ready".into(),
                value: built_json("ready"),
            }],
            remove: Vec::new(),
        });
        settle(cx);
        assert_eq!(shown_refusal(cx), None, "{words}: fixed, and noticed");
        assert_eq!(cx.debug_bounds(FIX), None, "{words}");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("launcher-open-recipes"),
            "{words}"
        );
        assert_eq!(draft(cx), before, "{words}");
    }
}

/// Apply a channel push inside the caller's update. GPUI draws dirty windows at the end of each test update.
fn push_before_redraw(cx: &mut gpui::App, push: CollectionChanges) {
    let store = crate::session::current_store(cx).unwrap();
    let changes = farhelm_helm_client::collections::decode_changes(push).unwrap();
    store.update(cx, |store, cx| store.apply(&changes, cx));
}

/// A successful save can close Settings immediately after its push. Queue the dismissal behind the store
/// notification so observers see the covered launcher, but the launcher has no frame to draw its fallback yet.
pub(super) fn push_and_close_settings(cx: &mut VisualTestContext, push: CollectionChanges) {
    cx.update(|window, cx| {
        push_before_redraw(cx, push);
        let handle = window.window_handle();
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| {
                    assert!(crate::layers::dismiss_top(window, cx))
                })
                .unwrap();
        });
    });
    settle(cx);
}

/// A template clears the refusal while a build finishes. Search is right for a control the template took away,
/// but losing focus on Build to Launch could bill the user on the next Enter.
#[gpui::test]
fn a_push_does_not_replace_a_templates_focus_choice(cx: &mut TestAppContext) {
    // A template can also remove the entire snapshot section, including a still-unbuilt recipe.
    const BUILD: &str = "launcher-recipe-build-plain";
    for (change_host, focus, push_first) in [
        (false, FIX, false),
        (true, FIX, false),
        (false, BUILD, false),
        (true, BUILD, false),
        (false, BUILD, true),
        (true, BUILD, true),
    ] {
        let mut app = cx.new_app();
        // Build needs a readable place before it accepts keyboard focus.
        let mut places = sandbox_place("ready", 2, false);
        let plain = super::recipe_build_tests::unbuilt_place(
            "plain",
            farhelm_proto::recipes::BuildView::Idle,
        );
        places.meta = meta(&[plain.key.as_str(), places.entries[0].key.as_str()]);
        places.entries.insert(0, plain);
        let (_helm, cx, _) = ready_to_press(&mut app, &usable(), ready_sized(2, 10), places);
        assert!(test_support::drawn(cx, BUILD));
        test_support::click(cx, "launcher-launch");
        assert!(test_support::drawn(cx, FIX));
        for _ in 0..60 {
            if focused_id(cx).as_deref() == Some(focus) {
                break;
            }
            test_support::keys(cx, "tab");
        }
        assert_eq!(focused_id(cx).as_deref(), Some(focus));
        let apply = move |window: &mut gpui::Window, cx: &mut gpui::App| {
            let launcher = super::entry::open_launcher(window, cx).unwrap();
            launcher.update(cx, |launcher, cx| {
                launcher.apply_batch(
                    move |draft, _, _| {
                        if change_host {
                            draft.choose_host(0, String::new());
                        }
                        draft.edit_command("from-template".into());
                        Ok(super::view::BatchApplied {
                            notice: None,
                            note: None,
                            template: Some("example".into()),
                            switched_agent: false,
                            escalation: None,
                            folder_set: false,
                            model_set: false,
                        })
                    },
                    window,
                    cx,
                );
            });
        };
        cx.update(|window, cx| {
            if !push_first {
                apply(window, cx);
            }
            push_before_redraw(
                cx,
                CollectionChanges {
                    collection: Collection::Recipes,
                    meta: meta(&["plain", "ready"]),
                    upsert: vec![KeyedEntry {
                        key: "plain".into(),
                        value: built_json("plain"),
                    }],
                    remove: Vec::new(),
                },
            );
            if push_first {
                // Model a batch released by a catalog reply after the store notification. No intervening
                // input, so its mark is still current. Both preferences compete for the same redraw.
                let handle = window.window_handle();
                cx.defer(move |cx| {
                    handle
                        .update(cx, |_, window, cx| apply(window, cx))
                        .unwrap();
                });
            }
        });
        settle(cx);
        assert_eq!(draft(cx).command.command, "from-template");
        assert!(!test_support::drawn(cx, FIX));
        assert!(!test_support::drawn(cx, BUILD));
        if focus == BUILD && !change_host {
            assert_eq!(focused_id(cx).as_deref(), Some("launcher-open-recipes"));
        } else {
            assert!(view_tests::search_focused(cx), "{:?}", focused_id(cx));
        }
    }
}

/// With all snapshots built there is normally no Recipes button to return to. A size correction can arrive while
/// Settings covers the launcher or just before a saving close, with no frame to draw that button first. Both paths
/// must leave Enter on Recipes. A click that left focus on the command field must still return there.
#[gpui::test]
fn a_recipe_fix_under_settings_keeps_enter_off_launch(cx: &mut TestAppContext) {
    for (same_tick, click_focuses) in [(false, true), (true, true), (false, false)] {
        let mut app = cx.new_app();
        let mut recipes = catalog();
        recipes.entries.retain(|entry| entry.key == "ready");
        recipes.meta = meta(&["ready"]);
        let (mut helm, cx) = window_with_more(
            &mut app,
            command_draft(),
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
            vec![recipes, sandbox_place("ready", 2, false)],
        );
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        pick_host_menu_row(cx, "launcher-host-option-New sandbox");
        assert_eq!(draft(cx).target, Some(sandbox("ready")));
        let change = |recipe| CollectionChanges {
            collection: Collection::Recipes,
            meta: meta(&["ready"]),
            upsert: vec![KeyedEntry {
                key: "ready".into(),
                value: recipe,
            }],
            remove: Vec::new(),
        };
        helm.push(change(ready_sized(2, 10)));
        settle(cx);
        test_support::click(cx, "launcher-launch");
        assert!(shown_refusal(cx).is_some_and(|words| words.contains("Snapshot needs")));
        if !click_focuses {
            view_tests::click_in_body(cx, "launcher-command");
            assert!(view_tests::command_focused(cx));
            cx.update(|_, cx| crate::focus::set_click_focuses_controls(false, cx));
        }
        test_support::click(cx, FIX);
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert!(focus_in(cx, "recipe-edit-ready"));
        assert!(test_support::drawn(cx, FIX));
        assert!(!test_support::drawn(cx, "launcher-open-recipes"));

        let corrected = change(built_json("ready"));
        if same_tick {
            push_and_close_settings(cx, corrected);
        } else {
            helm.push(corrected);
            settle(cx);
            assert!(!test_support::drawn(cx, FIX));
            assert!(name_of(cx, "settings-heading").is_some());
            test_support::keys(cx, "escape");
        }
        assert_eq!(name_of(cx, "settings-heading"), None);
        assert_eq!(shown_refusal(cx), None);
        if click_focuses {
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("launcher-open-recipes"),
                "same tick: {same_tick}"
            );
        } else {
            assert!(view_tests::command_focused(cx));
        }
    }
}

/// The account can answer after the user has resumed editing. Removing the setup line must leave the caret there.
#[gpui::test]
fn a_late_account_fix_leaves_focus_in_the_command(cx: &mut TestAppContext) {
    let unset = account(false, SshKeyStatus::NotCreated);
    let (mut helm, cx) = opened(cx, &unset);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    view_tests::click_in_body(cx, "launcher-open-setup");
    answer_with(&mut helm, cx, Some(&unset), |_| false);
    assert!(focus_in(cx, "tensorlake-key"));
    test_support::keys(cx, "escape");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-open-setup"));
    view_tests::click_in_body(cx, "launcher-command");
    assert!(view_tests::command_focused(cx));
    answer_with(&mut helm, cx, Some(&usable()), |_| false);
    assert!(!test_support::drawn(cx, "launcher-open-setup"));
    assert!(view_tests::command_focused(cx));
}

/// R-9BKQW: a button that leads nowhere useful is worse than none, since the user spends a trip finding that out.
/// Specified: with an unreadable SSH key, which nothing in Settings repairs, and with a recipe that has no snapshot,
/// whose builds the launcher itself lists, a refused press shows its reason and no button.
#[gpui::test]
fn a_refusal_no_setting_fixes_has_no_button(cx: &mut TestAppContext) {
    let unreadable = SshKeyStatus::Unavailable {
        reason: "disk full".into(),
    };
    let unbuilt = recipe_json("ready", json!({ "kind": "tensorlake_ubuntu" }));
    for (account, recipe, words) in [
        (
            account(true, unreadable),
            built_json("ready"),
            "Not launched. Farhelm's local SSH key is unavailable: disk full",
        ),
        (usable(), unbuilt, "Not launched. No snapshot yet"),
    ] {
        let mut app = cx.new_app();
        let mut recipes = catalog();
        recipes.entries[1].value = recipe;
        let mut prefilled = command_draft();
        prefilled.choose_runs_on(
            RunsOn::New(ProviderKind::Tensorlake),
            Some(sandbox("ready")),
        );
        let (mut helm, cx) = window_with_more(
            &mut app,
            prefilled,
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
            vec![recipes, sandbox_place("ready", 2, false)],
        );
        answer_with(&mut helm, cx, Some(&account), |_| false);
        test_support::click(cx, "launcher-launch");
        assert_eq!(shown_refusal(cx).as_deref(), Some(words));
        assert_eq!(cx.debug_bounds(FIX), None, "{words}");
    }
}

/// R-8E0C9, R-9BKQW: Create SSH key is drawn only once the account read answers, so focus has to wait for it, and a user
/// who pressed a key meanwhile is somewhere else by then. Specified: while Settings' account read is out, focus is not
/// on the button; when it answers with no SSH key, focus moves to Create SSH key; after a Tab first, focus stays where
/// that Tab put it.
#[gpui::test]
fn the_ssh_key_button_gets_focus_once_the_account_answers(cx: &mut TestAppContext) {
    const CREATE: &str = "tensorlake-ssh-key-create";
    let keyless = account(true, SshKeyStatus::NotCreated);
    for moved_on in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx, _) = ready_to_press(
            &mut app,
            &keyless,
            built_json("ready"),
            sandbox_place("ready", 2, false),
        );
        test_support::click(cx, "launcher-launch");
        test_support::click(cx, FIX);
        let read = hold_account_read(&mut helm, cx);
        assert_eq!(
            name_of(cx, "settings-heading").as_deref(),
            Some("Tensorlake")
        );
        assert_eq!(
            cx.debug_bounds(CREATE),
            None,
            "the premise: nothing to focus yet"
        );
        if moved_on {
            test_support::keys(cx, "tab");
        }
        let before = focused_id(cx);
        helm.reply(read.id, 200, Some(serde_json::to_value(&keyless).unwrap()));
        settle(cx);
        assert!(cx.debug_bounds(CREATE).is_some(), "the button is there now");
        let expected = if moved_on {
            before
        } else {
            Some(CREATE.to_owned())
        };
        assert_eq!(focused_id(cx), expected, "moved on: {moved_on}");
    }
}

/// R-9BKQW: the refusal about missing setup details answers a press that is over, and nothing works it out again, so it
/// would stand after the user had put the recipe right. Any way into Settings counts, since the user may take the
/// button beside the snapshot builds instead. Specified: opened from either button, closing Settings takes the refusal
/// away and leaves the draft and the launcher, with focus still inside it; and pressing Launch again, with the details
/// still missing, says it again.
#[gpui::test]
fn closing_settings_drops_the_refusal_about_missing_setup_details(cx: &mut TestAppContext) {
    for way_in in [FIX, "launcher-open-recipes"] {
        let mut app = cx.new_app();
        let (mut helm, cx, before) =
            ready_to_press(&mut app, &usable(), built_json("ready"), no_places());
        test_support::click(cx, "launcher-launch");
        assert_eq!(shown_refusal(cx).as_deref(), Some(NO_DETAILS));
        test_support::click(cx, way_in);
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert_eq!(
            name_of(cx, "settings-heading").as_deref(),
            Some("Recipes"),
            "{way_in}"
        );
        test_support::keys(cx, "escape");
        answer_with(&mut helm, cx, Some(&usable()), |_| false);
        assert_eq!(shown_refusal(cx), None, "{way_in}");
        assert!(any_open(cx), "{way_in}: the launcher is still open");
        assert!(focus_in(cx, "launcher"), "{way_in}: {:?}", focused_id(cx));
        assert_eq!(draft(cx), before, "{way_in}");
        test_support::click(cx, "launcher-launch");
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some(NO_DETAILS),
            "{way_in}: nothing was fixed"
        );
    }
}

/// R-G2CDR, R-JEQ5E: "Session didn't start" tells the user to open the launcher to see why, so the reason has to be
/// there when they do, even if they look at Settings first. Specified: a quick launch prepared out of sight finds no
/// setup details after the user moved on, so it waits behind its notice; opening Settings as the gear does and closing it
/// leaves the notice; and the launcher the notice opens still shows the reason, with its button.
#[gpui::test]
fn a_launcher_behind_its_notice_keeps_the_refusal_through_settings(cx: &mut TestAppContext) {
    let account = usable();
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![catalog(), no_places()],
    );
    answer_with(&mut helm, cx, Some(&account), |_| false);
    prepare_sandbox_unseen(cx);
    test_support::keys(cx, "x");
    assert_eq!(environment_creates(&mut helm, cx, &account), []);
    let waits = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            notices::waiting_launch(cx)
                .is_some_and(|launch| launch.reason == notices::WaitingReason::Refused)
        })
    };
    assert!(
        waits(cx) && !any_open(cx),
        "the premise: it waits behind its notice"
    );

    // This window draws the launcher alone, without the gear.
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        let opener = cx.focus_handle();
        assert!(crate::settings::open(&opener, &mark, window, cx).is_some());
    });
    answer_with(&mut helm, cx, Some(&account), |_| false);
    assert!(name_of(cx, "settings-heading").is_some(), "the premise");
    test_support::keys(cx, "escape");
    answer_with(&mut helm, cx, Some(&account), |_| false);
    assert!(waits(cx), "the notice still offers the launcher");

    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert_eq!(shown_refusal(cx).as_deref(), Some(NO_DETAILS));
    assert_eq!(name_of(cx, FIX).as_deref(), Some("Open Settings → Recipes"));
}

/// R-E3V4R: the refusal is drawn below the footer, so its button has to come after the footer's in the Tab order, or a
/// keyboard user would jump past it and back. Specified: with a refusal that has a button, Tab from Launch, the last
/// footer action, reaches the button next, and Shift+Tab returns to Launch. The messages are no stop of their own then
/// (R-A06TZ): Tab from the button wraps to the command field.
#[gpui::test]
fn tab_reaches_a_refusals_button_after_the_footer(cx: &mut TestAppContext) {
    let keyless = account(true, SshKeyStatus::NotCreated);
    let (_helm, cx, _) = ready_to_press(
        cx,
        &keyless,
        built_json("ready"),
        sandbox_place("ready", 2, false),
    );
    test_support::click(cx, "launcher-launch");
    assert!(
        test_support::bounds(cx, FIX).top() >= test_support::bounds(cx, "launcher-launch").bottom(),
        "the premise: the button is below the footer"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-launch"),
        "the premise: the click focused Launch"
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some(FIX));
    test_support::keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-launch"));
    test_support::keys(cx, "tab tab");
    assert!(
        super::view_tests::search_focused(cx),
        "no stop after the button, but {:?}",
        focused_id(cx)
    );
}

/// R-9BKQW, R-DHHS2: the setup line's button says which page it opens, and while a key is missing the user should not
/// have to look for the control on it. Specified: with no SSH key it lands on Create SSH key; with an unreadable SSH
/// key, and while the line only reminds the user to register the key, it opens the Tensorlake page and leaves focus on
/// the dialog. (`recipe_build_tests` covers a missing API key.)
#[gpui::test]
fn the_setup_lines_button_lands_on_a_missing_key_only(cx: &mut TestAppContext) {
    const CREATE: &str = "tensorlake-ssh-key-create";
    let unreadable = SshKeyStatus::Unavailable {
        reason: "disk full".into(),
    };
    for (account, names, control) in [
        (
            account(true, SshKeyStatus::NotCreated),
            &["plain", "ready"][..],
            Some(CREATE),
        ),
        (account(true, unreadable), &["plain", "ready"], None),
        (usable(), &["plain"], None),
    ] {
        let mut app = cx.new_app();
        let mut recipes = catalog();
        recipes.meta = meta(names);
        recipes
            .entries
            .retain(|entry| names.contains(&entry.key.as_str()));
        let (mut helm, cx) = window_with_more(
            &mut app,
            command_draft(),
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
            vec![recipes],
        );
        answer_with(&mut helm, cx, Some(&account), |_| false);
        pick_host_menu_row(cx, "launcher-host-option-New sandbox");
        test_support::click(cx, "launcher-open-setup");
        answer_with(&mut helm, cx, Some(&account), |_| false);
        assert_eq!(
            name_of(cx, "settings-heading").as_deref(),
            Some("Tensorlake")
        );
        let at = focused_id(cx);
        match control {
            Some(control) => assert_eq!(at.as_deref(), Some(control)),
            None => assert!(
                !focus_in(cx, "settings-body"),
                "{account:?}: focus is on {at:?}"
            ),
        }
    }
}

// ---- The extra wait to prepare a snapshot ---------------------------------------------------------------------------

/// Why the helm prepares a snapshot, as its step says it (`environment::tensorlake_creation::PREPARATION_EXPLANATION`).
const EXPLANATION: &str = "Farhelm prepares a snapshot on first use, after a rebuild or Farhelm update, or when the \
                           prepared snapshot is more than 24 hours old.";

/// The run of a sandbox launch at one running `step`, on a host the pushed fleet does not list.
fn sandbox_run(step: &str, name: &str, explanation: Option<&str>, message: Option<&str>) -> Value {
    json!({
        "host_id": NEW_HOST,
        "run_id": RUN,
        "operation": "add",
        "status": "running",
        "steps": [{
            "step": step,
            "name": name,
            "paths": [],
            "explanation": explanation,
            "status": "running",
            "message": message,
        }],
        "message": null,
        "outcome_unknown": false,
    })
}

/// A sandbox launch the helm accepted, whose run is preparing the snapshot, two seconds after the press.
fn preparing(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = opened(cx, &skipping);
    let sent = press_in_new_sandbox(&mut helm, cx, &skipping);
    let (create, _) = the_create(&sent);
    push_run(
        &mut helm,
        cx,
        sandbox_run(
            "prepare-snapshot",
            "Preparing ready for sessions…",
            Some(EXPLANATION),
            Some("Preparing snapshot: installing\u{202e}Farhelm (step 2 of 4)"),
        ),
    );
    helm.reply(
        create.id,
        202,
        Some(json!({ "host_id": NEW_HOST, "run_id": RUN })),
    );
    settle(cx);
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    (helm, cx)
}

/// Cleanup can fail after the sandbox itself is gone. Even then the lost session-create answer and
/// the snapshot failure both matter. A user who moves on hears the same complete warning as one
/// who waits, and opening the notice restores the draft without repeating the launch (R-0NTQR).
#[gpui::test]
fn a_sandbox_cleanup_warning_survives_switching_away(cx: &mut TestAppContext) {
    const WORDS: &str = "The session may have started. Check Hosts before deleting anything or launching again. \
        Cleaning up sandbox farhelm-sess-a failed: Farhelm terminated sandbox farhelm-sess-a but could not delete \
        its snapshot snap-1: Tensorlake answered HTTP 503: snapshot busy. To finish, use Delete sandbox in Hosts. \
        The host didn't confirm the launch: the supervisor connection closed after the request was sent";
    for moved in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = preparing(&mut app);
        assert!(name_of(cx, "launch-progress").is_some());
        if moved {
            test_support::keys(cx, "x");
        }
        let mut failed = sandbox_run("launch", "Starting session…", None, Some(WORDS));
        failed["steps"][0]["status"] = json!("failed");
        failed["status"] = json!("failed");
        failed["message"] = json!(WORDS);
        failed["outcome_unknown"] = json!(true);
        push_run(&mut helm, cx, failed);
        assert_eq!(name_of(cx, "launch-progress"), None);
        if moved {
            assert!(!any_open(cx));
            let posted = cx.update(|_, cx| notices::posted_with_sequence(cx));
            let [(sequence, _)] = posted.as_slice() else {
                panic!("one notice")
            };
            assert_eq!(
                test_support::announced(cx, &format!("notice-words-{sequence}")),
                Some((WORDS.to_owned(), Live::Polite))
            );
            test_support::click(cx, "notice-open-launcher-EnvironmentLaunchUnknown");
        }
        assert!(cx.update(|_, cx| notices::posted(cx)).is_empty());
        assert_eq!(draft(cx).target, Some(sandbox("ready")));
        assert_eq!(shown_refusal(cx).as_deref(), Some(WORDS));
        assert!(environment_creates(&mut helm, cx, &usable()).is_empty());
    }
}

/// Preparing takes about a minute and follows a build the user may have just waited for, so the launch must say what it
/// is doing and why, although a sandbox has no host to name (R-E733N, R-XVXMX). Specified: with a run on a host the
/// fleet does not list, the pill's status is the step and its explanation. The step's message shows beside it, with a
/// direction override escaped, as a label and not a status, and a new message leaves the status's name alone. The step
/// and the explanation are each announced politely, the message is not, and a new one announces neither again. The next
/// step takes the explanation and message away and starts the seconds over.
#[gpui::test]
fn the_pill_explains_a_sandboxs_preparation(cx: &mut TestAppContext) {
    let (mut helm, cx) = preparing(cx);
    let listed = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let collections = store.read(cx).collections();
        let key = farhelm_proto::ui_channel::HostView::key(NEW_HOST);
        collections
            .get::<farhelm_proto::ui_channel::HostView>(&key)
            .is_some()
    });
    assert!(!listed, "the premise: the run's host is not in the fleet");
    let status = Some(format!("Preparing ready for sessions… {EXPLANATION}"));
    assert_eq!(name_of(cx, "launch-progress"), status);
    assert!(is_status(cx, "launch-progress"));
    assert_eq!(
        name_of(cx, "launch-progress-message"),
        Some(farhelm_proto::text::escaped(
            "Preparing snapshot: installing\u{202e}Farhelm (step 2 of 4)"
        ))
    );
    let said = |cx: &mut VisualTestContext| {
        ["label", "explanation", "message"]
            .map(|part| test_support::announced(cx, &format!("launch-progress-{part}")))
    };
    let polite = |words: &str| Some((words.to_owned(), Live::Polite));
    let step = polite("Preparing ready for sessions…");
    let first = [step, polite(EXPLANATION), None];
    assert_eq!(said(cx), first);
    let why = test_support::accessible_node(cx, "launch-progress-explanation");
    let seconds = |cx: &mut VisualTestContext, words: &str| {
        painted(&test_support::frame(cx))
            .iter()
            .any(|line| line == words)
    };
    assert!(seconds(cx, "2 s"));

    push_run(
        &mut helm,
        cx,
        sandbox_run(
            "prepare-snapshot",
            "Preparing ready for sessions…",
            Some(EXPLANATION),
            Some("Preparing snapshot: checking the result (step 3 of 4)"),
        ),
    );
    assert_eq!(name_of(cx, "launch-progress"), status);
    assert_eq!(said(cx), first, "a new message");
    let same = test_support::accessible_node(cx, "launch-progress-explanation");
    assert_eq!(
        same, why,
        "the same words again on a new element would be read out again"
    );
    assert_eq!(
        name_of(cx, "launch-progress-message").as_deref(),
        Some("Preparing snapshot: checking the result (step 3 of 4)")
    );
    test_support::advance(cx, std::time::Duration::from_secs(3));
    assert!(seconds(cx, "5 s"));

    push_run(
        &mut helm,
        cx,
        sandbox_run("create-sandbox", "Creating a ready sandbox…", None, None),
    );
    assert_eq!(
        name_of(cx, "launch-progress").as_deref(),
        Some("Creating a ready sandbox…")
    );
    assert_eq!(said(cx), [polite("Creating a ready sandbox…"), None, None]);
    assert_eq!(name_of(cx, "launch-progress-message"), None);
    assert!(seconds(cx, "0 s"));
}

/// The explanation is longer than one line of the pill, and a clipped reason is no reason. Specified, with the real
/// fonts, in the default and the smallest window: the status and the message are drawn whole inside the window, the
/// explanation on more than one line, and the seconds beside them.
#[test]
fn the_pill_wraps_a_preparations_reason_instead_of_clipping_it() {
    super::view_tests::with_real_text_system(|cx| {
        let (_helm, cx) = preparing(cx);
        for size in [None, Some(crate::bootstrap::MIN_WINDOW_SIZE)] {
            if let Some(size) = size {
                cx.simulate_resize(size);
                settle(cx);
            }
            let window = cx.update(|window, _| window.viewport_size());
            let nodes = test_support::frame(cx);
            for id in [
                "launch-progress-pill",
                "launch-progress",
                "launch-progress-message",
            ] {
                let node = nodes
                    .iter()
                    .find(|node| node.element_id.as_deref() == Some(id))
                    .unwrap_or_else(|| panic!("{id} is drawn"));
                assert_eq!(node.visible_bounds, node.bounds, "{id} in {window:?}");
                assert!(
                    node.bounds.left() >= gpui::px(0.) && node.bounds.right() <= window.width,
                    "{id} is inside {window:?}: {:?}",
                    node.bounds
                );
            }
            let lines = painted(&nodes);
            // Without the isolate around the whole reason, which opens on its first line and closes on its last.
            let reason: Vec<&str> = lines
                .iter()
                .map(|line| line.trim_matches([' ', '\u{2066}', '\u{2069}']))
                .filter(|line| !line.is_empty() && EXPLANATION.contains(line))
                .collect();
            assert!(reason.len() > 1, "the reason wraps: {lines:?}");
            assert!(
                lines.iter().any(|line| line.contains("24 hours old.")),
                "the reason's end is drawn: {lines:?}"
            );
            assert!(lines.iter().any(|line| line == "2 s"), "{lines:?}");
        }
    });
}

/// A message cut without a sign reads as the whole message, so the user may act on half a sentence (R-E733N). Specified,
/// with the real fonts: a message longer than the pill's two lines is painted ending in an ellipsis, and its accessible
/// name still has all of it.
#[test]
fn a_long_message_in_the_pill_ends_in_an_ellipsis() {
    super::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx) = preparing(cx);
        let long = "installing another package and checking what it needs ".repeat(8);
        push_run(
            &mut helm,
            cx,
            sandbox_run(
                "prepare-snapshot",
                "Preparing ready for sessions…",
                Some(EXPLANATION),
                Some(long.trim()),
            ),
        );
        assert_eq!(
            name_of(cx, "launch-progress-message").as_deref(),
            Some(long.trim())
        );
        let lines = super::view_tests::painted_under(cx, "launch-progress-message");
        assert!(
            lines.last().is_some_and(|line| line.ends_with('…')),
            "the cut shows: {lines:?}"
        );
        assert!(
            !lines.concat().contains(long.trim()),
            "the premise: the message is cut: {lines:?}"
        );
    });
}

/// The wait and its cost must be known before the press, even when the user has turned the creation question off.
/// Specified: New sandbox on a recipe whose proposal expects a preparation says that it may take about a minute, that
/// it bills, and why. The note goes when a new proposal no longer expects one, and on an existing host.
#[gpui::test]
fn new_sandbox_says_when_a_launch_may_prepare_first(cx: &mut TestAppContext) {
    const NOTE: &str = "launcher-preparation-notice";
    let mut skipping = usable();
    skipping.create_without_asking = true;
    let (mut helm, cx) = opened(cx, &skipping);
    assert_eq!(name_of(cx, NOTE), None, "nothing to say on a host");
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    let note = name_of(cx, NOTE).expect("the proposal expects a preparation");
    for part in [
        "may first prepare",
        "about a minute",
        "billed",
        "first use",
        "rebuild or Farhelm update",
        "24 hours",
    ] {
        assert!(note.contains(part), "{part:?} in {note}");
    }
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert_eq!(name_of(cx, NOTE), None);
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert!(
        name_of(cx, NOTE).is_some(),
        "the premise: the note is back before the new proposal"
    );
    refresh_proposal(&mut helm, 2, true);
    settle(cx);
    assert_eq!(name_of(cx, NOTE), None, "already prepared");
}

/// Only a provider with a preparation of its own explains one here, and only for a recipe that could launch. A
/// container's first launch has its own note, an unbuilt recipe is offered a build instead, and beside any other refusal
/// (a missing SSH key, say) a warning about billing would be about a launch that cannot happen.
#[test]
fn the_preparation_notice_is_for_a_built_sandbox_recipe() {
    use farhelm_proto::ui_channel::KeyedEntry;
    let KeyedEntry { value, .. } = sandbox_place("ready", 2, false).entries.remove(0);
    let place: farhelm_proto::RecipePlaceView = serde_json::from_value(value).unwrap();
    let mut proposal = place.creation[0].clone();
    assert!(proposal.needs_prepare && !proposal.needs_build);
    let says = |provider, proposal: &_| {
        crate::environment_ui::ProviderUi(provider)
            .preparation_notice(proposal)
            .is_some()
    };
    assert!(says(ProviderKind::Tensorlake, &proposal));
    assert!(!says(ProviderKind::Podman, &proposal));
    proposal.unavailable_reason = Some("no key".into());
    assert!(!says(ProviderKind::Tensorlake, &proposal));
    proposal.unavailable_reason = None;
    proposal.needs_build = true;
    assert!(!says(ProviderKind::Tensorlake, &proposal));
}
