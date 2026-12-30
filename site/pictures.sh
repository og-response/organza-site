#!/bin/sh
# Draws the pictures of the site with Organza, on a Mac, and puts them in site/img,
# and the frames of what reacts in site/loom, site/live and site/cells.
# The films, and the pictures of what waits for a merge in Organza, come from .github/workflows/draw.yml.
# Run it from the root of the repository, with Organza in the folder organza/.
set -e
out=pictures/target/site
draw() { name=$1; shift; cargo run -q --release --manifest-path pictures/Cargo.toml --bin "$name" -- "$@"; }
draw site "$out"
mkdir -p site/img
draw loom "$out" pictures/target/loom
node site/webp.mjs pictures/target/loom site/loom
for tone in light dark; do
  sips -s format jpeg -s formatOptions 72 -Z 2400 "$out/cloth-$tone.png" --out "site/img/cloth-$tone.jpg" >/dev/null
done
for file in "$out"/*.png; do
  case "$file" in */cloth-*) ;; *) cp "$file" site/img/ ;; esac
done
draw kit site/img
draw live site/live site/img
draw cells site/cells
