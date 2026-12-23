#!/bin/sh
# Installs PHP from Debian and citeproc-php into the directory $1, without
# changing the system. Needs Podman.
set -eu
out=$1
name=citeprocx-php-$$
trap 'podman rm --force "$name" >/dev/null 2>&1' EXIT
podman run --quiet --name "$name" --volume "$PWD:/src:ro" docker.io/library/debian:trixie-slim sh -euc '
    export DEBIAN_FRONTEND=noninteractive COMPOSER_ALLOW_SUPERUSER=1
    apt-get update -qq
    apt-get install -qq --no-install-recommends \
        php-cli php-intl php-xml php-mbstring composer unzip ca-certificates >/dev/null 2>&1
    mkdir /app
    cp /src/composer.json /src/composer.lock /app
    composer install --quiet --no-interaction --no-scripts --no-plugins --working-dir=/app'
podman export "$name" | tar -x -C "$out" --wildcards 'app/*' 'usr/bin/php8.4' 'usr/lib/php/*' \
    'usr/lib64/*' 'usr/lib/x86_64-linux-gnu/*'
cat >"$out/php" <<'EOF'
#!/bin/sh
here=$(dirname "$0")
exec "$here/usr/lib64/ld-linux-x86-64.so.2" --library-path "$here/usr/lib/x86_64-linux-gnu" \
    "$here/usr/bin/php8.4" -n -d extension_dir="$(echo "$here"/usr/lib/php/20*)" \
    -d extension=ctype -d extension=dom -d extension=simplexml -d extension=mbstring \
    -d extension=intl "$@"
EOF
chmod +x "$out/php"
