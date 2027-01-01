//! Real pings: ICMP echo requests.

use std::{
    io,
    net::IpAddr,
    sync::{
        Arc,
        atomic::{AtomicU16, Ordering},
    },
    time::Duration,
};

use async_trait::async_trait;
use surge_ping::{Client, Config, ICMP, IcmpPacket, PingIdentifier, PingSequence, SurgeError};
use tokio::{sync::OnceCell, task::JoinSet, time::sleep};

use super::{PingError, Pinger};

/// Time between two pings to one address. Faster ones are dropped by many
/// routers, which would look like a loss.
const SPACING: Duration = Duration::from_millis(500);
/// How long to wait for an answer. Satellite links need up to about a second.
const TIMEOUT: Duration = Duration::from_secs(2);
/// Bytes sent along, as many as the `ping` command sends on Linux.
const PAYLOAD: [u8; 56] = [0; 56];

/// Pings over the network.
///
/// Needs no administrator rights on Linux if the system allows pings for
/// everyone (`net.ipv4.ping_group_range`), and otherwise the capability
/// `CAP_NET_RAW`. The sockets are opened with the first ping, so that a program
/// that hardly pings also starts where neither is given.
#[derive(Default)]
pub struct IcmpPinger {
    v4: OnceCell<Client>,
    v6: OnceCell<Client>,
    /// Numbers all pings, so that answers to two checks of one address at the same
    /// time cannot be mixed up.
    next_number: Arc<AtomicU16>,
}

impl IcmpPinger {
    /// Checks that pings may be sent, for a program that depends on it.
    pub async fn check(&self) -> Result<(), PingError> {
        self.client(IpAddr::from([0, 0, 0, 0])).await.map(drop)
    }

    /// The socket for this kind of address.
    async fn client(&self, address: IpAddr) -> Result<&Client, PingError> {
        let (cell, kind) = match address {
            IpAddr::V4(_) => (&self.v4, ICMP::V4),
            IpAddr::V6(_) => (&self.v6, ICMP::V6),
        };
        cell.get_or_try_init(|| async { Client::new(&Config::builder().kind(kind).build()) })
            .await
            .map_err(|error: io::Error| PingError(error.to_string()))
    }
}

#[async_trait]
impl Pinger for IcmpPinger {
    async fn ping(&self, address: IpAddr, count: u16) -> Result<Vec<Option<f32>>, PingError> {
        let client = self.client(address).await?;
        let identifier = PingIdentifier(u16::try_from(std::process::id() & 0xffff).unwrap_or(1));
        // Each ping starts on time, even if earlier ones are still waiting.
        let mut pings = JoinSet::new();
        for index in 0..count {
            let client = client.clone();
            let number = self.next_number.fetch_add(1, Ordering::Relaxed);
            pings.spawn(async move {
                sleep(SPACING * u32::from(index)).await;
                let mut pinger = client.pinger(address, identifier).await;
                let answer = pinger
                    .timeout(TIMEOUT)
                    .ping(PingSequence(number), &PAYLOAD)
                    .await;
                (index, answer)
            });
        }

        let mut round_trips = vec![None; count.into()];
        while let Some(finished) = pings.join_next().await {
            let (index, answer) = finished.map_err(|error| PingError(error.to_string()))?;
            match answer {
                Ok((packet, time)) if is_answer(&packet) => {
                    round_trips[usize::from(index)] = Some(time.as_secs_f32() * 1000.0)
                }
                // A router on the way says that the address cannot be reached.
                Ok(_) => {}
                // Lost, or refused on the way, for example because there is no route.
                Err(SurgeError::Timeout { .. } | SurgeError::IOError(_)) => {}
                Err(error) => return Err(PingError(error.to_string())),
            }
        }
        Ok(round_trips)
    }
}

/// Whether this came from the pinged address itself. The library also hands over
/// messages such as "destination unreachable", with which a router on the way
/// reports that there is no answer. Counting those would show a dead link as up.
fn is_answer(packet: &IcmpPacket) -> bool {
    // The numbers of an echo reply in RFC 792 and RFC 4443.
    match packet {
        IcmpPacket::V4(packet) => packet.get_icmp_type().0 == 0,
        IcmpPacket::V6(packet) => packet.get_icmpv6_type().0 == 129,
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use socket2::Type;
    use surge_ping::Icmpv4Packet;

    use super::*;

    const LINK: [u8; 4] = [203, 0, 113, 10];
    const ROUTER: [u8; 4] = [198, 51, 100, 1];
    const SERVER: [u8; 4] = [192, 0, 2, 2];

    /// An IPv4 header without options, followed by its content.
    fn ipv4(from: [u8; 4], to: [u8; 4], content: &[u8]) -> Vec<u8> {
        let length = u8::try_from(20 + content.len()).unwrap();
        let mut packet = vec![0x45, 0, 0, length, 0, 0, 0, 0, 64, 1, 0, 0];
        packet.extend(from);
        packet.extend(to);
        packet.extend(content);
        packet
    }

    fn received(packet: &[u8]) -> IcmpPacket {
        let any = Ipv4Addr::UNSPECIFIED;
        IcmpPacket::V4(Icmpv4Packet::decode(packet, Type::RAW, any, any).unwrap())
    }

    #[test]
    fn only_the_pinged_address_can_answer() {
        let reply = ipv4(LINK, SERVER, &[0, 0, 0, 0, 0, 7, 0, 1]);
        assert!(is_answer(&received(&reply)));

        // "Host unreachable" and "time exceeded", each with the request inside.
        for kind in [[3, 1], [11, 0]] {
            let mut content = vec![kind[0], kind[1], 0, 0, 0, 0, 0, 0];
            content.extend(ipv4(SERVER, LINK, &[8, 0, 0, 0, 0, 7, 0, 1]));
            assert!(!is_answer(&received(&ipv4(ROUTER, SERVER, &content))));
        }
    }
}
