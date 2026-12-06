//! Parser for `netstat -ano` output.
//!
//! ```text
//!   Proto  Local Address          Foreign Address        State           PID
//!   TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1368
//!   TCP    [::]:445               [::]:0                 LISTENING       4
//!   UDP    [fe80::1%8]:1900       *:*                                    6428
//!   UDP    [::]:55336             [2607:f8b0::5f]:443                    12824
//! ```

use std::net::SocketAddr;
use std::str::FromStr;

use crate::error::{Result, VigilError};
use crate::model::{Connection, TcpState};

const PROGRAM: &str = "netstat";

/// Parses the full output of `netstat -ano` into connections.
///
/// Lines that aren't entries (the title, column headers, blank lines) are
/// skipped on purpose. A line that starts with `TCP` or `UDP` but doesn't
/// parse is skipped too, and returned as a [`VigilError::Parse`] so the
/// caller can report it.
pub(super) fn parse(output: &str) -> (Vec<Connection>, Vec<VigilError>) {
    let mut connections = Vec::new();
    let mut skipped = Vec::new();

    for line in output.lines() {
        match parse_line(line) {
            Ok(Some(conn)) => connections.push(conn),
            Ok(None) => {}
            Err(err) => skipped.push(err),
        }
    }
    (connections, skipped)
}

/// Parses one line.
///
/// Returns `Ok(None)` for lines that aren't entries, and an error for entry
/// lines that are malformed.
fn parse_line(line: &str) -> Result<Option<Connection>> {
    let fields: Vec<&str> = line.split_whitespace().collect();

    let conn = match fields.as_slice() {
        ["TCP", local, remote, state, pid] => Connection::tcp(
            field(local, "invalid local address", line)?,
            field(remote, "invalid foreign address", line)?,
            parse_state(state)
                .ok_or_else(|| VigilError::parse(PROGRAM, "unknown TCP state", line))?,
            field(pid, "invalid PID", line)?,
        ),
        ["UDP", local, remote, pid] => Connection::udp(
            field(local, "invalid local address", line)?,
            parse_udp_remote(remote, line)?,
            field(pid, "invalid PID", line)?,
        ),
        ["TCP" | "UDP", ..] => {
            return Err(VigilError::parse(PROGRAM, "wrong number of columns", line));
        }
        _ => return Ok(None),
    };
    Ok(Some(conn))
}

/// Parses one column into any type that implements [`FromStr`]
/// (`SocketAddr`, `u32`, ...), turning a failure into a parse error for `line`.
fn field<T: FromStr>(value: &str, reason: &'static str, line: &str) -> Result<T> {
    value
        .parse()
        .map_err(|_| VigilError::parse(PROGRAM, reason, line))
}

/// A UDP socket's foreign address is `*:*` unless the socket is connected
/// (e.g. QUIC/HTTP3 to port 443), in which case it's a real address.
fn parse_udp_remote(value: &str, line: &str) -> Result<Option<SocketAddr>> {
    if value == "*:*" {
        Ok(None)
    } else {
        field(value, "invalid foreign address", line).map(Some)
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
  UDP    [::]:55336             [2607:f8b0:4002:c08::5f]:443           12824\r
";

    #[test]
    fn parses_tcp_and_udp_ipv4_and_ipv6() {
        let (conns, skipped) = parse(SAMPLE);
        assert_eq!(conns.len(), 6);
        assert!(skipped.is_empty());

        let est = &conns[1];
        assert_eq!(est.protocol(), Protocol::Tcp);
        assert_eq!(est.local(), "192.168.1.10:50000".parse().unwrap());
        assert_eq!(est.remote(), Some("142.250.80.46:443".parse().unwrap()));
        assert_eq!(est.state(), Some(TcpState::Established));
        assert_eq!(est.pid(), 1234);

        assert_eq!(conns[2].local(), "[::]:445".parse().unwrap());
    }

    #[test]
    fn unconnected_udp_has_no_remote_or_state() {
        let udp = &parse(SAMPLE).0[3];
        assert_eq!(udp.protocol(), Protocol::Udp);
        assert_eq!(udp.remote(), None);
        assert_eq!(udp.state(), None);
        assert_eq!(udp.pid(), 3968);
    }

    #[test]
    fn connected_udp_keeps_its_remote() {
        let udp = &parse(SAMPLE).0[5];
        assert_eq!(
            udp.remote(),
            Some("[2607:f8b0:4002:c08::5f]:443".parse().unwrap())
        );
        assert_eq!(udp.state(), None);
    }

    #[test]
    fn keeps_ipv6_zone_id() {
        let SocketAddr::V6(addr) = parse(SAMPLE).0[4].local() else {
            panic!("expected an IPv6 address");
        };
        assert_eq!(addr.scope_id(), 8);
        assert_eq!(addr.port(), 1900);
    }

    #[test]
    fn listening_maps_to_listen() {
        assert_eq!(parse_state("LISTENING"), Some(TcpState::Listen));
    }

    /// Real `netstat -ano` output with addresses replaced by documentation ranges.
    const FIXTURE: &str = include_str!("../../tests/fixtures/netstat.txt");

    #[test]
    fn parses_saved_netstat_output() {
        let (conns, skipped) = parse(FIXTURE);
        assert!(skipped.is_empty(), "{skipped:?}");

        let tcp = conns.iter().filter(|c| c.protocol() == Protocol::Tcp);
        let udp = conns.iter().filter(|c| c.protocol() == Protocol::Udp);
        assert_eq!(tcp.count(), 9);
        assert_eq!(udp.count(), 5);
    }

    #[test]
    fn saved_output_covers_every_state_it_contains() {
        let (conns, _) = parse(FIXTURE);
        let states: Vec<TcpState> = conns.iter().filter_map(|c| c.state()).collect();
        for expected in [
            TcpState::Listen,
            TcpState::Established,
            TcpState::SynSent,
            TcpState::TimeWait,
            TcpState::CloseWait,
        ] {
            assert!(states.contains(&expected), "missing {expected}");
        }
    }

    #[test]
    fn listening_vs_established() {
        let listening = parse_line("  TCP    0.0.0.0:135   0.0.0.0:0   LISTENING   1368")
            .unwrap()
            .unwrap();
        let established =
            parse_line("  TCP    192.0.2.10:50000   203.0.113.46:443   ESTABLISHED   12824")
                .unwrap()
                .unwrap();

        // A listening socket has no peer yet: Windows reports the remote as 0.0.0.0:0.
        assert_eq!(listening.state(), Some(TcpState::Listen));
        assert_eq!(listening.remote(), Some("0.0.0.0:0".parse().unwrap()));

        assert_eq!(established.state(), Some(TcpState::Established));
        assert_eq!(
            established.remote(),
            Some("203.0.113.46:443".parse().unwrap())
        );
    }

    #[test]
    fn time_wait_sockets_belong_to_pid_0() {
        let (conns, _) = parse(FIXTURE);
        let time_wait = conns
            .iter()
            .find(|c| c.state() == Some(TcpState::TimeWait))
            .unwrap();
        assert_eq!(time_wait.pid(), 0);
    }

    #[test]
    fn non_entry_lines_are_ignored() {
        for line in [
            "",
            "Active Connections",
            "  Proto  Local Address  Foreign Address",
        ] {
            assert!(parse_line(line).unwrap().is_none(), "{line:?}");
        }
    }

    /// Asserts that `line` is rejected with `expected` as the reason.
    fn assert_rejected(line: &str, expected: &str) {
        match parse_line(line) {
            Err(VigilError::Parse { reason, .. }) => assert_eq!(reason, expected, "{line:?}"),
            other => panic!("expected a parse error for {line:?}, got {other:?}"),
        }
    }

    #[test]
    fn malformed_entries_are_reported() {
        assert_rejected(
            "  TCP  not-an-address  0.0.0.0:0  LISTENING  4",
            "invalid local address",
        );
        assert_rejected(
            "  TCP  0.0.0.0:135  0.0.0.0:0  NOT_A_STATE  4",
            "unknown TCP state",
        );
        assert_rejected(
            "  TCP  0.0.0.0:135  0.0.0.0:0  LISTENING",
            "wrong number of columns",
        );
        assert_rejected("  UDP  0.0.0.0:123  *:*  not-a-pid", "invalid PID");
        assert_rejected("  UDP  0.0.0.0:123  nonsense  4", "invalid foreign address");
    }

    #[test]
    fn malformed_entries_are_collected_not_dropped() {
        let output = "  TCP  0.0.0.0:135  0.0.0.0:0  LISTENING  1368\n  TCP  garbage\n";
        let (conns, skipped) = parse(output);
        assert_eq!(conns.len(), 1);
        assert_eq!(skipped.len(), 1);
    }
}
