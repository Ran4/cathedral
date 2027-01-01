//! The journal's Case tab: every matter before the player, where its review
//! stands, the accounts people have given of it, the controls that ask for an
//! account, lodge the picked ones or tell them to somebody, the control that
//! asks for a comparison of what the player carries (M6), the order a finding
//! gave and each step of it, the agreements the player is a party to or can
//! bring two of the cast to, with when each falls due and the control that
//! takes one up or calls in a favour (M7, M10), what lodging a matter would
//! break, the player's own watch of an errand (M10), and one list that tells
//! what was only said from what was asked, taken up, done or broken off.

use std::collections::BTreeSet;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use cathedral_sim::agreements::AgreementState;
use cathedral_sim::orders::OrderState;
use cathedral_sim::{
    CaseAccount, CaseAgreement, CaseExamination, CaseExaminationState, CaseInquiry, CaseOrder,
    CaseWarrant, FactId, cap_first,
};

use crate::fonts::CathedralFonts;

use super::SmartActorRuntime;
use super::bridge::{BridgeCommand, BridgeHandle};
use super::hud::{self, SmartActorHudState};
use super::interaction::InteractionState;
use super::journal_ui::{
    BUTTON_BG, BUTTON_HOVER, CaseEntriesRoot, JournalTab, JournalUiState, locative, spawn_text,
};
use super::model::{self, WorldMirror};
use super::saving;
use super::targeting::ActorFocus;

const PICKED_BG: Color = Color::srgba(0.15, 0.26, 0.19, 1.0);

/// How many request rows are kept. Past this the oldest finished one makes
/// room for the next.
const REQUESTS_MAX: usize = 12;

/// One account in the player's notes: the sim's handles for its fact and its
/// speaker, kept as they came and only ever handed back.
pub(super) type Pick = (FactId, cathedral_sim::ActorId);

/// The player's record of each inquiry, as the sim last published it, and what
/// the player is doing with it. The sim has already resolved every name
/// through the player, so the rows are kept as they came and only joined into
/// lines when drawn.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub(super) struct PlayerCase {
    pub inquiries: Vec<CaseInquiry>,
    /// The comparisons the player has asked for, under way or as they ended.
    pub examinations: Vec<CaseExamination>,
    /// The orders the matters' findings gave, each with its log.
    pub orders: Vec<CaseOrder>,
    /// The agreements offered, made or decided.
    pub agreements: Vec<CaseAgreement>,
    /// The player's watch of an errand's carrier, under way or as it ended.
    pub watch: Option<CaseExamination>,
    /// The accounts picked for lodging. A draft: it outlives the overlay
    /// closing and a refused lodging, and an account leaves it only by being
    /// unpicked or taken by a reviewer.
    pub picked: BTreeSet<Pick>,
    /// What the player has asked of the city from this tab and what people
    /// have said they will do, oldest first.
    pub requests: Vec<RequestRow>,
    /// Whether this city's record has arrived once. What the first message
    /// after a start or a load lists was already so, and is no news.
    pub synced: bool,
}

/// One ask or lodging put to the engine and what came of it, or something
/// somebody said they would do.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RequestRow {
    /// The engine's handle for an ask or a lodging. Empty for words heard,
    /// which the engine owes no answer.
    pub request_id: String,
    /// The picks a lodging handed over. Empty for anything else.
    pub sent: Vec<Pick>,
    /// Whether granting it takes the row off the list, because what came of
    /// it is listed in its place: a taken lodging's dated review, a begun
    /// comparison's own row, a made agreement's own row.
    pub gives_way: bool,
    pub state: RequestState,
    /// What was asked for while it is pending, then the engine's own sentence.
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RequestState {
    /// Somebody said they would. Nothing was asked of the city and nothing
    /// has been done.
    Said,
    Pending,
    /// Taken up and dated: a bundle a reviewer holds until its review, an
    /// agreement made until its office, a subject held until the review, a
    /// walk waiting for the hoist.
    Accepted,
    /// Somebody is at the work now: a comparison being made, a walk walked, a
    /// favour carried.
    UnderWay,
    Done,
    BrokenOff,
}

impl RequestState {
    fn label(self) -> &'static str {
        match self {
            Self::Said => "SAID — words only",
            Self::Pending => "PENDING",
            Self::Accepted => "ACCEPTED",
            Self::UnderWay => "UNDER WAY",
            Self::Done => "DONE",
            Self::BrokenOff => "BROKEN OFF",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Said | Self::Pending => hud::MUTED,
            Self::Accepted | Self::UnderWay => hud::TEXT,
            Self::Done => hud::ONLINE,
            Self::BrokenOff => hud::DEGRADED,
        }
    }
}

/// Whether a spoken line reads as an undertaking: "I will fetch the reeve".
pub(super) fn sounds_like_a_promise(text: &str) -> bool {
    let text = text.to_lowercase();
    ["i will ", "i'll ", "i shall "]
        .iter()
        .any(|promise| text.contains(promise))
}

/// What a newly published record adds to the one on show, a line each: the
/// accounts first, then the comparisons broken off, and the reviews last, so
/// that where only the last line fits it is a review's. A comparison held is
/// news as the account it gave.
pub(super) fn notices(
    before: &[CaseInquiry],
    after: &[CaseInquiry],
    compared_before: &[CaseExamination],
    compared_after: &[CaseExamination],
) -> Vec<String> {
    let earlier = |inquiry: &CaseInquiry| before.iter().find(|known| known.id == inquiry.id);
    let mut lines = Vec::new();
    for inquiry in after {
        let known = earlier(inquiry);
        for account in &inquiry.accounts {
            // A re-ask replaces a row in place and is not a new account.
            let had = known.is_some_and(|known| {
                known
                    .accounts
                    .iter()
                    .any(|old| old.fact == account.fact && old.speaker == account.speaker)
            });
            if !had {
                lines.push(format!(
                    "New account: {} on {}",
                    account.speaker_name, inquiry.title
                ));
            }
        }
    }
    // An examiner's record keeps its place in the list, and a broken-off one
    // carries the time it ended, so it is news only where that place did not
    // already show this ending. Its names are not compared: an examiner
    // introduced since, or a paper gone since, renames it without ending it
    // again.
    for (index, examination) in compared_after.iter().enumerate() {
        if matches!(examination.state, CaseExaminationState::BrokenOff { .. })
            && compared_before
                .get(index)
                .is_none_or(|before| before.state != examination.state)
        {
            lines.push(comparison_row(examination).1);
        }
    }
    for inquiry in after {
        if inquiry.finding.is_some()
            && earlier(inquiry).is_none_or(|known| known.finding != inquiry.finding)
        {
            lines.push(format!("The review of {} was held", inquiry.title));
        }
    }
    lines
}

/// What a newly published watch adds to the one on show: its line, once it
/// is newly broken off. Held, it is news as the account it gave.
pub(super) fn watch_notice(
    before: Option<&CaseExamination>,
    after: Option<&CaseExamination>,
) -> Option<String> {
    let after = after.filter(|after| {
        matches!(after.state, CaseExaminationState::BrokenOff { .. })
            && before.is_none_or(|before| before.state != after.state)
    })?;
    Some(comparison_row(after).1)
}

/// What a newly published record's orders and agreements add to the one on
/// show, a line each: every step an order has logged since, and every
/// agreement whose standing has changed.
pub(super) fn order_notices(
    before: &[CaseOrder],
    after: &[CaseOrder],
    agreed_before: &[CaseAgreement],
    agreed_after: &[CaseAgreement],
) -> Vec<String> {
    let mut lines = Vec::new();
    for order in after {
        let known = before.iter().find(|known| known.inquiry == order.inquiry);
        // A full log makes room by dropping an early step, so a step is new
        // only where the record on show did not have it at all.
        for (state, step) in &order.steps {
            let had = known.is_some_and(|known| {
                known
                    .steps
                    .iter()
                    .any(|(was, said)| was == state && said == step)
            });
            if !had {
                lines.push(format!(
                    "Order on {}: {} — {step}",
                    order.title,
                    state.label()
                ));
            }
        }
    }
    for agreement in agreed_after {
        let known = agreed_before.iter().find(|known| known.id == agreement.id);
        if known.is_none_or(|known| known.state != agreement.state) {
            let word = match agreement.state {
                AgreementState::Unoffered | AgreementState::Offered => "offered",
                AgreementState::Accepted => "made",
                AgreementState::Kept => "kept",
                AgreementState::Broken => "broken",
            };
            lines.push(format!("Agreement {word}: {}", agreement_text(agreement)));
        }
    }
    lines
}

/// An agreement in words, and how it ended once it has, or that the player
/// has breached it.
fn agreement_text(agreement: &CaseAgreement) -> String {
    match &agreement.ended {
        Some(ended) => format!("{} — {ended}", agreement.line),
        None if agreement.breached => format!("{} — breached by you", agreement.line),
        None => agreement.line.clone(),
    }
}

/// Where an agreement stands, as a row of the request list: offered and
/// waiting on the player, made and its sparks put by, paid, or broken. A
/// favour is carried from the moment it is called in, so an accepted one is
/// under way.
fn agreement_row(agreement: &CaseAgreement) -> (RequestState, String) {
    let state = match agreement.state {
        AgreementState::Unoffered | AgreementState::Offered => RequestState::Pending,
        AgreementState::Accepted if agreement.favour => RequestState::UnderWay,
        AgreementState::Accepted => RequestState::Accepted,
        AgreementState::Kept => RequestState::Done,
        AgreementState::Broken => RequestState::BrokenOff,
    };
    (state, agreement_text(agreement))
}

/// Where an order stands, as a row of the request list (D07): waiting while
/// it is only issued, received or suspended, under way from the officer
/// being sent to the escort, taken up while its subject is held, and done
/// once discharged. The row ends with its last step, which is what a
/// suspension or a failed lead is told by.
fn order_row(order: &CaseOrder) -> (RequestState, String) {
    let state = match order.state {
        OrderState::Issued | OrderState::Received | OrderState::Suspended => RequestState::Pending,
        OrderState::Assigned
        | OrderState::Searching
        | OrderState::Encountered
        | OrderState::Seized
        | OrderState::Escorting => RequestState::UnderWay,
        OrderState::Committed => RequestState::Accepted,
        OrderState::Discharged => RequestState::Done,
    };
    let mut text = format!(
        "{}: order against {} — {}",
        order.title,
        order.subject,
        order.state.label()
    );
    if let Some((_, step)) = order.steps.last() {
        text.push_str(&format!(", {step}"));
    }
    (state, text)
}

/// What a finding's order is doing now, and who is carrying it out.
fn order_line(order: &CaseOrder) -> String {
    let mut line = format!("ORDER against {} — {}", order.subject, order.state.label());
    if let Some(officer) = &order.officer {
        line.push_str(&format!(" — {officer}"));
    }
    line
}

/// Where a comparison or a walk the player asked for, or their own watch,
/// stands, as a row of the request list: under way, done, or broken off and
/// why.
fn comparison_row(examination: &CaseExamination) -> (RequestState, String) {
    let CaseExamination {
        examiner: who,
        doing,
        did,
        ..
    } = examination;
    let is = if who == "You" { "are" } else { "is" };
    match &examination.state {
        CaseExaminationState::Waiting { when } => (
            RequestState::Accepted,
            format!("{who} {is} {doing}; {when}"),
        ),
        CaseExaminationState::UnderWay { when } => (
            RequestState::UnderWay,
            format!("{who} {is} {doing}; {when}"),
        ),
        CaseExaminationState::Held { at } => (RequestState::Done, format!("{who} {did} at {at}")),
        CaseExaminationState::BrokenOff { at, why } => (
            RequestState::BrokenOff,
            format!("{who} stopped {doing} at {at}: {why}"),
        ),
    }
}

/// The rows the matters themselves add to the request list: each review that
/// was held, each bundle a reviewer has taken that waits for its review, each
/// comparison the player asked for, their watch, each order a finding gave,
/// and each agreement.
fn review_rows(case: &PlayerCase) -> Vec<(RequestState, String)> {
    let mut rows = Vec::new();
    for inquiry in &case.inquiries {
        if let Some(finding) = &inquiry.finding {
            rows.push((
                RequestState::Done,
                format!("{}: review held at {}", inquiry.title, finding.held),
            ));
        }
        if let Some(at) = &inquiry.review_at {
            rows.push((
                RequestState::Accepted,
                format!(
                    "{}: lodged with {}, review at {at}",
                    inquiry.title, inquiry.reviewer
                ),
            ));
        }
    }
    rows.extend(case.examinations.iter().map(comparison_row));
    rows.extend(case.watch.iter().map(comparison_row));
    rows.extend(case.orders.iter().map(order_row));
    rows.extend(case.agreements.iter().map(agreement_row));
    rows
}

impl PlayerCase {
    /// The picked accounts of one matter, in the order its rows show them.
    fn picks_for(&self, inquiry: &CaseInquiry) -> Vec<Pick> {
        inquiry
            .accounts
            .iter()
            .map(|account| (account.fact.clone(), account.speaker.clone()))
            .filter(|pick| self.picked.contains(pick))
            .collect()
    }

    /// Put a request to the engine and list it as pending. One the queue will
    /// not take is reported and leaves no row.
    fn send(
        &mut self,
        handle: &BridgeHandle,
        hud: &mut SmartActorHudState,
        command: BridgeCommand,
        row: RequestRow,
    ) {
        if let Err(error) = handle.try_send(command) {
            hud.toast(error);
            return;
        }
        self.list(row);
    }

    /// List what somebody said they would do, as words and nothing more.
    pub fn note_speech(&mut self, speaker: &str, text: &str) {
        self.list(RequestRow {
            request_id: String::new(),
            sent: Vec::new(),
            gives_way: false,
            state: RequestState::Said,
            text: format!("{speaker}: “{text}”"),
        });
    }

    fn list(&mut self, row: RequestRow) {
        if self.requests.len() >= REQUESTS_MAX {
            let oldest_finished = self
                .requests
                .iter()
                .position(|old| old.state != RequestState::Pending)
                .unwrap_or(0);
            self.requests.remove(oldest_finished);
        }
        self.requests.push(row);
    }

    /// Whether the engine still owes this tab an answer to `request_id`.
    pub fn awaits(&self, request_id: &str) -> bool {
        self.requests
            .iter()
            .any(|row| row.request_id == request_id && row.state == RequestState::Pending)
    }

    /// The engine's answer to a request this tab [`awaits`](Self::awaits).
    ///
    /// An ask or a telling keeps its row, now carrying what was said. A row
    /// that [gives way](RequestRow::gives_way) leaves the list when granted,
    /// and what a lodging handed over leaves the picks. A refusal keeps the
    /// row with the reason, and the picks stay for another try.
    pub fn settle(&mut self, request_id: &str, success: bool, message: String) {
        let Some(index) = self
            .requests
            .iter()
            .position(|row| row.request_id == request_id)
        else {
            return;
        };
        if success && self.requests[index].gives_way {
            for pick in self.requests.remove(index).sent {
                self.picked.remove(&pick);
            }
            return;
        }
        let row = &mut self.requests[index];
        row.state = if success {
            RequestState::Done
        } else {
            RequestState::BrokenOff
        };
        row.text = message;
    }
}

/// What a press on one of the page's buttons does.
#[derive(Component, Debug, Clone)]
pub(super) enum CaseButton {
    /// Pick an account for lodging, or put it back.
    Account(Pick),
    /// Ask whoever the player is facing about the matter with this id.
    Ask(String),
    /// Lodge the matter's picked accounts with its reviewer.
    Lodge(String),
    /// Tell whoever the player is facing the matter's picked accounts. The
    /// picks stay picked.
    Tell(String),
    /// Ask whoever the player is facing to compare two things the player
    /// carries.
    Examine,
    /// Take up the offered agreement with this id, or call in the favour.
    Agree(String),
}

impl CaseButton {
    /// The `Name` the drive's `click` finds the button by.
    fn name(&self) -> String {
        match self {
            Self::Account((fact, speaker)) => format!("Case account: {fact} {speaker}"),
            Self::Ask(inquiry_id) => format!("Case ask: {inquiry_id}"),
            Self::Lodge(inquiry_id) => format!("Case lodge: {inquiry_id}"),
            Self::Tell(inquiry_id) => format!("Case tell: {inquiry_id}"),
            Self::Examine => "Case examine".to_string(),
            Self::Agree(agreement_id) => format!("Case agree: {agreement_id}"),
        }
    }
}

/// A button's fill: lifted under the pointer, tinted while its account is
/// picked.
fn fill(interaction: Interaction, picked: bool) -> Color {
    match (interaction, picked) {
        (Interaction::None, false) => BUTTON_BG,
        (Interaction::None, true) => PICKED_BG,
        _ => BUTTON_HOVER,
    }
}

/// Whoever the crosshair rests on, and the name the player has for them.
fn faced(
    focus: Option<&ActorFocus>,
    mirror: Option<&WorldMirror>,
) -> Option<(model::ActorId, String)> {
    let id = &focus?.actor.as_ref()?.actor_id;
    let name = mirror
        .and_then(|mirror| mirror.actor(id))
        .map_or_else(|| id.0.clone(), |actor| actor.name_for_player.clone());
    Some((id.clone(), name))
}

/// Who takes the accounts, and whether a bundle is waiting on them.
fn review_line(inquiry: &CaseInquiry) -> String {
    match (&inquiry.review_at, &inquiry.finding) {
        (Some(at), _) => format!("Reviewer: {} — review at {at}", inquiry.reviewer),
        (None, Some(_)) => format!("Reviewer: {}", inquiry.reviewer),
        (None, None) => format!("Reviewer: {} — nothing lodged yet", inquiry.reviewer),
    }
}

/// The leave a matter's finding gives the player to search, and until when,
/// or when it ran out.
fn warrant_line(warrant: &CaseWarrant) -> String {
    let CaseWarrant { what, until, live } = warrant;
    let when = if *live { "until" } else { "ran out at" };
    format!("LEAVE ON THE FINDING — {what}, {when} {until}")
}

/// Who gave the account, when and where, what it rests on, and where it
/// stands with the player and the reviewer.
fn account_line(account: &CaseAccount, picked: bool) -> String {
    let mut line = format!("{} — {}", account.speaker_name, account.when);
    if let Some(place) = &account.place {
        line.push_str(&format!(", {}", locative(place)));
    }
    line.push_str(&format!(" — {}", account.register));
    if account.lodged {
        line.push_str(" — LODGED");
    }
    if picked {
        line.push_str(" — PICKED");
    }
    line
}

/// One of the page's pill controls.
fn spawn_control(
    parent: &mut ChildSpawnerCommands,
    button: CaseButton,
    label: &str,
    font: &FontSource,
) {
    parent
        .spawn((
            Name::new(button.name()),
            Button,
            button,
            Node {
                flex_shrink: 0.0,
                padding: UiRect::axes(px(14), px(6)),
                border_radius: BorderRadius::all(px(999)),
                ..default()
            },
            BackgroundColor(BUTTON_BG),
        ))
        .with_children(|pill| spawn_text(pill, label, font, 14.0, hud::TEXT));
}

/// A press on the Case page: pick an account or put it back, ask whoever is
/// faced, lodge the picks or tell them to whoever is faced, ask whoever is
/// faced for a comparison, or take up an agreement. Each request goes straight
/// to the engine and stays listed as pending until it answers
/// (`CommandResult`, in the drain).
#[allow(clippy::too_many_arguments)]
pub(super) fn case_buttons(
    presses: Query<(&Interaction, &CaseButton), Changed<Interaction>>,
    journal: Res<JournalUiState>,
    runtime: Res<SmartActorRuntime>,
    focus: Res<ActorFocus>,
    mirror: Res<WorldMirror>,
    handle: Res<BridgeHandle>,
    mut interaction: ResMut<InteractionState>,
    mut case: ResMut<PlayerCase>,
    mut hud: ResMut<SmartActorHudState>,
) {
    // The page is built while the Words tab is on show too, where a drive
    // `click` could still reach its buttons.
    if !journal.open || journal.tab != JournalTab::Case || !runtime.interactions_enabled() {
        return;
    }
    for (pressed, button) in &presses {
        if *pressed != Interaction::Pressed {
            continue;
        }
        match button {
            CaseButton::Account(pick) => {
                if !case.picked.remove(pick) {
                    case.picked.insert(pick.clone());
                }
            }
            CaseButton::Ask(inquiry_id) => {
                let Some(inquiry) = case.inquiries.iter().find(|i| i.id == *inquiry_id) else {
                    continue;
                };
                let Some((target_id, name)) = faced(Some(&*focus), Some(&*mirror)) else {
                    hud.toast("Face someone to ask them");
                    continue;
                };
                let text = format!("Asking {name} about “{}”", inquiry.title);
                let request_id = interaction.request_id();
                let command = BridgeCommand::PlayerAsk {
                    request_id: request_id.clone(),
                    target_id,
                    inquiry_id: inquiry_id.clone(),
                };
                let row = RequestRow {
                    request_id,
                    sent: Vec::new(),
                    gives_way: false,
                    state: RequestState::Pending,
                    text,
                };
                case.send(&handle, &mut hud, command, row);
            }
            CaseButton::Lodge(inquiry_id) => {
                let Some(inquiry) = case.inquiries.iter().find(|i| i.id == *inquiry_id) else {
                    continue;
                };
                let accounts = case.picks_for(inquiry);
                if accounts.is_empty() {
                    hud.toast("Pick the accounts to lodge first");
                    continue;
                }
                let text = format!(
                    "Lodging {} with {} about “{}”",
                    accounts.len(),
                    inquiry.reviewer,
                    inquiry.title
                );
                let request_id = interaction.request_id();
                let command = BridgeCommand::PlayerLodge {
                    request_id: request_id.clone(),
                    inquiry_id: inquiry_id.clone(),
                    accounts: accounts.clone(),
                };
                let row = RequestRow {
                    request_id,
                    sent: accounts,
                    gives_way: true,
                    state: RequestState::Pending,
                    text,
                };
                case.send(&handle, &mut hud, command, row);
            }
            CaseButton::Tell(inquiry_id) => {
                let Some(inquiry) = case.inquiries.iter().find(|i| i.id == *inquiry_id) else {
                    continue;
                };
                let accounts = case.picks_for(inquiry);
                if accounts.is_empty() {
                    hud.toast("Pick the accounts to tell first");
                    continue;
                }
                let Some((target_id, name)) = faced(Some(&*focus), Some(&*mirror)) else {
                    hud.toast("Face someone to tell them");
                    continue;
                };
                let text = format!(
                    "Telling {name} {} about “{}”",
                    accounts.len(),
                    inquiry.title
                );
                let request_id = interaction.request_id();
                let command = BridgeCommand::PlayerTell {
                    request_id: request_id.clone(),
                    target_id,
                    accounts,
                };
                let row = RequestRow {
                    request_id,
                    sent: Vec::new(),
                    gives_way: false,
                    state: RequestState::Pending,
                    text,
                };
                case.send(&handle, &mut hud, command, row);
            }
            CaseButton::Examine => {
                let Some((examiner, name)) = faced(Some(&*focus), Some(&*mirror)) else {
                    hud.toast("Face someone to ask them");
                    continue;
                };
                let request_id = interaction.request_id();
                let command = BridgeCommand::PlayerExamine {
                    request_id: request_id.clone(),
                    examiner,
                };
                let row = RequestRow {
                    request_id,
                    sent: Vec::new(),
                    gives_way: true,
                    state: RequestState::Pending,
                    text: format!("Asking {name} to examine or demonstrate"),
                };
                case.send(&handle, &mut hud, command, row);
            }
            CaseButton::Agree(agreement_id) => {
                let Some(agreement) = case.agreements.iter().find(|a| a.id == *agreement_id) else {
                    continue;
                };
                let text = format!("Agreeing: {}", agreement.line);
                let request_id = interaction.request_id();
                let command = BridgeCommand::PlayerAgree {
                    request_id: request_id.clone(),
                    agreement: agreement_id.clone(),
                };
                let row = RequestRow {
                    request_id,
                    sent: Vec::new(),
                    gives_way: true,
                    state: RequestState::Pending,
                    text,
                };
                case.send(&handle, &mut hud, command, row);
            }
        }
    }
}

/// Rebuild only when what the page shows changes, as the Words tab does, so
/// it keeps its place while an account or a finding arrives. Closing the
/// overlay takes the rows down and leaves the place alone, so the page opens
/// again where the reader left it (D05). A loaded world's record is one the
/// reader has not read, so it opens at its first matter.
#[allow(clippy::too_many_arguments)]
pub(super) fn refresh_case_tab(
    mut commands: Commands,
    state: Res<JournalUiState>,
    case: Res<PlayerCase>,
    focus: Option<Res<ActorFocus>>,
    mirror: Option<Res<WorldMirror>>,
    fonts: Option<Res<CathedralFonts>>,
    mut loads: MessageReader<saving::WorldLoaded>,
    mut roots: Query<(Entity, Option<&Children>, &mut ScrollPosition), With<CaseEntriesRoot>>,
    mut drawn: Local<Option<(PlayerCase, Option<String>)>>,
) {
    let loaded = loads.read().count() > 0;
    let Ok((entity, children, mut scroll)) = roots.single_mut() else {
        return;
    };
    if loaded && scroll.0 != Vec2::ZERO {
        scroll.0 = Vec2::ZERO;
    }
    let asking = faced(focus.as_deref(), mirror.as_deref()).map(|(_, name)| name);
    let next = state.open.then_some((&*case, &asking));
    if (*drawn).as_ref().map(|(case, asking)| (case, asking)) == next {
        return;
    }
    for child in children.into_iter().flatten() {
        commands.entity(*child).despawn();
    }
    if let Some((case, asking)) = next {
        let font = fonts
            .as_deref()
            .map(CathedralFonts::body)
            .unwrap_or_default();
        let (ask_label, tell_label, examine_label) = match asking {
            Some(name) => (
                format!("Ask {name} about this"),
                format!("Tell {name}"),
                format!("Ask {name} to examine or demonstrate"),
            ),
            None => (
                "Ask about this".to_string(),
                "Tell someone".to_string(),
                "Ask someone to examine or demonstrate".to_string(),
            ),
        };
        commands.entity(entity).with_children(|root| {
            if case.inquiries.is_empty() {
                spawn_text(root, "No matters are before you.", &font, 16.0, hud::MUTED);
            }
            for inquiry in &case.inquiries {
                root.spawn(Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    row_gap: px(6),
                    ..default()
                })
                .with_children(|matter| {
                    spawn_text(matter, &inquiry.title, &font, 18.0, hud::TEXT);
                    spawn_text(matter, &review_line(inquiry), &font, 14.0, hud::MUTED);
                    if let Some(finding) = &inquiry.finding {
                        spawn_text(
                            matter,
                            &format!("Reviewed at {}: {}", finding.held, finding.text),
                            &font,
                            16.0,
                            if finding.full {
                                hud::ONLINE
                            } else {
                                hud::DEGRADED
                            },
                        );
                    }
                    if let Some(warrant) = &inquiry.warrant {
                        let color = if warrant.live { hud::TEXT } else { hud::MUTED };
                        spawn_text(matter, &warrant_line(warrant), &font, 16.0, color);
                    }
                    for order in case
                        .orders
                        .iter()
                        .filter(|order| order.inquiry == inquiry.id)
                    {
                        spawn_text(matter, &order_line(order), &font, 16.0, hud::TEXT);
                        for (state, step) in &order.steps {
                            let step = format!("{} — {step}", state.label());
                            spawn_text(matter, &step, &font, 14.0, hud::MUTED);
                        }
                    }
                    for account in &inquiry.accounts {
                        let pick = (account.fact.clone(), account.speaker.clone());
                        let picked = case.picked.contains(&pick);
                        let button = CaseButton::Account(pick);
                        matter
                            .spawn((
                                Name::new(button.name()),
                                Button,
                                button,
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    flex_shrink: 0.0,
                                    row_gap: px(4),
                                    padding: UiRect::axes(px(12), px(8)),
                                    margin: UiRect {
                                        left: px(18),
                                        top: px(2),
                                        ..default()
                                    },
                                    border_radius: BorderRadius::all(px(6)),
                                    ..default()
                                },
                                BackgroundColor(fill(Interaction::None, picked)),
                            ))
                            .with_children(|row| {
                                spawn_text(
                                    row,
                                    &account_line(account, picked),
                                    &font,
                                    14.0,
                                    hud::MUTED,
                                );
                                spawn_text(
                                    row,
                                    &format!("“{}”", account.word),
                                    &font,
                                    16.0,
                                    hud::TEXT,
                                );
                            });
                    }
                    matter
                        .spawn(Node {
                            flex_shrink: 0.0,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: px(8),
                            row_gap: px(6),
                            margin: UiRect {
                                top: px(4),
                                ..default()
                            },
                            ..default()
                        })
                        .with_children(|controls| {
                            spawn_control(
                                controls,
                                CaseButton::Ask(inquiry.id.clone()),
                                &ask_label,
                                &font,
                            );
                            spawn_control(
                                controls,
                                CaseButton::Lodge(inquiry.id.clone()),
                                &format!(
                                    "Lodge {} with {}",
                                    case.picks_for(inquiry).len(),
                                    inquiry.reviewer
                                ),
                                &font,
                            );
                            spawn_control(
                                controls,
                                CaseButton::Tell(inquiry.id.clone()),
                                &tell_label,
                                &font,
                            );
                        });
                    let sealed = format!("Lodged under seal: only {} reads it.", inquiry.reviewer);
                    spawn_text(matter, &sealed, &font, 14.0, hud::MUTED);
                    let picks = case.picks_for(inquiry);
                    // The terms are listed once, under AGREEMENTS; a matter
                    // only names whom it would cross. Only an agreement that
                    // pays the player withholds, so that is its payer.
                    for agreement in case.agreements.iter().filter(|agreement| {
                        agreement.state == AgreementState::Accepted && !agreement.breached
                    }) {
                        let who = agreement.other_party.as_deref().unwrap_or("them");
                        if agreement.withhold.contains(&inquiry.id) {
                            let breaks = format!("Lodging this breaks your agreement with {who}");
                            spawn_text(matter, &breaks, &font, 14.0, hud::DEGRADED);
                        }
                        // The same test the telling applies: a picked account
                        // of a fact some withheld matter turns on.
                        if picks
                            .iter()
                            .any(|(fact, _)| agreement.breaking_facts.contains(fact))
                        {
                            let breaks = format!(
                                "Telling this to anybody but its payer breaks your agreement \
                                 with {who}"
                            );
                            spawn_text(matter, &breaks, &font, 14.0, hud::DEGRADED);
                        }
                    }
                });
            }
            // A comparison's finding is a fact of some matter, so with no
            // matter there is nothing it could be asked for.
            if !case.inquiries.is_empty() {
                root.spawn(Node {
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|controls| {
                    spawn_control(controls, CaseButton::Examine, &examine_label, &font);
                });
            }
            if !case.agreements.is_empty() {
                root.spawn(Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    row_gap: px(6),
                    ..default()
                })
                .with_children(|list| {
                    spawn_text(list, "AGREEMENTS", &font, 14.0, hud::MUTED);
                    for agreement in &case.agreements {
                        spawn_text(list, &agreement_text(agreement), &font, 16.0, hud::TEXT);
                        if let Some(due) = &agreement.due {
                            spawn_text(list, &cap_first(due), &font, 14.0, hud::MUTED);
                        }
                        if agreement.state == AgreementState::Offered {
                            list.spawn(Node {
                                flex_shrink: 0.0,
                                ..default()
                            })
                            .with_children(|controls| {
                                let agree = CaseButton::Agree(agreement.id.clone());
                                // Between two of the cast the player is no
                                // party, only the one who brings them to it.
                                let label = if agreement.favour {
                                    "Call in this favour"
                                } else if agreement.other_party.is_none() {
                                    "Bring them to agree"
                                } else {
                                    "Agree to this"
                                };
                                spawn_control(controls, agree, label, &font);
                            });
                        }
                    }
                });
            }
            let rows: Vec<(RequestState, String)> = case
                .requests
                .iter()
                .map(|row| (row.state, row.text.clone()))
                .chain(review_rows(case))
                .collect();
            if !rows.is_empty() {
                root.spawn(Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    row_gap: px(6),
                    ..default()
                })
                .with_children(|list| {
                    spawn_text(list, "REQUESTS", &font, 14.0, hud::MUTED);
                    for (state, text) in &rows {
                        spawn_text(
                            list,
                            &format!("{} — {text}", state.label()),
                            &font,
                            15.0,
                            state.color(),
                        );
                    }
                });
            }
        });
    }
    *drawn = next.map(|(case, asking)| (case.clone(), asking.clone()));
}

/// Hover feedback for the page's buttons, over a picked account's own tint.
pub(super) fn tint_case_buttons(
    case: Res<PlayerCase>,
    mut buttons: Query<(&Interaction, &CaseButton, &mut BackgroundColor), Changed<Interaction>>,
) {
    for (interaction, button, mut background) in &mut buttons {
        let picked = matches!(button, CaseButton::Account(pick) if case.picked.contains(pick));
        background.0 = fill(*interaction, picked);
    }
}

#[cfg(test)]
mod tests {
    use cathedral_sim::{ActorId, CaseFinding};

    use super::super::journal_ui::spawn_journal_ui;
    use super::super::targeting::FocusedActor;
    use super::*;

    fn account(speaker: &str, register: &str, lodged: bool) -> CaseAccount {
        CaseAccount {
            fact: FactId::from_raw("dev.barrow"),
            speaker: ActorId::from_raw(speaker),
            speaker_name: speaker.to_string(),
            word: "The barrow was fetched.".into(),
            when: "the Waning, day 2".into(),
            place: Some("The masons' lodge".into()),
            register: register.to_string(),
            lodged,
        }
    }

    fn pick(speaker: &str) -> Pick {
        (FactId::from_raw("dev.barrow"), ActorId::from_raw(speaker))
    }

    /// A request put to the engine; one that hands over picks is a lodging,
    /// which gives way when taken.
    fn pending(request_id: &str, sent: Vec<Pick>) -> RequestRow {
        RequestRow {
            request_id: request_id.into(),
            gives_way: !sent.is_empty(),
            sent,
            state: RequestState::Pending,
            text: format!("Request {request_id}"),
        }
    }

    /// The page's lines, top to bottom.
    fn lines(app: &mut App) -> Vec<String> {
        fn collect(world: &World, entity: Entity, out: &mut Vec<String>) {
            if let Some(text) = world.get::<Text>(entity) {
                out.push(text.0.clone());
            }
            for child in world.get::<Children>(entity).into_iter().flatten() {
                collect(world, *child, out);
            }
        }
        let world = app.world_mut();
        let root = world
            .query_filtered::<Entity, With<CaseEntriesRoot>>()
            .single(world)
            .unwrap();
        let mut out = Vec::new();
        collect(world, root, &mut out);
        out
    }

    /// The journal with its Case tab open, drawn by `refresh_case_tab` alone.
    fn case_page_app() -> App {
        let mut app = App::new();
        app.insert_resource(JournalUiState {
            open: true,
            tab: JournalTab::Case,
        })
        .init_resource::<PlayerCase>()
        .add_message::<saving::WorldLoaded>()
        .add_systems(Startup, spawn_journal_ui)
        .add_systems(Update, refresh_case_tab);
        app
    }

    /// The Case page's scroll root.
    fn case_page(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<CaseEntriesRoot>>()
            .single(world)
            .unwrap()
    }

    #[test]
    fn each_matter_shows_its_review_its_finding_and_who_said_what() {
        let mut app = case_page_app();
        app.update();
        assert_eq!(lines(&mut app), ["No matters are before you."]);

        let mut noll = account("Noll", "saw it themselves", true);
        noll.place = None;
        app.world_mut().resource_mut::<PlayerCase>().inquiries = vec![
            CaseInquiry {
                id: "dev_scaffold".into(),
                title: "The scaffold pole".into(),
                reviewer: "Ewart Toll".into(),
                review_at: None,
                finding: None,
                warrant: None,
                accounts: Vec::new(),
            },
            CaseInquiry {
                id: "dev_barrow".into(),
                title: "The lime barrow".into(),
                reviewer: "Ewart Toll".into(),
                review_at: Some("High Wick, day 3".into()),
                finding: Some(CaseFinding {
                    full: false,
                    text: "Not established.".into(),
                    held: "High Wick, day 2".into(),
                }),
                warrant: None,
                accounts: vec![noll, account("Clemence", "had it from Noll", false)],
            },
        ];
        app.update();
        assert_eq!(
            lines(&mut app),
            [
                "The scaffold pole",
                "Reviewer: Ewart Toll — nothing lodged yet",
                "Ask about this",
                "Lodge 0 with Ewart Toll",
                "Tell someone",
                "Lodged under seal: only Ewart Toll reads it.",
                "The lime barrow",
                "Reviewer: Ewart Toll — review at High Wick, day 3",
                "Reviewed at High Wick, day 2: Not established.",
                "Noll — the Waning, day 2 — saw it themselves — LODGED",
                "“The barrow was fetched.”",
                "Clemence — the Waning, day 2, at The masons' lodge — had it from Noll",
                "“The barrow was fetched.”",
                "Ask about this",
                "Lodge 0 with Ewart Toll",
                "Tell someone",
                "Lodged under seal: only Ewart Toll reads it.",
                "Ask someone to examine or demonstrate",
                "REQUESTS",
                "DONE — The lime barrow: review held at High Wick, day 2",
                "ACCEPTED — The lime barrow: lodged with Ewart Toll, review at High Wick, day 3",
            ]
        );

        // The review has been held and nothing more is lodged.
        app.world_mut().resource_mut::<PlayerCase>().inquiries[1].review_at = None;
        app.update();
        assert_eq!(lines(&mut app)[7], "Reviewer: Ewart Toll");

        // A pick is marked on its row and counted on its matter's lodge
        // control alone; a request and a promise are listed under the matters,
        // ahead of the reviews; and the ask, tell and examine controls name
        // whoever the crosshair rests on.
        {
            let mut case = app.world_mut().resource_mut::<PlayerCase>();
            case.picked.insert(pick("Clemence"));
            case.requests.push(pending("rust-1", Vec::new()));
            case.note_speech("Clemence", "I will fetch the reeve.");
        }
        app.insert_resource(ActorFocus {
            actor: Some(FocusedActor {
                actor_id: model::ActorId("b6clm".into()),
                entity: Entity::PLACEHOLDER,
                ray_distance_m: 2.0,
                body_distance_m: 2.0,
            }),
            item: None,
        });
        app.update();
        let shown = lines(&mut app);
        assert_eq!(
            shown[11],
            "Clemence — the Waning, day 2, at The masons' lodge — had it from Noll — PICKED"
        );
        assert_eq!(
            shown
                .iter()
                .filter(|line| line.starts_with("Lodge "))
                .collect::<Vec<_>>(),
            ["Lodge 0 with Ewart Toll", "Lodge 1 with Ewart Toll"]
        );
        for (control, count) in [
            ("Ask b6clm about this", 2),
            ("Tell b6clm", 2),
            ("Ask b6clm to examine or demonstrate", 1),
        ] {
            assert_eq!(
                shown.iter().filter(|line| *line == control).count(),
                count,
                "{control}"
            );
        }
        assert_eq!(
            shown[shown.len() - 4..],
            [
                "REQUESTS",
                "PENDING — Request rust-1",
                "SAID — words only — Clemence: “I will fetch the reeve.”",
                "DONE — The lime barrow: review held at High Wick, day 2",
            ]
        );

        app.world_mut().resource_mut::<JournalUiState>().open = false;
        app.update();
        assert!(lines(&mut app).is_empty());
    }

    /// A full finding that names a search shows the leave it gives under the
    /// finding, until when, and once it has run out, when it did.
    #[test]
    fn a_found_matter_shows_its_leave_to_search_and_when_it_ran_out() {
        let mut app = case_page_app();
        app.world_mut().resource_mut::<PlayerCase>().inquiries = vec![CaseInquiry {
            id: "dev_findings_candles".into(),
            title: "The candles".into(),
            reviewer: "Gude Tarn".into(),
            review_at: None,
            finding: Some(CaseFinding {
                full: true,
                text: "The desk is to be searched.".into(),
                held: "the Snuffing, day 1".into(),
            }),
            warrant: Some(CaseWarrant {
                what: "the desk".into(),
                until: "21:00 on day 4".into(),
                live: true,
            }),
            accounts: Vec::new(),
        }];
        app.update();
        assert_eq!(
            lines(&mut app)[..4],
            [
                "The candles",
                "Reviewer: Gude Tarn",
                "Reviewed at the Snuffing, day 1: The desk is to be searched.",
                "LEAVE ON THE FINDING — the desk, until 21:00 on day 4",
            ]
        );

        app.world_mut().resource_mut::<PlayerCase>().inquiries[0]
            .warrant
            .as_mut()
            .unwrap()
            .live = false;
        app.update();
        assert_eq!(
            lines(&mut app)[3],
            "LEAVE ON THE FINDING — the desk, ran out at 21:00 on day 4"
        );
    }

    /// D05: closing the overlay to walk to the reviewer and opening it again
    /// finds the page where the reader left it.
    #[test]
    fn the_page_keeps_its_place_while_the_overlay_is_closed() {
        let mut app = case_page_app();
        app.update();
        let page = case_page(&mut app);
        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 240.0;
        let place = |app: &App| app.world().get::<ScrollPosition>(page).unwrap().y;

        app.world_mut().resource_mut::<JournalUiState>().open = false;
        app.update();
        assert!(lines(&mut app).is_empty());
        assert_eq!(place(&app), 240.0);

        app.world_mut().resource_mut::<JournalUiState>().open = true;
        app.update();
        assert_eq!(lines(&mut app), ["No matters are before you."]);
        assert_eq!(place(&app), 240.0);
    }

    /// The place kept across closing belongs to the record that was read. A
    /// load replaces that record, so the page opens at the top of the new one,
    /// whether the overlay was closed or open when the world was loaded.
    #[test]
    fn a_loaded_world_opens_the_page_at_its_first_matter() {
        let mut app = case_page_app();
        app.update();
        let page = case_page(&mut app);
        let place = |app: &App| app.world().get::<ScrollPosition>(page).unwrap().y;

        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 600.0;
        app.world_mut().resource_mut::<JournalUiState>().open = false;
        app.update();
        assert_eq!(place(&app), 600.0);
        app.world_mut().write_message(saving::WorldLoaded);
        app.update();
        assert_eq!(place(&app), 0.0);
        app.world_mut().resource_mut::<JournalUiState>().open = true;
        app.update();
        assert_eq!(lines(&mut app), ["No matters are before you."]);
        assert_eq!(place(&app), 0.0);

        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 600.0;
        app.world_mut().write_message(saving::WorldLoaded);
        app.update();
        assert_eq!(place(&app), 0.0);
        // A message is read once: the next frame leaves the reader's place.
        app.world_mut().get_mut::<ScrollPosition>(page).unwrap().y = 120.0;
        app.update();
        assert_eq!(place(&app), 120.0);
    }

    #[test]
    fn a_promise_is_heard_in_i_will_ill_and_i_shall() {
        for line in [
            "I will fetch the reeve.",
            "Wait here, I'll see to it.",
            "That I SHALL not do.",
        ] {
            assert!(sounds_like_a_promise(line), "{line}");
        }
        for line in ["The reeve will hear of it.", "Will you fetch the reeve?"] {
            assert!(!sounds_like_a_promise(line), "{line}");
        }
    }

    #[test]
    fn only_a_new_account_and_a_new_review_are_news_and_the_review_comes_last() {
        let matter = |id: &str, title: &str| CaseInquiry {
            id: id.into(),
            title: title.into(),
            reviewer: "Ewart Toll".into(),
            review_at: None,
            finding: None,
            warrant: None,
            accounts: vec![account("Noll", "saw it themselves", false)],
        };
        let before = vec![
            matter("dev_scaffold", "The scaffold pole"),
            matter("dev_barrow", "The lime barrow"),
        ];
        let mut after = before.clone();
        assert!(notices(&before, &after, &[], &[]).is_empty());

        // Asked again, lodged and awaiting review: the same account still.
        after[0].accounts[0].when = "Lamplight, day 2".into();
        after[0].accounts[0].lodged = true;
        after[0].review_at = Some("High Wick, day 3".into());
        assert!(notices(&before, &after, &[], &[]).is_empty());

        let held = |day: u32| CaseFinding {
            full: false,
            text: "Not established.".into(),
            held: format!("High Wick, day {day}"),
        };
        after[0].finding = Some(held(3));
        after[1]
            .accounts
            .push(account("Clemence", "had it from Noll", false));
        assert_eq!(
            notices(&before, &after, &[], &[]),
            [
                "New account: Clemence on The lime barrow",
                "The review of The scaffold pole was held",
            ]
        );

        // A second review of the same matter is news again.
        let before = after.clone();
        after[0].finding = Some(held(4));
        assert_eq!(
            notices(&before, &after, &[], &[]),
            ["The review of The scaffold pole was held"]
        );
        // And to a record that had nothing, everything is.
        assert_eq!(notices(&[], &after, &[], &[]).len(), 4);
    }

    #[test]
    fn an_answer_settles_its_request_and_only_a_taken_lodging_spends_its_picks() {
        let mut case = PlayerCase::default();
        case.picked.extend([pick("Clemence"), pick("Noll")]);
        case.requests = vec![
            pending("ask", Vec::new()),
            pending("refused", vec![pick("Clemence")]),
            pending("taken", vec![pick("Clemence")]),
        ];
        assert!(case.awaits("ask") && !case.awaits("somebody else's"));

        case.settle("ask", true, "Noll tells you: \"It was fetched.\"".into());
        assert!(!case.awaits("ask"));
        assert_eq!(case.requests[0].state, RequestState::Done);
        assert_eq!(case.requests[0].text, "Noll tells you: \"It was fetched.\"");

        case.settle("refused", false, "Ewart Toll is not here to take it".into());
        assert_eq!(case.requests[1].state, RequestState::BrokenOff);
        assert_eq!(case.requests[1].text, "Ewart Toll is not here to take it");
        assert_eq!(case.picked.len(), 2, "a refusal keeps the draft");

        case.settle("taken", true, "Ewart Toll takes 1 account".into());
        assert_eq!(case.requests.len(), 2);
        assert_eq!(case.picked, BTreeSet::from([pick("Noll")]));

        // A comparison begun gives way to its own row; a telling keeps its row
        // and the picks it told.
        case.requests.push(RequestRow {
            gives_way: true,
            ..pending("examine", Vec::new())
        });
        case.requests.push(pending("tell", Vec::new()));
        case.settle("examine", true, "Noll begins to compare".into());
        case.settle("tell", true, "You tell Noll: \"It was fetched.\"".into());
        let ids: Vec<&str> = case
            .requests
            .iter()
            .map(|row| row.request_id.as_str())
            .collect();
        assert_eq!(ids, ["ask", "refused", "tell"]);
        assert_eq!(case.requests[2].state, RequestState::Done);
        assert_eq!(case.picked, BTreeSet::from([pick("Noll")]));
    }

    fn comparison(state: CaseExaminationState) -> CaseExamination {
        CaseExamination {
            examiner: "Noll".into(),
            doing: "comparing the letter and the deed".into(),
            did: "compared the letter and the deed".into(),
            state,
        }
    }

    /// Each comparison asked for is a row of its own, where it stands: under
    /// way as taken up, held as done, and broken off with the reason. Only a
    /// newly broken-off one is news; a held one is news as the account it
    /// gives.
    #[test]
    fn each_comparison_is_listed_where_it_stands_and_only_a_new_break_is_news() {
        let under_way = comparison(CaseExaminationState::UnderWay {
            when: "done at about 15:04 on day 1".into(),
        });
        let held = comparison(CaseExaminationState::Held {
            at: "15:04 on day 1".into(),
        });
        let broken = comparison(CaseExaminationState::BrokenOff {
            at: "14:50 on day 1".into(),
            why: "you went out of each other's reach".into(),
        });
        let mut app = case_page_app();
        {
            let mut case = app.world_mut().resource_mut::<PlayerCase>();
            case.inquiries = vec![CaseInquiry {
                id: "dev_barrow".into(),
                title: "The lime barrow".into(),
                reviewer: "Ewart Toll".into(),
                review_at: None,
                finding: None,
                warrant: None,
                accounts: Vec::new(),
            }];
            case.examinations = vec![under_way.clone(), held.clone(), broken.clone()];
        }
        app.update();
        let broke = "Noll stopped comparing the letter and the deed at 14:50 on day 1: you went \
                     out of each other's reach";
        let shown = lines(&mut app);
        assert_eq!(
            shown[shown.len() - 4..],
            [
                "REQUESTS".to_string(),
                "UNDER WAY — Noll is comparing the letter and the deed; done at about 15:04 on day 1"
                    .to_string(),
                "DONE — Noll compared the letter and the deed at 15:04 on day 1".to_string(),
                format!("BROKEN OFF — {broke}"),
            ]
        );

        assert_eq!(
            notices(
                &[],
                &[],
                std::slice::from_ref(&under_way),
                std::slice::from_ref(&broken)
            ),
            [broke]
        );
        let already = std::slice::from_ref(&broken);
        assert!(notices(&[], &[], already, already).is_empty());
        assert!(notices(&[], &[], &[under_way], &[held]).is_empty());
        // Renamed since, by an introduction or a paper gone, the same ending
        // is not news again; another examiner's like ending is.
        let renamed = CaseExamination {
            examiner: "Noll Arbe".into(),
            doing: "comparing the letter and the something".into(),
            did: "compared the letter and the something".into(),
            ..broken.clone()
        };
        assert!(notices(&[], &[], already, std::slice::from_ref(&renamed)).is_empty());
        let another = CaseExamination {
            examiner: "Wenna".into(),
            ..broken.clone()
        };
        assert_eq!(
            notices(&[], &[], already, &[renamed, another]),
            [broke.replacen("Noll", "Wenna", 1)]
        );
    }

    /// A walk (M8) is listed as a comparison is, in its own words: accepted
    /// while it waits for the hoist, under way while the load goes up,
    /// walked, or stopped and why, before it set off as well as after.
    #[test]
    fn a_walk_is_listed_waiting_on_its_way_walked_or_stopped() {
        let walk = |state| CaseExamination {
            examiner: "Noll".into(),
            doing: "walking the upper way and back".into(),
            did: "walked the upper way and back".into(),
            state,
        };
        let waiting = |state| CaseExamination {
            doing: "waiting to walk the upper way and back".into(),
            ..walk(state)
        };
        let mut app = case_page_app();
        {
            let mut case = app.world_mut().resource_mut::<PlayerCase>();
            case.inquiries = vec![CaseInquiry {
                id: "dev_hoist".into(),
                title: "The hoist".into(),
                reviewer: "Ewart Toll".into(),
                review_at: None,
                finding: None,
                warrant: None,
                accounts: Vec::new(),
            }];
            case.examinations = vec![
                waiting(CaseExaminationState::Waiting {
                    when: "they start when the hoist next lifts".into(),
                }),
                walk(CaseExaminationState::UnderWay {
                    when: "the load is going up".into(),
                }),
                walk(CaseExaminationState::Held {
                    at: "07:30 on day 1".into(),
                }),
                walk(CaseExaminationState::BrokenOff {
                    at: "07:31 on day 1".into(),
                    why: "the load was nearly up before they were back".into(),
                }),
                waiting(CaseExaminationState::BrokenOff {
                    at: "07:22 on day 1".into(),
                    why: "you were not there to see them set off".into(),
                }),
            ];
        }
        app.update();
        let shown = lines(&mut app);
        assert_eq!(
            shown[shown.len() - 6..],
            [
                "REQUESTS",
                "ACCEPTED — Noll is waiting to walk the upper way and back; they start when the \
                 hoist next lifts",
                "UNDER WAY — Noll is walking the upper way and back; the load is going up",
                "DONE — Noll walked the upper way and back at 07:30 on day 1",
                "BROKEN OFF — Noll stopped walking the upper way and back at 07:31 on day 1: the \
                 load was nearly up before they were back",
                "BROKEN OFF — Noll stopped waiting to walk the upper way and back at 07:22 on \
                 day 1: you were not there to see them set off",
            ]
        );
    }

    #[test]
    fn a_full_request_list_drops_its_oldest_finished_row_first() {
        let (sender, _commands) = crossbeam_channel::bounded(32);
        let handle = BridgeHandle::new(sender, "/tmp".into());
        let mut hud = SmartActorHudState::default();
        let mut case = PlayerCase::default();
        let mut send = |case: &mut PlayerCase, id: usize| {
            let request_id = format!("r{id}");
            let command = BridgeCommand::PlayerAsk {
                request_id: request_id.clone(),
                target_id: model::ActorId("b6clm".into()),
                inquiry_id: "dev_barrow".into(),
            };
            case.send(&handle, &mut hud, command, pending(&request_id, Vec::new()));
        };
        for id in 0..REQUESTS_MAX {
            send(&mut case, id);
        }
        case.settle("r3", false, "too far".into());
        send(&mut case, REQUESTS_MAX);
        let ids: Vec<&str> = case
            .requests
            .iter()
            .map(|row| row.request_id.as_str())
            .collect();
        assert_eq!(ids.len(), REQUESTS_MAX);
        assert!(!ids.contains(&"r3") && ids.contains(&"r0"), "{ids:?}");
        assert_eq!(ids.last(), Some(&"r12"));
    }

    /// The lime barrow's order, issued and then at `state` with `note`.
    fn order(state: OrderState, officer: Option<&str>, note: &str) -> CaseOrder {
        CaseOrder {
            inquiry: "dev_barrow".into(),
            title: "The lime barrow".into(),
            subject: "Noll".into(),
            officer: officer.map(str::to_string),
            state,
            steps: vec![
                (
                    OrderState::Issued,
                    "06:00 on day 1 — on the finding on The lime barrow".into(),
                ),
                (state, format!("07:30 on day 1 — {note}")),
            ],
        }
    }

    fn agreement(id: &str, state: AgreementState, ended: Option<&str>) -> CaseAgreement {
        CaseAgreement {
            id: id.into(),
            line: "Clemence pays you — three sparks paid at the Waning".into(),
            other_party: Some("Clemence".into()),
            state,
            due: None,
            favour: false,
            withhold: Vec::new(),
            breaking_facts: Vec::new(),
            breached: false,
            ended: ended.map(str::to_string),
        }
    }

    /// D07's ten states each read as the request list's word for where the
    /// order stands, its row ending with the step that put it there, and each
    /// agreement's standing as its own word, a favour called in as being
    /// carried.
    #[test]
    fn each_order_and_agreement_state_maps_to_its_request_row() {
        use OrderState::*;
        for (state, row) in [
            (Issued, RequestState::Pending),
            (Received, RequestState::Pending),
            (Assigned, RequestState::UnderWay),
            (Searching, RequestState::UnderWay),
            (Encountered, RequestState::UnderWay),
            (Seized, RequestState::UnderWay),
            (Escorting, RequestState::UnderWay),
            (Committed, RequestState::Accepted),
            (Suspended, RequestState::Pending),
            (Discharged, RequestState::Done),
        ] {
            let case = PlayerCase {
                orders: vec![order(state, None, "not at the kiln gate")],
                ..default()
            };
            let text = format!(
                "The lime barrow: order against Noll — {}, 07:30 on day 1 — not at the kiln gate",
                state.label()
            );
            assert_eq!(review_rows(&case), [(row, text)], "{state:?}");
        }
        let line = "Clemence pays you — three sparks paid at the Waning";
        for (state, favour, ended, row) in [
            (AgreementState::Offered, false, None, RequestState::Pending),
            (
                AgreementState::Accepted,
                false,
                None,
                RequestState::Accepted,
            ),
            (AgreementState::Accepted, true, None, RequestState::UnderWay),
            (
                AgreementState::Kept,
                false,
                Some("paid at the Waning"),
                RequestState::Done,
            ),
            (
                AgreementState::Broken,
                false,
                Some("the withheld matter was lodged before the Waning"),
                RequestState::BrokenOff,
            ),
        ] {
            let case = PlayerCase {
                agreements: vec![CaseAgreement {
                    favour,
                    ..agreement("dev_debt", state, ended)
                }],
                ..default()
            };
            let text = ended.map_or(line.to_string(), |ended| format!("{line} — {ended}"));
            assert_eq!(
                review_rows(&case),
                [(row, text)],
                "{state:?}, favour {favour}"
            );
        }
    }

    /// Under its matter the order says where it stands and who is carrying
    /// it out, then every step; the agreements follow the matters, and only
    /// one still offered has a control to take it up.
    #[test]
    fn a_matter_shows_its_order_and_an_offered_agreement_its_control() {
        let mut app = case_page_app();
        {
            let mut case = app.world_mut().resource_mut::<PlayerCase>();
            case.inquiries = vec![CaseInquiry {
                id: "dev_barrow".into(),
                title: "The lime barrow".into(),
                reviewer: "Ewart Toll".into(),
                review_at: None,
                finding: None,
                warrant: None,
                accounts: Vec::new(),
            }];
            case.orders = vec![order(
                OrderState::Escorting,
                Some("Jos Fitch"),
                "to The Stone House",
            )];
            case.agreements = vec![
                agreement("dev_debt", AgreementState::Offered, None),
                agreement("dev_hush", AgreementState::Kept, Some("paid at the Waning")),
            ];
        }
        app.update();
        let line = "Clemence pays you — three sparks paid at the Waning";
        let kept = format!("{line} — paid at the Waning");
        let (offered_row, kept_row) = (format!("PENDING — {line}"), format!("DONE — {kept}"));
        assert_eq!(
            lines(&mut app),
            [
                "The lime barrow",
                "Reviewer: Ewart Toll — nothing lodged yet",
                "ORDER against Noll — ESCORTING — Jos Fitch",
                "ISSUED — 06:00 on day 1 — on the finding on The lime barrow",
                "ESCORTING — 07:30 on day 1 — to The Stone House",
                "Ask about this",
                "Lodge 0 with Ewart Toll",
                "Tell someone",
                "Lodged under seal: only Ewart Toll reads it.",
                "Ask someone to examine or demonstrate",
                "AGREEMENTS",
                line,
                "Agree to this",
                kept.as_str(),
                "REQUESTS",
                "UNDER WAY — The lime barrow: order against Noll — ESCORTING, 07:30 on day 1 — to \
                 The Stone House",
                offered_row.as_str(),
                kept_row.as_str(),
            ]
        );
        let world = app.world_mut();
        let mut buttons = world.query::<&Name>();
        let agree: Vec<&str> = buttons
            .iter(world)
            .map(Name::as_str)
            .filter(|name| name.starts_with("Case agree: "))
            .collect();
        assert_eq!(agree, ["Case agree: dev_debt"]);
    }

    /// Each agreement says when it falls due, a favour is called in and two
    /// of the cast are brought to agree, each matter says that its lodging is
    /// sealed and whose agreement with the player it would break, without
    /// repeating the terms, and the player's own watch is a row of the request
    /// list in the second person. Only a newly broken-off watch is news.
    #[test]
    fn agreements_say_when_they_fall_due_and_a_lodge_what_it_breaks() {
        let mut app = case_page_app();
        let hush = CaseAgreement {
            line: "Renna pays you — two sparks paid now".into(),
            other_party: Some("Renna".into()),
            due: Some("due at the Waning, day 0".into()),
            withhold: vec!["dev_after_seal".into(), "dev_after_butter".into()],
            ..agreement("dev_after_hush", AgreementState::Accepted, None)
        };
        let favour = CaseAgreement {
            line: "Clemence pays you — one thing carried to the shelf".into(),
            due: Some("carried by the end of the Waning, day 0 if called in now".into()),
            favour: true,
            ..agreement("dev_after_favour", AgreementState::Offered, None)
        };
        let brokered = CaseAgreement {
            line: "Renna pays Clemence — two sparks for the short butter".into(),
            other_party: None,
            due: Some("falls due at the Waning, day 0 if agreed now".into()),
            ..agreement("dev_after_amends", AgreementState::Offered, None)
        };
        let watching = CaseExamination {
            examiner: "You".into(),
            doing: "watching Renna carry the packet".into(),
            did: "watched Renna carry the packet from the shelf".into(),
            state: CaseExaminationState::UnderWay {
                when: "carried from the shelf, watched since 17:02 on day 0".into(),
            },
        };
        let matter = |id: &str, title: &str| CaseInquiry {
            id: id.into(),
            title: title.into(),
            reviewer: "Gude Dask".into(),
            review_at: None,
            finding: None,
            warrant: None,
            accounts: Vec::new(),
        };
        {
            let mut case = app.world_mut().resource_mut::<PlayerCase>();
            case.inquiries = vec![
                matter("dev_after_seal", "The light stone"),
                matter("dev_after_butter", "The short butter"),
            ];
            case.agreements = vec![hush.clone(), favour, brokered];
            case.watch = Some(watching.clone());
        }
        app.update();
        let shown = lines(&mut app);
        // The hush's terms are listed once, under AGREEMENTS (and its row
        // under REQUESTS); each matter it withholds only names its payer.
        assert_eq!(
            shown,
            [
                "The light stone",
                "Reviewer: Gude Dask — nothing lodged yet",
                "Ask about this",
                "Lodge 0 with Gude Dask",
                "Tell someone",
                "Lodged under seal: only Gude Dask reads it.",
                "Lodging this breaks your agreement with Renna",
                "The short butter",
                "Reviewer: Gude Dask — nothing lodged yet",
                "Ask about this",
                "Lodge 0 with Gude Dask",
                "Tell someone",
                "Lodged under seal: only Gude Dask reads it.",
                "Lodging this breaks your agreement with Renna",
                "Ask someone to examine or demonstrate",
                "AGREEMENTS",
                "Renna pays you — two sparks paid now",
                "Due at the Waning, day 0",
                "Clemence pays you — one thing carried to the shelf",
                "Carried by the end of the Waning, day 0 if called in now",
                "Call in this favour",
                "Renna pays Clemence — two sparks for the short butter",
                "Falls due at the Waning, day 0 if agreed now",
                "Bring them to agree",
                "REQUESTS",
                "UNDER WAY — You are watching Renna carry the packet; carried from the shelf, \
                 watched since 17:02 on day 0",
                "ACCEPTED — Renna pays you — two sparks paid now",
                "PENDING — Clemence pays you — one thing carried to the shelf",
                "PENDING — Renna pays Clemence — two sparks for the short butter",
            ]
        );

        let broken = CaseExamination {
            state: CaseExaminationState::BrokenOff {
                at: "17:03 on day 0".into(),
                why: "Renna passed behind a wall".into(),
            },
            ..watching.clone()
        };
        let line = "You stopped watching Renna carry the packet at 17:03 on day 0: Renna passed \
                    behind a wall";
        assert_eq!(watch_notice(None, Some(&watching)), None);
        assert_eq!(
            watch_notice(Some(&watching), Some(&broken)).as_deref(),
            Some(line)
        );
        assert_eq!(watch_notice(None, Some(&broken)).as_deref(), Some(line));
        assert_eq!(watch_notice(Some(&broken), Some(&broken)), None);
        let held = CaseExamination {
            state: CaseExaminationState::Held {
                at: "17:05 on day 0".into(),
            },
            did: "watched Renna carry the packet from the shelf to the desk".into(),
            ..watching
        };
        assert_eq!(watch_notice(Some(&broken), Some(&held)), None);
        let case = PlayerCase {
            watch: Some(held),
            ..default()
        };
        assert_eq!(
            review_rows(&case),
            [(
                RequestState::Done,
                "You watched Renna carry the packet from the shelf to the desk at 17:05 on day 0"
                    .to_string()
            )]
        );
        // A picked account of a fact the hush withholds says telling it
        // breaks the hush; breached, the hush says so and warns of nothing.
        {
            let mut case = app.world_mut().resource_mut::<PlayerCase>();
            case.inquiries[0].accounts = vec![account("p0091", "her own eyes", false)];
            case.picked.insert(pick("p0091"));
            case.agreements = vec![CaseAgreement {
                breaking_facts: vec![FactId::from_raw("dev.barrow")],
                ..hush.clone()
            }];
        }
        app.update();
        let shown = lines(&mut app);
        let telling = "Telling this to anybody but its payer breaks your agreement with Renna";
        assert_eq!(
            shown.iter().filter(|line| *line == telling).count(),
            1,
            "only under the matter with the pick: {shown:?}"
        );
        app.world_mut().resource_mut::<PlayerCase>().agreements = vec![CaseAgreement {
            breached: true,
            due: Some(
                "breached: an account of a withheld matter was told; it breaks at the Waning, \
                 day 0"
                    .into(),
            ),
            ..hush.clone()
        }];
        app.update();
        let shown = lines(&mut app);
        assert!(
            !shown
                .iter()
                .any(|line| line.contains("breaks your agreement")),
            "{shown:?}"
        );
        for line in [
            "Breached: an account of a withheld matter was told; it breaks at the Waning, day 0",
            "ACCEPTED — Renna pays you — two sparks paid now — breached by you",
        ] {
            assert!(
                shown.iter().any(|shown| shown == line),
                "{line} in {shown:?}"
            );
        }

        // Decided, the hush withholds nothing more.
        let kept = CaseAgreement {
            state: AgreementState::Kept,
            due: None,
            ..hush
        };
        app.world_mut().resource_mut::<PlayerCase>().agreements = vec![kept];
        app.update();
        assert!(
            !lines(&mut app)
                .iter()
                .any(|line| line.contains("breaks your agreement"))
        );
    }

    /// A step is news once, however a full log has moved it along; an
    /// agreement is news each time its standing changes.
    #[test]
    fn each_new_order_step_and_agreement_change_is_news_once() {
        let before = vec![order(OrderState::Searching, None, "the kiln gate")];
        let mut after = before.clone();
        assert!(order_notices(&before, &after, &[], &[]).is_empty());
        after[0].state = OrderState::Suspended;
        after[0].steps.extend([
            (
                OrderState::Searching,
                "08:00 on day 1 — not at the kiln gate".to_string(),
            ),
            (
                OrderState::Suspended,
                "08:00 on day 1 — no known place to look".to_string(),
            ),
        ]);
        assert_eq!(
            order_notices(&before, &after, &[], &[]),
            [
                "Order on The lime barrow: SEARCHING — 08:00 on day 1 — not at the kiln gate",
                "Order on The lime barrow: SUSPENDED — 08:00 on day 1 — no known place to look",
            ]
        );
        // A full log drops its second step to make room for the next.
        let mut full = after.clone();
        full[0].steps.remove(1);
        full[0]
            .steps
            .push((OrderState::Suspended, "09:00 on day 1 — called away".into()));
        assert_eq!(
            order_notices(&after, &full, &[], &[]),
            ["Order on The lime barrow: SUSPENDED — 09:00 on day 1 — called away"]
        );
        assert_eq!(order_notices(&[], &before, &[], &[]).len(), 2);

        let offered = [agreement("dev_debt", AgreementState::Offered, None)];
        let made = [agreement("dev_debt", AgreementState::Accepted, None)];
        let kept = [agreement(
            "dev_debt",
            AgreementState::Kept,
            Some("paid at the Waning"),
        )];
        let line = "Clemence pays you — three sparks paid at the Waning";
        assert!(order_notices(&[], &[], &offered, &offered).is_empty());
        assert_eq!(
            order_notices(&[], &[], &offered, &made),
            [format!("Agreement made: {line}")]
        );
        assert_eq!(
            order_notices(&[], &[], &made, &kept),
            [format!("Agreement kept: {line} — paid at the Waning")]
        );
    }
}
