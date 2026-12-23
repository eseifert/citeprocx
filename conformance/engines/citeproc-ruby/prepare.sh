#!/bin/sh
# Installs citeproc-ruby into the directory $1. Needs RubyGems.
set -eu
gem install --quiet --no-document --install-dir "$1/gems" citeproc-ruby:2.3.0
