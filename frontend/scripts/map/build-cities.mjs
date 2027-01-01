// Turns Natural Earth's list of cities into the short one in public/map. Called
// by build-map.sh with the file to read and the file to write.
import { readFileSync, writeFileSync } from "node:fs";

/** States that changed their names, or that the source confuses: it puts all of
 * Gujarat under its small neighbour. */
const STATES = {
  Orissa: "Odisha",
  Uttaranchal: "Uttarakhand",
  "Andaman and Nicobar": "Andaman and Nicobar Islands",
  "Dadra and Nagar Haveli": "Gujarat",
};

/** The cities that really are in that neighbour. */
const DADRA_AND_DAMAN = ["Silvassa", "Daman", "Diu"];

/** Names in use today that the source does not know, by the name it has. */
const OTHER_NAMES = {
  Allahabad: ["Prayagraj"],
  Alappuzha: ["Alleppey"],
  Ballari: ["Bellary"],
  Belagavi: ["Belgaum"],
  "Dehra Dun": ["Dehradun"],
  Faizabad: ["Ayodhya"],
  Gurgaon: ["Gurugram"],
  Haora: ["Howrah"],
  Hubballi: ["Hubli"],
  Kalaburagi: ["Gulbarga"],
  Kochi: ["Cochin", "Ernakulam"],
  Kollam: ["Quilon"],
  Kozhikode: ["Calicut"],
  Mangaluru: ["Mangalore"],
  Mysuru: ["Mysore"],
  Puducherry: ["Pondicherry"],
  Raurkela: ["Rourkela"],
  Shivamogga: ["Shimoga"],
  Thiruvananthapuram: ["Trivandrum"],
  Tiruchirappalli: ["Trichy"],
  Tiruppur: ["Tirupur"],
  Tumakuru: ["Tumkur"],
  Tuticorin: ["Thoothukudi"],
  Vijayapura: ["Bijapur"],
};

const [, , source, target] = process.argv;
const places = JSON.parse(readFileSync(source, "utf8")).features;
const cities = places
  .map(({ properties: place }) => {
    const inIndia = place.ISO_A2 === "IN";
    const names = [
      place.NAME,
      ...(place.NAMEALT ?? "").split("|"),
      place.NAMEPAR,
      ...(inIndia ? (OTHER_NAMES[place.NAME] ?? []) : []),
    ].filter(Boolean);
    return {
      names: [...new Set(names)],
      country: place.ISO_A2,
      state: DADRA_AND_DAMAN.includes(place.NAME)
        ? "Dadra and Nagar Haveli and Daman and Diu"
        : (STATES[place.ADM1NAME] ?? place.ADM1NAME ?? ""),
      at: [place.LATITUDE, place.LONGITUDE].map((n) => Number(n.toFixed(3))),
      // From which zoom on its name is shown.
      zoom: Math.max(3, Math.ceil(place.MIN_ZOOM)),
      people: place.POP_MAX,
    };
  })
  // The largest first, as their names take precedence on the map.
  .sort((a, b) => b.people - a.people)
  .map(({ names, country, state, at, zoom }) => [
    names,
    country,
    state,
    at,
    zoom,
  ]);
writeFileSync(target, `${JSON.stringify(cities)}\n`);
