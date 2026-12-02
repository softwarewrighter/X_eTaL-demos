#!/usr/bin/env bash
# The README's pictures of this demo's X_eTaL, as rendered
# (scripts/code-image.sh): each day's definitions cut by name from
# advent-2026.xtl itself, so a picture never differs from the program,
# and the fragments the day 1 table explains.
#   demos/advent-2026/images.sh        (just code-images advent-2026)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
img="$here/../../scripts/code-image.sh"

# The definitions named, each from its `NAME :=` line to the next blank
# or comment line, a blank line between them.
defs() {
  awk -v names="$*" '
    BEGIN { n = split(names, want, " "); for (i = 1; i <= n; i++) keep[want[i]] = 1 }
    on && (/^$/ || /^#/) { on = 0 }
    /^[^ #]/ { split($0, w, " "); if (w[1] in keep && w[2] == ":=") { if (done++) print ""; on = 1 } }
    on { print }
  ' "$here/advent-2026.xtl"
}

defs numbers u:c_ounts u:m_ost u:l_east | "$img" "$here/xetal-day1.png"
defs colors wheel regroup u:s_teps u:r_egrouped | "$img" "$here/xetal-day2.png"
printf '%s\n' "'+ r_/_2 (r_ange 'm_ax r_/ v) '= t_able v" | "$img" "$here/xetal-histogram.png"
printf '%s\n' "g_rade n_eg" | "$img" "$here/xetal-grade-down.png"
printf '%s\n' "c + (1 + t_ally v) * c = 0" | "$img" "$here/xetal-infinity.png"
printf '%s\n' "'* r_/ 3 t_ake" | "$img" "$here/xetal-take-product.png"
