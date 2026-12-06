//! Parser for `netstat -ano` output.
//!
//! ```text
//!   Proto  Local Address          Foreign Address        State           PID
//!   TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1368
//!   TCP    [::]:445               [::]:0                 LISTENING       4
//!   UDP    [fe80::1%8]:1900       *:*                                    6428
//! ```

use crate::model::{Connection, TcpState};

/// Parses the full output of `netstat -ano` into connections.
///
/// Lines that aren't a TCP or UDP entry (the title, the column headers,
/// blank lines) are skipped. So are entries that don't parse; reporting
/// them comes with proper error handling (#8).
pub(super) fn parse(output: &str) -> Vec<Connection> {
    output.lines().filter_map(parse_line).collect()
}

/// Parses one line, or returns `None` if it isn't a valid TCP or UDP entry.
fn parse_line(line: &str) -> Option<Connection> {
    let fields: Vec<&str> = line.split_whitespace().collect();

    match fields.as_slice() {
        ["TCP", local, remote, state, pid] => Some(Connection::tcp(
            local.parse().ok()?,
            remote.parse().ok()?,
            parse_state(state)?,
            pid.parse().ok()?,
        )),
        // UDP has no state column, and its foreign address is always `*:*`.
        ["UDP", local, _remote, pid] => {
            Some(Connection::udp(local.parse().ok()?, pid.parse().ok()?))
        }
        _ => None,
    }
}

/// Maps a netstat state name to a [`TcpState`].
fn parse_state(state: &str) -> Option<TcpState> {
    let state = match state {
        "CLOSED" => TcpState::Closed,
        "LISTENING" => TcpState::Listen,
        "SYN_SENT" => TcpState::SynSent,
        "SYN_RECEIVED" => TcpState::SynReceived,
        "ESTABLISHED" => TcpState::Established,
        "FIN_WAIT_1" => TcpState::FinWait1,
        "FIN_WAIT_2" => TcpState::FinWait2,
        "CLOSE_WAIT" => TcpState::CloseWait,
        "CLOSING" => TcpState::Closing,
        "LAST_ACK" => TcpState::LastAck,
        "TIME_WAIT" => TcpState::TimeWait,
        "DELETE_TCB" => TcpState::DeleteTcb,
        _ => return None,
    };
    Some(state)
}

#[cfg(test)]
mod tests {
    use std::net::SocketAddr;

    use super::*;
    use crate::model::Protocol;

    const SAMPLE: &str = "\r
Active Connections\r
\r
  Proto  Local Address          Foreign Address        State           PID\r
  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1368\r
  TCP    192.168.1.10:50000     142.250.80.46:443      ESTABLISHED     1234\r
  TCP    [::]:445               [::]:0                 LISTENING       4\r
  UDP    0.0.0.0:123            *:*                                    3968\r
  UDP    [fe80::5065:fe83:521:1854%8]:1900  *:*                        6428\r
";

    #[test]
    fn parses_tcp_and_udp_ipv4_and_ipv6() {
        let conns = parse(SAMPLE);
        assert_eq!(conns.len(), 5);

        let est = &conns[1];
        assert_eq!(est.protocol(), Protocol::Tcp);
        assert_eq!(est.local(), "192.168.1.10:50000".parse().unwrap());
        assert_eq!(est.remote(), Some("142.250.80.46:443".parse().unwrap()));
        assert_eq!(est.state(), Some(TcpState::Established));
        assert_eq!(est.pid(), 1234);

        assert_eq!(conns[2].local(), "[::]:445".parse().unwrap());
    }

    #[test]
    fn udp_has_no_remote_or_state() {
        let udp = &parse(SAMPLE)[3];
        assert_eq!(udp.protocol(), Protocol::Udp);
        assert_eq!(udp.remote(), None);
        assert_eq!(udp.state(), None);
        assert_eq!(udp.pid(), 3968);
    }

    #[test]
    fn keeps_ipv6_zone_id() {
        let SocketAddr::V6(addr) = parse(SAMPLE)[4].local() else {
            panic!("expected an IPv6 address");
        };
        assert_eq!(addr.scope_id(), 8);
        assert_eq!(addr.port(), 1900);
    }

    #[test]
    fn listening_maps_to_listen() {
        assert_eq!(parse_state("LISTENING"), Some(TcpState::Listen));
    }

    #[test]
    fn skips_malformed_lines() {
        assert!(parse_line("  TCP    not-an-address   0.0.0.0:0   LISTENING   4").is_none());
        assert!(parse_line("  TCP    0.0.0.0:135   0.0.0.0:0   NOT_A_STATE   4").is_none());
        assert!(parse_line("  TCP    0.0.0.0:135   0.0.0.0:0   LISTENING").is_none());
        assert!(parse_line("  UDP    0.0.0.0:123   *:*   not-a-pid").is_none());
    }
}
