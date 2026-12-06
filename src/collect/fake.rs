//! A [`Collector`] that returns fixed data, so tests don't depend on what's
//! running on the machine.

use std::collections::HashMap;

use super::Collector;
use crate::error::{Result, VigilError};
use crate::model::{Connection, Process, TcpState};

/// Returns the same connections and processes on every call.
pub(crate) struct FakeCollector {
    pub(crate) connections: Vec<Connection>,
    pub(crate) processes: HashMap<u32, Process>,
}

impl FakeCollector {
    /// A small, realistic snapshot: a browser with TCP and QUIC connections,
    /// a listening system service, and a connection whose PID has no process
    /// (as when a process exits between the two collections).
    pub(crate) fn sample() -> Self {
        let connections = vec![
            Connection::tcp(
                addr("0.0.0.0:135"),
                addr("0.0.0.0:0"),
                TcpState::Listen,
                1368,
            ),
            Connection::tcp(
                addr("192.168.1.10:50000"),
                addr("142.250.80.46:443"),
                TcpState::Established,
                1234,
            ),
            Connection::udp(addr("0.0.0.0:55336"), Some(addr("142.250.80.46:443")), 1234),
            Connection::udp(addr("0.0.0.0:123"), None, 99999),
        ];
        let processes = HashMap::from([
            (1234, process(1234, "chrome.exe")),
            (1368, process(1368, "svchost.exe")),
        ]);
        Self {
            connections,
            processes,
        }
    }
}

impl Collector for FakeCollector {
    // `&self` only lends us the data, but the trait returns owned values, so
    // we hand back clones and the fake stays reusable for the next call.
    fn connections(&self) -> Result<(Vec<Connection>, Vec<VigilError>)> {
        Ok((self.connections.clone(), Vec::new()))
    }

    fn processes(&self) -> Result<(HashMap<u32, Process>, Vec<VigilError>)> {
        Ok((self.processes.clone(), Vec::new()))
    }
}

fn addr(s: &str) -> std::net::SocketAddr {
    s.parse().unwrap()
}

fn process(pid: u32, name: &str) -> Process {
    Process {
        pid,
        name: name.to_string(),
        path: None,
    }
}
