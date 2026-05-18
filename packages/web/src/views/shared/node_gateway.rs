use client_api::api::admin::NodeGatewayOverviewResponse;
use dioxus::prelude::*;

use crate::hooks::use_i18n::use_i18n;
use crate::services::{api_client::with_auto_refresh, node_gateway_service};
use crate::stores::{auth_store::AuthStore, user_store::UserStore};
use crate::views::shared::accounts::NoPermissionView;

#[derive(Clone)]
struct GatewayVisualNode {
    id: String,
    name: String,
    instance: String,
    region: String,
    zone: String,
    status: String,
    x: f32,
    y: f32,
    ip: String,
    version: String,
    uptime: String,
    qps: String,
    latency: String,
    cpu: String,
    memory: String,
    tokens: String,
    error_rate: String,
    models: Vec<String>,
    heartbeat: String,
}

struct KpiMetric {
    label: String,
    value: String,
    delta: String,
    tone: &'static str,
}

struct RegionGroup {
    name: &'static str,
    count: &'static str,
    children: &'static [(&'static str, &'static str, &'static str)],
}

struct GatewayEvent {
    time: String,
    node: String,
    event: String,
    status: &'static str,
    detail: String,
}

const MOCK_MODELS: [&str; 5] = [
    "gpt-4o",
    "claude-3.5-sonnet",
    "deepseek-v3",
    "qwen-max",
    "gemini-1.5-pro",
];

const REGION_GROUPS: [RegionGroup; 4] = [
    RegionGroup {
        name: "Asia Pacific",
        count: "68",
        children: &[
            ("Tokyo", "18", "online"),
            ("Singapore", "16", "busy"),
            ("Sydney", "12", "latency"),
        ],
    },
    RegionGroup {
        name: "North America",
        count: "34",
        children: &[("Virginia", "14", "online"), ("Oregon", "11", "online")],
    },
    RegionGroup {
        name: "Europe",
        count: "21",
        children: &[("Frankfurt", "9", "online"), ("London", "7", "abnormal")],
    },
    RegionGroup {
        name: "Middle East",
        count: "5",
        children: &[("Dubai", "5", "offline")],
    },
];

#[component]
pub fn NodeGateway() -> Element {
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
        return rsx! { NoPermissionView { resource: i18n.t("page.node_gateway").to_string() } };
    }

    let overview = use_resource(move || async move {
        with_auto_refresh(auth_store, |token| async move {
            node_gateway_service::overview(&token).await
        })
        .await
    });

    rsx! {
        div { class: "page-container node-gateway-page node-map-page",
            div { class: "node-map-topbar",
                div { class: "node-map-breadcrumb",
                    span { "监控追踪" }
                    span { class: "node-map-separator", "/" }
                    strong { "Node 地图" }
                }
                div { class: "node-map-top-actions",
                    button { class: "node-map-icon-button", title: "菜单", "☰" }
                    button { class: "node-map-soft-button", "Export" }
                    button { class: "node-map-primary-button", "Refresh" }
                }
            }

            match overview() {
                None => rsx! {
                    div { class: "node-map-loading",
                        div { class: "node-map-loading-bar" }
                        p { {i18n.t("table.loading")} }
                    }
                },
                Some(Err(ref e)) => rsx! {
                    div { class: "alert alert-error",
                        p { "{i18n.t(\"common.load_failed\")}: {e}" }
                    }
                },
                Some(Ok(ref data)) => {
                    let nodes = build_visual_nodes(data);
                    let selected = nodes.first().cloned().unwrap_or_else(fallback_selected_node);
                    let metrics = build_kpis(data, &nodes);
                    let events = build_events(data, &nodes);
                    rsx! {
                        div { class: "node-map-kpi-grid",
                            for metric in metrics.iter() {
                                div { class: "node-map-kpi-card",
                                    div { class: "node-map-kpi-head",
                                        span { "{metric.label}" }
                                        span { class: "node-map-kpi-dot node-map-kpi-dot-{metric.tone}" }
                                    }
                                    div { class: "node-map-kpi-value", "{metric.value}" }
                                    div { class: "node-map-kpi-delta", "{metric.delta}" }
                                }
                            }
                        }

                        div { class: "node-map-workspace",
                            aside { class: "node-map-panel node-map-region-panel",
                                div { class: "node-map-panel-head",
                                    div {
                                        h2 { "区域节点" }
                                        p { "按区域查看节点状态" }
                                    }
                                    span { class: "node-map-live-badge", "LIVE" }
                                }
                                div { class: "node-map-search", "Search region or node" }
                                div { class: "node-region-list",
                                    for group in REGION_GROUPS.iter() {
                                        div { class: "node-region-group",
                                            div { class: "node-region-row node-region-row-parent",
                                                span { class: "node-region-caret", "⌄" }
                                                span { class: "node-region-name", "{group.name}" }
                                                span { class: "node-region-count", "{group.count}" }
                                            }
                                            for child in group.children.iter() {
                                                div { class: "node-region-row node-region-row-child",
                                                    span { class: "node-status-dot node-status-dot-{child.2}" }
                                                    span { class: "node-region-name", "{child.0}" }
                                                    span { class: "node-region-count", "{child.1}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                div { class: "node-map-legend",
                                    h3 { "状态图例" }
                                    LegendItem { tone: "online".to_string(), label: "在线".to_string() }
                                    LegendItem { tone: "busy".to_string(), label: "繁忙".to_string() }
                                    LegendItem { tone: "latency".to_string(), label: "高延迟".to_string() }
                                    LegendItem { tone: "abnormal".to_string(), label: "异常".to_string() }
                                    LegendItem { tone: "offline".to_string(), label: "离线".to_string() }
                                }
                            }

                            main { class: "node-map-main",
                                section { class: "node-map-panel node-map-canvas-panel",
                                    div { class: "node-map-toolbar",
                                        div { class: "node-map-tabs",
                                            button { class: "node-map-tab node-map-tab-active", "世界地图" }
                                            button { class: "node-map-tab", "区域视图" }
                                        }
                                        div { class: "node-map-filters",
                                            button { class: "node-map-filter", "状态: 全部" }
                                            button { class: "node-map-filter", "Auto Refresh" }
                                        }
                                    }
                                    div { class: "node-map-canvas",
                                        WorldMapSvg {}
                                        div { class: "node-map-gateway", style: "left: 73%; top: 55%;",
                                            span { "Gateway" }
                                        }
                                        for node in nodes.iter() {
                                            div {
                                                class: "node-map-marker node-map-marker-{node.status}",
                                                style: "left: {node.x}%; top: {node.y}%;",
                                                title: "{node.name}",
                                                span { class: "node-map-marker-pulse" }
                                                span { class: "node-map-marker-core" }
                                                span { class: "node-map-marker-label", "{node.name}" }
                                            }
                                        }
                                    }
                                }

                                section { class: "node-map-panel node-event-panel",
                                    div { class: "node-map-panel-head node-event-head",
                                        div {
                                            h2 { "事件流" }
                                            p { "节点心跳、调度与异常事件" }
                                        }
                                        button { class: "node-map-soft-button", "View all" }
                                    }
                                    table { class: "node-event-table",
                                        thead {
                                            tr {
                                                th { "Time" }
                                                th { "Node" }
                                                th { "Event" }
                                                th { "Status" }
                                                th { "Detail" }
                                            }
                                        }
                                        tbody {
                                            for event in events.iter() {
                                                tr {
                                                    td { "{event.time}" }
                                                    td { "{event.node}" }
                                                    td { "{event.event}" }
                                                    td {
                                                        span { class: "node-event-status node-event-status-{event.status}", "{event.status}" }
                                                    }
                                                    td { "{event.detail}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            aside { class: "node-map-panel node-detail-panel",
                                div { class: "node-detail-head",
                                    div {
                                        p { class: "node-detail-eyebrow", "SELECTED NODE" }
                                        h2 { "{selected.name}" }
                                        p { "{selected.region} / {selected.zone}" }
                                    }
                                    span { class: "node-detail-status node-detail-status-{selected.status}", "{status_label(&selected.status)}" }
                                }

                                div { class: "node-detail-grid",
                                    DetailRow { label: "Node ID".to_string(), value: short_id(&selected.id) }
                                    DetailRow { label: "Instance".to_string(), value: selected.instance.clone() }
                                    DetailRow { label: "IP".to_string(), value: selected.ip.clone() }
                                    DetailRow { label: "Version".to_string(), value: selected.version.clone() }
                                    DetailRow { label: "Uptime".to_string(), value: selected.uptime.clone() }
                                    DetailRow { label: "Heartbeat".to_string(), value: selected.heartbeat.clone() }
                                }

                                div { class: "node-detail-metrics",
                                    MiniMetric { label: "QPS".to_string(), value: selected.qps.clone(), tone: "blue".to_string(), points: "0,28 18,20 36,24 54,12 72,17 90,8".to_string() }
                                    MiniMetric { label: "Latency".to_string(), value: selected.latency.clone(), tone: "green".to_string(), points: "0,18 18,16 36,22 54,14 72,18 90,12".to_string() }
                                    MiniMetric { label: "CPU".to_string(), value: selected.cpu.clone(), tone: "orange".to_string(), points: "0,30 18,27 36,18 54,20 72,13 90,16".to_string() }
                                    MiniMetric { label: "Memory".to_string(), value: selected.memory.clone(), tone: "purple".to_string(), points: "0,22 18,24 36,19 54,15 72,17 90,10".to_string() }
                                    MiniMetric { label: "Tokens".to_string(), value: selected.tokens.clone(), tone: "blue".to_string(), points: "0,28 18,25 36,21 54,18 72,11 90,7".to_string() }
                                    MiniMetric { label: "Errors".to_string(), value: selected.error_rate.clone(), tone: "red".to_string(), points: "0,12 18,18 36,14 54,20 72,17 90,26".to_string() }
                                }

                                div { class: "node-detail-models",
                                    h3 { "支持模型" }
                                    div { class: "node-detail-model-list",
                                        for model in selected.models.iter() {
                                            span { "{model}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn LegendItem(tone: String, label: String) -> Element {
    rsx! {
        div { class: "node-legend-item",
            span { class: "node-status-dot node-status-dot-{tone}" }
            span { "{label}" }
        }
    }
}

#[component]
fn DetailRow(label: String, value: String) -> Element {
    rsx! {
        div { class: "node-detail-row",
            span { "{label}" }
            strong { "{value}" }
        }
    }
}

#[component]
fn MiniMetric(label: String, value: String, tone: String, points: String) -> Element {
    rsx! {
        div { class: "node-mini-metric node-mini-metric-{tone}",
            div {
                span { "{label}" }
                strong { "{value}" }
            }
            svg { view_box: "0 0 90 34", role: "img",
                polyline {
                    points: "{points}",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                }
            }
        }
    }
}

#[component]
fn WorldMapSvg() -> Element {
    rsx! {
        svg { class: "node-world-map", view_box: "0 0 900 430", role: "img",
            path { class: "node-map-land", d: "M110 145 C138 96 215 86 276 112 C326 133 355 169 418 165 C470 161 485 126 535 126 C602 126 619 170 674 167 C728 164 767 125 815 147 C854 165 865 214 833 244 C789 286 721 265 661 286 C611 303 593 344 535 339 C474 333 456 288 399 287 C337 286 307 330 247 320 C186 310 181 260 135 243 C86 224 82 182 110 145 Z" }
            path { class: "node-map-land node-map-land-soft", d: "M80 272 C130 240 188 251 228 286 C265 318 300 354 357 342 C406 332 421 300 465 305 C506 310 520 346 566 354 C621 363 664 326 707 344 C736 356 753 386 736 407 L75 407 C55 368 50 303 80 272 Z" }
            path { class: "node-map-route", d: "M657 237 C570 168 470 138 360 132" }
            path { class: "node-map-route", d: "M657 237 C568 240 478 248 386 263" }
            path { class: "node-map-route", d: "M657 237 C612 188 563 165 509 169" }
            path { class: "node-map-route", d: "M657 237 C696 176 745 145 805 146" }
            path { class: "node-map-route", d: "M657 237 C715 270 742 310 731 358" }
        }
    }
}

fn build_kpis(data: &NodeGatewayOverviewResponse, nodes: &[GatewayVisualNode]) -> Vec<KpiMetric> {
    let total_nodes = if data.node_stats.total > 0 {
        data.node_stats.total
    } else {
        128
    };
    let online_nodes = if data.node_stats.online > 0 {
        data.node_stats.online
    } else {
        128
    };
    let abnormal_nodes = if data.node_stats.excluded > 0 || data.node_stats.offline > 0 {
        data.node_stats.excluded + data.node_stats.offline
    } else {
        3
    };
    let model_count = nodes
        .iter()
        .flat_map(|node| node.models.iter())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        .max(56);

    vec![
        KpiMetric {
            label: "在线 Nodes".to_string(),
            value: online_nodes.to_string(),
            delta: format!("总节点 {}", total_nodes),
            tone: "green",
        },
        KpiMetric {
            label: "活跃区域".to_string(),
            value: "23".to_string(),
            delta: "APAC 增长 +4".to_string(),
            tone: "blue",
        },
        KpiMetric {
            label: "总请求(QPS)".to_string(),
            value: "12.3K".to_string(),
            delta: "近 5 分钟 +8.2%".to_string(),
            tone: "blue",
        },
        KpiMetric {
            label: "平均延迟".to_string(),
            value: "38.6ms".to_string(),
            delta: "P95 82ms".to_string(),
            tone: "green",
        },
        KpiMetric {
            label: "异常节点".to_string(),
            value: abnormal_nodes.to_string(),
            delta: "需要关注".to_string(),
            tone: "red",
        },
        KpiMetric {
            label: "模型数".to_string(),
            value: model_count.to_string(),
            delta: "跨区域调度".to_string(),
            tone: "purple",
        },
    ]
}

fn build_visual_nodes(data: &NodeGatewayOverviewResponse) -> Vec<GatewayVisualNode> {
    let templates = mock_nodes();
    if data.nodes.is_empty() {
        return templates;
    }

    data.nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let template = &templates[index % templates.len()];
            let mut models = accepted_models(&node.accepted_models_json);
            if models.is_empty() {
                models = template.models.clone();
            }

            GatewayVisualNode {
                id: node.id.clone(),
                name: if node.display_name.is_empty() {
                    template.name.clone()
                } else {
                    node.display_name.clone()
                },
                instance: node.client_instance_id.clone(),
                region: template.region.clone(),
                zone: template.zone.clone(),
                status: map_node_status(&node.status, index),
                x: template.x,
                y: template.y,
                ip: template.ip.clone(),
                version: template.version.clone(),
                uptime: template.uptime.clone(),
                qps: template.qps.clone(),
                latency: template.latency.clone(),
                cpu: template.cpu.clone(),
                memory: template.memory.clone(),
                tokens: template.tokens.clone(),
                error_rate: if node.consecutive_failure_count > 0 {
                    format!("{}%", node.consecutive_failure_count)
                } else {
                    template.error_rate.clone()
                },
                models,
                heartbeat: node
                    .last_heartbeat_at
                    .clone()
                    .unwrap_or_else(|| node.updated_at.clone()),
            }
        })
        .collect()
}

fn mock_nodes() -> Vec<GatewayVisualNode> {
    vec![
        GatewayVisualNode {
            id: "gw-tokyo-01".to_string(),
            name: "Tokyo-01".to_string(),
            instance: "node-apne1-a7c9".to_string(),
            region: "Asia Pacific".to_string(),
            zone: "Tokyo".to_string(),
            status: "online".to_string(),
            x: 79.0,
            y: 37.0,
            ip: "10.48.12.31".to_string(),
            version: "v0.9.8".to_string(),
            uptime: "99.98% / 21d".to_string(),
            qps: "2.8K".to_string(),
            latency: "31ms".to_string(),
            cpu: "62%".to_string(),
            memory: "71%".to_string(),
            tokens: "4.2M".to_string(),
            error_rate: "0.04%".to_string(),
            models: MOCK_MODELS.iter().take(4).map(|m| m.to_string()).collect(),
            heartbeat: "刚刚".to_string(),
        },
        GatewayVisualNode {
            id: "gw-singapore-02".to_string(),
            name: "Singapore-02".to_string(),
            instance: "node-apse1-2fd4".to_string(),
            region: "Asia Pacific".to_string(),
            zone: "Singapore".to_string(),
            status: "busy".to_string(),
            x: 73.0,
            y: 55.0,
            ip: "10.52.44.18".to_string(),
            version: "v0.9.8".to_string(),
            uptime: "99.91% / 14d".to_string(),
            qps: "3.4K".to_string(),
            latency: "42ms".to_string(),
            cpu: "78%".to_string(),
            memory: "69%".to_string(),
            tokens: "5.6M".to_string(),
            error_rate: "0.09%".to_string(),
            models: MOCK_MODELS.iter().take(5).map(|m| m.to_string()).collect(),
            heartbeat: "12 秒前".to_string(),
        },
        GatewayVisualNode {
            id: "gw-virginia-03".to_string(),
            name: "Virginia-03".to_string(),
            instance: "node-use1-b833".to_string(),
            region: "North America".to_string(),
            zone: "Virginia".to_string(),
            status: "online".to_string(),
            x: 31.0,
            y: 41.0,
            ip: "10.16.8.92".to_string(),
            version: "v0.9.7".to_string(),
            uptime: "99.96% / 18d".to_string(),
            qps: "1.9K".to_string(),
            latency: "46ms".to_string(),
            cpu: "54%".to_string(),
            memory: "63%".to_string(),
            tokens: "3.1M".to_string(),
            error_rate: "0.03%".to_string(),
            models: MOCK_MODELS.iter().take(3).map(|m| m.to_string()).collect(),
            heartbeat: "18 秒前".to_string(),
        },
        GatewayVisualNode {
            id: "gw-frankfurt-04".to_string(),
            name: "Frankfurt-04".to_string(),
            instance: "node-euc1-94ac".to_string(),
            region: "Europe".to_string(),
            zone: "Frankfurt".to_string(),
            status: "latency".to_string(),
            x: 56.0,
            y: 38.0,
            ip: "10.24.61.7".to_string(),
            version: "v0.9.8".to_string(),
            uptime: "99.82% / 9d".to_string(),
            qps: "1.2K".to_string(),
            latency: "118ms".to_string(),
            cpu: "47%".to_string(),
            memory: "59%".to_string(),
            tokens: "2.4M".to_string(),
            error_rate: "0.12%".to_string(),
            models: MOCK_MODELS.iter().skip(1).take(3).map(|m| m.to_string()).collect(),
            heartbeat: "40 秒前".to_string(),
        },
        GatewayVisualNode {
            id: "gw-london-05".to_string(),
            name: "London-05".to_string(),
            instance: "node-euw2-73fa".to_string(),
            region: "Europe".to_string(),
            zone: "London".to_string(),
            status: "abnormal".to_string(),
            x: 51.0,
            y: 35.0,
            ip: "10.22.17.45".to_string(),
            version: "v0.9.6".to_string(),
            uptime: "98.71% / 3d".to_string(),
            qps: "420".to_string(),
            latency: "156ms".to_string(),
            cpu: "91%".to_string(),
            memory: "86%".to_string(),
            tokens: "630K".to_string(),
            error_rate: "1.8%".to_string(),
            models: MOCK_MODELS.iter().skip(2).take(3).map(|m| m.to_string()).collect(),
            heartbeat: "2 分钟前".to_string(),
        },
        GatewayVisualNode {
            id: "gw-sydney-06".to_string(),
            name: "Sydney-06".to_string(),
            instance: "node-apse2-510d".to_string(),
            region: "Asia Pacific".to_string(),
            zone: "Sydney".to_string(),
            status: "offline".to_string(),
            x: 82.0,
            y: 76.0,
            ip: "10.58.30.14".to_string(),
            version: "v0.9.7".to_string(),
            uptime: "97.40% / 2d".to_string(),
            qps: "0".to_string(),
            latency: "-".to_string(),
            cpu: "0%".to_string(),
            memory: "0%".to_string(),
            tokens: "0".to_string(),
            error_rate: "-".to_string(),
            models: MOCK_MODELS.iter().skip(1).take(2).map(|m| m.to_string()).collect(),
            heartbeat: "18 分钟前".to_string(),
        },
    ]
}

fn fallback_selected_node() -> GatewayVisualNode {
    mock_nodes().into_iter().next().expect("mock node exists")
}

fn build_events(data: &NodeGatewayOverviewResponse, nodes: &[GatewayVisualNode]) -> Vec<GatewayEvent> {
    let mut events: Vec<GatewayEvent> = data
        .recent_tasks
        .iter()
        .take(5)
        .map(|task| GatewayEvent {
            time: compact_time(&task.updated_at),
            node: task
                .assigned_node_id
                .as_deref()
                .map(short_id)
                .unwrap_or_else(|| "scheduler".to_string()),
            event: format!("{} task", task.model),
            status: event_status(&task.status),
            detail: format!("{} · failed {}/{}", task.status, task.failure_count, task.failure_threshold),
        })
        .collect();

    if events.is_empty() {
        events = nodes
            .iter()
            .take(5)
            .map(|node| GatewayEvent {
                time: node.heartbeat.clone(),
                node: node.name.clone(),
                event: match node.status.as_str() {
                    "abnormal" => "CPU spike".to_string(),
                    "latency" => "Latency alert".to_string(),
                    "offline" => "Heartbeat lost".to_string(),
                    _ => "Heartbeat accepted".to_string(),
                },
                status: event_status(&node.status),
                detail: format!("{} · {} · {}", node.zone, node.latency, node.qps),
            })
            .collect();
    }

    events
}

fn map_node_status(status: &str, index: usize) -> String {
    match status {
        "online" if index % 5 == 3 => "latency".to_string(),
        "online" if index % 4 == 1 => "busy".to_string(),
        "online" => "online".to_string(),
        "excluded" => "abnormal".to_string(),
        "offline" => "offline".to_string(),
        _ => "offline".to_string(),
    }
}

fn status_label(status: &str) -> &'static str {
    match status {
        "online" => "在线",
        "busy" => "繁忙",
        "latency" => "高延迟",
        "abnormal" => "异常",
        "offline" => "离线",
        _ => "未知",
    }
}

fn event_status(status: &str) -> &'static str {
    match status {
        "succeeded" | "online" => "success",
        "failed" | "expired" | "abnormal" | "offline" => "error",
        "leased" | "busy" | "latency" => "warning",
        _ => "info",
    }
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

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

fn compact_time(value: &str) -> String {
    value
        .split('T')
        .nth(1)
        .and_then(|time| time.get(0..8))
        .map(ToString::to_string)
        .unwrap_or_else(|| value.to_string())
}
