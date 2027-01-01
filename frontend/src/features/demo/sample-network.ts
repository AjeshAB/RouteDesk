/** A made-up link: provider, role, then figures. */
export interface SampleLink {
  isp: string;
  role: string;
  status: "up" | "weak" | "down";
  ms: number;
  loss: number;
  mbps: number;
  /** Percent of the month neither down nor weak. */
  quality: number;
  uptime: number;
}

/** A made-up site. */
export interface SampleSite {
  name: string;
  address: string;
  city: string;
  state: string;
  at: [number, number];
  links: SampleLink[];
}

/** Shortens the table below. */
function link(
  isp: string,
  role: string,
  status: SampleLink["status"],
  [ms, loss, mbps, quality, uptime]: [number, number, number, number, number],
): SampleLink {
  return { isp, role, status, ms, loss, mbps, quality, uptime };
}

/** A shop chain and ISPs that do not exist, with a bit of everything that can happen. */
export const SAMPLE_NETWORK: SampleSite[] = [
  {
    name: "Head office",
    address: "Residency Road",
    city: "Bengaluru",
    state: "Karnataka",
    at: [12.968, 77.6],
    links: [
      link("Northwind Fibre", "Primary", "up", [4, 0, 500, 99.99, 100]),
      link("Bluewave", "Secondary", "up", [6, 0, 300, 99.96, 99.99]),
    ],
  },
  {
    name: "Kochi flagship",
    address: "MG Road",
    city: "Kochi",
    state: "Kerala",
    at: [9.971, 76.285],
    links: [
      link("Bluewave", "Primary", "down", [0, 100, 200, 96.1, 97.2]),
      link("Coastline", "Backup", "up", [19, 0, 100, 99.4, 99.7]),
    ],
  },
  {
    name: "Pune branch",
    address: "FC Road",
    city: "Pune",
    state: "Maharashtra",
    at: [18.525, 73.841],
    links: [link("Metrolink", "Primary", "down", [0, 100, 150, 93.2, 94.8])],
  },
  {
    name: "Mumbai warehouse",
    address: "Andheri East",
    city: "Mumbai",
    state: "Maharashtra",
    at: [19.115, 72.869],
    links: [
      link("Northwind Fibre", "Primary", "up", [5, 0, 300, 99.93, 99.98]),
      link("Metrolink", "Secondary", "weak", [96, 4, 200, 97.8, 99.9]),
    ],
  },
  {
    name: "Delhi store",
    address: "Connaught Place",
    city: "New Delhi",
    state: "Delhi",
    at: [28.632, 77.219],
    links: [
      link("Northwind Fibre", "Primary", "up", [8, 0, 200, 99.9, 99.96]),
      link("Citynet", "Secondary", "up", [11, 0, 150, 99.7, 99.9]),
    ],
  },
  {
    name: "Chennai store",
    address: "Anna Salai",
    city: "Chennai",
    state: "Tamil Nadu",
    at: [13.063, 80.265],
    links: [link("Citynet", "Primary", "up", [7, 0, 300, 99.95, 99.99])],
  },
  {
    name: "Hyderabad store",
    address: "Banjara Hills",
    city: "Hyderabad",
    state: "Telangana",
    at: [17.415, 78.438],
    links: [
      link("Citynet", "Primary", "up", [9, 0, 300, 99.8, 99.93]),
      link("Bluewave", "Backup", "up", [12, 0, 100, 99.6, 99.9]),
    ],
  },
  {
    name: "Kolkata store",
    address: "Park Street",
    city: "Kolkata",
    state: "West Bengal",
    at: [22.553, 88.352],
    links: [
      link("Northwind Fibre", "Primary", "weak", [142, 6, 200, 95.9, 99.6]),
    ],
  },
  {
    name: "Ahmedabad store",
    address: "CG Road",
    city: "Ahmedabad",
    state: "Gujarat",
    at: [23.03, 72.558],
    links: [link("Bluewave", "Primary", "up", [10, 0, 200, 99.85, 99.95])],
  },
  {
    name: "Jaipur store",
    address: "MI Road",
    city: "Jaipur",
    state: "Rajasthan",
    at: [26.916, 75.803],
    links: [link("Northwind Fibre", "Primary", "up", [14, 0, 150, 99.5, 99.8])],
  },
  {
    name: "Lucknow store",
    address: "Hazratganj",
    city: "Lucknow",
    state: "Uttar Pradesh",
    at: [26.85, 80.946],
    links: [link("Coastline", "Primary", "up", [24, 1, 100, 98.2, 99.1])],
  },
  {
    name: "Guwahati store",
    address: "GS Road",
    city: "Guwahati",
    state: "Assam",
    at: [26.158, 91.769],
    links: [link("Coastline", "Primary", "up", [41, 0, 50, 98.9, 99.4])],
  },
  {
    name: "Coimbatore store",
    address: "Avinashi Road",
    city: "Coimbatore",
    state: "Tamil Nadu",
    at: [11.019, 76.985],
    links: [link("Northwind Fibre", "Primary", "up", [8, 0, 150, 99.9, 99.97])],
  },
  {
    name: "Nagpur depot",
    address: "Wardha Road",
    city: "Nagpur",
    state: "Maharashtra",
    at: [21.105, 79.07],
    links: [link("Bluewave", "Primary", "up", [13, 0, 100, 99.6, 99.85])],
  },
];
