/** A point as latitude and longitude. */
export type Position = [number, number];

/** A city as `public/map/cities.json` holds it, to keep that file small. */
export type CityRow = [
  names: string[],
  country: string,
  state: string,
  at: Position,
  zoom: number,
];

/** A city on the map. */
export interface City {
  /** The name to show. */
  name: string;
  /** This and other names for it. */
  names: string[];
  /** Country, such as IN. */
  country: string;
  /** Name of the state. Empty if unknown. */
  state: string;
  at: Position;
  /** From which zoom on its name is shown. */
  zoom: number;
}

/** Gives the values of a row their names. */
export function toCity([names, country, state, at, zoom]: CityRow): City {
  return { name: names[0] ?? "", names, country, state, at, zoom };
}
