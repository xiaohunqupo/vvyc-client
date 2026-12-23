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
    pub online: bool,
    pub relay_ready: bool,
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
            inputs.push(if addr.contains(':') {
                addr.to_string()
            } else {
                format!("{addr}:{}", host.host_port)
            });
        }
        if let Some(invite) = host.invite_url.clone().filter(|v| !v.trim().is_empty()) {
            inputs.push(invite);
        }
        for input in inputs {
            match crate::devices::save(&host.name, &input, &cancel) {
                Ok(_) => {
                    saved += 1;
                    break;
                }
                Err(err) => {
                    let message = err.message();
                    if message.contains("已在设备列表") {
                        saved += 1;
                        break;
                    }
                    if message.contains("不能连接本机") {
                        break;
                    }
                }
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
        inputs.push(if addr.contains(':') {
            addr.to_string()
        } else {
            format!("{addr}:{}", host.host_port)
        });
    }
    if let Some(invite) = host.invite_url.clone().filter(|v| !v.trim().is_empty()) {
        inputs.push(invite);
    }
    for input in inputs {
        match crate::devices::save(&host.name, &input, &cancel) {
            Ok(_) => return Ok(input),
            Err(err) => {
                let message = err.message();
                if message.contains("已在设备列表") {
                    return Ok(input);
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
    let target = crate::vvyc_relay::start_client_relay(&grant)?;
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
