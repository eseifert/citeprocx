#!/bin/sh
# Checks the package with the Python versions that are given, by default 3.14.
# It needs uv, and the library in src/citeprocx (`uv build --wheel` puts it there).
set -u
cd "$(dirname "$0")" || exit 1
failed=$(mktemp)
run() { "$@" || echo "$*" >> "$failed"; }
run uvx ruff@0.17.8 check . &
run uvx ruff@0.17.8 format --check . &
run uv run -q --no-project -p 3.14 --with mypy==2.5.0,pytest env MYPYPATH=src mypy &
wait
for version in "${@:-3.14}"; do
  run uv run -q --no-project -p "$version" --with pytest env PYTHONPATH=src pytest -q &
done
wait
if [ -s "$failed" ]; then
  echo "failed:" && cat "$failed" && exit 1
fi
