use cortel_core::state::AppState;
use cortel_core::Message;
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::time::timeout;
use std::time::Duration;
use chrono::Utc;
use mail_parser::{MessageParser, MimeHeaders};
use tracing::{info, error, warn};
use std::sync::Arc;
use dashmap::DashMap;

const MAX_EMAIL_SIZE: usize = 10 * 1024 * 1024;
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_RECIPIENTS: usize = 100;
const MAX_CONNECTIONS_PER_IP: usize = 10;
const MAX_TOTAL_CONNECTIONS: usize = 100;

pub async fn serve(port: u16, state: AppState) {
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await.expect("Failed to bind SMTP port");
    info!("SMTP listening on {}", addr);

    let connection_counts: Arc<DashMap<std::net::IpAddr, usize>> = Arc::new(DashMap::new());
    let total_connections = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    loop {
        match listener.accept().await {
            Ok((socket, peer_addr)) => {
                let ip = peer_addr.ip();
                let counts = connection_counts.clone();
                let total = total_connections.clone();
                
                let mut accepted = false;
                let current_total;
                loop {
                    let c = total.load(std::sync::atomic::Ordering::Relaxed);
                    if c >= MAX_TOTAL_CONNECTIONS {
                        current_total = c;
                        break;
                    }
                    if total.compare_exchange(c, c + 1, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok() {
                        accepted = true;
                        current_total = c + 1;
                        break;
                    }
                }

                if !accepted {
                    warn!("Global SMTP connection limit reached ({}). Rejecting {}.", current_total, peer_addr);
                    continue;
                }

                let current_count = *counts.entry(ip).or_insert(0);
                if current_count >= MAX_CONNECTIONS_PER_IP {
                    warn!("Too many connections from {}. Rejecting.", ip);
                    total.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                    continue;
                }
                
                counts.entry(ip).and_modify(|c| *c += 1);
                
                info!("New SMTP connection from {} (total: {}, per-ip: {})", peer_addr, current_total + 1, current_count + 1);
                let state = state.clone();
                tokio::spawn(async move {
                    let result = timeout(CONNECTION_TIMEOUT, handle_connection(socket, state)).await;
                    
                    total.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                    counts.entry(ip).and_modify(|c| if *c > 0 { *c -= 1 });
                    counts.remove_if(&ip, |_, v| *v == 0);
                    
                    match result {
                        Ok(Ok(_)) => {
                        }
                        Ok(Err(e)) => {
                            error!("SMTP connection error from {}: {}", peer_addr, e);
                        }
                        Err(_) => {
                            error!("SMTP connection timed out: {}", peer_addr);
                        }
                    }
                });
            }
            Err(e) => {
                error!("Failed to accept SMTP connection: {}", e);
            }
        }
    }
}

async fn read_line_limited<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    buf: &mut Vec<u8>,
    limit: usize,
) -> std::io::Result<usize> {
    let mut limited_reader = tokio::io::AsyncReadExt::take(reader, limit as u64);
    let n = tokio::io::AsyncBufReadExt::read_until(&mut limited_reader, b'\n', buf).await?;
    if n >= limit && !buf.ends_with(b"\n") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Line too long",
        ));
    }
    Ok(n)
}

fn parse_smtp_address(arg: &str) -> Option<String> {
    let arg = arg.trim();
    
    let path = if let Some((_, right)) = arg.split_once(':') {
        right.trim()
    } else {
        arg
    };

    if let Some(start) = path.find('<') {
        if let Some(end) = path[start..].find('>') {
            let addr = path[start + 1..start + end].trim().to_string();
            if !addr.is_empty() {
                return Some(addr);
            }
        }
    }
    
    for word in path.split_whitespace() {
        let word = word.trim_matches(|c: char| c == '<' || c == '>' || c == ',');
        if word.contains('@') {
            return Some(word.to_string());
        }
    }
    
    None
}

async fn handle_connection(mut socket: TcpStream, state: AppState) -> std::io::Result<()> {
    let (reader, mut writer) = socket.split();
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();

    let site_name = cortel_core::get_site_name();
    let domain = state.domains.get(0).cloned().unwrap_or_else(|| "localhost".to_string());
    let banner = format!("220 {} ESMTP {}\r\n", domain, site_name);
    writer.write_all(banner.as_bytes()).await?;

    let mut sender = String::new();
    let mut recipients: Vec<String> = Vec::new();
    let mut data_mode = false;
    let mut data_buffer = Vec::new();

    loop {
        line.clear();
        let bytes_read = read_line_limited(&mut reader, &mut line, 4096).await?;
        if bytes_read == 0 {
            break;
        }

        if data_mode {
            if data_buffer.len() + line.len() > MAX_EMAIL_SIZE {
                writer.write_all(b"552 Message too large\r\n").await?;
                return Ok(());
            }

            if line == b".\n" || line == b".\r\n" {
                data_mode = false;
                
                if recipients.is_empty() {
                    writer.write_all(b"503 No recipients\r\n").await?;
                    continue;
                }

                let now = Utc::now();
                
                let parsed = MessageParser::default().parse(&data_buffer);
                let (subject, body, body_html, attachments) = if let Some(p) = parsed {
                     let s = p.subject().unwrap_or("No Subject").to_string();
                     let b = Arc::new(p.body_text(0).unwrap_or(std::borrow::Cow::Borrowed("")).to_string());
                     let h = p.body_html(0).map(|c| {
                         let sanitized = ammonia::clean(&c);
                         Arc::new(sanitized)
                     });
                     
                     let atts = p.attachments().map(|a| {
                         cortel_core::Attachment {
                             name: a.attachment_name().unwrap_or("unnamed").to_string(),
                             content_type: a.content_type().map(|ct| ct.ctype()).unwrap_or("application/octet-stream").to_string(),
                             data: Arc::new(a.contents().to_vec()),
                         }
                     }).collect();

                     (s, b, h, atts)
                } else {
                    ("No Subject".to_string(), Arc::new(String::from_utf8_lossy(&data_buffer).to_string()), None, Vec::new())
                };

                let raw_arc = Arc::new(String::from_utf8_lossy(&data_buffer).to_string());

                info!("Received email from {} to {:?}: {} ({} attachments)", sender, recipients, subject, attachments.len());

                for rcpt in &recipients {
                    let msg = Message {
                        id: uuid::Uuid::new_v4().to_string(),
                        inbox_address: rcpt.clone(),
                        sender: sender.clone(),
                        subject: subject.clone(),
                        body: body.clone(),
                        body_html: body_html.clone(),
                        raw: raw_arc.clone(),
                        attachments: attachments.clone(),
                        received_at: now,
                    };
                    
                    if state.ensure_inbox(rcpt.clone()).is_ok() {
                        state.add_message(msg);
                    }
                }

                writer.write_all(b"250 OK\r\n").await?;
                data_buffer.clear();
                sender.clear();
                recipients.clear();
            } else {
                let content = if line.starts_with(b".") {
                    &line[1..]
                } else {
                    &line
                };
                data_buffer.extend_from_slice(content);
            }
            continue;
        }

        let cmd_line_str = String::from_utf8_lossy(&line);
        let cmd_line = cmd_line_str.trim();
        if cmd_line.is_empty() { continue; } 
        
        let parts: Vec<&str> = cmd_line.splitn(2, ' ').collect();
        let cmd = parts[0].to_uppercase();
        let arg = if parts.len() > 1 { parts[1] } else { "" };
        
        info!("SMTP command: {} {}", cmd, arg);

        match cmd.as_str() {
            "HELO" => {
                writer.write_all(b"250 Hello\r\n").await?;
            }
            "EHLO" => {
                let resp = format!("250-Hello\r\n250-SIZE {}\r\n250 OK\r\n", MAX_EMAIL_SIZE);
                writer.write_all(resp.as_bytes()).await?;
            }
            "MAIL" => {
                if let Some(a) = parse_smtp_address(arg) {
                    sender = a;
                    writer.write_all(b"250 OK\r\n").await?;
                } else {
                    writer.write_all(b"501 Invalid address format\r\n").await?;
                }
            }
            "RCPT" => {
                if let Some(rcpt) = parse_smtp_address(arg) {
                    if !state.is_valid_address(&rcpt) {
                        writer.write_all(b"550 Invalid recipient address\r\n").await?;
                    } else if recipients.len() >= MAX_RECIPIENTS {
                        writer.write_all(b"452 Too many recipients\r\n").await?;
                    } else {
                        recipients.push(rcpt);
                        writer.write_all(b"250 OK\r\n").await?;
                    }
                } else {
                    writer.write_all(b"501 Invalid address format\r\n").await?;
                }
            }
            "DATA" => {
                data_mode = true;
                writer.write_all(b"354 End data with <CR><LF>.<CR><LF>\r\n").await?;
            }
            "QUIT" => {
                writer.write_all(b"221 Bye\r\n").await?;
                return Ok(());
            }
            "RSET" => {
                sender.clear();
                recipients.clear();
                data_buffer.clear();
                writer.write_all(b"250 OK\r\n").await?;
            }
            _ => {
                writer.write_all(b"500 Unknown command\r\n").await?;
            }
        }
    }

    Ok(())
}