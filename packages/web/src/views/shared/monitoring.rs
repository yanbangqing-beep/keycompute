use client_api::api::admin::MonitoringTraceEntry;
use dioxus::prelude::*;
use ui::{Badge, BadgeVariant, Table, TableHead};

use crate::hooks::use_i18n::use_i18n;
use crate::services::{api_client::with_auto_refresh, monitoring_service};
use crate::stores::{auth_store::AuthStore, user_store::UserStore};
use crate::views::shared::accounts::NoPermissionView;

#[component]
pub fn Monitoring() -> Element {
    let i18n = use_i18n();
    let user_store = use_context::<UserStore>();
    let auth_store = use_context::<AuthStore>();
    let is_admin = user_store
        .info
        .read()
        .as_ref()
        .map(|u| u.is_admin())
        .unwrap_or(false);

    if !is_admin {
        return rsx! { NoPermissionView { resource: i18n.t("page.monitoring").to_string() } };
    }

    let overview = use_resource(move || async move {
        with_auto_refresh(auth_store, |token| async move {
            monitoring_service::overview(&token).await
        })
        .await
    });

    rsx! {
        div { class: "page-container monitoring-page",
            div { class: "page-header",
                div {
                    h1 { class: "page-title", {i18n.t("page.monitoring")} }
                    p { class: "page-description", {i18n.t("monitoring.subtitle")} }
                }
            }

            match overview() {
                None => rsx! { p { class: "text-secondary", {i18n.t("table.loading")} } },
                Some(Err(ref e)) => rsx! {
                    div { class: "alert alert-error",
                        p { "{i18n.t(\"common.load_failed\")}: {e}" }
                    }
                },
                Some(Ok(ref data)) => rsx! {
                    div { class: "section",
                        div { class: "monitoring-hero-row",
                            div {
                                h2 { class: "section-title", {i18n.t("monitoring.control_plane")} }
                                p { class: "text-secondary", {i18n.t("monitoring.control_plane_desc")} }
                            }
                            Badge { variant: BadgeVariant::Neutral, {i18n.t("monitoring.read_only")} }
                        }
                        div { class: "stats-grid",
                            StatCard { label: i18n.t("monitoring.online_nodes").to_string(), value: data.summary.online_nodes.to_string(), meta: i18n.t("monitoring.online_nodes_desc").to_string() }
                            StatCard { label: i18n.t("monitoring.active_tasks").to_string(), value: data.summary.active_node_tasks.to_string(), meta: i18n.t("monitoring.active_tasks_desc").to_string() }
                            StatCard { label: i18n.t("monitoring.succeeded_tasks").to_string(), value: data.summary.succeeded_node_tasks.to_string(), meta: i18n.t("monitoring.succeeded_tasks_desc").to_string() }
                            StatCard { label: i18n.t("monitoring.avg_latency").to_string(), value: format_duration(data.summary.avg_node_latency_ms), meta: i18n.t("monitoring.avg_latency_desc").to_string() }
                        }
                    }

                    div { class: "monitoring-grid",
                        div { class: "section monitoring-flow-section",
                            h2 { class: "section-title", {i18n.t("monitoring.flow_title")} }
                            div { class: "monitoring-flow",
                                FlowStep { label: i18n.t("monitoring.flow_gateway").to_string(), desc: i18n.t("monitoring.flow_gateway_desc").to_string() }
                                FlowStep { label: i18n.t("monitoring.flow_queue").to_string(), desc: i18n.t("monitoring.flow_queue_desc").to_string() }
                                FlowStep { label: i18n.t("monitoring.flow_node").to_string(), desc: i18n.t("monitoring.flow_node_desc").to_string() }
                                FlowStep { label: i18n.t("monitoring.flow_usage").to_string(), desc: i18n.t("monitoring.flow_usage_desc").to_string() }
                            }
                        }

                        div { class: "section monitoring-health-section",
                            h2 { class: "section-title", {i18n.t("monitoring.health_title")} }
                            div { class: "monitoring-health-list",
                                if data.nodes.is_empty() {
                                    div { class: "table-empty-content",
                                        div { class: "table-empty-mark" }
                                        p { class: "table-empty-text", {i18n.t("monitoring.no_nodes")} }
                                    }
                                }
                                for node in data.nodes.iter() {
                                    div { class: "monitoring-node-card",
                                        div { class: "monitoring-node-head",
                                            div {
                                                p { class: "monitoring-node-name", "{node.display_name}" }
                                                p { class: "monitoring-node-meta", "{short_id(&node.id)}" }
                                            }
                                            NodeStatusBadge { status: node.status.clone() }
                                        }
                                        div { class: "monitoring-node-stats",
                                            span { "{i18n.t(\"monitoring.active\")}: {node.active_tasks}" }
                                            span { "{i18n.t(\"monitoring.succeeded\")}: {node.succeeded_tasks}" }
                                            span { "{i18n.t(\"monitoring.failed\")}: {node.failed_tasks}" }
                                        }
                                        div { class: "account-models",
                                            for model in accepted_models(&node.accepted_models_json).iter() {
                                                span { class: "account-model-chip", "{model}" }
                                            }
                                            if accepted_models(&node.accepted_models_json).is_empty() {
                                                span { class: "account-model-chip account-model-chip-muted", {i18n.t("node_gateway.no_models")} }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "section",
                        h2 { class: "section-title", {i18n.t("monitoring.traces_title")} }
                        div { class: "monitoring-trace-list",
                            if data.traces.is_empty() {
                                div { class: "table-empty-content",
                                    div { class: "table-empty-mark" }
                                    p { class: "table-empty-text", {i18n.t("monitoring.no_traces")} }
                                }
                            }
                            for trace in data.traces.iter() {
                                TraceCard { trace: trace.clone() }
                            }
                        }
                    }

                    div { class: "section",
                        h2 { class: "section-title", {i18n.t("monitoring.records_title")} }
                        Table {
                            empty: data.traces.is_empty(),
                            empty_text: i18n.t("monitoring.no_traces"),
                            col_count: 7,
                            thead {
                                tr {
                                    TableHead { {i18n.t("monitoring.request")} }
                                    TableHead { {i18n.t("pricing.model_name")} }
                                    TableHead { {i18n.t("table.status")} }
                                    TableHead { {i18n.t("monitoring.node")} }
                                    TableHead { {i18n.t("monitoring.duration")} }
                                    TableHead { {i18n.t("monitoring.tokens")} }
                                    TableHead { {i18n.t("monitoring.queued_at")} }
                                }
                            }
                            tbody {
                                for trace in data.traces.iter() {
                                    tr {
                                        td { span { class: "account-id", "{short_id(&trace.request_id)}" } }
                                        td { "{trace.model}" }
                                        td { TaskStatusBadge { status: trace.status.clone() } }
                                        td { "{trace.node_name.as_deref().unwrap_or(\"—\")}" }
                                        td { "{format_duration(trace.duration_ms)}" }
                                        td { "{trace.total_tokens.map(|v| v.to_string()).unwrap_or_else(|| \"—\".to_string())}" }
                                        td { span { class: "account-time-value", "{trace.queued_at}" } }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "monitoring-summary-line text-secondary",
                        "{i18n.t(\"monitoring.total_usage_logs\")}: {data.summary.total_usage_logs} · {i18n.t(\"monitoring.total_node_tasks\")}: {data.summary.total_node_tasks} · {i18n.t(\"monitoring.failed_tasks\")}: {data.summary.failed_node_tasks}"
                    }
                },
            }
        }
    }
}

#[component]
fn StatCard(label: String, value: String, meta: String) -> Element {
    rsx! {
        div { class: "stat-card",
            p { class: "stat-label", "{label}" }
            p { class: "stat-value", "{value}" }
            p { class: "stat-meta", "{meta}" }
        }
    }
}

#[component]
fn FlowStep(label: String, desc: String) -> Element {
    rsx! {
        div { class: "monitoring-flow-step",
            span { class: "monitoring-flow-dot" }
            div {
                p { class: "monitoring-flow-label", "{label}" }
                p { class: "monitoring-flow-desc", "{desc}" }
            }
        }
    }
}

#[component]
fn TraceCard(trace: MonitoringTraceEntry) -> Element {
    let i18n = use_i18n();
    rsx! {
        div { class: "monitoring-trace-card",
            div { class: "monitoring-trace-head",
                div {
                    div { class: "monitoring-trace-title",
                        span { "{trace.model}" }
                        span { class: "account-id", "{short_id(&trace.request_id)}" }
                    }
                    p { class: "monitoring-trace-meta",
                        "{i18n.t(\"monitoring.task\")}: {short_id(&trace.task_id)} · {i18n.t(\"monitoring.lease\")}: {trace.lease_id.as_deref().map(short_id).unwrap_or_else(|| \"—\".to_string())}"
                    }
                }
                TaskStatusBadge { status: trace.status.clone() }
            }
            div { class: "monitoring-trace-steps",
                TraceStage { label: i18n.t("monitoring.stage_queued").to_string(), value: trace.queued_at.clone(), active: true }
                TraceStage { label: i18n.t("monitoring.stage_claimed").to_string(), value: trace.claimed_at.clone().unwrap_or_else(|| "—".to_string()), active: trace.claimed_at.is_some() }
                TraceStage { label: i18n.t("monitoring.stage_finished").to_string(), value: trace.finished_at.clone().unwrap_or_else(|| "—".to_string()), active: trace.finished_at.is_some() }
                TraceStage { label: i18n.t("monitoring.stage_usage").to_string(), value: trace.usage_status.clone().unwrap_or_else(|| "—".to_string()), active: trace.usage_status.is_some() }
            }
            div { class: "monitoring-trace-footer",
                span { "{i18n.t(\"monitoring.node\")}: {trace.node_name.as_deref().unwrap_or(\"—\")}" }
                span { "{i18n.t(\"monitoring.duration\")}: {format_duration(trace.duration_ms)}" }
                span { "{i18n.t(\"monitoring.submissions\")}: {trace.submissions_count}" }
                span { "{i18n.t(\"monitoring.amount\")}: {trace.amount.as_deref().unwrap_or(\"—\")}" }
            }
        }
    }
}

#[component]
fn TraceStage(label: String, value: String, active: bool) -> Element {
    let cls = if active {
        "monitoring-trace-stage active"
    } else {
        "monitoring-trace-stage"
    };
    rsx! {
        div { class: "{cls}",
            span { class: "monitoring-stage-dot" }
            div {
                p { class: "monitoring-stage-label", "{label}" }
                p { class: "monitoring-stage-value", "{value}" }
            }
        }
    }
}

#[component]
fn NodeStatusBadge(status: String) -> Element {
    let i18n = use_i18n();
    let variant = match status.as_str() {
        "online" => BadgeVariant::Success,
        "excluded" => BadgeVariant::Error,
        "offline" => BadgeVariant::Warning,
        _ => BadgeVariant::Neutral,
    };
    let label = match status.as_str() {
        "online" => i18n.t("node_gateway.status_online"),
        "offline" => i18n.t("node_gateway.status_offline"),
        "excluded" => i18n.t("node_gateway.status_excluded"),
        _ => status.as_str(),
    };
    rsx! { Badge { variant, "{label}" } }
}

#[component]
fn TaskStatusBadge(status: String) -> Element {
    let i18n = use_i18n();
    let variant = match status.as_str() {
        "succeeded" => BadgeVariant::Success,
        "failed" | "expired" => BadgeVariant::Error,
        "leased" => BadgeVariant::Warning,
        "queued" => BadgeVariant::Neutral,
        _ => BadgeVariant::Neutral,
    };
    let label = match status.as_str() {
        "queued" => i18n.t("node_gateway.task_queued"),
        "leased" => i18n.t("node_gateway.task_leased"),
        "succeeded" => i18n.t("node_gateway.task_succeeded"),
        "failed" => i18n.t("node_gateway.task_failed"),
        "expired" => i18n.t("node_gateway.task_expired"),
        _ => status.as_str(),
    };
    rsx! { Badge { variant, "{label}" } }
}

fn accepted_models(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .map(|models| {
            models
                .iter()
                .filter_map(|model| model.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn format_duration(ms: Option<i64>) -> String {
    match ms {
        Some(value) if value >= 1000 => format!("{:.1}s", value as f64 / 1000.0),
        Some(value) => format!("{}ms", value),
        None => "—".to_string(),
    }
}

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}
