//! A [`Collector`] that returns fixed data, so tests don't depend on what's
//! running on the machine.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};

use super::Collector;
use crate::error::{Result, VigilError};
use crate::model::{Connection, Process, TcpState};

/// Returns the same connections and processes on every call.
///
/// Public so integration tests in `tests/` can use it; not used by vigil itself.
pub struct FakeCollector {
    connections: Vec<Connection>,
    processes: HashMap<u32, Process>,
}

impl FakeCollector {
    /// A collector with no connections and no processes.
    pub fn empty() -> Self {
        Self {
            connections: Vec::new(),
            processes: HashMap::new(),
        }
    }

    /// A small, realistic snapshot: a browser with TCP and QUIC connections,
    /// a listening system service, and a connection whose PID has no process
    /// (as when a process exits between the two collections).
    pub fn sample() -> Self {
        let browser = 1234;
        let service = 1368;
        let exited = 99999;
        let server = addr([203, 0, 113, 46], 443);

        let connections = vec![
            Connection::tcp(
                addr([0, 0, 0, 0], 135),
                addr([0, 0, 0, 0], 0),
                TcpState::Listen,
                service,
            ),
            Connection::tcp(
                addr([192, 0, 2, 10], 50000),
                server,
                TcpState::Established,
                browser,
            ),
            Connection::udp(addr([0, 0, 0, 0], 55336), Some(server), browser),
            Connection::udp(addr([0, 0, 0, 0], 123), None, exited),
        ];
        let processes = HashMap::from([
            (browser, process(browser, "chrome.exe")),
            (service, process(service, "svchost.exe")),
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

/// Builds an IPv4 socket address from its parts; unlike parsing a string, this can't fail.
fn addr(ip: [u8; 4], port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::from(ip), port))
}

fn process(pid: u32, name: &str) -> Process {
    Process {
        pid,
        name: name.to_string(),
        path: None,
    }
}
