use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use leptos_router::nested_router::Outlet;
use crate::models::server_wizard::{ClusterOption, ProbedServerInfo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbePhase {
    Initial,
    Validating,
    Valid,
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthPhase {
    Default,
    Pending,
    Failure,
    Success,
}

#[derive(Clone, Copy)]
pub struct AddServerWizardState {
    pub address: RwSignal<String>,
    pub port: RwSignal<String>,
    pub probe_phase: RwSignal<ProbePhase>,
    pub probed_server: RwSignal<Option<ProbedServerInfo>>,
    pub probe_error: RwSignal<Option<String>>,

    pub hmac_key_input: RwSignal<String>,
    pub selected_hmac_key_ids: RwSignal<Vec<String>>,
    pub auth_phase: RwSignal<AuthPhase>,

    pub cluster_input: RwSignal<String>,
    pub selected_cluster_ids: RwSignal<Vec<String>>,
    pub selected_tags: RwSignal<Vec<String>>,
    pub note: RwSignal<String>,
}

impl AddServerWizardState {
    pub fn new() -> Self {
        Self {
            address: RwSignal::new(String::new()),
            port: RwSignal::new("27015".to_string()),
            probe_phase: RwSignal::new(ProbePhase::Initial),
            probed_server: RwSignal::new(None),
            probe_error: RwSignal::new(None),
            hmac_key_input: RwSignal::new(String::new()),
            selected_hmac_key_ids: RwSignal::new(Vec::new()),
            auth_phase: RwSignal::new(AuthPhase::Default),
            cluster_input: RwSignal::new(String::new()),
            selected_cluster_ids: RwSignal::new(Vec::new()),
            selected_tags: RwSignal::new(Vec::new()),
            note: RwSignal::new(String::new()),
        }
    }

    pub fn reset(&self) {
        self.address.set(String::new());
        self.port.set("27015".to_string());
        self.probe_phase.set(ProbePhase::Initial);
        self.probed_server.set(None);
        self.probe_error.set(None);
        self.hmac_key_input.set(String::new());
        self.selected_hmac_key_ids.set(Vec::new());
        self.auth_phase.set(AuthPhase::Default);
        self.cluster_input.set(String::new());
        self.selected_cluster_ids.set(Vec::new());
        self.selected_tags.set(Vec::new());
        self.note.set(String::new());
    }
}

#[component]
pub fn AddServerWizardShell() -> impl IntoView {
    provide_context(AddServerWizardState::new());
    view! { <Outlet /> }
}