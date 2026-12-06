//! Data types for processes and their network connections.

use std::fmt;
use std::net::SocketAddr;
use std::path::PathBuf;

/// A running process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Process {
    pub(crate) pid: u32,
    pub(crate) name: String,
    /// `None` when the image path can't be read (e.g. protected system processes).
    #[allow(dead_code)]
    // Always `None` from tasklist; filled by the native process list (#14).
    pub(crate) path: Option<PathBuf>,
}

/// Transport protocol of a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Protocol {
    Tcp,
    Udp,
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Protocol::Tcp => "TCP",
            Protocol::Udp => "UDP",
        })
    }
}

/// State of a TCP connection (RFC 793 states, as reported by Windows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TcpState {
    Closed,
    Listen,
    SynSent,
    SynReceived,
    Established,
    FinWait1,
    FinWait2,
    CloseWait,
    Closing,
    LastAck,
    TimeWait,
    DeleteTcb,
}

impl fmt::Display for TcpState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            TcpState::Closed => "CLOSED",
            TcpState::Listen => "LISTEN",
            TcpState::SynSent => "SYN_SENT",
            TcpState::SynReceived => "SYN_RECEIVED",
            TcpState::Established => "ESTABLISHED",
            TcpState::FinWait1 => "FIN_WAIT_1",
            TcpState::FinWait2 => "FIN_WAIT_2",
            TcpState::CloseWait => "CLOSE_WAIT",
            TcpState::Closing => "CLOSING",
            TcpState::LastAck => "LAST_ACK",
            TcpState::TimeWait => "TIME_WAIT",
            TcpState::DeleteTcb => "DELETE_TCB",
        })
    }
}

/// A network connection or listening socket owned by a process.
///
/// UDP is connectionless, so a UDP entry has no `state`, and has a `remote`
/// only if the socket is connected (e.g. QUIC). A TCP entry always has both.
/// The fields are private to this module, so the only way to build one is
/// [`Connection::tcp`] or [`Connection::udp`], and those rules always hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Connection {
    protocol: Protocol,
    local: SocketAddr,
    /// Always `Some` for TCP; a listening socket's remote is `0.0.0.0:0`, as
    /// Windows reports it. `None` for an unconnected UDP socket.
    remote: Option<SocketAddr>,
    /// `None` for UDP.
    state: Option<TcpState>,
    pid: u32,
}

impl Connection {
    pub(crate) fn tcp(local: SocketAddr, remote: SocketAddr, state: TcpState, pid: u32) -> Self {
        Self {
            protocol: Protocol::Tcp,
            local,
            remote: Some(remote),
            state: Some(state),
            pid,
        }
    }

    pub(crate) fn udp(local: SocketAddr, remote: Option<SocketAddr>, pid: u32) -> Self {
        Self {
            protocol: Protocol::Udp,
            local,
            remote,
            state: None,
            pid,
        }
    }

    pub(crate) fn protocol(&self) -> Protocol {
        self.protocol
    }

    pub(crate) fn local(&self) -> SocketAddr {
        self.local
    }

    pub(crate) fn remote(&self) -> Option<SocketAddr> {
        self.remote
    }

    pub(crate) fn state(&self) -> Option<TcpState> {
        self.state
    }

    pub(crate) fn pid(&self) -> u32 {
        self.pid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_display() {
        assert_eq!(Protocol::Tcp.to_string(), "TCP");
        assert_eq!(Protocol::Udp.to_string(), "UDP");
    }

    #[test]
    fn tcp_state_display() {
        assert_eq!(TcpState::Listen.to_string(), "LISTEN");
        assert_eq!(TcpState::Established.to_string(), "ESTABLISHED");
        assert_eq!(TcpState::TimeWait.to_string(), "TIME_WAIT");
        assert_eq!(TcpState::CloseWait.to_string(), "CLOSE_WAIT");
    }

    #[test]
    fn tcp_connection_has_remote_and_state() {
        let local: SocketAddr = "127.0.0.1:50000".parse().unwrap();
        let remote: SocketAddr = "[2606:4700::1111]:443".parse().unwrap();
        let conn = Connection::tcp(local, remote, TcpState::Established, 1234);

        assert_eq!(conn.protocol(), Protocol::Tcp);
        assert_eq!(conn.local(), local);
        assert_eq!(conn.remote(), Some(remote));
        assert_eq!(conn.state(), Some(TcpState::Established));
        assert_eq!(conn.pid(), 1234);
    }

    #[test]
    fn udp_connection_has_no_state() {
        let local: SocketAddr = "0.0.0.0:53".parse().unwrap();
        let conn = Connection::udp(local, None, 4);

        assert_eq!(conn.protocol(), Protocol::Udp);
        assert_eq!(conn.remote(), None);
        assert_eq!(conn.state(), None);

        let remote: SocketAddr = "142.250.80.46:443".parse().unwrap();
        let quic = Connection::udp(local, Some(remote), 4);
        assert_eq!(quic.remote(), Some(remote));
        assert_eq!(quic.state(), None);
    }

    #[test]
    fn process_path_is_optional() {
        let system = Process {
            pid: 4,
            name: String::from("System"),
            path: None,
        };
        let chrome = Process {
            pid: 1234,
            name: String::from("chrome.exe"),
            path: Some(PathBuf::from(r"C:\Program Files\Google\Chrome\chrome.exe")),
        };

        assert!(system.path.is_none());
        assert_eq!(
            chrome.path.as_deref().and_then(|p| p.file_name()),
            Some("chrome.exe".as_ref())
        );
    }
}
