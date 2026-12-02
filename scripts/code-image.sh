#!/usr/bin/env bash
# Draw X_eTaL source as rendered, never as typed: the pinned xetal's
# `render --html --rainbow` (decorated, syntax-colored), in JuliaMono and
# the live demo's colors, photographed by headless Chrome into a PNG for
# a README (markdown here is ASCII-only, so rendered code goes in as a
# picture). The source comes on standard input, ASCII as typed.
#   scripts/code-image.sh OUT.png < source.xtl
# JuliaMono: $JULIAMONO, else work/fonts/JuliaMono-Regular.woff2, fetched
# once from the font's repository at a fixed tag. Chrome: $CHROME.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?usage: code-image.sh OUT.png < source}"
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
[ -x "$chrome" ] || chrome="$(command -v google-chrome || command -v chromium || true)"
[ -n "$chrome" ] || { echo "code-image: no Chrome (set CHROME)" >&2; exit 1; }
font="${JULIAMONO:-$root/work/fonts/JuliaMono-Regular.woff2}"
if [ ! -f "$font" ]; then
  mkdir -p "$(dirname "$font")"
  curl -fsSL -o "$font" \
    https://raw.githubusercontent.com/cormullion/juliamono/v0.062/webfonts/JuliaMono-Regular.woff2
fi
py="$("$root/scripts/python-venv.sh")"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
"$root/bin/xetal" render --html --rainbow /dev/stdin > "$tmp/spans.html"
# The page, sized to the code: JuliaMono's every character is 0.6 em
# wide (a combining underline adds none), so the window is the picture.
size="$("$py" - "$tmp/spans.html" "$tmp/page.html" "$font" <<'PY'
import html, re, sys, unicodedata
spans = open(sys.argv[1]).read().rstrip("\n")
text = html.unescape(re.sub(r"<[^>]+>", "", spans))
lines = text.split("\n")
cols = max(sum(1 for c in l if not unicodedata.combining(c)) for l in lines)
px, lh, pad = 20, 30, 16
open(sys.argv[2], "w").write(f"""<!doctype html><meta charset="utf-8"><style>
@font-face {{ font-family: JuliaMono; src: url("file://{sys.argv[3]}") format("woff2"); }}
html, body {{ margin: 0; background: #1d2027; }}
pre {{ margin: 0; padding: {pad}px {pad + 4}px; font: {px}px/{lh}px JuliaMono; color: #e6e6e6;
  font-variant-ligatures: none; white-space: pre; }}
.c-builtin {{ color: #5b9cff; }} .c-userfunc {{ color: #3fbf5f; }} .c-libfunc {{ color: #22b8c8; }}
.c-lambdaarg {{ color: #d25fd2; }} .c-number, .c-exponent {{ color: #e0b400; }}
.c-string {{ color: #e8d27a; }} .c-symbol {{ color: #7fbfff; }} .c-quote {{ font-weight: bold; }}
.c-comment {{ color: #8a8f98; }} .c-macro {{ color: #e0b400; font-weight: bold; }}
.c-doc {{ color: #8fc79a; font-style: italic; }} .c-heading {{ color: #8fc79a; font-weight: bold; }}
.c-depth0 {{ color: #9a9a9a; }} .c-depth1 {{ color: #ff9a3c; }} .c-depth2 {{ color: #ffa8d2; }}
.c-depth3 {{ color: #f4f4f4; }} .c-unmatched, .c-error {{ color: #ff6b6b; }}
</style><pre>{spans}</pre>""")
print(f"{round(cols * px * 0.6) + 2 * (pad + 4) + 2},{len(lines) * lh + 2 * pad}")
PY
)"
"$chrome" --headless=new --no-sandbox --disable-gpu --hide-scrollbars --allow-file-access-from-files \
  --force-device-scale-factor=2 --window-size="$size" --virtual-time-budget=3000 \
  --screenshot="$tmp/shot.png" "file://$tmp/page.html" > /dev/null 2>&1
mv "$tmp/shot.png" "$out"
echo "$out"
