#!/usr/bin/env bash
# Get the Python for scripts/*.py (demos.py, build-catalog.py,
# check-spelling.py): a uv-managed venv at .venv (gitignored), never
# the system python3 (too old for tomllib on this machine). Safe to
# run at any time: with nothing to do it only prints the interpreter's
# path. No third-party packages are needed (stdlib only); if a script
# ever needs one, add it with `uv pip install --python .venv/bin/python3 PKG`.
#   scripts/python-venv.sh        # creates .venv/ on first run, prints its python3
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
venv="$root/.venv"

if [ ! -x "$venv/bin/python3" ]; then
    echo "python-venv: creating .venv (uv venv --python 3.12)" >&2
    uv venv --python 3.12 "$venv" >&2
fi
echo "$venv/bin/python3"
