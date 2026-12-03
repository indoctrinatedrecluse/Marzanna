use std::sync::Arc;

use marzanna_protocol::{DaemonRequest, DaemonResponse, PIPE_NAME};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use tracing::{debug, error, info, warn};

use crate::telemetry::{self, TelemetryState};
use crate::updater;
use crate::windows_extra;

pub fn spawn_ipc_server(state: Arc<TelemetryState>) {
    tokio::spawn(async move {
        let mut server = match ServerOptions::new()
            .first_pipe_instance(true)
            .create(PIPE_NAME)
        {
            Ok(s) => {
                info!("Named Pipe server listening on {PIPE_NAME}");
                s
            }
            Err(e) => {
                error!("Failed to create Named Pipe {PIPE_NAME}: {e}");
                return;
            }
        };

        loop {
            if let Err(e) = server.connect().await {
                error!("Named Pipe accept error: {e}");
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                continue;
            }

            let connected = server;
            server = match ServerOptions::new().create(PIPE_NAME) {
                Ok(next) => next,
                Err(e) => {
                    error!("Failed to recreate Named Pipe instance: {e}");
                    break;
                }
            };

            let state_clone = Arc::clone(&state);
            tokio::spawn(async move {
                handle_client(connected, state_clone).await;
            });
        }
    });
}

async fn handle_client(pipe: NamedPipeServer, state: Arc<TelemetryState>) {
    let (reader, mut writer) = tokio::io::split(pipe);
    let mut lines = BufReader::new(reader).lines();
    debug!("Frontend client connected to {PIPE_NAME}");

    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<DaemonRequest>(&line) {
            Ok(req) => process_request(req, &state).await,
            Err(e) => DaemonResponse::Error {
                message: format!("Invalid request JSON: {e}"),
            },
        };

        match serde_json::to_string(&response) {
            Ok(mut json) => {
                json.push('\n');
                if let Err(e) = writer.write_all(json.as_bytes()).await {
                    warn!("Pipe write closed: {e}");
                    break;
                }
            }
            Err(e) => {
                error!("Failed to serialize response: {e}");
            }
        }
    }

    debug!("Foreground client disconnected");
}

async fn process_request(req: DaemonRequest, state: &Arc<TelemetryState>) -> DaemonResponse {
    match req {
        DaemonRequest::Ping => DaemonResponse::Pong {
            version: env!("CARGO_PKG_VERSION").to_string(),
            uptime_secs: state.started_at.elapsed().as_secs(),
        },
        DaemonRequest::GetSnapshot => DaemonResponse::Snapshot(state.snapshot()),
        DaemonRequest::GetHistory { max_samples } => {
            DaemonResponse::History(state.history(max_samples.clamp(1, 3600)))
        }
        DaemonRequest::GetServicesAndNet => {
            let names = state.process_name_map();
            match tokio::task::spawn_blocking(move || windows_extra::collect_services_and_net(&names))
                .await
            {
                Ok(snap) => DaemonResponse::ServicesAndNet(snap),
                Err(e) => DaemonResponse::Error {
                    message: format!("Services task failed: {e}"),
                },
            }
        }
        DaemonRequest::GetProcessDetails { pid } => {
            let names = state.process_name_map();
            match tokio::task::spawn_blocking(move || {
                windows_extra::collect_process_details(pid, &names)
            })
            .await
            {
                Ok(Ok(details)) => DaemonResponse::ProcessDetails(details),
                Ok(Err(message)) => DaemonResponse::Error { message },
                Err(e) => DaemonResponse::Error {
                    message: format!("Process details task failed: {e}"),
                },
            }
        }
        DaemonRequest::GetProcessIcons { paths } => {
            let st = Arc::clone(state);
            match tokio::task::spawn_blocking(move || st.icons.get_icons(&paths)).await {
                Ok(icons) => DaemonResponse::ProcessIcons(icons),
                Err(e) => DaemonResponse::Error {
                    message: format!("Icon extraction task failed: {e}"),
                },
            }
        }
        DaemonRequest::KillProcess { pid } => action_to_response(telemetry::kill_process(pid)),
        DaemonRequest::KillProcessTree { pid } => {
            match tokio::task::spawn_blocking(move || windows_extra::kill_process_tree(pid)).await {
                Ok(res) => action_to_response(res),
                Err(e) => DaemonResponse::Error {
                    message: format!("Kill tree task failed: {e}"),
                },
            }
        }
        DaemonRequest::SuspendProcess { pid } => action_to_response(telemetry::suspend_process(pid)),
        DaemonRequest::ResumeProcess { pid } => action_to_response(telemetry::resume_process(pid)),
        DaemonRequest::SetProcessPriority { pid, priority } => {
            let res = windows_extra::set_process_priority(pid, priority);
            if res.is_ok() {
                state.invalidate_process_meta();
            }
            action_to_response(res)
        }
        DaemonRequest::SetProcessAffinity { pid, mask } => {
            let res = windows_extra::set_process_affinity(pid, mask);
            if res.is_ok() {
                state.invalidate_process_meta();
            }
            action_to_response(res)
        }
        DaemonRequest::TrimWorkingSets => {
            match tokio::task::spawn_blocking(windows_extra::trim_all_working_sets).await {
                Ok(res) => action_to_response(res),
                Err(e) => DaemonResponse::Error {
                    message: format!("Trim working sets task failed: {e}"),
                },
            }
        }
        DaemonRequest::ThawAllFrozen => {
            match tokio::task::spawn_blocking(windows_extra::thaw_all_frozen).await {
                Ok(res) => action_to_response(res),
                Err(e) => DaemonResponse::Error {
                    message: format!("Thaw all task failed: {e}"),
                },
            }
        }
        DaemonRequest::ControlService { name, start } => {
            match tokio::task::spawn_blocking(move || windows_extra::control_service(&name, start))
                .await
            {
                Ok(res) => action_to_response(res),
                Err(e) => DaemonResponse::Error {
                    message: format!("Service control task failed: {e}"),
                },
            }
        }
        DaemonRequest::GetRules => DaemonResponse::Rules(state.rules.list_rules()),
        DaemonRequest::UpsertRule(rule) => {
            let name = rule.name.clone();
            state.rules.upsert_rule(rule);
            DaemonResponse::ActionResult {
                ok: true,
                message: format!("Saved ward rule '{name}'"),
            }
        }
        DaemonRequest::DeleteRule { id } => {
            let ok = state.rules.delete_rule(&id);
            DaemonResponse::ActionResult {
                ok,
                message: if ok {
                    "Removed ward rule".to_string()
                } else {
                    "Ward rule not found".to_string()
                },
            }
        }
        DaemonRequest::CheckForUpdates => {
            match tokio::task::spawn_blocking(updater::check_for_updates).await {
                Ok(info) => DaemonResponse::UpdateCheck(info),
                Err(e) => DaemonResponse::Error {
                    message: format!("Update check task failed: {e}"),
                },
            }
        }
        DaemonRequest::ApplyUpdate {
            download_url,
            asset_name,
        } => match tokio::task::spawn_blocking(move || {
            updater::apply_update(&download_url, &asset_name)
        })
        .await
        {
            Ok(res) => action_to_response(res),
            Err(e) => DaemonResponse::Error {
                message: format!("Update apply task failed: {e}"),
            },
        },
    }
}

fn action_to_response(res: Result<String, String>) -> DaemonResponse {
    match res {
        Ok(message) => DaemonResponse::ActionResult { ok: true, message },
        Err(message) => DaemonResponse::ActionResult { ok: false, message },
    }
}
