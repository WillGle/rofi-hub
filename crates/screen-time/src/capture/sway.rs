use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::Event;
use crate::sessions;

const MAGIC: &[u8; 6] = b"i3-ipc";
const GET_TREE: u32 = 4;
const SUBSCRIBE: u32 = 2;
const WORKSPACE_EVENT: u32 = 0x8000_0000;
const WINDOW_EVENT: u32 = 0x8000_0003;

#[derive(Deserialize)]
struct Node {
    #[serde(default)]
    focused: bool,
    app_id: Option<String>,
    window_properties: Option<WindowProperties>,
    #[serde(default)]
    nodes: Vec<Node>,
    #[serde(default)]
    floating_nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct WindowProperties {
    class: Option<String>,
}

impl Node {
    fn app(&self) -> Option<String> {
        self.app_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .or_else(|| self.window_properties.as_ref()?.class.as_deref())
            .and_then(sessions::normalize_app)
    }

    fn focused(&self) -> Option<&Self> {
        if self.focused {
            return Some(self);
        }
        self.nodes
            .iter()
            .chain(&self.floating_nodes)
            .find_map(Self::focused)
    }
}

fn connect(path: &Path) -> Result<BufReader<UnixStream>> {
    let stream = UnixStream::connect(path)
        .with_context(|| format!("cannot connect to {}", path.display()))?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    Ok(BufReader::new(stream))
}

fn send(stream: &mut UnixStream, kind: u32, payload: &[u8]) -> Result<()> {
    stream.write_all(MAGIC)?;
    stream.write_all(&(payload.len() as u32).to_le_bytes())?;
    stream.write_all(&kind.to_le_bytes())?;
    stream.write_all(payload)?;
    Ok(())
}

fn receive(reader: &mut impl Read) -> Result<(u32, Vec<u8>)> {
    let mut header = [0; 14];
    reader.read_exact(&mut header)?;
    ensure!(&header[..6] == MAGIC, "invalid Sway IPC header");
    let len = u32::from_le_bytes(header[6..10].try_into()?) as usize;
    let kind = u32::from_le_bytes(header[10..14].try_into()?);
    ensure!(len <= 64 * 1024 * 1024, "Sway IPC reply is too large");
    let mut body = vec![0; len];
    reader.read_exact(&mut body)?;
    Ok((kind, body))
}

pub(super) fn query(path: &Path) -> Result<Option<String>> {
    let mut reader = connect(path)?;
    send(reader.get_mut(), GET_TREE, b"")?;
    let (kind, body) = receive(&mut reader).context("cannot read Sway tree reply")?;
    ensure!(kind == GET_TREE, "unexpected Sway tree reply type {kind}");
    let tree: Node = serde_json::from_slice(&body)?;
    Ok(tree.focused().and_then(Node::app))
}

pub(super) fn listen(path: &Path, tx: &Sender<Event>, stop: &AtomicBool) -> Result<()> {
    #[derive(Deserialize)]
    struct Subscription {
        success: bool,
    }

    #[derive(Deserialize)]
    struct Change {
        change: String,
        container: Option<Node>,
    }

    let mut reader = connect(path)?;
    send(reader.get_mut(), SUBSCRIBE, br#"["window","workspace"]"#)?;
    let (kind, body) = receive(&mut reader).context("cannot read Sway subscription reply")?;
    ensure!(
        kind == SUBSCRIBE && serde_json::from_slice::<Subscription>(&body)?.success,
        "Sway rejected the focus event subscription"
    );

    let mut current = query(path)?;
    let _ = tx.send(Event::focus(current.clone()));
    while !stop.load(Ordering::Relaxed) {
        // An idle socket can time out repeatedly. A timeout during a frame
        // requires reconnecting before reading the next frame.
        match reader.fill_buf() {
            Ok([]) => return Ok(()),
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            Err(error) => return Err(error.into()),
        }

        let (kind, body) = receive(&mut reader)?;
        let change: Change = serde_json::from_slice(&body)?;
        let active = match (kind, change.change.as_str()) {
            (WINDOW_EVENT, "focus") => change.container.as_ref().and_then(Node::app),
            (WINDOW_EVENT, "close" | "new" | "move") | (WORKSPACE_EVENT, "focus") => query(path)?,
            _ => continue,
        };
        if active != current {
            let _ = tx.send(Event::focus(active.clone()));
            current = active;
        }
    }
    Ok(())
}
