#!/bin/sh
# Builds the adapter with citeproc-go into the directory $1. Needs Go.
set -eu
go build -o "$1/engine-citeproc-go" .
