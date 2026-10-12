#!/usr/bin/env bash
# Build the live site into pages/, which is committed: the Pages
# workflow publishes that folder as it is (nothing is built on GitHub).
#   - every demo with a web app (demos/<slug>/web/) is built with trunk
#     into pages/<slug>/, served under /X_eTaL-demos/<slug>/;
#   - pages/index.html, the catalog, from every demo.toml;
#   - pages/doc/, the cross-reference (scripts/doc-site.sh).
# A demo removed from demos/ loses its pages/<slug>/.
#   scripts/build-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
base="/X_eTaL-demos"
"$root/scripts/xetal.sh" >/dev/null  # the demos build on work/xetal
"$root/scripts/libraries.sh" >/dev/null  # and read libraries from work/libraries
py="$("$root/scripts/python-venv.sh")"
"$py" "$root/scripts/demos.py" check
mkdir -p "$root/pages"
touch "$root/pages/.nojekyll"
keep=()
while IFS= read -r slug; do
  [ -n "$slug" ] || continue
  web="$root/demos/$slug/web"
  # A command-line demo: only its terminal recording, for its card.
  if [ ! -f "$web/Cargo.toml" ] && [ -f "$root/demos/$slug/demo.gif" ]; then
    keep+=("$slug"); mkdir -p "$root/pages/$slug"; cp "$root/demos/$slug/demo.gif" "$root/pages/$slug/"
  fi
  [ -f "$web/Cargo.toml" ] || continue
  keep+=("$slug")
  dist="$root/target/pages-dist/$slug"
  echo "==> trunk build $slug"
  # The app's own index.html is the trunk entry: demos/<slug>/web/index.html.
  (cd "$web" && trunk build --release --public-url "$base/$slug/" --dist "$dist")
  rsync -a --delete "$dist/" "$root/pages/$slug/"
  # The catalog card's picture, when the demo has one (just screenshots).
  if [ -f "$root/demos/$slug/screenshot.png" ]; then cp "$root/demos/$slug/screenshot.png" "$root/pages/$slug/"; fi
done < <("$py" "$root/scripts/demos.py" list)
# Drop pages/<slug>/ of demos that no longer have a web app (doc/ is
# not a demo slug; scripts/doc-site.sh below owns it).
for d in "$root"/pages/*/; do
  [ -d "$d" ] || continue
  s="$(basename "$d")"
  [ "$s" = doc ] && continue
  printf '%s\n' ${keep[@]+"${keep[@]}"} | grep -qx "$s" || { echo "removing pages/$s/"; rm -rf "$d"; }
done
cp "$root/images/modern-xetal-logo.jpg" "$root/images/favicon.ico" "$root/pages/"
"$py" "$root/scripts/build-catalog.py"
"$root/scripts/doc-site.sh"
echo "pages/ built (not tracked); just publish publishes it."
