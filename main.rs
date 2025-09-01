Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\utils.rs
use crate::lobby::{Lobby, Participant};
use urlencoding::encode;

pub fn create_opgg_link(summoners: &Vec<Participant>, region: &str) -> String {
    let base_url = format!("https://www.op.gg/multisearch/{}?summoners=", region);
    let mut link_path = String::new();
    for summoner in summoners {
        let full_tag = format!("{}#{}", summoner.game_name, summoner.game_tag);
        link_path.push_str(&full_tag);
        link_path.push(',');
    }
    link_path.pop();

    let encoded_path = encode(&link_path);
    format!("{}{}", base_url, encoded_path)
}

pub fn create_deeplol_link(summoners: &Vec<Participant>, region: &str) -> String {
    let base_url = format!("https://deeplol.gg/multi/{}/", region);
    let mut link_path = String::new();
    for summoner in summoners {
        let full_tag = format!("{}#{}", summoner.game_name, summoner.game_tag);
        link_path.push_str(&full_tag);
        link_path.push(',');
    }
    link_path.pop();

    let encoded_path = encode(&link_path);
    format!("{}{}", base_url, encoded_path)
}

pub fn create_ugg_link(summoners: &Vec<Participant>, region: String) -> String {
    let base_url = format!("https://u.gg/multisearch?region={}", region.to_lowercase());
    let mut link_path = String::new();
    for summoner in summoners {
        let full_tag = format!("{}-{}", summoner.game_name, summoner.game_tag);
        link_path.push_str(&full_tag);
        link_path.push(',');
    }
    link_path.pop();

    let encoded_path = encode(&link_path);
    format!("{}&summoners={}", base_url, encoded_path)
}

pub fn create_tracker_link(summoners: &Vec<Participant>, region: &str) -> String {
    let base_url = format!("https://tracker.gg/lol/multisearch/{}/", region);
    let mut link_path = String::new();
    for summoner in summoners {
        let full_tag = format!("{}#{}", summoner.game_name, summoner.game_tag);
        link_path.push_str(&full_tag);
        link_path.push(',');
    }
    link_path.pop();

    let encoded_path = encode(&link_path);
    format!("{}{}", base_url, encoded_path)
}

pub fn display_champ_select(lobby: &Lobby, region: &str, site: &String) {
    if lobby.participants.is_empty() {
        return;
    }

    let mut team_string = String::new();
    for summoner in lobby.participants.iter() {
        let participant = format!(
            "{}#{} ({})",
            summoner.game_name, summoner.game_tag, summoner.name
        );
        team_string.push_str(&participant);
        if summoner.name != lobby.participants.last().unwrap().name {
            team_string.push_str(", ");
        }
    }

    println!("Team: {}", team_string);
    let link = match site.as_str() {
        "opgg" => create_opgg_link(&lobby.participants, region),
        "deeplol" => create_deeplol_link(&lobby.participants, region),
        "ugg" => create_ugg_link(&lobby.participants, format!("{}1", region)),
        "tracker" => create_tracker_link(&lobby.participants, region),
        _ => panic!("Invalid site"),
    };

    match open::that(&link) {
        Ok(_) => {}
        Err(_) => {
            println!("Failed to open link in browser");
        }
    }
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\summoner.rs
use serde::{Deserialize, Serialize};
use shaco::rest::RESTClient;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summoner {
    pub account_id: i64,
    pub display_name: String,
    pub game_name: String,
    pub internal_name: String,
    pub name_change_flag: bool,
    pub percent_complete_for_next_level: i64,
    pub privacy: String,
    pub profile_icon_id: i64,
    pub puuid: String,
    pub reroll_points: RerollPoints,
    pub summoner_id: i64,
    pub summoner_level: i64,
    pub tag_line: String,
    pub unnamed: bool,
    pub xp_since_last_level: i64,
    pub xp_until_next_level: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RerollPoints {
    pub current_points: i64,
    pub max_rolls: i64,
    pub number_of_rolls: i64,
    pub points_cost_to_roll: i64,
    pub points_to_reroll: i64,
}

pub async fn get_current_summoner(remoting_client: &RESTClient) -> Summoner {
    let summoner: Summoner = serde_json::from_value(
        remoting_client
            .get("/lol-summoner/v1/current-summoner".to_string())
            .await
            .unwrap(),
    )
    .unwrap();

    summoner
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\state.rs
use crate::{champ_select::handle_champ_select_start, AppConfig};
use shaco::rest::RESTClient;
use tauri::{AppHandle, Manager};

pub async fn get_gameflow_state(remoting_client: &RESTClient) -> String {
    let gameflow_state = remoting_client
        .get("/lol-gameflow/v1/gameflow-phase".to_string())
        .await
        .unwrap()
        .to_string();

    let cleaned_state = gameflow_state.replace('\"', "");
    cleaned_state
}

pub async fn handle_client_state(
    client_state: String,
    app_handle: &AppHandle,
    remoting_client: &RESTClient,
    app_client: &RESTClient,
) {
    match client_state.as_str() {
        "ChampSelect" => {
            let cloned_app_handle = app_handle.clone();
            let cloned_app_client = app_client.clone();
            let cloned_remoting = remoting_client.clone();

            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;

                let cfg = cloned_app_handle.state::<AppConfig>();
                let cfg = cfg.0.lock().await;
                handle_champ_select_start(
                    &cloned_app_client,
                    &cloned_remoting,
                    &cfg,
                    &cloned_app_handle,
                )
                .await;
            });
        }
        "ReadyCheck" => {
            let cfg = app_handle.state::<AppConfig>();
            let cfg = cfg.0.lock().await;
            if cfg.auto_accept {
                tokio::time::sleep(std::time::Duration::from_millis(
                    (cfg.accept_delay as u64) - 1000,
                ))
                .await;
                let _resp = remoting_client
                    .post(
                        "/lol-matchmaking/v1/ready-check/accept".to_string(),
                        serde_json::json!({}),
                    )
                    .await;
            }
        }
        _ => {}
    }

    println!("Client State Update: {}", client_state);
    app_handle
        .emit_all("client_state_update", client_state)
        .unwrap();
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\region.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionInfo {
    pub locale: String,
    pub region: String,
    pub web_language: String,
    pub web_region: String,
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\main.rs
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analytics;
mod champ_select;
mod commands;
mod lobby;
mod region;
mod state;
mod summoner;
mod utils;

use crate::champ_select::ChampSelectSession;
use crate::lobby::Lobby;
use crate::region::RegionInfo;
use crate::utils::display_champ_select;
use commands::{
    app_ready, dodge, enable_dodge, get_config, get_lcu_info, get_lcu_state, open_opgg_link,
    set_config,
};
use futures_util::StreamExt;
use lobby::Participant;
use serde::{Deserialize, Serialize};
use serde_json::json;
use shaco::model::ws::LcuEvent;
use shaco::rest::RESTClient;
use shaco::utils::process_info;
use shaco::ws::LcuWebsocketClient;
use shaco::{model::ws::LcuSubscriptionType::JsonApiEvent, rest::LCUClientInfo};
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

struct LCU(Mutex<LCUState>);

pub struct LCUState {
    pub connected: bool,
    pub data: Option<LCUClientInfo>,
}

struct ManagedDodgeState(Mutex<DodgeState>);

pub struct DodgeState {
    pub last_dodge: Option<u64>,
    pub enabled: Option<u64>,
}

struct AppConfig(Mutex<Config>);

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct Config {
    pub auto_open: bool,
    pub auto_accept: bool,
    pub accept_delay: u32,
    #[serde(default = "default_provider")]
    pub multi_provider: String,
}

fn default_provider() -> String {
    "opgg".to_string()
}

fn main() {
    tauri::Builder::default()
        .manage(LCU(Mutex::new(LCUState {
            connected: false,
            data: None,
        })))
        .manage(ManagedDodgeState(Mutex::new(DodgeState {
            last_dodge: None,
            enabled: None,
        })))
        .setup(|app| {
            let app_handle = app.handle();
            let cfg_folder = app.path_resolver().app_config_dir().unwrap();
            if !cfg_folder.exists() {
                std::fs::create_dir(&cfg_folder).unwrap();
            }

            let cfg_path = cfg_folder.join("config.json");
            if !cfg_path.exists() {
                let cfg = Config {
                    auto_open: true,
                    auto_accept: false,
                    accept_delay: 2000,
                    multi_provider: "opgg".to_string(),
                };

                let cfg_json = serde_json::to_string(&cfg).unwrap();
                std::fs::write(&cfg_path, cfg_json).unwrap();
            }

            let cfg_json = std::fs::read_to_string(&cfg_path).unwrap();
            let cfg: Config = serde_json::from_str(&cfg_json).unwrap();
            app.manage(AppConfig(Mutex::new(cfg)));

            tauri::async_runtime::spawn(async move {
                let mut connected = true;

                loop {
                    let args = process_info::get_league_process_args();
                    if args.is_none() {
                        if connected {
                            println!("Waiting for League Client to open...");
                            connected = false;
                            app_handle.emit_all("lcu_state_update", false).unwrap();
                        }

                        tokio::time::sleep(Duration::from_secs(2)).await;
                        continue;
                    }

                    let args = args.unwrap();

                    let lcu_info = process_info::get_auth_info(args).unwrap();
                    let app_client = RESTClient::new(lcu_info.clone(), false).unwrap();
                    let remoting_client = RESTClient::new(lcu_info.clone(), true).unwrap();

                    let cloned_app_handle = app_handle.clone();
                    let lcu = cloned_app_handle.state::<LCU>();

                    connected = true;
                    app_handle.emit_all("lcu_state_update", true).unwrap();

                    let mut lcu = lcu.0.lock().await;
                    lcu.connected = true;
                    lcu.data = Some(lcu_info);

                    drop(lcu);

                    // The websocket event API will not be opened until a few seconds after the client is opened.
                    let mut ws = match LcuWebsocketClient::connect().await {
                        Ok(ws) => ws,
                        Err(_) => {
                            let mut attempts = 0;
                            loop {
                                tokio::time::sleep(Duration::from_secs(3)).await;
                                if attempts > 5 {
                                    panic!("Failed to connect to League Client!");
                                }

                                attempts += 1;
                                match LcuWebsocketClient::connect().await {
                                    Ok(ws) => break ws,
                                    Err(_) => continue,
                                }
                            }
                        }
                    };

                    ws.subscribe(JsonApiEvent("/lol-gameflow/v1/gameflow-phase".to_string()))
                        .await
                        .unwrap();

                    ws.subscribe(JsonApiEvent("/lol-champ-select/v1/session".to_string()))
                        .await
                        .unwrap();

                    println!("Connected to League Client!");

                    let state = state::get_gameflow_state(&remoting_client).await;
                    state::handle_client_state(state, &app_handle, &remoting_client, &app_client)
                        .await;

                    while let Some(msg) = ws.next().await {
                        handle_ws_message(msg, &app_handle, &remoting_client, &app_client).await;
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_ready,
            get_lcu_state,
            get_lcu_info,
            get_config,
            set_config,
            open_opgg_link,
            dodge,
            enable_dodge
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

async fn handle_ws_message(
    msg: LcuEvent,
    app_handle: &AppHandle,
    remoting_client: &RESTClient,
    app_client: &RESTClient,
) {
    let msg_type = msg.subscription_type.to_string();

    match msg_type.as_str() {
        "OnJsonApiEvent_lol-gameflow_v1_gameflow-phase" => {
            let client_state = msg.data.to_string().replace('\"', "");
            state::handle_client_state(client_state, app_handle, remoting_client, app_client).await;
        }
        "OnJsonApiEvent_lol-champ-select_v1_session" => {
            let champ_select = serde_json::from_value::<ChampSelectSession>(msg.data.clone());
            if champ_select.is_err() {
                println!("Failed to parse champ select session!, {:?}", champ_select);
                return;
            }

            let champ_select = champ_select.unwrap();
            if champ_select.timer.phase == "FINALIZATION" {
                let time = champ_select.timer.adjusted_time_left_in_phase;
                let cloned_remoting = remoting_client.clone();
                let game_id = champ_select.game_id;
                let dodge_state = app_handle.state::<ManagedDodgeState>();
                let mut dodge_state = dodge_state.0.lock().await;

                if let Some(last_dodge) = dodge_state.last_dodge {
                    if last_dodge == game_id {
                        return;
                    }
                }

                if (dodge_state.enabled.is_some() && dodge_state.enabled.unwrap() != game_id)
                    || dodge_state.enabled.is_none()
                {
                    return;
                }

                dodge_state.last_dodge = Some(game_id);
                drop(dodge_state);

                println!("Spawned task to dodge in finalization timer: {}ms", time);

                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(time)).await;
                    println!("Last second dodge calling quit endpoint...");
                    let _resp = cloned_remoting
                        .post(
                            "/lol-login/v1/session/invoke?destination=lcdsServiceProxy&method=call&args=[\"\",\"teambuilder-draft\",\"quitV2\",\"\"]".to_string(),
                            serde_json::json!({}),
                        )
                        .await
                        .unwrap();
                });
            }
        }
        _ => {
            println!("Unhandled Message: {}", msg_type);
        }
    }
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\lobby.rs
use serde::{Deserialize, Serialize};
use shaco::rest::RESTClient;

#[derive(Debug, Serialize, Deserialize)]
pub struct Participant {
    pub cid: String,
    pub game_name: String,
    pub game_tag: String,
    pub muted: bool,
    pub name: String,
    pub pid: String,
    pub puuid: String,
    pub region: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Lobby {
    pub participants: Vec<Participant>,
}

pub async fn get_lobby_info(app_client: &RESTClient) -> Lobby {
    let team: Lobby = serde_json::from_value(
        app_client
            .get("/chat/v5/participants".to_string())
            .await
            .unwrap(),
    )
    .unwrap();

    // filter out all cids that contain champ-select
    let team_participants = team
        .participants
        .into_iter()
        .filter(|p| p.cid.contains("champ-select"))
        .collect::<Vec<Participant>>();

    let team = Lobby {
        participants: team_participants,
    };

    team
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\commands.rs
use crate::{
    champ_select::ChampSelectSession, lobby::get_lobby_info, region::RegionInfo,
    utils::display_champ_select, AppConfig, Config, ManagedDodgeState, LCU,
};
use shaco::rest::{LCUClientInfo, RESTClient};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub async fn app_ready(
    app_handle: AppHandle,
    lcu: tauri::State<'_, LCU>,
    cfg: tauri::State<'_, AppConfig>,
) -> Result<Config, ()> {
    println!("App Ready!");
    let lcu = lcu.0.lock().await;
    let cfg = cfg.0.lock().await;

    println!("LCU State: {}", lcu.connected);
    println!("Config: {:?}", cfg);

    app_handle
        .emit_all("lcu_state_update", lcu.connected)
        .unwrap();

    Ok(cfg.clone())
}

#[tauri::command]
pub async fn get_lcu_state(lcu: tauri::State<'_, LCU>) -> Result<bool, ()> {
    let lcu = lcu.0.lock().await;
    Ok(lcu.connected)
}

#[tauri::command]
pub async fn get_config(cfg: tauri::State<'_, AppConfig>) -> Result<Config, ()> {
    let cfg = cfg.0.lock().await;
    Ok(cfg.clone())
}

#[tauri::command]
pub async fn set_config(
    cfg: tauri::State<'_, AppConfig>,
    new_cfg: Config,
    app_handle: AppHandle,
) -> Result<(), ()> {
    println!("Setting Config: {:?}", new_cfg);
    let mut cfg = cfg.0.lock().await;
    *cfg = new_cfg;

    // Save config to disk
    let cfg_folder = app_handle.path_resolver().app_config_dir().unwrap();
    let cfg_path = cfg_folder.join("config.json");
    let cfg_json = serde_json::to_string(&cfg.clone()).unwrap();
    tokio::fs::write(&cfg_path, cfg_json).await.unwrap();

    Ok(())
}

#[tauri::command]
pub async fn open_opgg_link(app_handle: AppHandle) -> Result<(), ()> {
    let lcu_state = app_handle.state::<LCU>();
    let lcu_state = lcu_state.0.lock().await;
    let app_client = RESTClient::new(lcu_state.data.clone().unwrap(), false).unwrap();

    let config = app_handle.state::<AppConfig>();
    let config = config.0.lock().await;

    let team = get_lobby_info(&app_client).await;
    let region_info: RegionInfo = serde_json::from_value(
        app_client
            .get("/riotclient/region-locale".to_string())
            .await
            .unwrap(),
    )
    .unwrap();

    let region = match region_info.web_region.as_str() {
        "SG2" => "SG",
        _ => &region_info.web_region,
    };

    display_champ_select(&team, region, &config.multi_provider);

    Ok(())
}

#[tauri::command]
pub async fn get_lcu_info(lcu: tauri::State<'_, LCU>) -> Result<LCUClientInfo, ()> {
    let lcu = lcu.0.lock().await;
    Ok(lcu.data.clone().unwrap())
}

#[tauri::command]
pub async fn dodge(app_handle: AppHandle) {
    let lcu_state = app_handle.state::<LCU>();
    let lcu_state = lcu_state.0.lock().await;
    let remoting_client = RESTClient::new(lcu_state.data.clone().unwrap(), true).unwrap();

    println!("Attempting to quit champ select...");
    let _resp = remoting_client
        .post(
            "/lol-login/v1/session/invoke?destination=lcdsServiceProxy&method=call&args=[\"\",\"teambuilder-draft\",\"quitV2\",\"\"]".to_string(),
            serde_json::json!({}),
        )
        .await
        .unwrap();
}

#[tauri::command]
pub async fn enable_dodge(app_handle: AppHandle) -> Result<(), ()> {
    let lcu_state = app_handle.state::<LCU>();
    let lcu_state = lcu_state.0.lock().await;
    let remoting_client = RESTClient::new(lcu_state.data.clone().unwrap(), true).unwrap();

    let dodge_state = app_handle.state::<ManagedDodgeState>();
    let mut dodge_state = dodge_state.0.lock().await;

    if dodge_state.enabled.is_some() {
        dodge_state.enabled = None;
        return Ok(());
    }

    let champ_select = serde_json::from_value::<ChampSelectSession>(
        remoting_client
            .get("/lol-champ-select/v1/session".to_string())
            .await
            .unwrap(),
    )
    .unwrap();

    dodge_state.enabled = Some(champ_select.game_id);
    Ok(())
}


Path of file: C:\Users\Administrator.pc\Desktop\reveal-main\src-tauri\src\champ_select.rs
use crate::{analytics, lobby, region::RegionInfo, summoner, utils::display_champ_select, Config};
use serde::{Deserialize, Serialize};
use shaco::rest::RESTClient;
use tauri::{AppHandle, Manager};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectSession {
    pub allow_battle_boost: bool,
    pub allow_duplicate_picks: bool,
    pub allow_locked_events: bool,
    pub allow_rerolling: bool,
    pub allow_skin_selection: bool,
    pub bench_enabled: bool,
    pub boostable_skin_count: i64,
    pub counter: i64,
    pub game_id: u64,
    pub has_simultaneous_bans: bool,
    pub has_simultaneous_picks: bool,
    pub is_custom_game: bool,
    pub is_spectating: bool,
    pub local_player_cell_id: i64,
    pub locked_event_index: i64,
    //pub my_team: Vec<Team>,
    pub recovery_counter: i64,
    pub rerolls_remaining: i64,
    pub skip_champion_select: bool,
    pub timer: Timer,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub actor_cell_id: i64,
    pub champion_id: i64,
    pub completed: bool,
    pub id: i64,
    pub is_ally_action: bool,
    pub is_in_progress: bool,
    #[serde(rename = "type")]
    pub action_type: Type,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    Ban,
    Pick,
    #[serde(rename = "ten_bans_reveal")]
    TenBansReveal,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bans {
    pub my_team_bans: Vec<Option<serde_json::Value>>,
    pub num_bans: i64,
    pub their_team_bans: Vec<Option<serde_json::Value>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatDetails {
    pub muc_jwt_dto: MucJwtDto,
    pub multi_user_chat_id: String,
    pub multi_user_chat_password: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MucJwtDto {
    pub channel_claim: String,
    pub domain: String,
    pub jwt: String,
    pub target_region: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub assigned_position: String,
    pub cell_id: i64,
    pub champion_id: i64,
    pub champion_pick_intent: i64,
    pub name_visibility_type: NameVisibilityType,
    pub obfuscated_puuid: String,
    pub obfuscated_summoner_id: i64,
    pub puuid: String,
    pub selected_skin_id: i64,
    pub spell1_id: i64,
    pub spell2_id: i64,
    pub summoner_id: i64,
    pub team: i64,
    pub ward_skin_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum NameVisibilityType {
    #[serde(rename = "HIDDEN")]
    Hidden,
    #[serde(rename = "UNHIDDEN")]
    Unhidden,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickOrderSwap {
    pub cell_id: i64,
    pub id: i64,
    pub state: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timer {
    pub adjusted_time_left_in_phase: u64,
    pub internal_now_in_epoch_ms: u64,
    pub is_infinite: bool,
    pub phase: String,
    pub total_time_in_phase: i64,
}

pub async fn handle_champ_select_start(
    app_client: &RESTClient,
    remoting_client: &RESTClient,
    config: &Config,
    app_handle: &AppHandle,
) {
    let team = lobby::get_lobby_info(app_client).await;
    let region_info: RegionInfo = serde_json::from_value(
        app_client
            .get("/riotclient/region-locale".to_string())
            .await
            .unwrap(),
    )
    .unwrap();

    app_handle.emit_all("champ_select_started", &team).unwrap();

    if config.auto_open {
        let region = match region_info.web_region.as_str() {
            "SG2" => "SG",
            _ => &region_info.web_region,
        };

        display_champ_select(&team, region, &config.multi_provider);
    }

    let summoner = summoner::get_current_summoner(remoting_client).await;
    analytics::send_analytics_event(&team, &summoner, &region_info).await;
}

