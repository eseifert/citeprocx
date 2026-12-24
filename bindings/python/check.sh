#!/bin/sh
# Checks the package with the Python versions that are given, by default 3.14.
# It needs uv, the library in src/citeprocx (`uv build --wheel` puts it there), and
# the locales (from ../locales/fetch.sh).
set -u
cd "$(dirname "$0")" || exit 1
failed=$(mktemp)
run() { "$@" || echo "$*" >> "$failed"; }
locales=../locales/python
run uvx ruff@0.17.8 check . "$locales" &
run uvx ruff@0.17.8 format --check . "$locales" &
run uv run -q --no-project -p 3.14 --with mypy==2.5.0,pytest env MYPYPATH=src:$locales/src mypy &
wait
for version in "${@:-3.14}"; do
  run uv run -q --no-project -p "$version" --with pytest env PYTHONPATH=src:$locales/src pytest -q . "$locales" &
done
wait
if [ -s "$failed" ]; then
  echo "failed:" && cat "$failed" && exit 1
fi
