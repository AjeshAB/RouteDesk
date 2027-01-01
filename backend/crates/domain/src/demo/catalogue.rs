//! The made-up customers, their sites and their links.

use std::net::{IpAddr, Ipv4Addr};

use super::Health;
use crate::{links::Stage, locations::LocationStatus, projects::ProjectStatus};

/// A made-up customer.
#[derive(Debug, Clone, Copy)]
pub struct DemoProject {
    /// Its name.
    pub name: &'static str,
    /// Where it stands.
    pub status: ProjectStatus,
    /// Its sites.
    pub sites: &'static [DemoSite],
}

/// A made-up site of a customer.
#[derive(Debug, Clone, Copy)]
pub struct DemoSite {
    /// Its name.
    pub name: &'static str,
    /// Its kind, from the list of location types.
    pub kind: &'static str,
    /// Where it stands.
    pub status: LocationStatus,
    /// City.
    pub city: &'static str,
    /// Indian state code.
    pub region: &'static str,
    /// Position on the map: degrees north and east.
    pub position: (f64, f64),
    /// Its links.
    pub links: &'static [DemoLink],
}

/// A made-up link of a site.
#[derive(Debug, Clone, Copy)]
pub struct DemoLink {
    /// Name of the ISP, one of those that every installation starts with.
    pub isp: &'static str,
    /// Its role, from the list of link roles.
    pub role: &'static str,
    /// How it is delivered, from the list of connection types.
    pub connection: &'static str,
    /// Download and upload speed, in Mbps.
    pub speed: (i32, i32),
    /// Where it stands. Live links are monitored.
    pub stage: Stage,
    /// How a live link did over the last day.
    pub health: Health,
}

/// The pinged address of the made-up link with this number.
///
/// They come from the ranges kept for documentation (RFC 5737), which no real
/// network uses, so a real ping to them never reaches anyone.
pub fn demo_address(number: usize) -> IpAddr {
    let ranges = [[192, 0, 2], [198, 51, 100], [203, 0, 113]];
    let [a, b, c] = ranges[(number / 250) % ranges.len()];
    let host = u8::try_from(number % 250 + 1).unwrap_or(1);
    IpAddr::V4(Ipv4Addr::new(a, b, c, host))
}

/// A live link.
const fn link(
    isp: &'static str,
    role: &'static str,
    connection: &'static str,
    speed: (i32, i32),
    health: Health,
) -> DemoLink {
    DemoLink {
        isp,
        role,
        connection,
        speed,
        stage: Stage::Live,
        health,
    }
}

/// A fibre link that is not live yet.
const fn pending(isp: &'static str, role: &'static str, stage: Stage) -> DemoLink {
    DemoLink {
        isp,
        role,
        connection: "Fibre broadband",
        speed: (100, 100),
        stage,
        health: Health::Steady,
    }
}

/// Connection types, as the list starts.
const LEASED: &str = "Internet leased line";
const FIBRE: &str = "Fibre broadband";
const MOBILE: &str = "4G / 5G";

/// Every made-up customer. Together they show each link stage and each status.
pub const DEMO_PROJECTS: &[DemoProject] = &[
    DemoProject {
        name: "Kayal Retail",
        status: ProjectStatus::Active,
        sites: &[
            DemoSite {
                name: "Kochi Head Office",
                kind: "Head Office",
                status: LocationStatus::Active,
                city: "Kochi",
                region: "KL",
                position: (9.9816, 76.2999),
                links: &[
                    link(
                        "Tata Communications",
                        "Primary",
                        LEASED,
                        (200, 200),
                        Health::Steady,
                    ),
                    link(
                        "Asianet Broadband",
                        "Secondary",
                        FIBRE,
                        (300, 300),
                        Health::Steady,
                    ),
                ],
            },
            DemoSite {
                name: "Thrissur Store",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Thrissur",
                region: "KL",
                position: (10.5276, 76.2144),
                links: &[
                    link("Jio", "Primary", FIBRE, (150, 150), Health::DownNow),
                    link("Airtel", "Backup", MOBILE, (50, 20), Health::Steady),
                ],
            },
            DemoSite {
                name: "Kozhikode Store",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Kozhikode",
                region: "KL",
                position: (11.2588, 75.7804),
                links: &[link("BSNL", "Primary", FIBRE, (100, 100), Health::Lossy)],
            },
            DemoSite {
                name: "Kannur Store",
                kind: "Branch",
                status: LocationStatus::Planned,
                city: "Kannur",
                region: "KL",
                position: (11.8745, 75.3704),
                links: &[pending("Jio", "Primary", Stage::Requested)],
            },
        ],
    },
    DemoProject {
        name: "Nila Logistics",
        status: ProjectStatus::Active,
        sites: &[
            DemoSite {
                name: "Coimbatore Warehouse",
                kind: "Corporate Office",
                status: LocationStatus::Active,
                city: "Coimbatore",
                region: "TN",
                position: (11.0168, 76.9558),
                links: &[
                    link("Airtel", "Primary", LEASED, (500, 500), Health::Steady),
                    link(
                        "ACT Fibernet",
                        "Secondary",
                        FIBRE,
                        (300, 300),
                        Health::OutageEarlier,
                    ),
                ],
            },
            DemoSite {
                name: "Chennai Depot",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Chennai",
                region: "TN",
                position: (13.0827, 80.2707),
                links: &[
                    link(
                        "ACT Fibernet",
                        "Primary",
                        FIBRE,
                        (200, 200),
                        Health::SlowNow,
                    ),
                    link("Jio", "Backup", MOBILE, (40, 15), Health::Steady),
                ],
            },
            DemoSite {
                name: "Madurai Depot",
                kind: "Sub Branch",
                status: LocationStatus::Active,
                city: "Madurai",
                region: "TN",
                position: (9.9252, 78.1198),
                links: &[
                    link("BSNL", "Primary", FIBRE, (100, 100), Health::Steady),
                    pending("Airtel", "Secondary", Stage::Installation),
                ],
            },
        ],
    },
    DemoProject {
        name: "Periyar Clinics",
        status: ProjectStatus::Active,
        sites: &[
            DemoSite {
                name: "Kottayam Clinic",
                kind: "Head Office",
                status: LocationStatus::Active,
                city: "Kottayam",
                region: "KL",
                position: (9.5916, 76.5222),
                links: &[
                    link("RailTel", "Primary", LEASED, (100, 100), Health::Steady),
                    link(
                        "Asianet Broadband",
                        "Secondary",
                        FIBRE,
                        (200, 200),
                        Health::Steady,
                    ),
                ],
            },
            DemoSite {
                name: "Alappuzha Clinic",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Alappuzha",
                region: "KL",
                position: (9.4981, 76.3388),
                links: &[link(
                    "Asianet Broadband",
                    "Primary",
                    FIBRE,
                    (150, 150),
                    Health::OutageEarlier,
                )],
            },
            DemoSite {
                name: "Pathanamthitta Clinic",
                kind: "Branch",
                status: LocationStatus::Planned,
                city: "Pathanamthitta",
                region: "KL",
                position: (9.2648, 76.787),
                links: &[pending("BSNL", "Primary", Stage::Feasibility)],
            },
        ],
    },
    DemoProject {
        name: "Sahya Schools",
        status: ProjectStatus::Active,
        sites: &[
            DemoSite {
                name: "Bengaluru Campus",
                kind: "Head Office",
                status: LocationStatus::Active,
                city: "Bengaluru",
                region: "KA",
                position: (12.9716, 77.5946),
                links: &[
                    link(
                        "Tata Communications",
                        "Primary",
                        LEASED,
                        (1000, 1000),
                        Health::Steady,
                    ),
                    link("Airtel", "Secondary", FIBRE, (500, 500), Health::SlowNow),
                ],
            },
            DemoSite {
                name: "Mysuru Campus",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Mysuru",
                region: "KA",
                position: (12.2958, 76.6394),
                links: &[
                    link("ACT Fibernet", "Primary", FIBRE, (300, 300), Health::Steady),
                    pending("Jio", "Backup", Stage::Ordered),
                ],
            },
            DemoSite {
                name: "Mangaluru Campus",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Mangaluru",
                region: "KA",
                position: (12.9141, 74.856),
                links: &[link("BSNL", "Primary", FIBRE, (100, 100), Health::DownNow)],
            },
        ],
    },
    DemoProject {
        name: "Vembanad Stays",
        status: ProjectStatus::OnHold,
        sites: &[
            DemoSite {
                name: "Kumarakom Resort",
                kind: "Branch",
                status: LocationStatus::Active,
                city: "Kumarakom",
                region: "KL",
                position: (9.6175, 76.43),
                links: &[link(
                    "Asianet Broadband",
                    "Primary",
                    FIBRE,
                    (200, 200),
                    Health::Steady,
                )],
            },
            DemoSite {
                name: "Munnar Cottage",
                kind: "Sub Branch",
                status: LocationStatus::Active,
                city: "Munnar",
                region: "KL",
                position: (10.0889, 77.0595),
                links: &[link(
                    "BSNL",
                    "Primary",
                    "Wireless (RF)",
                    (30, 10),
                    Health::Lossy,
                )],
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn links() -> impl Iterator<Item = &'static DemoLink> {
        DEMO_PROJECTS
            .iter()
            .flat_map(|project| project.sites)
            .flat_map(|site| site.links)
    }

    #[test]
    fn addresses_are_for_documentation_only() {
        for number in 0..750 {
            let IpAddr::V4(address) = demo_address(number) else {
                panic!("not IPv4");
            };
            assert!(address.is_documentation(), "{address}");
        }
        assert_ne!(demo_address(0), demo_address(1));
    }

    #[test]
    fn every_status_and_several_stages_appear() {
        let live = links().filter(|link| link.stage == Stage::Live);
        let healths: Vec<Health> = live.map(|link| link.health).collect();
        for health in [
            Health::Steady,
            Health::SlowNow,
            Health::DownNow,
            Health::OutageEarlier,
            Health::Lossy,
        ] {
            assert!(healths.contains(&health), "{health:?}");
        }
        assert!(links().filter(|link| link.stage != Stage::Live).count() >= 3);
    }

    #[test]
    fn a_site_uses_each_single_role_once() {
        for site in DEMO_PROJECTS.iter().flat_map(|project| project.sites) {
            let mut roles: Vec<&str> = site.links.iter().map(|link| link.role).collect();
            roles.sort_unstable();
            roles.dedup();
            assert_eq!(roles.len(), site.links.len(), "{}", site.name);
        }
    }
}
