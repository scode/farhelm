//! Set up a second conversation on the same ACP connection (R-BWGME).
//!
//! The run still owns the old conversation. Only a reply can advance
//! setup or settle what Restart will carry. An update can change what
//! viewers will see, or give us reason to check Guarded again. Neither
//! can publish a partial switch. The runtime checkpoints the completed
//! switch before showing it, just as it does for Codex.

use super::*;

const TOO_LARGE: &str = "the new conversation's settings are too large";
const NOT_GUARDED: &str = "Farhelm could not confirm Guarded permissions for the new conversation";
pub(super) const CONTINUES: &str = "This conversation continues.";

/// One per setup step (mode, model, effort). A model the effort
/// reply loses still has its warning available because that carry
/// succeeded. Allow three more if repeating the mode resets both
/// other choices, and one each for cancelled permissions, cancelled
/// forms, malformed forms and unusable request IDs.
const MAX_WARNINGS: usize = 3 + 3 + 4;

/// A bounded prefix is enough for display but can miss an answer
/// or the only way to carry a choice (R-A6JEC, R-PS4ZX). Derive the
/// exceptions from the outstanding RPC and the saved setup on every
/// listing, including after adoption. No extra state is checkpointed.
pub(super) struct MenuTargets {
    wanted: SavedChoices,
    request: Option<(ConfigCategory, String)>,
}

impl MenuTargets {
    /// The repeat has no remaining steps. It compares the choices
    /// the earlier replies confirmed. Otherwise each pending choice
    /// takes precedence over the agent's previous default.
    fn for_request(settings: &ConversationSettings, position: Option<usize>, value: &str) -> Self {
        let prior = |category| {
            settings
                .first_stated(category)
                .map(|i| settings.config_options[i].current.clone())
        };
        let mut wanted = SavedChoices {
            model: prior(ConfigCategory::Model),
            effort: prior(ConfigCategory::Effort),
        };
        let mut remember = |category, value: &str| match category {
            ConfigCategory::Model => wanted.model = Some(value.to_owned()),
            ConfigCategory::Effort => wanted.effort = Some(value.to_owned()),
            ConfigCategory::Other => {}
        };
        for step in &settings.startup {
            if let StartupStep::Carry { setting, value, .. } = step {
                remember(setting.category(), value);
            }
        }
        let request = position.map(|i| {
            let option = &settings.config_options[i];
            remember(option.category, value);
            (option.category, option.id.clone())
        });
        Self { wanted, request }
    }

    /// Only the two choices that survive a clear can claim a slot
    /// outside the ordinary prefix on the strength of a saved ID.
    fn wanted(&self, category: ConfigCategory) -> Option<&str> {
        match category {
            ConfigCategory::Model => self.wanted.model.as_deref(),
            ConfigCategory::Effort => self.wanted.effort.as_deref(),
            ConfigCategory::Other => None,
        }
    }

    /// Keep the labels for the reported and requested IDs, including
    /// a requested choice offered only in a late group. Once both are
    /// present the rest of a full list cannot affect the decision.
    pub(super) fn choices(
        &self,
        category: ConfigCategory,
        option: &Value,
        mut current: Option<&str>,
    ) -> Vec<ConfigChoice> {
        let mut wanted = self.wanted(category);
        let mut kept = Vec::new();
        for_each_select_option(option.get("options"), &mut |id, name, _| {
            let needed = wanted == Some(id) || current == Some(id);
            if wanted == Some(id) {
                wanted = None;
            }
            if current == Some(id) {
                current = None;
            }
            keep_entry(&mut kept, needed, || ConfigChoice {
                id: id.to_owned(),
                name: clamp_label(name),
            });
            kept.len() < MAX_KEPT_LIST || wanted.is_some() || current.is_some()
        });
        kept.into_iter().map(|(entry, _)| entry).collect()
    }

    /// The first control may have no current value. Keep it for
    /// warnings and keep the first stated one for display and Restart.
    /// Dispatch also needs the first that offers the carried ID and
    /// the first that reports it. Also keep the addressed control
    /// and, if an empty answer shares its ID, the first usable answer.
    pub(super) fn controls(
        &self,
        parsed: impl Iterator<Item = (ConfigOption, bool)>,
    ) -> Vec<(ConfigOption, bool)> {
        let mut kept = Vec::new();
        let mut model = [false; 4];
        let mut effort = [false; 4];
        let mut request = self.request.as_ref();
        let mut seen_request = false;
        for (option, unstated) in parsed {
            let mut needed = false;
            if request
                .is_some_and(|(category, id)| *category == option.category && *id == option.id)
            {
                needed = !seen_request;
                seen_request = true;
                if self
                    .wanted(option.category)
                    .is_some_and(|value| answers(&option, unstated, value))
                {
                    needed = true;
                    request = None;
                }
            }
            let seen = match option.category {
                ConfigCategory::Model => Some(&mut model),
                ConfigCategory::Effort => Some(&mut effort),
                ConfigCategory::Other => None,
            };
            if let Some([first, stated, offered, current]) = seen {
                needed |= !*first || (!unstated && !*stated);
                *first = true;
                *stated |= !unstated;
                if let Some(id) = self.wanted(option.category) {
                    if !*offered && option.choices.iter().any(|choice| choice.id == id) {
                        needed = true;
                        *offered = true;
                    }
                    if !*current && !unstated && option.current == id {
                        needed = true;
                        *current = true;
                    }
                }
            }
            keep_entry(&mut kept, needed, || (option, unstated));
        }
        kept.into_iter().map(|(entry, _)| entry).collect()
    }
}

/// Preserve order, displacing the last unrelated entry only when
/// necessary. At most ten controls or two choices can be needed.
/// Repeated IDs never force repeated eviction or unbounded storage.
fn keep_entry<T>(kept: &mut Vec<(T, bool)>, needed: bool, entry: impl FnOnce() -> T) {
    if kept.len() == MAX_KEPT_LIST {
        if !needed {
            return;
        }
        let index = kept
            .iter()
            .rposition(|(_, protected)| !protected)
            .expect("setup needs fewer than the menu limit");
        kept.remove(index);
    }
    kept.push((entry(), needed));
}

/// An omitted current value confirms a request only when the control
/// still offers that exact ID. Use the same test when bounding the
/// menu and when choosing among controls with the same ID.
fn answers(option: &ConfigOption, unstated: bool, value: &str) -> bool {
    !unstated || option.choices.iter().any(|choice| choice.id == value)
}

/// Format 20. The opening request's ID is also the viewer's stop
/// target, even after a different request has taken its place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Clear {
    pub(super) id: u64,
    candidate: Option<Candidate>,
    /// Diagnostics alone. Losing these on adoption can repeat a debug
    /// log, but never spends one of the run's compatibility notices.
    #[serde(skip)]
    pub(super) seen: Vec<String>,
}

impl Clear {
    /// Allocate the stop target before dispatch. Until the reply
    /// arrives only the run's conversation can receive updates.
    pub(super) fn opening(id: u64) -> Self {
        Self {
            id,
            candidate: None,
            seen: Vec::new(),
        }
    }
}

/// An opened conversation that has never taken a prompt. Dropping
/// it must leave no trace in the run's permission evidence or menus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Candidate {
    session_id: String,
    /// None means unreadable, including on a second adoption.
    #[serde(default, deserialize_with = "tolerant")]
    settings: Option<ConversationSettings>,
    /// A missing update and one we cannot read have different safety
    /// implications. Restore folds Some(None) into unreadable settings
    /// before a second save can encode it as null.
    #[serde(deserialize_with = "read_update")]
    update: Option<Option<ConversationSettings>>,
    /// Without a listing the options came from the old conversation.
    /// Only bare successes establish values we can keep from them.
    listed: bool,
    /// Carried choices established in the current menu. With a
    /// borrowed menu only a bare success confirms a position. With
    /// a listing, remember a successful model carry while effort is
    /// out so its reply can't silently replace that model. A default
    /// the previous conversation never asked to carry doesn't count.
    confirmed_options: Vec<usize>,
    /// Omitted when the option ID already identifies the first match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending_position: Option<usize>,
    #[serde(default, deserialize_with = "tolerant")]
    commands: Vec<CommandInfo>,
    warnings: Vec<String>,
    /// The last asking mode a reply confirmed. Once in doubt, only a
    /// successful repeat of the request settles the question (R-3CZP5).
    confirmed_mode: Option<String>,
    doubt: bool,
    repeating: bool,
    observed: bool,
    switched: bool,
    tool_state_lost: Option<ToolStateLoss>,
}

/// A null means there's no later menu to show. Any other value was
/// intended to replace the reply's menu and has to pass its checks.
fn read_update<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<Option<ConversationSettings>>, D::Error> {
    let value = Value::deserialize(d)?;
    Ok((!value.is_null()).then(|| serde_json::from_value(value).ok()))
}

/// Save the labels while we still have the old menu. A later setup
/// reply can replace a control or withdraw a choice entirely.
struct ConfirmedChoice {
    setting: Carried,
    value: String,
    label: String,
}

impl ConversationSettings {
    /// Find the control that will be active once commit drops the
    /// display defaults. A bare success or a matching offer in a
    /// setting reply can establish a value before then.
    pub(super) fn first_stated(&self, category: ConfigCategory) -> Option<usize> {
        self.config_options
            .iter()
            .enumerate()
            .position(|(index, option)| {
                option.category == category && !self.unstated.contains(&index)
            })
    }

    /// Repeating the mode can reset both current settings. An effort
    /// reply can undo a successful model carry, even if only a bare
    /// success established it in a borrowed menu. Other settings
    /// haven't had their turn yet when the first mode or model is set.
    fn confirmed_choices(
        &self,
        adapter: &'static dyn AcpAdapter,
        repeating: bool,
        confirmed: &[usize],
    ) -> Vec<ConfirmedChoice> {
        [Carried::Model, Carried::Effort]
            .into_iter()
            .filter_map(|setting| {
                let index = if repeating {
                    self.first_stated(setting.category())?
                } else {
                    confirmed
                        .iter()
                        .copied()
                        .find(|&i| self.config_options[i].category == setting.category())?
                };
                let option = &self.config_options[index];
                let menu = self.request_menu(adapter, Some(index));
                Some(ConfirmedChoice {
                    setting,
                    value: option.current.clone(),
                    label: menu.setting_choice_label(Some(&option.id), &option.current),
                })
            })
            .collect()
    }

    /// An ordinary carry targets a particular control in its category.
    /// A later request didn't address that control, so it follows the
    /// active one in the category even if the agent renamed it. Use
    /// positions throughout, since looking up the ID again can find
    /// an unrelated control.
    ///
    /// On a later reply an explicit report takes precedence over inference.
    /// If no control reports a value, the first offering the prior ID
    /// can confirm it. If none offers it, the presence of a control
    /// still distinguishes an omitted value from a missing setting.
    pub(super) fn check_candidate_choice(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        category: ConfigCategory,
        (requested_id, value): (Option<&str>, &str),
        label: &str,
        requested_label: String,
    ) -> Option<String> {
        let selected = self.answer_position(category, requested_id, value);
        if let Some(index) = selected
            && self.unstated.contains(&index)
            && answers(&self.config_options[index], true, value)
        {
            value.clone_into(&mut self.config_options[index].current);
            self.unstated.retain(|&i| i != index);
        }
        self.choice_warning(adapter, category, (selected, value), label, requested_label)
    }

    /// Prefer an answer to an empty control with the same ID. Keep
    /// the first empty one if it is all we have, for the warning.
    fn answer_position(
        &self,
        category: ConfigCategory,
        id: Option<&str>,
        value: &str,
    ) -> Option<usize> {
        if id.is_none()
            && let Some(active) = self.first_stated(category)
        {
            return Some(active);
        }
        let mut options = self
            .config_options
            .iter()
            .enumerate()
            .filter(|(_, option)| {
                option.category == category && id.is_none_or(|id| option.id == id)
            });
        options
            .clone()
            .find(|(index, option)| answers(option, self.unstated.contains(index), value))
            .or_else(|| options.next())
            .map(|(index, _)| index)
    }

    /// A later control can accept or refuse a change and leave a
    /// different value active. Name that fallback from the same entry
    /// Restart will save. Otherwise still warn if the addressed control
    /// disappeared or refused the request.
    fn choice_warning(
        &self,
        adapter: &'static dyn AcpAdapter,
        category: ConfigCategory,
        (selected, value): (Option<usize>, &str),
        label: &str,
        requested_label: String,
    ) -> Option<String> {
        let reported = self
            .first_stated(category)
            .filter(|&index| self.config_options[index].current != value)
            .or(selected);
        let answer = match reported {
            None => ReportedSetting::Missing,
            Some(index) if self.unstated.contains(&index) => ReportedSetting::Unstated,
            Some(index) => ReportedSetting::Current(self.config_options[index].current.clone()),
        };
        let menu = self.request_menu(adapter, reported);
        let option_id = reported.map(|i| self.config_options[i].id.as_str());
        menu.setting_warning((option_id, value, true), label, requested_label, answer)
    }

    /// Only setup needs controls with no established current value.
    /// Keep them until the last reply in case a bare success supplies
    /// the missing value. Neither viewers nor Restart get a guess.
    fn omit_unstated(&mut self) {
        for index in self.unstated.drain(..).rev() {
            self.config_options.remove(index);
        }
    }
}

impl Candidate {
    /// Budget the agent-controlled data together (R-PS4ZX). Check
    /// after any growth, including on the final reply. Text chunks
    /// and tool activity don't change these fields.
    fn fits(&self) -> bool {
        serde_json::to_vec(&(&self.settings, &self.update, &self.commands, &self.warnings))
            .is_ok_and(|bytes| bytes.len() <= 2 * 1024 * 1024)
    }

    /// A listing replaces even the newest update. Use that update
    /// for the mode transition, though. Switching back into an
    /// unrestricted opening mode counts, repeating it doesn't.
    fn listing(&mut self, adapter: &'static dyn AcpAdapter, guarded: bool, report: SettingsReport) {
        let settings = self
            .settings
            .as_ref()
            .expect("only a readable candidate takes a listing");
        self.listed = true;
        self.confirmed_options.clear();
        self.observed |= report.observed;
        self.switched |= match self.update.take().flatten() {
            Some(previous) => report.observed && previous.current_mode != settings.current_mode,
            None => report.switched,
        };
        if guarded {
            if settings.menu(adapter).current_mode_is_guarded() {
                self.confirmed_mode.clone_from(&settings.current_mode);
            } else if self.confirmed_mode.is_some() {
                self.doubt = true;
            }
        }
    }

    /// If a later request reset an already confirmed choice, tell the
    /// user and save the agent's pair. Trying to fix the choice could
    /// undo the later request.
    fn compare_choices(
        &mut self,
        adapter: &'static dyn AcpAdapter,
        before: Vec<ConfirmedChoice>,
        saved: bool,
    ) {
        let settings = self
            .settings
            .as_mut()
            .expect("only a readable candidate takes a listing");
        for previous in before {
            if let Some(warning) = settings.check_candidate_choice(
                adapter,
                previous.setting.category(),
                (None, &previous.value),
                previous.setting.noun(),
                previous.label,
            ) {
                self.warnings.push(warning);
                settings.config_fallback |= saved;
            }
        }
    }
}

impl AcpDriver {
    /// The opening's ID was checked independently of the old one.
    /// In particular an old, unsendable ID doesn't prevent recovery.
    pub(super) fn prepare_candidate(
        &mut self,
        session_id: String,
        pair: SavedChoices,
        options: Option<&[Value]>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let mut settings = ConversationSettings::default();
        if options.is_none() {
            settings.modes.clone_from(&self.state.meta.modes);
            settings
                .config_options
                .clone_from(&self.state.meta.config_options);
        }
        let targets = MenuTargets {
            wanted: pair.clone(),
            request: None,
        };
        settings.apply_opening_config(self.adapter, options, Some(&targets), plan.guarded);
        let menu = settings.menu(self.adapter);
        let observed = menu.current_mode_is_unrestricted();
        let mut confirmed_mode = None;
        if plan.guarded {
            if menu.current_mode_is_guarded() {
                confirmed_mode.clone_from(&settings.current_mode);
            }
            match menu.guarded_step() {
                Ok(step) => settings.startup.extend(step),
                Err(why) => {
                    return self.keep_conversation(
                        &format!("{NOT_GUARDED} because {why}"),
                        now_ms,
                        out,
                    );
                }
            }
        }
        settings.startup.extend(pair.steps(options.is_none()));
        self.advance_candidate(
            Candidate {
                session_id,
                settings: Some(settings),
                update: None,
                listed: options.is_some(),
                confirmed_options: Vec::new(),
                pending_position: None,
                commands: Vec::new(),
                warnings: Vec::new(),
                confirmed_mode,
                doubt: false,
                repeating: false,
                observed,
                switched: false,
                tool_state_lost: None,
            },
            None,
            plan,
            now_ms,
            out,
        );
    }

    /// A refused first mode switch can leave an asking opening intact.
    /// A refusal of the repeat leaves a contradiction unresolved. No
    /// other step can settle it, even if it listed an asking mode.
    pub(super) fn candidate_reply(
        &mut self,
        option_id: &str,
        value: &str,
        result: Result<Value, String>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let mut candidate = self
            .state
            .clear
            .as_mut()
            .and_then(|clear| clear.candidate.take())
            .expect("only an opened candidate has a pending background setup request");
        let settings = candidate
            .settings
            .as_mut()
            .expect("on_response defers unreadable candidates");
        let position = candidate.pending_position.take().or_else(|| {
            settings
                .config_options
                .iter()
                .position(|option| option.id == option_id)
        });
        let explicit = settings
            .request_menu(self.adapter, position)
            .model_or_effort(option_id);
        let before = if candidate.repeating || explicit == Some(Carried::Effort) {
            settings.confirmed_choices(
                self.adapter,
                candidate.repeating,
                &candidate.confirmed_options,
            )
        } else {
            Vec::new()
        };
        let change = ConfigChange {
            option_id,
            position,
            targets: Some(MenuTargets::for_request(settings, position, value)),
            value,
            startup: true,
            clearing: true,
            superseded: false,
            explicit,
            requested_mode: None,
        };
        let saved = self.state.persisted_overrides.is_some();
        let mut reply = settings.config_reply(self.adapter, plan, SetupGuard::None, change, result);
        // With no listing, the other controls belong to the old
        // conversation. Only the position just set will survive commit.
        if reply.bare
            && candidate.listed
            && let Some(index) = position
        {
            let requested = settings.request_menu(self.adapter, position);
            reply.warning = settings.choice_warning(
                self.adapter,
                settings.config_options[index].category,
                (position, value),
                &requested.setting_label(option_id),
                requested.setting_choice_label(Some(option_id), value),
            );
            reply.accepted = reply.warning.is_none();
        }
        if settings
            .setup_reply(self.adapter, option_id, &reply, saved)
            .is_err()
            || (candidate.repeating && !reply.listed)
        {
            return self.keep_conversation(NOT_GUARDED, now_ms, out);
        }
        candidate.warnings.extend(reply.warning);
        if reply.listed {
            candidate.listing(self.adapter, plan.guarded, reply.report);
            candidate.compare_choices(self.adapter, before, saved);
            if candidate.repeating {
                candidate.doubt = false;
            }
        } else if reply.bare
            && let Some(position) = position
        {
            if !candidate.listed {
                candidate.confirmed_options.push(position);
            }
            if let Some(Some(update)) = &mut candidate.update {
                // Updates have their own order. Match the category as
                // well as the ID to avoid overwriting another control.
                let category = settings.config_options[position].category;
                if let Some(index) = update.answer_position(category, Some(option_id), value) {
                    update.set_current(option_id, value, Some(index));
                }
            }
        }
        let accepted_model = (explicit == Some(Carried::Model) && reply.accepted).then_some(value);
        self.advance_candidate(candidate, accepted_model, plan, now_ms, out);
    }

    /// Resolve carried choices against replies only, one step at a
    /// time. Nothing can interleave between the last confirmation
    /// and the switch, even when the last step needed no request.
    fn advance_candidate(
        &mut self,
        mut candidate: Candidate,
        accepted_model: Option<&str>,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let settings = candidate
            .settings
            .as_mut()
            .expect("only a readable candidate advances");
        // The model can be settled by the preceding request or by
        // the opening or mode reply already reporting the wanted ID.
        // Capture its position before next_step consumes a matching
        // carry without sending anything. Never trust a borrowed menu.
        let model = accepted_model.or_else(|| match settings.startup.front() {
            Some(StartupStep::Carry {
                setting: Carried::Model,
                value,
                unknown: false,
            }) => Some(value.as_str()),
            _ => None,
        });
        let carried_model = settings
            .first_stated(ConfigCategory::Model)
            .filter(|&i| Some(settings.config_options[i].current.as_str()) == model);
        let step = settings.next_step(
            plan,
            SetupKind::Candidate,
            self.state.persisted_overrides.is_some(),
            |text| candidate.warnings.push(text),
        );
        let send = match step {
            NextStep::Config(option, value, position) => {
                if candidate.listed
                    && let Some(index) = carried_model
                    && position.is_some_and(|i| {
                        settings.config_options[i].category == ConfigCategory::Effort
                    })
                {
                    candidate.confirmed_options.push(index);
                }
                candidate.pending_position = position.filter(|&index| {
                    settings.config_options[..index]
                        .iter()
                        .any(|earlier| earlier.id == option)
                });
                Some((option, value))
            }
            NextStep::Ready(None) if plan.guarded && candidate.doubt => {
                candidate.confirmed_options.clear();
                let Some((option, value)) = self
                    .adapter
                    .mode_config_option_id()
                    .zip(candidate.confirmed_mode.clone())
                else {
                    return self.keep_conversation(NOT_GUARDED, now_ms, out);
                };
                candidate.repeating = true;
                Some((option.to_string(), value))
            }
            NextStep::Ready(None) => None,
            NextStep::Ready(Some(_)) | NextStep::LegacyMode(_) => {
                unreachable!("launch step in a clear")
            }
        };
        if !candidate.fits() {
            return self.keep_conversation(TOO_LARGE, now_ms, out);
        }
        if let Some((option, value)) = send {
            let id = Value::String(candidate.session_id.clone());
            self.state
                .clear
                .as_mut()
                .expect("the clear stays pending throughout setup")
                .candidate = Some(candidate);
            self.send_set_config(Some(id), option, value, out);
        } else if plan.guarded
            && !candidate
                .settings
                .as_ref()
                .expect("only a readable candidate advances")
                .menu(self.adapter)
                .current_mode_is_guarded()
        {
            self.keep_conversation(NOT_GUARDED, now_ms, out);
        } else {
            self.commit_clear(candidate, plan, now_ms, out);
        }
    }

    /// Take the saved pair and the restoration notice from replies.
    /// The newer update, if any, is for display alone. The counters,
    /// warning latches and mid-turn prompt policy belong to the run.
    fn commit_clear(
        &mut self,
        candidate: Candidate,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let restoring = self.menu().needs_restoration(plan);
        let mut settings = candidate
            .settings
            .expect("only a readable candidate can commit");
        if candidate.listed {
            settings.omit_unstated();
        } else {
            settings.config_options = settings
                .config_options
                .into_iter()
                .enumerate()
                .filter(|(index, _)| candidate.confirmed_options.contains(index))
                .map(|(_, option)| option)
                .collect();
        }
        let fallback = std::mem::take(&mut settings.config_fallback);
        let menu = settings.menu(self.adapter);
        let pair = fallback.then(|| menu.active_choices());
        let notice = restoring.then(|| {
            let mode = if plan.guarded {
                candidate.confirmed_mode.as_ref()
            } else {
                settings.opening.as_ref()
            };
            let label = settings
                .modes
                .iter()
                .find(|m| Some(&m.id) == mode)
                .map(|m| m.name.as_str());
            if plan.guarded {
                format!(
                    "New conversation. Permissions returned to {}.",
                    label.unwrap_or("Guarded")
                )
            } else if let Some(label) = label {
                format!("New conversation. Mode: {label}. Skip permissions stays on.")
            } else {
                "New conversation. Mode unknown. Skip permissions stays on.".to_owned()
            }
        });

        self.state.clear = None;
        self.state.session_id = Some(candidate.session_id);
        if let Some(mut display) = candidate.update.flatten() {
            display.omit_unstated();
            self.state.install_settings(display);
        } else {
            self.state.install_settings(settings);
        }
        self.state.meta.commands = candidate.commands;
        self.state.meta.context = None;
        self.state.plan.clear();
        self.state.calls.clear();
        self.state.tool_state_lost = candidate.tool_state_lost;
        self.legacy_clear.clear();
        self.state.live_modes.observed |= candidate.observed;
        self.state.yolo |= candidate.switched;

        out.fresh_transcript = true;
        out.event(DirectAgentOutput::SessionMetaUpdated(
            self.state.meta.clone(),
        ));
        if let Some(notice) = notice {
            out.notice(NoticeKind::Info, notice);
        }
        for warning in candidate.warnings {
            out.notice(NoticeKind::Warning, warning);
        }
        if let Some(pair) = pair {
            self.accept_pair(pair);
        }
        self.state.phase = Phase::Ready;
        self.send_queued(now_ms, out);
    }

    /// Retire even requests still in transit. A late answer has no
    /// matching ID and a late request changes only the discarded
    /// conversation. The caller supplies the last sentence because
    /// broken stdin leaves the conversation open but unable to take
    /// any more prompts.
    pub(super) fn abandon_clear(&mut self, why: &str, outcome: &str, out: &mut Effects) {
        self.state.clear = None;
        self.state.requests.retain(|rpc| !rpc.call.is_clear_step());
        self.state.phase = Phase::Ready;
        out.notice(
            NoticeKind::Warning,
            farhelm_proto::direct_agent::clear_refused(&format!("{why}. {outcome}")),
        );
        self.drop_legacy_clear(out);
    }

    /// Only input from other agents may follow a failed clear back to
    /// the old conversation. Legacy viewer input was set aside above.
    pub(super) fn keep_conversation(&mut self, why: &str, now_ms: u64, out: &mut Effects) {
        self.abandon_clear(why, CONTINUES, out);
        self.send_queued(now_ms, out);
    }
}

// ---- Notifications and requests before the first prompt --------------------

impl AcpDriver {
    /// Before session/new answers we can't attribute any messages to
    /// the new conversation, even if they turn out to have its ID.
    pub(super) fn is_candidate(&self, session: Option<&str>) -> bool {
        self.state
            .clear
            .as_ref()
            .and_then(|clear| clear.candidate.as_ref())
            .is_some_and(|candidate| session == Some(candidate.session_id.as_str()))
    }

    /// A dropped message or forgotten call may affect both
    /// conversations. Each keeps the most recent applicable cause.
    pub(super) fn mark_tool_loss(&mut self, cause: ToolStateLoss) {
        self.state.tool_state_lost = Some(cause);
        if let Some(candidate) = self
            .state
            .clear
            .as_mut()
            .and_then(|clear| clear.candidate.as_mut())
        {
            candidate.tool_state_lost = Some(cause);
        }
    }

    /// Unscoped reports belong to the old conversation. They can
    /// undermine safety evidence, but never supply any for the new one.
    pub(super) fn ambiguous_update(&mut self, update: &Value) {
        let Some(candidate) = self
            .state
            .clear
            .as_mut()
            .and_then(|clear| clear.candidate.as_mut())
        else {
            return;
        };
        match update["sessionUpdate"].as_str() {
            Some("tool_call" | "tool_call_update") => {
                candidate.tool_state_lost = Some(ToolStateLoss::ClearSetup);
            }
            Some("config_option_update")
                if candidate.confirmed_mode.is_some() && !candidate.doubt =>
            {
                if let Some(options) = update["configOptions"].as_array() {
                    let mut report = ConversationSettings::default();
                    report.apply_opening_config(self.adapter, Some(options), None, true);
                    candidate.doubt = !report.menu(self.adapter).current_mode_is_guarded();
                }
            }
            _ => {}
        }
    }

    /// These messages are never turn activity in the run. Even a
    /// tool call has no drawer here. Guard its first permission
    /// request instead of treating missing details as an empty action.
    pub(super) fn candidate_update(
        &mut self,
        update: &Value,
        plan: &LaunchPlan,
        now_ms: u64,
        out: &mut Effects,
    ) {
        let clear = self
            .state
            .clear
            .as_mut()
            .expect("on_line matched the pending clear");
        let candidate = clear
            .candidate
            .as_mut()
            .expect("on_line matched the candidate ID");
        let Some(settings) = candidate.settings.as_ref() else {
            return;
        };
        match update["sessionUpdate"].as_str().unwrap_or("update") {
            "tool_call" | "tool_call_update" => {
                candidate.tool_state_lost = Some(ToolStateLoss::ClearSetup);
                return;
            }
            "config_option_update" => {
                let Some(options) = update["configOptions"].as_array() else {
                    return;
                };
                // The previous display supplies only the comparison
                // for permission evidence. Never let an update touch
                // the reply menu or resolve a carried choice.
                let mut display =
                    candidate
                        .update
                        .take()
                        .flatten()
                        .unwrap_or_else(|| ConversationSettings {
                            current_mode: settings.current_mode.clone(),
                            valid: settings.valid,
                            lost: settings.lost,
                            opening: settings.opening.clone(),
                            changed: settings.changed,
                            modes: settings.modes.clone(),
                            ..Default::default()
                        });
                let targets = self.state.requests.first().and_then(|rpc| {
                    let Call::SetConfig {
                        option_id, value, ..
                    } = &rpc.call
                    else {
                        return None;
                    };
                    let position = candidate.pending_position.or_else(|| {
                        settings
                            .config_options
                            .iter()
                            .position(|option| option.id == *option_id)
                    });
                    Some(MenuTargets::for_request(settings, position, value))
                });
                let report = display.reported_config_options(
                    self.adapter,
                    options,
                    None,
                    SetupGuard::None,
                    plan,
                    targets.as_ref(),
                );
                candidate.observed |= report.observed;
                candidate.switched |= report.switched;
                candidate.doubt |= candidate.confirmed_mode.is_some()
                    && !display.menu(self.adapter).current_mode_is_guarded();
                candidate.update = Some(Some(display));
            }
            "available_commands_update" => {
                candidate.commands = update["availableCommands"]
                    .as_array()
                    .map(|c| commands_of(c))
                    .unwrap_or_default();
            }
            "current_mode_update" | "session_info_update" | "usage_update" => return,
            other => {
                let kind = clamp_text(other, MAX_UNHANDLED_KIND_BYTES);
                if clear.seen.len() < MAX_UNHANDLED_KINDS && !clear.seen.contains(&kind) {
                    tracing::debug!(
                        kind = unhandled_log_label(&kind),
                        "Ignored ACP update during clear"
                    );
                    clear.seen.push(kind);
                }
                return;
            }
        }
        if !candidate.fits() {
            self.keep_conversation(TOO_LARGE, now_ms, out);
        }
    }

    /// Keep only one notice per kind, including for requests whose
    /// IDs cannot go back over the wire.
    /// Neither request text nor form contents belong in this warning.
    pub(super) fn candidate_warning(&mut self, text: &'static str, now_ms: u64, out: &mut Effects) {
        let candidate = self
            .state
            .clear
            .as_mut()
            .and_then(|clear| clear.candidate.as_mut())
            .expect("on_request matched the candidate ID");
        if candidate.settings.is_some() && !candidate.warnings.iter().any(|warning| warning == text)
        {
            candidate.warnings.push(text.to_owned());
            if !candidate.fits() {
                self.keep_conversation(TOO_LARGE, now_ms, out);
            }
        }
    }
}

// ---- Adoption --------------------------------------------------------------

impl AcpDriver {
    /// The reply in the journal cannot repair a menu that no longer
    /// decodes. Keep its RPC until the post-replay refusal.
    pub(super) fn unreadable_candidate(&self) -> bool {
        self.state
            .clear
            .as_ref()
            .and_then(|clear| clear.candidate.as_ref())
            .is_some_and(|candidate| candidate.settings.is_none())
    }
}

impl AcpState {
    /// A pre-20 opening still has the old conversation. Upgrade it
    /// in place. An older setup RPC means the writer already switched,
    /// so it continues against the run's own settings.
    pub(super) fn restore_clear(&mut self, adapter: &'static dyn AcpAdapter) -> Result<(), String> {
        if self.clear.is_none() {
            if self.phase != Phase::Clearing {
                return Ok(());
            }
            match self.requests.as_slice() {
                [
                    PendingRpc {
                        id,
                        call: Call::NewConversation,
                    },
                ] => self.clear = Some(Clear::opening(*id)),
                [rpc] if rpc.call.is_clear_step() => return Ok(()),
                _ => return Err("missing or conflicting request for a conversation clear".into()),
            }
        }
        let clear = self
            .clear
            .as_mut()
            .expect("an opening was saved or upgraded above");
        if self.phase != Phase::Clearing
            || self.turn.is_some()
            || !self.permissions.is_empty()
            || !self.questions.is_empty()
            || !self.startup.is_empty()
            || self.config_fallback
            || self.live_modes.request.is_some()
        {
            return Err("background clear conflicts with the run's state".into());
        }
        let [request] = self.requests.as_slice() else {
            return Err("expected one request for a conversation clear".into());
        };
        if request.id >= self.next_id {
            return Err("invalid request ID for a conversation clear".into());
        }
        let Some(candidate) = clear.candidate.as_mut() else {
            return if request.id == clear.id && matches!(request.call, Call::NewConversation) {
                Ok(())
            } else {
                Err("clear does not match its opening request".into())
            };
        };
        let Call::SetConfig {
            startup: true,
            option_id,
            value,
            ..
        } = &request.call
        else {
            return Err("missing setup request for a conversation clear".into());
        };
        if request.id <= clear.id
            || !sendable_conversation(&candidate.session_id)
            || !adapter.accepts_conversation(&candidate.session_id)
            || self.session_id.as_ref() == Some(&candidate.session_id)
        {
            return Err("invalid conversation or request ID for a clear".into());
        }
        if candidate
            .confirmed_mode
            .as_ref()
            .is_some_and(|m| !fits_stream_id(m) || !adapter.is_guarded_mode(m))
            || (candidate.doubt && candidate.confirmed_mode.is_none())
            || (candidate.repeating
                && (!candidate.doubt
                    || adapter.mode_config_option_id() != Some(option_id.as_str())
                    || candidate.confirmed_mode.as_ref() != Some(value)))
            || candidate.confirmed_options.len() > 2
            || candidate.warnings.len() > MAX_WARNINGS
        {
            return Err("inconsistent confirmation or warnings for a conversation clear".into());
        }
        candidate.restore_menus(adapter, self.persisted_overrides.is_some(), option_id);
        Ok(())
    }
}

impl Candidate {
    /// Commands are display only. Losing the settings, on the other
    /// hand, costs this clear, never the usable old conversation.
    fn restore_menus(&mut self, adapter: &'static dyn AcpAdapter, saved: bool, option_id: &str) {
        let commands = SessionMeta {
            commands: self.commands.clone(),
            ..Default::default()
        };
        if DirectAgentOutput::SessionMetaUpdated(commands)
            .validate()
            .is_err()
        {
            self.commands.clear();
        }
        let valid = self.settings.as_mut().is_some_and(|settings| {
            settings.restore_menu(adapter)
                && self.pending_position.is_none_or(|i| {
                    settings
                        .config_options
                        .get(i)
                        .is_some_and(|option| option.id == option_id)
                })
                && settings.valid_carry(
                    &self.confirmed_options,
                    self.listed,
                    self.pending_position,
                    option_id,
                )
                && (!settings.config_fallback || saved)
                && (!self.repeating || settings.startup.is_empty())
                && settings.startup.len() <= 2
                && settings.startup.iter().all(
                    |step| matches!(step, StartupStep::Carry {value, ..} if fits_stream_id(value)),
                )
        }) && self.update.as_mut().is_none_or(|update| {
            update.as_mut().is_some_and(|settings| {
                settings.restore_menu(adapter)
                    && settings.startup.is_empty()
                    && !settings.config_fallback
            })
        });
        if !valid || !self.fits() {
            self.settings = None;
            self.update = None;
            self.commands.clear();
            self.warnings.clear();
        }
    }
}

impl ConversationSettings {
    /// The only carry that can survive to another request is a
    /// model waiting for effort. A listed menu must identify the
    /// active model. A borrowed menu confirms just the position that
    /// got the bare success. Other positions are still the old run's.
    fn valid_carry(
        &self,
        confirmed: &[usize],
        listed: bool,
        pending: Option<usize>,
        option_id: &str,
    ) -> bool {
        let &[model] = confirmed else {
            return confirmed.is_empty();
        };
        let position = pending.or_else(|| {
            self.config_options
                .iter()
                .position(|option| option.id == option_id)
        });
        self.config_options
            .get(model)
            .is_some_and(|option| option.category == ConfigCategory::Model)
            && !self.unstated.contains(&model)
            && (!listed || self.first_stated(ConfigCategory::Model) == Some(model))
            && position
                .and_then(|i| self.config_options.get(i))
                .is_some_and(|option| option.category == ConfigCategory::Effort)
    }

    /// Apply the same normalization and stream bounds to both saved
    /// menus as to the run. Keep only options the current adapter
    /// treats as ordinary settings.
    fn restore_menu(&mut self, adapter: &'static dyn AcpAdapter) -> bool {
        let mut meta = SessionMeta {
            modes: std::mem::take(&mut self.modes),
            current_mode: self.current_mode.clone(),
            config_options: std::mem::take(&mut self.config_options),
            ..Default::default()
        };
        // A current writer always keeps mode options separate. If
        // normalization removed one, the saved positions could now
        // name different choices. Never adopt those guesses.
        let count = meta.config_options.len();
        if !restore_meta(&mut meta, adapter)
            || count != meta.config_options.len()
            || self.unstated.iter().any(|&index| index >= count)
            || self.unstated.windows(2).any(|pair| pair[0] >= pair[1])
            || self
                .opening
                .as_deref()
                .is_some_and(|id| !fits_stream_id(id))
        {
            return false;
        }
        self.modes = meta.modes;
        self.config_options = meta.config_options;
        true
    }
}
