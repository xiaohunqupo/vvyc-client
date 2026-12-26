use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const DEFAULT_SERVER: &str = "http://127.0.0.1:8787";
const REFRESH_SKEW_SECS: i64 = 60;
static SESSION_LOCK: Mutex<()> = Mutex::new(());

pub fn configured_server() -> String {
    std::env::var("VVYC_SERVER")
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| DEFAULT_SERVER.to_string())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub server: String,
    pub email: String,
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_at: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudHost {
    pub id: String,
    pub name: String,
    pub host_port: u16,
    pub lan_addresses: Vec<String>,
    pub invite_url: Option<String>,
    #[serde(default)]
    pub invite_urls: Vec<String>,
    pub online: bool,
    pub relay_ready: bool,
    #[serde(default)]
    pub device_code: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistLookup {
    pub host: CloudHost,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthReply {
    access_token: String,
    refresh_token: String,
    expires_in: i64,
    user: UserReply,
}

#[derive(Deserialize)]
struct UserReply {
    email: String,
}

#[derive(Deserialize)]
struct ErrorReply {
    error: Option<String>,
}

pub fn session_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("client-session.json"))
}

pub fn load_session() -> Option<Session> {
    let path = session_path()?;
    let text = fs::read_to_string(path).ok()?;
    let session: Session = serde_json::from_str(&text).ok()?;
    if session.access_token.is_empty() || session.refresh_token.is_empty() {
        None
    } else {
        Some(session)
    }
}

pub fn save_session(session: &Session) -> Result<(), String> {
    let path = session_path().ok_or_else(|| "无法定位本地配置目录。".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, serde_json::to_vec_pretty(session).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

pub fn clear_session() {
    if let Some(path) = session_path() {
        let _ = fs::remove_file(path);
    }
}

pub fn logout() {
    if let Some(session) = load_session() {
        let _ = post_empty(
            &session.server,
            "/v1/auth/logout",
            Some(&session.access_token),
            &serde_json::json!({ "refreshToken": session.refresh_token }),
        );
    }
    clear_session();
}

pub fn default_server() -> String {
    load_session()
        .map(|s| s.server)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(configured_server)
}

pub fn verify_account_password(server: &str, email: &str, password: &str) -> Result<(), String> {
    if email.trim().is_empty() || password.is_empty() {
        return Err("请填写账号密码。".into());
    }
    let _: AuthReply = post_json(
        server,
        "/v1/auth/login",
        None,
        &serde_json::json!({ "email": email, "password": password }),
    )?;
    Ok(())
}

pub fn authenticate(server: &str, email: &str, password: &str, register: bool) -> Result<Session, String> {
    if email.trim().is_empty() || password.is_empty() {
        return Err("请填写邮箱和密码。".into());
    }
    let path = if register {
        "/v1/auth/register"
    } else {
        "/v1/auth/login"
    };
    let reply: AuthReply = post_json(
        server,
        path,
        None,
        &serde_json::json!({ "email": email, "password": password }),
    )?;
    let session = session_from_reply(server, reply);
    save_session(&session)?;
    Ok(session)
}

pub fn list_hosts(session: &Session) -> Result<Vec<CloudHost>, String> {
    let hosts: Vec<CloudHost> = get_json(session, "/v1/hosts")?;
    Ok(dedupe_hosts(hosts))
}

fn dedupe_hosts(hosts: Vec<CloudHost>) -> Vec<CloudHost> {
    let mut unique: Vec<CloudHost> = Vec::new();
    for host in hosts {
        if let Some(existing) = unique.iter_mut().find(|item| item.name == host.name) {
            let better = (!existing.online && host.online)
                || (existing.online == host.online && !existing.relay_ready && host.relay_ready);
            if better {
                *existing = host;
            }
        } else {
            unique.push(host);
        }
    }
    unique
}

pub fn sync_hosts(session: &Session) -> Result<usize, String> {
    let hosts = list_hosts(session)?;
    let cancel = AtomicBool::new(false);
    let mut saved = 0usize;
    for host in hosts {
        let mut inputs = Vec::new();
        for addr in &host.lan_addresses {
            let addr = addr.trim();
            if addr.is_empty() {
                continue;
            }
            inputs.push(registered_lan_address(addr, host.host_port));
        }
        let mut saved_host = false;
        for input in inputs {
            match crate::devices::remember_registered_address(&host.name, &input, &cancel) {
                Ok(_) => {
                    saved += 1;
                    saved_host = true;
                    break;
                }
                Err(err) => {
                    let message = err.message();
                    if message.contains("不能连接本机") {
                        saved_host = true;
                        break;
                    }
                }
            }
        }
        if saved_host {
            continue;
        }
        let invites = punch_invites(&host);
        if let Ok(invite) = crate::devices::first_reachable_invite(&invites, &cancel) {
            match crate::devices::save(&host.name, &invite, &cancel) {
                Ok(_) => saved += 1,
                Err(err) => {
                    if err.message().contains("已在设备列表") {
                        saved += 1;
                    }
                }
                Err(_) => {}
            }
        }
    }
    Ok(saved)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .into()
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn session_from_reply(server: &str, reply: AuthReply) -> Session {
    Session {
        server: server.trim_end_matches('/').to_string(),
        email: reply.user.email,
        access_token: reply.access_token,
        refresh_token: reply.refresh_token,
        access_expires_at: now_secs() + reply.expires_in.max(60),
    }
}

fn ensure_session(session: &Session) -> Result<Session, String> {
    let _guard = SESSION_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    let mut current = load_session().unwrap_or_else(|| session.clone());
    if now_secs() + REFRESH_SKEW_SECS < current.access_expires_at {
        return Ok(current);
    }
    refresh_locked(&mut current)?;
    Ok(current)
}

fn refresh_locked(session: &mut Session) -> Result<(), String> {
    let reply: AuthReply = post_json(
        &session.server,
        "/v1/auth/refresh",
        None,
        &serde_json::json!({ "refreshToken": session.refresh_token }),
    )
    .map_err(|err| {
        clear_session();
        err
    })?;
    *session = session_from_reply(&session.server, reply);
    save_session(session)
}

fn post_json<T: for<'de> Deserialize<'de>>(
    server: &str,
    path: &str,
    token: Option<&str>,
    body: &serde_json::Value,
) -> Result<T, String> {
    let (status, text) = send_json("POST", server, path, token, Some(body))?;
    parse_json(status, text)
}

fn post_empty(
    server: &str,
    path: &str,
    token: Option<&str>,
    body: &serde_json::Value,
) -> Result<(), String> {
    let (status, text) = send_json("POST", server, path, token, Some(body))?;
    if status == 204 || (200..300).contains(&status) {
        Ok(())
    } else {
        Err(error_message(text))
    }
}

fn get_json<T: for<'de> Deserialize<'de>>(session: &Session, path: &str) -> Result<T, String> {
    let mut current = ensure_session(session)?;
    let (status, text) = send_json("GET", &current.server, path, Some(&current.access_token), None)?;
    if status == 401 {
        {
            let _guard = SESSION_LOCK.lock().unwrap_or_else(|err| err.into_inner());
            refresh_locked(&mut current)?;
        }
        let (status, text) = send_json("GET", &current.server, path, Some(&current.access_token), None)?;
        return parse_json(status, text);
    }
    parse_json(status, text)
}

fn authed_post_json<T: for<'de> Deserialize<'de>>(
    session: &Session,
    path: &str,
    body: &serde_json::Value,
) -> Result<T, String> {
    let mut current = ensure_session(session)?;
    let (status, text) = send_json(
        "POST",
        &current.server,
        path,
        Some(&current.access_token),
        Some(body),
    )?;
    if status == 401 {
        {
            let _guard = SESSION_LOCK.lock().unwrap_or_else(|err| err.into_inner());
            refresh_locked(&mut current)?;
        }
        let (status, text) = send_json(
            "POST",
            &current.server,
            path,
            Some(&current.access_token),
            Some(body),
        )?;
        return parse_json(status, text);
    }
    parse_json(status, text)
}

fn send_json(
    method: &str,
    server: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&serde_json::Value>,
) -> Result<(u16, String), String> {
    let url = format!("{}{path}", server.trim_end_matches('/'));
    let response = if method == "GET" {
        let mut req = agent().get(&url);
        if let Some(token) = token {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }
        req.call()
    } else {
        let mut req = agent().post(&url).header("Content-Type", "application/json");
        if let Some(token) = token {
            req = req.header("Authorization", &format!("Bearer {token}"));
        }
        req.send_json(body.cloned().unwrap_or(serde_json::json!({})))
    }
    .map_err(|e| format!("无法连接账号服务器：{e}"))?;
    let status = response.status().as_u16();
    let mut response = response;
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    Ok((status, text))
}

fn parse_json<T: for<'de> Deserialize<'de>>(status: u16, text: String) -> Result<T, String> {
    if !(200..300).contains(&status) {
        return Err(error_message(text));
    }
    serde_json::from_str(&text).map_err(|e| format!("服务器返回无法解析：{e}"))
}

fn error_message(text: String) -> String {
    serde_json::from_str::<ErrorReply>(&text)
        .ok()
        .and_then(|e| e.error)
        .unwrap_or(text)
}

static RELAY_LOOPBACK: AtomicBool = AtomicBool::new(false);

pub fn set_relay_loopback(active: bool) {
    RELAY_LOOPBACK.store(active, Ordering::SeqCst);
}

pub fn relay_loopback_allowed() -> bool {
    RELAY_LOOPBACK.load(Ordering::SeqCst)
}

pub fn prepare_cloud_host(session: &Session, host: &CloudHost) -> Result<String, String> {
    let cancel = AtomicBool::new(false);
    let mut inputs = Vec::new();
    for addr in &host.lan_addresses {
        let addr = addr.trim();
        if addr.is_empty() {
            continue;
        }
        inputs.push(registered_lan_address(addr, host.host_port));
    }
    for input in inputs {
        match crate::devices::remember_registered_address(&host.name, &input, &cancel) {
            Ok(saved) => return Ok(saved),
            Err(err) => {
                let message = err.message();
                if message.contains("不能连接本机") {
                    return Err(message);
                }
            }
        }
    }
    let invites = punch_invites(host);
    if !invites.is_empty() {
        if let Ok(invite) = crate::devices::first_reachable_invite(&invites, &cancel) {
            match crate::devices::save(&host.name, &invite, &cancel) {
                Ok(_) => return Ok(invite),
                Err(err) => {
                    let message = err.message();
                    if message.contains("已在设备列表") {
                        return Ok(invite);
                    }
                }
            }
        }
    }
    if host.relay_ready {
        return start_host_relay(session, &host.id, &host.name);
    }
    Err(if host.online {
        "这台电脑当前无法直连，也还没有打开中继。".into()
    } else {
        "这台电脑当前离线。".into()
    })
}

pub fn start_host_relay(session: &Session, host_id: &str, host_name: &str) -> Result<String, String> {
    let grant = open_relay(session, host_id)?;
    save_relay_target(host_name, &grant)
}

pub fn format_device_code(code: &str) -> String {
    let digits: String = code.chars().filter(|ch| ch.is_ascii_digit()).collect();
    if digits.len() == 9 {
        format!("{} {} {}", &digits[..3], &digits[3..6], &digits[6..])
    } else {
        digits
    }
}

pub fn load_or_create_assist_code() -> String {
    if let Some(code) = read_assist_code() {
        if assist_code_rotated_at() == 0 {
            mark_assist_code_rotated();
        }
        return code;
    }
    let code = generate_assist_code();
    let _ = save_assist_code(&code);
    mark_assist_code_rotated();
    code
}

pub fn rotate_assist_code() -> String {
    let code = generate_assist_code();
    let _ = save_assist_code(&code);
    mark_assist_code_rotated();
    code
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistRefreshPolicy {
    AfterSession,
    Hourly,
    Every12Hours,
    Every24Hours,
    Off,
}

impl AssistRefreshPolicy {
    pub fn caption(self) -> &'static str {
        match self {
            Self::AfterSession => "每次远控结束刷新",
            Self::Hourly => "每小时刷新",
            Self::Every12Hours => "每12小时刷新",
            Self::Every24Hours => "每24小时刷新",
            Self::Off => "不自动刷新",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AfterSession => "每次远控结束",
            Self::Hourly => "每小时",
            Self::Every12Hours => "每12小时",
            Self::Every24Hours => "每24小时",
            Self::Off => "关闭",
        }
    }

    fn interval_secs(self) -> Option<i64> {
        match self {
            Self::Hourly => Some(60 * 60),
            Self::Every12Hours => Some(12 * 60 * 60),
            Self::Every24Hours => Some(24 * 60 * 60),
            Self::AfterSession | Self::Off => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::AfterSession => "session",
            Self::Hourly => "hour",
            Self::Every12Hours => "12h",
            Self::Every24Hours => "24h",
            Self::Off => "off",
        }
    }

    fn parse(value: &str) -> Self {
        match value.trim() {
            "hour" => Self::Hourly,
            "12h" => Self::Every12Hours,
            "24h" => Self::Every24Hours,
            "off" => Self::Off,
            _ => Self::AfterSession,
        }
    }
}

pub fn assist_refresh_policy() -> AssistRefreshPolicy {
    let Some(path) = assist_refresh_path() else {
        return AssistRefreshPolicy::AfterSession;
    };
    fs::read_to_string(path)
        .map(|text| AssistRefreshPolicy::parse(&text))
        .unwrap_or(AssistRefreshPolicy::AfterSession)
}

pub fn set_assist_refresh_policy(policy: AssistRefreshPolicy) {
    let Some(path) = assist_refresh_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, policy.as_str());
}

pub fn assist_code_refresh_due() -> bool {
    let Some(interval) = assist_refresh_policy().interval_secs() else {
        return false;
    };
    if !assist_verify_mode().uses_temporary() || !assist_access_enabled() {
        return false;
    }
    let rotated = assist_code_rotated_at();
    rotated > 0 && now_secs().saturating_sub(rotated) >= interval
}

pub fn local_assist_session_busy() -> Option<bool> {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    let port = local_host_http_port();
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(400)).ok()?;
    stream.set_read_timeout(Some(Duration::from_millis(800))).ok()?;
    stream.set_write_timeout(Some(Duration::from_millis(800))).ok()?;
    let request = format!(
        "GET /serverinfo?uniqueid=0123456789ABCDEF HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).ok()?;
    let mut body = String::new();
    stream.read_to_string(&mut body).ok()?;
    if body.contains("SUNSHINE_SERVER_BUSY") {
        return Some(true);
    }
    if let Some(start) = body.find("<currentgame>") {
        let rest = &body[start + "<currentgame>".len()..];
        if let Some(end) = rest.find("</currentgame>") {
            if rest[..end].trim().parse::<u32>().ok().is_some_and(|game| game != 0) {
                return Some(true);
            }
        }
    }
    if body.contains("SUNSHINE_SERVER_FREE") || body.contains("<currentgame>") {
        return Some(false);
    }
    None
}

pub fn hash_assist_code(code: &str) -> String {
    use sha2::{Digest, Sha256};
    let normalized = code.trim().to_ascii_uppercase();
    format!("{:x}", Sha256::digest(normalized.as_bytes()))
}

pub fn publish_self(session: &Session) -> Result<CloudHost, String> {
    if !local_host_ready_for_presence() {
        mark_self_offline(session)?;
        return Err("本机被控服务未运行。".into());
    }
    let access_on = assist_access_enabled();
    ensure_local_invite_for_account();
    let summary = local_publish_snapshot();
    let host_id = read_local_host_id();
    let (assist_hash, custom_hash) = if access_on {
        published_assist_hashes()
    } else {
        (String::new(), String::new())
    };
    let invite_urls = summary.invite_urls.clone();
    let invite_url = invite_urls
        .first()
        .cloned()
        .or_else(|| summary.invite_url.clone());
    let host: CloudHost = authed_post_json(
        session,
        "/v1/hosts/self",
        &serde_json::json!({
            "hostId": host_id,
            "name": summary.name,
            "fingerprint": summary.fingerprint,
            "hostPort": summary.host_port,
            "lanAddresses": summary.lan_addresses,
            "inviteUrl": invite_url,
            "inviteUrls": invite_urls,
            "assistEnabled": access_on,
            "assistCodeHash": assist_hash,
            "assistCustomHash": custom_hash,
        }),
    )?;
    if !host.id.is_empty() {
        write_local_host_id(&host.id);
    }
    Ok(host)
}

pub fn mark_self_offline(session: &Session) -> Result<(), String> {
    let Some(host_id) = read_local_host_id() else {
        return Ok(());
    };
    let _: CloudHost = authed_post_json(
        session,
        "/v1/hosts/self/offline",
        &serde_json::json!({ "hostId": host_id }),
    )?;
    Ok(())
}

fn local_host_ready_for_presence() -> bool {
    let exe = std::env::current_exe().unwrap_or_default();
    let stop = AtomicBool::new(false);
    matches!(
        crate::settings::query_local_access_summary(&exe, &stop),
        crate::settings::LocalHostPoll::Ready(_) | crate::settings::LocalHostPoll::TransientBusy
    )
}

pub fn lookup_assist(session: &Session, device_code: &str, assist_code: &str) -> Result<CloudHost, String> {
    let reply: AssistLookup = authed_post_json(
        session,
        "/v1/assist/lookup",
        &serde_json::json!({
            "deviceCode": device_code,
            "assistCode": assist_code,
        }),
    )?;
    Ok(reply.host)
}

pub fn prepare_assist_host(
    session: &Session,
    host: &CloudHost,
    device_code: &str,
    assist_code: &str,
) -> Result<String, String> {
    match prepare_cloud_host(session, host) {
        Ok(target) => Ok(target),
        Err(err) if host.relay_ready || err.contains("中继") || err.contains("无法直连") => {
            start_assist_relay(session, device_code, assist_code, &host.name)
        }
        Err(err) => Err(err),
    }
}

fn start_assist_relay(
    session: &Session,
    device_code: &str,
    assist_code: &str,
    host_name: &str,
) -> Result<String, String> {
    let grant: crate::vvyc_relay::RelayGrant = authed_post_json(
        session,
        "/v1/assist/relay",
        &serde_json::json!({
            "deviceCode": device_code,
            "assistCode": assist_code,
        }),
    )?;
    save_relay_target(host_name, &grant)
}

fn save_relay_target(host_name: &str, grant: &crate::vvyc_relay::RelayGrant) -> Result<String, String> {
    let target = crate::vvyc_relay::start_client_relay(grant)?;
    let cancel = AtomicBool::new(false);
    match crate::devices::save(host_name, &target, &cancel) {
        Ok(_) => Ok(target),
        Err(err) => {
            let message = err.message();
            if message.contains("已在设备列表") {
                Ok(target)
            } else {
                Err(message)
            }
        }
    }
}

fn open_relay(session: &Session, host_id: &str) -> Result<crate::vvyc_relay::RelayGrant, String> {
    authed_post_json(
        session,
        "/v1/relay/sessions",
        &serde_json::json!({ "hostId": host_id }),
    )
}

struct LocalPublishSnapshot {
    name: String,
    fingerprint: Option<String>,
    host_port: u16,
    lan_addresses: Vec<String>,
    invite_url: Option<String>,
    invite_urls: Vec<String>,
}

fn punch_invites(host: &CloudHost) -> Vec<String> {
    let mut urls = Vec::new();
    for url in host.invite_urls.iter().chain(host.invite_url.iter()) {
        let url = url.trim();
        if url.is_empty() || urls.iter().any(|existing| existing == url) {
            continue;
        }
        urls.push(url.to_string());
    }
    urls
}

fn published_invite_urls(link: Option<&str>, registered: &[String]) -> Vec<String> {
    let Some(link) = link.map(str::trim).filter(|value| !value.is_empty()) else {
        return Vec::new();
    };
    let rewritten = piulink_host_core::direct_invite::invite_urls_for_servers(link, registered);
    if rewritten.is_empty() {
        vec![link.to_string()]
    } else {
        rewritten
    }
}

fn ensure_local_invite_for_account() {
    let exe = std::env::current_exe().unwrap_or_default();
    let stop = AtomicBool::new(false);
    let open = match crate::settings::query_local_access_summary(&exe, &stop) {
        crate::settings::LocalHostPoll::Ready(summary) | crate::settings::LocalHostPoll::Offline(summary) => {
            summary.enabled && summary.link.is_some()
        }
        crate::settings::LocalHostPoll::TransientBusy => true,
    };
    if !open {
        let _ = crate::settings::enable_local_invite(&exe, &stop);
    }
}

fn local_publish_snapshot() -> LocalPublishSnapshot {
    let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "本机".to_string());
    let exe = std::env::current_exe().unwrap_or_default();
    let stop = AtomicBool::new(false);
    match crate::settings::query_local_access_summary(&exe, &stop) {
        crate::settings::LocalHostPoll::Ready(summary) | crate::settings::LocalHostPoll::Offline(summary) => {
            LocalPublishSnapshot {
                name,
                fingerprint: summary.host_fingerprint,
                host_port: if summary.host_port == 0 {
                    crate::devices::DEFAULT_PORT
                } else {
                    summary.host_port
                },
                lan_addresses: summary.addresses,
                invite_url: summary.link.as_ref().map(|link| link.to_string()),
                invite_urls: published_invite_urls(
                    summary.link.as_ref().map(|link| link.as_str()),
                    &summary.registered_rendezvous,
                ),
            }
        }
        crate::settings::LocalHostPoll::TransientBusy => LocalPublishSnapshot {
            name,
            fingerprint: None,
            host_port: crate::devices::DEFAULT_PORT,
            lan_addresses: Vec::new(),
            invite_url: None,
            invite_urls: Vec::new(),
        },
    }
}

fn generate_assist_code() -> String {
    const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    (0..8)
        .map(|_| {
            let index = (uuid::Uuid::new_v4().as_u128() % ALPHABET.len() as u128) as usize;
            ALPHABET[index] as char
        })
        .collect()
}

pub fn assist_access_enabled() -> bool {
    let saved = assist_access_path().and_then(|path| fs::read_to_string(path).ok());
    assist_access_from_saved(saved.as_deref())
}

fn assist_access_from_saved(saved: Option<&str>) -> bool {
    saved.is_some_and(|text| text.trim() == "1")
}

pub fn set_assist_access_enabled(enabled: bool) {
    let Some(path) = assist_access_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, if enabled { "1" } else { "0" });
}

fn assist_access_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("assist-access.txt"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistVerifyMode {
    Temporary,
    Custom,
    Both,
}

impl AssistVerifyMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Temporary => "仅使用临时验证码",
            Self::Custom => "仅使用自定义验证码",
            Self::Both => "同时使用两种验证码",
        }
    }

    pub fn uses_temporary(self) -> bool {
        matches!(self, Self::Temporary | Self::Both)
    }

    pub fn uses_custom(self) -> bool {
        matches!(self, Self::Custom | Self::Both)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Temporary => "temporary",
            Self::Custom => "custom",
            Self::Both => "both",
        }
    }

    fn parse(value: &str) -> Self {
        match value.trim() {
            "custom" => Self::Custom,
            "both" => Self::Both,
            _ => Self::Temporary,
        }
    }
}

pub fn assist_verify_mode() -> AssistVerifyMode {
    let Some(path) = assist_verify_path() else {
        return AssistVerifyMode::Temporary;
    };
    fs::read_to_string(path)
        .map(|text| AssistVerifyMode::parse(&text))
        .unwrap_or(AssistVerifyMode::Temporary)
}

pub fn set_assist_verify_mode(mode: AssistVerifyMode) {
    let Some(path) = assist_verify_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, mode.as_str());
}

pub fn load_custom_assist_code() -> String {
    let Some(path) = custom_assist_code_path() else {
        return String::new();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|text| normalize_custom_assist_code(&text).ok())
        .unwrap_or_default()
}

pub fn save_custom_assist_code(code: &str) -> Result<String, String> {
    let code = normalize_custom_assist_code(code)?;
    let path = custom_assist_code_path().ok_or_else(|| "无法定位本地配置目录。".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, &code).map_err(|e| e.to_string())?;
    Ok(code)
}

pub fn normalize_custom_assist_code(code: &str) -> Result<String, String> {
    let code = code.trim().to_ascii_uppercase();
    if !(6..=16).contains(&code.len()) || !code.chars().all(|ch| ch.is_ascii_alphanumeric()) {
        return Err("自定义验证码需为 6 到 16 位字母或数字。".into());
    }
    Ok(code)
}

fn published_assist_hashes() -> (String, String) {
    let mode = assist_verify_mode();
    let temporary = if mode.uses_temporary() {
        hash_assist_code(&load_or_create_assist_code())
    } else {
        String::new()
    };
    let custom_code = load_custom_assist_code();
    let custom = if mode.uses_custom() && !custom_code.is_empty() {
        hash_assist_code(&custom_code)
    } else {
        String::new()
    };
    (temporary, custom)
}

fn assist_code_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("assist-code.txt"))
}

fn assist_verify_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("assist-verify.txt"))
}

fn custom_assist_code_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("assist-custom-code.txt"))
}

fn assist_refresh_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("assist-refresh.txt"))
}

fn assist_code_rotated_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("assist-code-rotated-at.txt"))
}

fn assist_code_rotated_at() -> i64 {
    let Some(path) = assist_code_rotated_path() else {
        return 0;
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

fn mark_assist_code_rotated() {
    let Some(path) = assist_code_rotated_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, now_secs().to_string());
}

fn registered_lan_address(addr: &str, port: u16) -> String {
    let addr = addr.trim();
    let port = if port == 0 {
        crate::devices::DEFAULT_PORT
    } else {
        port
    };
    if addr.contains(':') {
        addr.to_string()
    } else {
        format!("{addr}:{port}")
    }
}

fn local_host_http_port() -> u16 {
    piulink_host_core::config::HostConfig::default().get_configured_http_port()
}

fn read_assist_code() -> Option<String> {
    let path = assist_code_path()?;
    let text = fs::read_to_string(path).ok()?;
    let code = text.trim().to_ascii_uppercase();
    if code.len() >= 6 {
        Some(code)
    } else {
        None
    }
}

fn save_assist_code(code: &str) -> Result<(), String> {
    let path = assist_code_path().ok_or_else(|| "无法定位本地配置目录。".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, code).map_err(|e| e.to_string())
}

fn local_host_id_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("client-host-id.txt"))
}

fn agent_host_id_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("VVYC").join("agent-host-id.txt"))
}

pub fn local_registered_host_id() -> Option<String> {
    read_local_host_id()
}

fn read_local_host_id() -> Option<String> {
    for path in [local_host_id_path(), agent_host_id_path()].into_iter().flatten() {
        if let Ok(text) = fs::read_to_string(path) {
            let id = text.trim().to_string();
            if !id.is_empty() {
                return Some(id);
            }
        }
    }
    None
}

fn write_local_host_id(id: &str) {
    if let Some(path) = local_host_id_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, id);
    }
}

#[cfg(test)]
mod tests {
    use super::assist_access_from_saved;

    #[test]
    fn assist_access_defaults_off_until_explicitly_enabled() {
        assert!(!assist_access_from_saved(None));
        assert!(!assist_access_from_saved(Some("")));
        assert!(!assist_access_from_saved(Some("0")));
        assert!(assist_access_from_saved(Some("1")));
        assert!(assist_access_from_saved(Some(" 1\n")));
    }
}
