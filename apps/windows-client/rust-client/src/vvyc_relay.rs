use serde::Deserialize;
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream, UdpSocket},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::Duration,
};

const FRAME_OPEN_TCP: u8 = 1;
const FRAME_DATA: u8 = 3;
const FRAME_CLOSE: u8 = 4;
const FRAME_UDP: u8 = 5;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelayGrant {
    pub ticket: String,
    pub relay_host: String,
    pub data_port: u16,
    pub local_ports: LocalPorts,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPorts {
    pub http: u16,
    pub https: u16,
    pub rtsp: u16,
    pub companion: u16,
    pub file: u16,
    pub video: u16,
    pub control: u16,
    pub audio: u16,
}

impl LocalPorts {
    fn tcp_ports(&self) -> [u16; 5] {
        [self.http, self.https, self.rtsp, self.companion, self.file]
    }
    fn udp_ports(&self) -> [u16; 4] {
        [self.video, self.control, self.audio, self.rtsp]
    }
}

static RELAY_RUNNING: AtomicBool = AtomicBool::new(false);

pub fn start_client_relay(grant: &RelayGrant) -> Result<String, String> {
    for port in grant.local_ports.tcp_ports() {
        TcpListener::bind(("127.0.0.1", port))
            .map_err(|e| format!("本机端口 {port} 已被占用，无法建立中继：{e}"))?;
    }
    if RELAY_RUNNING.swap(true, Ordering::SeqCst) {
        return Err("已有中继会话正在运行，请先断开后再试。".into());
    }
    crate::vvyc::set_relay_loopback(true);

    let addr = format!("{}:{}", grant.relay_host, grant.data_port);
    let mut data = TcpStream::connect(&addr).map_err(|e| {
        stop_relay();
        format!("无法连接中继服务器：{e}")
    })?;
    data.set_nodelay(true).ok();
    data.write_all(format!("VVYC1 client {}\n", grant.ticket).as_bytes())
        .map_err(|e| {
            stop_relay();
            format!("中继握手失败：{e}")
        })?;

    let target = format!("127.0.0.1:{}", grant.local_ports.http);
    let ports = grant.local_ports.clone();
    thread::Builder::new()
        .name("vvyc-client-relay".into())
        .spawn(move || {
            if let Err(err) = run_client_proxy(data, ports) {
                eprintln!("vvyc relay ended: {err}");
            }
            stop_relay();
        })
        .map_err(|e| {
            stop_relay();
            e.to_string()
        })?;
    thread::sleep(Duration::from_millis(250));
    Ok(target)
}

fn stop_relay() {
    RELAY_RUNNING.store(false, Ordering::SeqCst);
    crate::vvyc::set_relay_loopback(false);
}

fn run_client_proxy(data: TcpStream, ports: LocalPorts) -> Result<(), String> {
    let writer = Arc::new(Mutex::new(
        data.try_clone().map_err(|e| e.to_string())?,
    ));
    let streams: Arc<Mutex<HashMap<u32, mpsc::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let udp_peers: Arc<Mutex<HashMap<u16, std::net::SocketAddr>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let next_id = Arc::new(AtomicU32::new(1));

    for port in ports.tcp_ports() {
        let writer = writer.clone();
        let streams = streams.clone();
        let next_id = next_id.clone();
        thread::spawn(move || {
            let _ = listen_tcp(port, writer, streams, next_id);
        });
    }
    for port in ports.udp_ports() {
        let writer = writer.clone();
        let udp_peers = udp_peers.clone();
        thread::spawn(move || {
            let _ = listen_udp(port, writer, udp_peers);
        });
    }

    let mut reader = data;
    while let Some((kind, stream, port, payload)) = read_frame(&mut reader)? {
        match kind {
            FRAME_DATA => {
                if let Some(tx) = streams.lock().unwrap().get(&stream) {
                    let _ = tx.send(payload);
                }
            }
            FRAME_CLOSE => {
                streams.lock().unwrap().remove(&stream);
            }
            FRAME_UDP => {
                if let Some(peer) = udp_peers.lock().unwrap().get(&port).copied() {
                    if let Ok(sock) = UdpSocket::bind("127.0.0.1:0") {
                        let _ = sock.send_to(&payload, peer);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn listen_tcp(
    port: u16,
    writer: Arc<Mutex<TcpStream>>,
    streams: Arc<Mutex<HashMap<u32, mpsc::Sender<Vec<u8>>>>>,
    next_id: Arc<AtomicU32>,
) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    for incoming in listener.incoming() {
        let Ok(local) = incoming else { continue };
        let stream_id = next_id.fetch_add(1, Ordering::Relaxed);
        {
            let mut w = writer.lock().unwrap();
            write_frame(&mut *w, FRAME_OPEN_TCP, stream_id, port, &[])?;
        }
        let (tx, rx) = mpsc::channel();
        streams.lock().unwrap().insert(stream_id, tx);
        let mut local_read = local.try_clone().map_err(|e| e.to_string())?;
        let mut local_write = local;
        let writer_out = writer.clone();
        thread::spawn(move || {
            let mut buf = vec![0u8; 16 * 1024];
            loop {
                match local_read.read(&mut buf) {
                    Ok(0) | Err(_) => {
                        if let Ok(mut w) = writer_out.lock() {
                            let _ = write_frame(&mut *w, FRAME_CLOSE, stream_id, port, &[]);
                        }
                        break;
                    }
                    Ok(n) => {
                        if let Ok(mut w) = writer_out.lock() {
                            if write_frame(&mut *w, FRAME_DATA, stream_id, port, &buf[..n]).is_err()
                            {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
            }
        });
        thread::spawn(move || {
            while let Ok(chunk) = rx.recv() {
                if local_write.write_all(&chunk).is_err() {
                    break;
                }
            }
        });
    }
    Ok(())
}

fn listen_udp(
    port: u16,
    writer: Arc<Mutex<TcpStream>>,
    peers: Arc<Mutex<HashMap<u16, std::net::SocketAddr>>>,
) -> Result<(), String> {
    let sock = UdpSocket::bind(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let (n, addr) = sock.recv_from(&mut buf).map_err(|e| e.to_string())?;
        peers.lock().unwrap().insert(port, addr);
        let mut w = writer.lock().unwrap();
        write_frame(&mut *w, FRAME_UDP, 0, port, &buf[..n])?;
    }
}

fn write_frame(
    writer: &mut TcpStream,
    kind: u8,
    stream: u32,
    port: u16,
    payload: &[u8],
) -> Result<(), String> {
    if payload.len() > u16::MAX as usize {
        return Err("中继帧过大".into());
    }
    let mut header = [0u8; 9];
    header[0] = kind;
    header[1..5].copy_from_slice(&stream.to_be_bytes());
    header[5..7].copy_from_slice(&port.to_be_bytes());
    header[7..9].copy_from_slice(&(payload.len() as u16).to_be_bytes());
    writer.write_all(&header).map_err(|e| e.to_string())?;
    writer.write_all(payload).map_err(|e| e.to_string())?;
    writer.flush().map_err(|e| e.to_string())
}

fn read_frame(reader: &mut TcpStream) -> Result<Option<(u8, u32, u16, Vec<u8>)>, String> {
    let mut header = [0u8; 9];
    match reader.read_exact(&mut header) {
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(err) => return Err(err.to_string()),
    }
    let kind = header[0];
    let stream = u32::from_be_bytes(header[1..5].try_into().unwrap());
    let port = u16::from_be_bytes(header[5..7].try_into().unwrap());
    let len = u16::from_be_bytes(header[7..9].try_into().unwrap()) as usize;
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload).map_err(|e| e.to_string())?;
    Ok(Some((kind, stream, port, payload)))
}
