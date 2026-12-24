#!/bin/sh
# Generates citeprocx_arginfo.h from citeprocx.stub.php, with the tool of PHP 8.6 in
# Docker, so that the result is the same everywhere. The stub asks for the code for PHP
# 8.2, because the generator forgets functions in namespaces if 8.3 is the oldest one.
set -eu
cd "$(dirname "$0")"
docker run --rm -i php:8.6-cli-alpine sh -c '
  mkdir /tmp/work && cd /tmp/work && cat > citeprocx.stub.php
  cp /usr/local/lib/php/build/gen_stub.php .
  php gen_stub.php citeprocx.stub.php >&2 && cat citeprocx_arginfo.h
' < citeprocx.stub.php > citeprocx_arginfo.h.new
mv citeprocx_arginfo.h.new citeprocx_arginfo.h
