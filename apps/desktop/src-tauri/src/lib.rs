//! Zodyark desktop coordinator. Domain logic remains in workspace crates.

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, State, WindowEvent,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_notification::NotificationExt;
use tokio::sync::{Mutex, RwLock, watch};
use tokio_util::sync::CancellationToken;
use ts_rs::TS;
use uuid::Uuid;
use zodyark_ai::{AiClient, AiContext, AiPayloadPreview, AiProfile, AiResponse};
use zodyark_core::{
    ActivitySuitability, AppError, AppSettings, ConfidenceLevel, ConnectionCondition,
    ErrorCategory, InterfaceKind, MonitoringProfile, NetworkSnapshot, SampleQuality, ScoreConfig,
    ScoreInput, assess_activities, score_health, smooth_score,
};
use zodyark_diagnostics::{Diagnosis, diagnose};
use zodyark_forecast::{Forecast, generate_forecast};
use zodyark_platform::NativeSecretStore;
use zodyark_probes::{
    DnsProbe, Probe, ProbeContext, ProbeRunner, active_local_address, default_targets,
    summarize_latency,
};
use zodyark_reports::{ReportOptions, render_csv, render_html, render_json, summarize};
use zodyark_router::RouterProfile;
use zodyark_storage::Storage;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum MonitoringStatus {
    Starting,
    Running,
    Paused,
    BackingOff,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct BootstrapState {
    pub settings: AppSettings,
    pub monitoring_status: MonitoringStatus,
    pub snapshot: NetworkSnapshot,
    pub diagnosis: Diagnosis,
    pub forecast: Forecast,
    pub activities: Vec<ActivitySuitability>,
    pub ai_configured: bool,
    pub router_configured: bool,
    pub app_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct HistoryQuery {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub max_points: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ConnectionTestResult {
    pub completed_at: DateTime<Utc>,
    pub online: bool,
    pub latency_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub failed_request_percent: Option<f64>,
    pub dns_latency_ms: Option<f64>,
    pub download_mbps: Option<f64>,
    pub upload_mbps: Option<f64>,
    pub loaded_latency_ms: Option<f64>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number")]
    pub bytes_transferred: u64,
    pub provider: String,
    pub route: String,
    pub note: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ExportFormat {
    Csv,
    Json,
    Html,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ExportRequest {
    pub path: String,
    pub format: ExportFormat,
    pub options: ReportOptions,
}

#[derive(Clone)]
struct RuntimeData {
    storage: Storage,
    settings: Arc<RwLock<AppSettings>>,
    snapshot: Arc<RwLock<NetworkSnapshot>>,
    diagnosis: Arc<RwLock<Diagnosis>>,
    forecast: Arc<RwLock<Forecast>>,
    activities: Arc<RwLock<Vec<ActivitySuitability>>>,
}

struct MonitoringSupervisor {
    status_tx: watch::Sender<MonitoringStatus>,
    cancellation: Mutex<Option<CancellationToken>>,
}

impl MonitoringSupervisor {
    fn new() -> Self {
        let (status_tx, _) = watch::channel(MonitoringStatus::Starting);
        Self {
            status_tx,
            cancellation: Mutex::new(None),
        }
    }

    fn status(&self) -> MonitoringStatus {
        *self.status_tx.borrow()
    }

    async fn start(&self, app: AppHandle, runtime: RuntimeData) {
        let mut guard = self.cancellation.lock().await;
        if guard.is_some() {
            return;
        }
        let cancellation = CancellationToken::new();
        *guard = Some(cancellation.clone());
        let status = self.status_tx.clone();
        tauri::async_runtime::spawn(async move {
            monitoring_loop(app, runtime, status, cancellation).await;
        });
    }

    fn pause(&self) {
        let _ = self.status_tx.send(MonitoringStatus::Paused);
    }
    fn resume(&self) {
        let _ = self.status_tx.send(MonitoringStatus::Running);
    }

    async fn shutdown(&self) {
        if let Some(token) = self.cancellation.lock().await.take() {
            token.cancel();
        }
        let _ = self.status_tx.send(MonitoringStatus::Stopped);
    }
}

struct AppState {
    runtime: RuntimeData,
    supervisor: MonitoringSupervisor,
    ai_client: AiClient,
}

fn command_error(
    code: &str,
    category: ErrorCategory,
    user_message: impl Into<String>,
    error: impl std::fmt::Display,
    retryable: bool,
) -> AppError {
    AppError::new(code, category, error.to_string(), user_message, retryable)
}

async fn collect_snapshot(
    runner: &ProbeRunner,
    previous: &NetworkSnapshot,
    cancellation: CancellationToken,
) -> NetworkSnapshot {
    let started = Utc::now();
    let probe_context = ProbeContext {
        timeout: Duration::from_secs(4),
        cancellation,
        user_agent: "Zodyark/0.1 connection-health-probe".into(),
    };
    let local_address = active_local_address(Duration::from_secs(2)).await;
    if local_address.is_none() {
        let mut snapshot = NetworkSnapshot::unknown(started);
        snapshot.condition = ConnectionCondition::Offline;
        snapshot.raw_health_score = Some(0.0);
        snapshot.health_score = Some(0.0);
        return snapshot;
    }
    let dns = DnsProbe {
        hostname: "one.one.one.one".into(),
    }
    .execute(&probe_context)
    .await
    .ok();
    let quorum = runner.run_quorum(&default_targets(), &probe_context).await;
    let latencies = quorum
        .observations
        .iter()
        .filter_map(|item| item.latency_ms)
        .collect::<Vec<_>>();
    let (latency, jitter) = summarize_latency(&latencies);
    let attempts = quorum.attempts.max(1);
    let loss = f64::from(attempts.saturating_sub(quorum.successes)) / f64::from(attempts) * 100.0;
    let score = score_health(
        ScoreInput {
            has_active_interface: true,
            confirmed_offline: !quorum.online,
            availability_ratio: Some(f64::from(quorum.successes) / f64::from(attempts)),
            packet_loss_percent: Some(loss),
            latency_ms: latency,
            jitter_ms: jitter,
            dns_latency_ms: dns.as_ref().and_then(|item| item.latency_ms),
            http_latency_ms: latency,
        },
        ScoreConfig::default(),
    );
    let raw = score.raw_score;
    let displayed =
        raw.map(|value| smooth_score(previous.health_score, value, 0.36, !quorum.online));
    let condition = displayed.map_or(score.condition, |value| {
        if quorum.online {
            zodyark_core::condition_for_score(value, ScoreConfig::default())
        } else {
            ConnectionCondition::Offline
        }
    });
    NetworkSnapshot {
        observed_at: started,
        network_profile_id: previous.network_profile_id,
        session_id: previous.session_id,
        online: quorum.online,
        interface_kind: InterfaceKind::Unknown,
        interface_label: Some("Active network".into()),
        ipv4_available: local_address.is_some_and(|address| address.is_ipv4()),
        ipv6_available: local_address.is_some_and(|address| address.is_ipv6()),
        latency_ms: latency,
        latency_p95_ms: latencies.iter().copied().max_by(f64::total_cmp),
        jitter_ms: jitter,
        packet_loss_percent: Some(loss),
        dns_latency_ms: dns.as_ref().and_then(|item| item.latency_ms),
        http_latency_ms: latency,
        download_mbps: previous.download_mbps,
        upload_mbps: previous.upload_mbps,
        loaded_latency_ms: previous.loaded_latency_ms,
        raw_health_score: raw,
        health_score: displayed,
        condition,
        confidence: ConfidenceLevel::from_ratio(
            (f64::from(quorum.successes) / f64::from(attempts) * 0.7)
                + (f64::from(quorum.successes.min(3)) / 3.0 * 0.3),
        ),
        sample_quality: SampleQuality {
            successful_samples: quorum.successes + u32::from(dns.is_some()),
            attempted_samples: quorum.attempts + 1,
            independent_targets: u8::try_from(quorum.successes.min(3)).unwrap_or(3),
            methods: vec![
                "system_resolver".into(),
                "https".into(),
                "tcp_fallback".into(),
            ],
        },
    }
}

async fn monitoring_loop(
    app: AppHandle,
    runtime: RuntimeData,
    status: watch::Sender<MonitoringStatus>,
    cancellation: CancellationToken,
) {
    let runner = match ProbeRunner::new(Duration::from_secs(5)) {
        Ok(value) => value,
        Err(error) => {
            tracing::error!(error = %error, "probe runner initialization failed");
            let _ = status.send(MonitoringStatus::Stopped);
            return;
        }
    };
    let _ = status.send(MonitoringStatus::Running);
    let mut outage_started_at: Option<DateTime<Utc>> = None;
    let mut outage_alerted = false;
    let mut poor_started_at: Option<DateTime<Utc>> = None;
    let mut poor_alerted = false;
    let mut forecast_alerted_for: Option<DateTime<Utc>> = None;
    loop {
        if cancellation.is_cancelled() {
            break;
        }
        if *status.borrow() == MonitoringStatus::Paused {
            tokio::select! {
                () = cancellation.cancelled() => break,
                () = tokio::time::sleep(Duration::from_millis(400)) => continue,
            }
        }
        let previous = runtime.snapshot.read().await.clone();
        let current = collect_snapshot(&runner, &previous, cancellation.child_token()).await;
        let current_diagnosis = diagnose(&current);
        let current_activities = assess_activities(&current);
        if let Err(error) = runtime.storage.insert_snapshot(&current).await {
            tracing::warn!(error = %error, "snapshot persistence failed");
        }
        if let Err(error) = runtime.storage.insert_diagnosis(&current_diagnosis).await {
            tracing::warn!(error = %error, "diagnosis persistence failed");
        }
        let history = runtime
            .storage
            .query_history(Utc::now() - ChronoDuration::days(30), Utc::now(), 10_000)
            .await
            .unwrap_or_default();
        let current_forecast = generate_forecast(&history, Some(&current), Utc::now(), 12);
        if let Err(error) = runtime.storage.insert_forecast(&current_forecast).await {
            tracing::warn!(error = %error, "forecast persistence failed");
        }
        *runtime.snapshot.write().await = current.clone();
        *runtime.diagnosis.write().await = current_diagnosis.clone();
        *runtime.activities.write().await = current_activities.clone();
        *runtime.forecast.write().await = current_forecast.clone();

        let settings = runtime.settings.read().await.clone();
        if current.online {
            if outage_alerted && settings.outage_notifications {
                let _ = app
                    .notification()
                    .builder()
                    .title("Connection restored")
                    .body("Zodyark's independent checks can reach the internet again.")
                    .show();
            }
            outage_started_at = None;
            outage_alerted = false;
        } else {
            let started = outage_started_at.get_or_insert(current.observed_at);
            if !outage_alerted
                && settings.outage_notifications
                && current.observed_at.signed_duration_since(*started)
                    >= ChronoDuration::seconds(30)
            {
                let _ = app
                    .notification()
                    .builder()
                    .title("Internet connection appears offline")
                    .body("The alert waited for sustained, multi-target evidence to avoid a transient warning.")
                    .show();
                outage_alerted = true;
            }
        }

        let poor_now = current.online
            && matches!(
                current.condition,
                ConnectionCondition::Poor | ConnectionCondition::Critical
            );
        if poor_now {
            let started = poor_started_at.get_or_insert(current.observed_at);
            if !poor_alerted
                && settings.outage_notifications
                && current.observed_at.signed_duration_since(*started) >= ChronoDuration::minutes(5)
            {
                let _ = app
                    .notification()
                    .builder()
                    .title("Connection quality has stayed poor")
                    .body("Open Zodyark to review the evidence and likely cause.")
                    .show();
                poor_alerted = true;
            }
        } else {
            poor_started_at = None;
            poor_alerted = false;
        }

        if settings.forecast_warnings
            && let Some(window) = current_forecast.windows.iter().find(|window| {
                window.starts_at <= Utc::now() + ChronoDuration::minutes(30)
                    && window.poor_connection_probability >= 0.7
                    && window.confidence >= 0.55
            })
            && forecast_alerted_for != Some(window.starts_at)
        {
            let _ = app
                .notification()
                .builder()
                .title("Poor connection period may be approaching")
                .body(format!(
                    "Local patterns estimate a {:.0}% chance near {}.",
                    window.poor_connection_probability * 100.0,
                    window.starts_at.format("%H:%M UTC")
                ))
                .show();
            forecast_alerted_for = Some(window.starts_at);
        }
        let _ = app.emit("zodyark://snapshot", &current);
        let _ = app.emit("zodyark://diagnosis", &current_diagnosis);
        let _ = app.emit("zodyark://forecast", &current_forecast);
        if let Some(tray) = app.tray_by_id("zodyark-tray") {
            let score = current
                .health_score
                .map_or("—".into(), |value| format!("{value:.0}"));
            let _ = tray.set_tooltip(Some(format!(
                "Zodyark — {:?} · {score}/100",
                current.condition
            )));
        }
        let interval = match settings.monitoring_profile {
            MonitoringProfile::DataSaver => Duration::from_secs(60),
            MonitoringProfile::Balanced => Duration::from_secs(15),
            MonitoringProfile::Detailed => Duration::from_secs(5),
        };
        tokio::select! {
            () = cancellation.cancelled() => break,
            () = tokio::time::sleep(interval) => {},
        }
    }
    let _ = status.send(MonitoringStatus::Stopped);
}

async fn manual_connection_test(runtime: &RuntimeData) -> Result<ConnectionTestResult, AppError> {
    let started = std::time::Instant::now();
    let runner = ProbeRunner::new(Duration::from_secs(8)).map_err(|error| {
        command_error(
            "probe.runner",
            ErrorCategory::InternalInvariant,
            "The connection test could not start.",
            error,
            false,
        )
    })?;
    let cancellation = CancellationToken::new();
    let context = ProbeContext {
        timeout: Duration::from_secs(8),
        cancellation,
        user_agent: "Zodyark/0.1 manual-connection-test".into(),
    };
    let dns = DnsProbe {
        hostname: "one.one.one.one".into(),
    }
    .execute(&context)
    .await
    .ok();
    let quorum = runner.run_quorum(&default_targets(), &context).await;
    let latencies = quorum
        .observations
        .iter()
        .filter_map(|item| item.latency_ms)
        .collect::<Vec<_>>();
    let (latency, jitter) = summarize_latency(&latencies);
    let bytes = quorum
        .observations
        .iter()
        .map(|item| item.bytes_transferred)
        .sum();
    let attempts = quorum.attempts.max(1);
    let local = active_local_address(Duration::from_secs(2)).await;
    let result = ConnectionTestResult {
        completed_at: Utc::now(), online: quorum.online, latency_ms: latency, jitter_ms: jitter,
        failed_request_percent: Some(f64::from(attempts.saturating_sub(quorum.successes)) / f64::from(attempts) * 100.0),
        dns_latency_ms: dns.and_then(|value| value.latency_ms), download_mbps: None, upload_mbps: None,
        loaded_latency_ms: None, duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        bytes_transferred: bytes, provider: "Zodyark small-payload quorum".into(),
        route: local.map_or("Unavailable".into(), |address| if address.is_ipv4() { "IPv4".into() } else { "IPv6".into() }),
        note: "This safe test measures DNS, latency, variation, and failed-request rate. Throughput remains unmeasured until a documented provider is configured; Zodyark does not silently run a large transfer.".into(),
    };
    let mut snapshot = runtime.snapshot.write().await;
    snapshot.download_mbps = result.download_mbps;
    snapshot.upload_mbps = result.upload_mbps;
    Ok(result)
}

#[tauri::command]
async fn get_bootstrap_state(state: State<'_, AppState>) -> Result<BootstrapState, AppError> {
    let settings = state.runtime.settings.read().await.clone();
    let snapshot = state.runtime.snapshot.read().await.clone();
    let diagnosis = state.runtime.diagnosis.read().await.clone();
    let forecast = state.runtime.forecast.read().await.clone();
    let activities = state.runtime.activities.read().await.clone();
    let ai_configured = state
        .runtime
        .storage
        .list_ai_profiles()
        .await
        .map_err(|error| {
            command_error(
                "storage.ai_profiles",
                ErrorCategory::Database,
                "AI profiles could not be loaded.",
                error,
                true,
            )
        })?
        .iter()
        .any(|profile| profile.enabled);
    let router_configured = !state
        .runtime
        .storage
        .list_router_profiles()
        .await
        .map_err(|error| {
            command_error(
                "storage.router_profiles",
                ErrorCategory::Database,
                "Router profiles could not be loaded.",
                error,
                true,
            )
        })?
        .is_empty();
    Ok(BootstrapState {
        settings,
        monitoring_status: state.supervisor.status(),
        snapshot,
        diagnosis,
        forecast,
        activities,
        ai_configured,
        router_configured,
        app_version: env!("CARGO_PKG_VERSION").into(),
    })
}

#[tauri::command]
async fn get_current_snapshot(state: State<'_, AppState>) -> Result<NetworkSnapshot, AppError> {
    Ok(state.runtime.snapshot.read().await.clone())
}

#[tauri::command]
fn get_monitoring_status(state: State<'_, AppState>) -> MonitoringStatus {
    state.supervisor.status()
}

#[tauri::command]
fn pause_monitoring(state: State<'_, AppState>) {
    state.supervisor.pause();
}

#[tauri::command]
fn resume_monitoring(state: State<'_, AppState>) {
    state.supervisor.resume();
}

#[tauri::command]
async fn run_connection_test(state: State<'_, AppState>) -> Result<ConnectionTestResult, AppError> {
    manual_connection_test(&state.runtime).await
}

#[tauri::command]
async fn query_history(
    query: HistoryQuery,
    state: State<'_, AppState>,
) -> Result<Vec<NetworkSnapshot>, AppError> {
    if query.from >= query.to {
        return Err(command_error(
            "history.range",
            ErrorCategory::InternalInvariant,
            "Choose an end time after the start time.",
            "history range is reversed",
            false,
        ));
    }
    state
        .runtime
        .storage
        .query_history(query.from, query.to, query.max_points)
        .await
        .map_err(|error| {
            command_error(
                "storage.history",
                ErrorCategory::Database,
                "History could not be loaded.",
                error,
                true,
            )
        })
}

#[tauri::command]
async fn query_diagnoses(
    query: HistoryQuery,
    state: State<'_, AppState>,
) -> Result<Vec<Diagnosis>, AppError> {
    state
        .runtime
        .storage
        .query_diagnoses(query.from, query.to, query.max_points)
        .await
        .map_err(|error| {
            command_error(
                "storage.diagnoses",
                ErrorCategory::Database,
                "Diagnoses could not be loaded.",
                error,
                true,
            )
        })
}

#[tauri::command]
async fn get_forecast(state: State<'_, AppState>) -> Result<Forecast, AppError> {
    Ok(state.runtime.forecast.read().await.clone())
}

#[tauri::command]
async fn update_settings(
    settings: AppSettings,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSettings, AppError> {
    if !(1..=3650).contains(&settings.retention_days) {
        return Err(command_error(
            "settings.retention",
            ErrorCategory::InternalInvariant,
            "Retention must be between 1 and 3650 days.",
            "retention out of range",
            false,
        ));
    }
    state
        .runtime
        .storage
        .save_settings(&settings)
        .await
        .map_err(|error| {
            command_error(
                "storage.settings",
                ErrorCategory::Database,
                "Settings could not be saved.",
                error,
                true,
            )
        })?;
    let autolaunch = app.autolaunch();
    let autostart_result = if settings.start_at_login {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
    if let Err(error) = autostart_result {
        return Err(command_error(
            "platform.autostart",
            ErrorCategory::PlatformUnsupported,
            "Start at login could not be changed on this system.",
            error,
            true,
        ));
    }
    *state.runtime.settings.write().await = settings.clone();
    Ok(settings)
}

#[tauri::command]
async fn clear_history(state: State<'_, AppState>) -> Result<(), AppError> {
    state
        .runtime
        .storage
        .clear_history()
        .await
        .map_err(|error| {
            command_error(
                "storage.clear_history",
                ErrorCategory::Database,
                "Local history could not be deleted.",
                error,
                true,
            )
        })
}

#[tauri::command]
async fn list_routers(state: State<'_, AppState>) -> Result<Vec<RouterProfile>, AppError> {
    state
        .runtime
        .storage
        .list_router_profiles()
        .await
        .map_err(|error| {
            command_error(
                "storage.router_profiles",
                ErrorCategory::Database,
                "Router profiles could not be loaded.",
                error,
                true,
            )
        })
}

#[tauri::command]
async fn list_ai_profiles(state: State<'_, AppState>) -> Result<Vec<AiProfile>, AppError> {
    state
        .runtime
        .storage
        .list_ai_profiles()
        .await
        .map_err(|error| {
            command_error(
                "storage.ai_profiles",
                ErrorCategory::Database,
                "AI profiles could not be loaded.",
                error,
                true,
            )
        })
}

#[derive(Debug, Clone, Deserialize)]
struct SaveAiProfileInput {
    profile: AiProfile,
    api_key: Option<String>,
}

#[tauri::command]
async fn save_ai_profile(
    input: SaveAiProfileInput,
    state: State<'_, AppState>,
) -> Result<AiProfile, AppError> {
    input.profile.validate().map_err(|error| {
        command_error(
            "ai.configuration",
            ErrorCategory::InternalInvariant,
            "Review the provider settings.",
            error,
            false,
        )
    })?;
    if let (Some(reference), Some(secret)) =
        (&input.profile.api_key_reference, input.api_key.as_deref())
    {
        NativeSecretStore::set(reference, secret).map_err(|error| {
            command_error(
                "secret.write",
                ErrorCategory::SecretStore,
                "The API key could not be stored securely.",
                error,
                true,
            )
        })?;
    }
    state
        .runtime
        .storage
        .save_ai_profile(&input.profile)
        .await
        .map_err(|error| {
            command_error(
                "storage.ai_profile",
                ErrorCategory::Database,
                "The AI profile could not be saved.",
                error,
                true,
            )
        })?;
    Ok(input.profile)
}

#[tauri::command]
async fn delete_ai_profile(id: Uuid, state: State<'_, AppState>) -> Result<(), AppError> {
    let profiles = state
        .runtime
        .storage
        .list_ai_profiles()
        .await
        .map_err(|error| {
            command_error(
                "storage.ai_profiles",
                ErrorCategory::Database,
                "AI profiles could not be loaded.",
                error,
                true,
            )
        })?;
    if let Some(reference) = profiles
        .iter()
        .find(|profile| profile.id == id)
        .and_then(|profile| profile.api_key_reference.as_deref())
    {
        NativeSecretStore::delete(reference).map_err(|error| {
            command_error(
                "secret.delete",
                ErrorCategory::SecretStore,
                "The stored API key could not be deleted.",
                error,
                true,
            )
        })?;
    }
    state
        .runtime
        .storage
        .delete_ai_profile(id)
        .await
        .map_err(|error| {
            command_error(
                "storage.ai_profile",
                ErrorCategory::Database,
                "The AI profile could not be deleted.",
                error,
                true,
            )
        })
}

#[tauri::command]
fn preview_ai_payload(
    profile: AiProfile,
    context: AiContext,
) -> Result<AiPayloadPreview, AppError> {
    zodyark_ai::preview_payload(&profile, &context).map_err(|error| {
        command_error(
            "ai.preview",
            ErrorCategory::InternalInvariant,
            "The provider payload could not be prepared.",
            error,
            false,
        )
    })
}

#[tauri::command]
async fn ask_ai(
    profile_id: Uuid,
    context: AiContext,
    state: State<'_, AppState>,
) -> Result<AiResponse, AppError> {
    let profile = state
        .runtime
        .storage
        .list_ai_profiles()
        .await
        .map_err(|error| {
            command_error(
                "storage.ai_profiles",
                ErrorCategory::Database,
                "AI profiles could not be loaded.",
                error,
                true,
            )
        })?
        .into_iter()
        .find(|profile| profile.id == profile_id)
        .ok_or_else(|| {
            command_error(
                "ai.profile_missing",
                ErrorCategory::InternalInvariant,
                "Choose an available AI profile.",
                "profile not found",
                false,
            )
        })?;
    let key = profile
        .api_key_reference
        .as_deref()
        .map(NativeSecretStore::get)
        .transpose()
        .map_err(|error| {
            command_error(
                "secret.read",
                ErrorCategory::SecretStore,
                "The API key could not be read securely.",
                error,
                true,
            )
        })?
        .flatten();
    state
        .ai_client
        .send(
            &profile,
            &context,
            key.as_deref(),
            &BTreeMap::default(),
            CancellationToken::new(),
        )
        .await
        .map_err(|error| {
            command_error(
                "ai.request",
                ErrorCategory::Http,
                "The AI provider did not complete the request.",
                error,
                true,
            )
        })
}

#[tauri::command]
async fn export_report(
    request: ExportRequest,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let path = PathBuf::from(&request.path);
    validate_export_path(&path, request.format)?;
    let snapshots = state
        .runtime
        .storage
        .query_history(request.options.from, request.options.to, 10_000)
        .await
        .map_err(|error| {
            command_error(
                "storage.report",
                ErrorCategory::Database,
                "Report data could not be loaded.",
                error,
                true,
            )
        })?;
    let diagnoses = state
        .runtime
        .storage
        .query_diagnoses(request.options.from, request.options.to, 10_000)
        .await
        .map_err(|error| {
            command_error(
                "storage.report",
                ErrorCategory::Database,
                "Report diagnoses could not be loaded.",
                error,
                true,
            )
        })?;
    let summary = summarize(&request.options, &snapshots, &diagnoses);
    let contents = match request.format {
        ExportFormat::Csv => render_csv(&snapshots).map_err(|error| {
            command_error(
                "report.csv",
                ErrorCategory::Export,
                "The CSV report could not be created.",
                error,
                false,
            )
        })?,
        ExportFormat::Json => render_json(&summary).map_err(|error| {
            command_error(
                "report.json",
                ErrorCategory::Export,
                "The JSON report could not be created.",
                error,
                false,
            )
        })?,
        ExportFormat::Html => render_html(&summary, request.options.report_kind),
    };
    tokio::fs::write(&path, contents).await.map_err(|error| {
        command_error(
            "report.write",
            ErrorCategory::Filesystem,
            "The report could not be saved at the selected location.",
            error,
            true,
        )
    })?;
    Ok(path.to_string_lossy().into_owned())
}

fn validate_export_path(path: &Path, format: ExportFormat) -> Result<(), AppError> {
    if !path.is_absolute() || path.parent().is_none_or(|parent| !parent.exists()) {
        return Err(command_error(
            "report.path",
            ErrorCategory::Filesystem,
            "Choose an existing folder for the report.",
            "export path is not absolute or parent does not exist",
            false,
        ));
    }
    let expected = match format {
        ExportFormat::Csv => "csv",
        ExportFormat::Json => "json",
        ExportFormat::Html => "html",
    };
    if path
        .extension()
        .and_then(|value| value.to_str())
        .is_none_or(|value| !value.eq_ignore_ascii_case(expected))
    {
        return Err(command_error(
            "report.extension",
            ErrorCategory::Export,
            format!("Use a .{expected} filename for this report."),
            "export extension does not match format",
            false,
        ));
    }
    Ok(())
}

fn show_window(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn create_tray(app: &tauri::App) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text("open", "Open Zodyark")
        .text("compact", "Current condition")
        .text("test", "Run connection test")
        .text("pause", "Pause or resume monitoring")
        .separator()
        .text("reports", "Open reports")
        .text("settings", "Settings")
        .separator()
        .text("quit", "Quit")
        .build()?;
    let mut builder = TrayIconBuilder::with_id("zodyark-tray")
        .menu(&menu)
        .tooltip("Zodyark — gathering connection evidence")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app, "main"),
            "compact" => show_window(app, "compact"),
            "test" => {
                show_window(app, "compact");
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let state = app.state::<AppState>();
                    match manual_connection_test(&state.runtime).await {
                        Ok(result) => {
                            let _ = app.emit("zodyark://connection-test", result);
                        }
                        Err(error) => {
                            let _ = app.emit("zodyark://command-error", error);
                        }
                    }
                });
            }
            "pause" => {
                let state = app.state::<AppState>();
                if state.supervisor.status() == MonitoringStatus::Paused {
                    state.supervisor.resume();
                } else {
                    state.supervisor.pause();
                }
            }
            "reports" => {
                show_window(app, "main");
                let _ = app.emit("zodyark://navigate", "reports");
            }
            "settings" => {
                show_window(app, "main");
                let _ = app.emit("zodyark://navigate", "settings");
            }
            "quit" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    app.state::<AppState>().supervisor.shutdown().await;
                    app.exit(0);
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show_window(tray.app_handle(), "compact");
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(
            |app, _arguments, _working_directory| {
                show_window(app, "main");
            },
        ))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let data_directory = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_directory)?;
            let storage =
                tauri::async_runtime::block_on(Storage::open(&data_directory.join("zodyark.db")))
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            let settings = tauri::async_runtime::block_on(storage.load_settings())
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let snapshot = NetworkSnapshot::unknown(Utc::now());
            let diagnosis = diagnose(&snapshot);
            let forecast = generate_forecast(&[], Some(&snapshot), Utc::now(), 12);
            let runtime = RuntimeData {
                storage,
                settings: Arc::new(RwLock::new(settings)),
                snapshot: Arc::new(RwLock::new(snapshot.clone())),
                diagnosis: Arc::new(RwLock::new(diagnosis)),
                forecast: Arc::new(RwLock::new(forecast)),
                activities: Arc::new(RwLock::new(assess_activities(&snapshot))),
            };
            let supervisor = MonitoringSupervisor::new();
            let ai_client =
                AiClient::new().map_err(|error| std::io::Error::other(error.to_string()))?;
            app.manage(AppState {
                runtime: runtime.clone(),
                supervisor,
                ai_client,
            });
            create_tray(app)?;
            for label in ["main", "compact"] {
                if let Some(window) = app.get_webview_window(label) {
                    let event_window = window.clone();
                    window.on_window_event(move |event| match event {
                        WindowEvent::CloseRequested { api, .. } => {
                            api.prevent_close();
                            if label == "compact" {
                                let _ = event_window.hide();
                            } else {
                                let handle = event_window.app_handle().clone();
                                let window = event_window.clone();
                                tauri::async_runtime::spawn(async move {
                                    let keep_running = handle
                                        .state::<AppState>()
                                        .runtime
                                        .settings
                                        .read()
                                        .await
                                        .keep_running_on_close;
                                    if keep_running {
                                        let _ = window.hide();
                                    } else {
                                        handle.state::<AppState>().supervisor.shutdown().await;
                                        handle.exit(0);
                                    }
                                });
                            }
                        }
                        WindowEvent::Focused(false) if label == "compact" => {
                            let _ = event_window.hide();
                        }
                        _ => {}
                    });
                }
            }
            show_window(app.handle(), "main");
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                state.supervisor.start(handle.clone(), runtime).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap_state,
            get_current_snapshot,
            get_monitoring_status,
            pause_monitoring,
            resume_monitoring,
            run_connection_test,
            query_history,
            query_diagnoses,
            get_forecast,
            update_settings,
            clear_history,
            list_routers,
            list_ai_profiles,
            save_ai_profile,
            delete_ai_profile,
            preview_ai_payload,
            ask_ai,
            export_report,
        ]);

    if let Err(error) = builder.run(tauri::generate_context!()) {
        eprintln!("Zodyark failed to start: {error}");
    }
}
