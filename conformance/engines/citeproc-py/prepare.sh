#!/bin/sh
# Installs citeproc-py into the directory $1. Needs uv.
set -eu
uv venv --quiet --allow-existing "$1/venv"
uv pip install --quiet --python "$1/venv/bin/python" --only-binary :all: -r requirements.txt
