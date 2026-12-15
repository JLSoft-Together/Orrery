use core_vm::derive::resources::{port_rows, ResourcesView};
use core_vm::derive::statusbar::{status_bar, Cell, Metric, QuotaSource, StatusBarInput, UpdateInfo};
use core_vm::state::MonitorState;
use core_store::model::TerminalStatus;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostStatus {
    pub machines: Metric<u32>,
    pub update: Option<UpdateInfo>,
    pub locale: String,
    pub tasks: usize,
    pub machine_name: String,
}

pub fn cells_of(state: &MonitorState, host: &HostStatus, now_ms: i64) -> Vec<Cell> {
    let mut view = ResourcesView::new();
    let report = state.resources.as_ref();
    if let Some(v) = report {
        view.set_value(v);
    }
    let report = view.report();
    let terminals = state.terminals.values().filter(|t| t.status != TerminalStatus::Stale).count() as u32;
    let ram = report.map_or(Metric::default(), |r| Metric::fresh(r.totals.ram_bytes as f64));
    let ports = report.map_or(Metric::default(), |r| Metric::fresh(port_rows(Some(r)).len() as u32));
    let locale = if host.locale.is_empty() { "en" } else { host.locale.as_str() };
    status_bar(&StatusBarInput {
        quota: QuotaSource { claude: state.extras.limits.as_ref(), codex: state.extras.codex_limits.as_ref(), full_at_of: None },
        now_ms: now_ms as f64,
        locale,
        ram_bytes: ram,
        terminals: Metric::fresh(terminals),
        ports,
        machines: host.machines,
        update: host.update.as_ref(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::derive::statusbar::CellId;

    #[test]
    fn without_a_resource_report_ram_and_ports_are_hidden_and_host_metrics_show() {
        let state = MonitorState::default();
        let host = HostStatus { machines: Metric::fresh(2), update: Some(UpdateInfo { version: Some("1.2.3".into()), ready: true }), ..HostStatus::default() };
        let ids: Vec<CellId> = cells_of(&state, &host, 0).iter().map(|c| c.id).collect();
        assert_eq!(ids, vec![CellId::Terminals, CellId::Machines, CellId::Update]);
        let bare: Vec<CellId> = cells_of(&state, &HostStatus::default(), 0).iter().map(|c| c.id).collect();
        assert_eq!(bare, vec![CellId::Terminals]);
    }
}
