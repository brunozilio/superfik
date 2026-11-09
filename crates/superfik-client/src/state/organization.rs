//! The team this app belongs to, as its server last told it: who the users
//! are and who this app signed in as. The app reaches the server from
//! Settings › Server (`server_link`), where its admins also add and remove
//! users.

use superfik_core::Member;
use superfik_core::access::{Colleague, OrgRole};
use superfik_protocol::ClientCommand;

use super::{Effect, Session};

/// What happens in Settings › Server (`Action::Organization`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgAction {
    /// An approver allows (`true`) or denies the `n`th waiting ask.
    AnswerDelegated(usize, bool),
    /// An admin removes the `n`th item of the library.
    RemoveFromLibrary(usize),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrganizationState {
    /// Who the organization's server welcomed; `None` alone.
    pub me: Option<Member>,
    /// Active members, as listed by the organization's server.
    pub members: Vec<Colleague>,
    /// Asks members handed to the approvers (listed to approvers only).
    pub delegated: Vec<superfik_core::delegation::DelegatedAsk>,
    /// The skills and agents the organization published.
    pub library: Vec<superfik_core::library::LibraryItem>,
    /// The organization's policy, and what this member spent this month.
    pub policy: superfik_core::policy::Policy,
    pub spent_usd: f64,
    /// Everyone's spending this month (owners and admins).
    pub usage: Vec<superfik_protocol::MemberUsage>,
    /// The organization's teams, and the one whose members are being set.
    pub teams: Vec<superfik_core::sharing::Team>,
    pub team_open: Option<superfik_core::TeamId>,
}

impl OrganizationState {
    pub fn joined(&self) -> bool {
        self.me.is_some()
    }

    pub fn members_listed(&mut self, mut members: Vec<Colleague>) {
        members.sort_by_key(|member| member.name.to_lowercase());
        self.members = members;
    }
}

impl Session {
    /// Whether this member governs the organization (policy, library,
    /// teams, spending, users): an owner or admin of its server.
    pub fn manages_organization(&self) -> bool {
        let manager = |role: OrgRole| matches!(role, OrgRole::Owner | OrgRole::Admin);
        let Some(me) = self.organization.me else { return false };
        self.organization.members.iter().any(|member| member.user == me.user && manager(member.role))
    }

    pub(super) fn organization_action(&mut self, action: OrgAction) -> Vec<Effect> {
        match action {
            OrgAction::AnswerDelegated(index, allow) => self.answer_delegated(index, allow),
            OrgAction::RemoveFromLibrary(index) => self.remove_from_library(index),
        }
    }

    /// Asks for the members when the app belongs to an organization.
    pub(super) fn refresh_members(&self) -> Vec<Effect> {
        if self.organization.joined() {
            // Spending is for owners and admins; others would only hear "no".
            let usage = self.manages_organization().then_some(ClientCommand::ListUsage);
            [ClientCommand::ListMembers, ClientCommand::ListDelegated, ClientCommand::ListTeams]
                .into_iter()
                .chain(usage)
                .map(|command| Effect::Command(Box::new(command)))
                .collect()
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use superfik_core::{OrgId, Principal, UserId};
    use superfik_protocol::{PROTOCOL_VERSION, ServerEvent};

    use super::*;
    use crate::state::tests::commands;
    use crate::state::{Action, SettingsPane};

    fn colleague(name: &str, role: OrgRole) -> Colleague {
        Colleague { user: UserId::new(), name: name.into(), role, pending: false }
    }

    fn joined() -> (Session, Member) {
        let mut session = Session::default();
        let me = Member { user: UserId::new(), org: OrgId::new() };
        let welcome = ServerEvent::Welcome { version: PROTOCOL_VERSION, principal: Principal::Member(me) };
        session.apply(Action::Server(welcome), 0.0);
        (session, me)
    }

    #[test]
    fn members_are_listed_by_name() {
        let mut session = Session::default();
        let members = vec![colleague("bia", OrgRole::Member), colleague("Ana", OrgRole::Member)];
        session.apply(Action::Server(ServerEvent::Members(members)), 0.0);
        let names: Vec<&str> = session.organization.members.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Ana", "bia"]);
    }

    #[test]
    fn the_server_pane_asks_for_members_only_once_joined() {
        let mut alone = Session::default();
        let effects = alone.apply(Action::ShowSettingsPane(SettingsPane::Server), 0.0);
        assert!(!commands(&effects).iter().any(|c| matches!(c, ClientCommand::ListMembers)));
        let (mut session, _) = joined();
        let effects = session.apply(Action::ShowSettingsPane(SettingsPane::Server), 0.0);
        assert!(commands(&effects).iter().any(|c| matches!(c, ClientCommand::ListMembers)));
    }

    #[test]
    fn the_servers_admins_manage_its_governance() {
        let (mut session, me) = joined();
        assert!(!session.manages_organization());
        let admin = Colleague { user: me.user, ..colleague("Olga", OrgRole::Admin) };
        session.apply(Action::Server(ServerEvent::Members(vec![admin])), 0.0);
        assert!(session.manages_organization());
    }
}
