#!/bin/sh
# Builds the files in public/map from Natural Earth, which is in the public
# domain. Only needed to change the map: the results are committed.
#
#   sh scripts/map/build-map.sh [viewpoint]
#
# Countries disagree about some borders. Natural Earth has one version for each
# viewpoint, such as "ind" for India, which is what RouteDesk ships, or "usa".
# India requires maps to show its borders as India sees them.
set -eu

viewpoint="${1:-ind}"
here="$(cd "$(dirname "$0")" && pwd)"
target="$here/../../public/map"
source="https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$target"

countries="ne_10m_admin_0_countries_$viewpoint"
for name in "$countries" ne_10m_admin_1_states_provinces_lines \
  ne_50m_admin_1_states_provinces_lines ne_10m_populated_places; do
  curl -fsS -o "$work/$name.json" "$source/$name.geojson"
done

mapshaper() { npx --yes mapshaper@0.6.102 "$@"; }

# Fine state borders for India, rough ones for the other large countries. Lines
# that others draw inside India are cut out.
mapshaper "$work/$countries.json" -filter "ADM0_A3 == 'IND'" -o "$work/india.json"
mapshaper "$work/ne_50m_admin_1_states_provinces_lines.json" \
  -filter "ADM0_A3 != 'IND'" -erase "$work/india.json" -filter-fields \
  -o "$work/other-states.json"
mapshaper "$work/ne_10m_admin_1_states_provinces_lines.json" \
  -filter "ADM0_A3 == 'IND'" -filter-fields -o "$work/states.json"
mapshaper "$work/$countries.json" -filter "ADM0_A3 != 'ATA'" -filter-fields \
  -o "$work/countries.json"

# Points closer together than 2 km are left out, which keeps the file small.
mapshaper -i "$work/countries.json" "$work/other-states.json" "$work/states.json" \
  combine-files -merge-layers target=other-states,states name=states force \
  -simplify interval=2000 keep-shapes target='*' \
  -dissolve target=states \
  -o "$target/borders.json" format=topojson quantization=20000 target='*'

node "$here/build-cities.mjs" "$work/ne_10m_populated_places.json" "$target/cities.json"
