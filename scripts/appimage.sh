#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

work=target/appimage
appdir=$work/AppDir
mkdir -p "$work/tools"

fetch() {
    [ -f "$work/tools/$1" ] || curl -fL --retry 3 -o "$work/tools/$1" "$2"
    echo "$3  $work/tools/$1" | sha256sum -c -
}

fetch appimagetool https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage \
    e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03 &
fetch runtime https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 \
    617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46 &

docker run --rm -v "$PWD:/src:ro" -v "$PWD/$work:/out" -e OWNER="$(id -u):$(id -g)" rust:1.95-slim-bullseye sh -euc '
    echo "deb http://deb.debian.org/debian bullseye main" > /etc/apt/sources.list
    rm -f /etc/apt/sources.list.d/*
    apt-get update -qq
    apt-get install -qq -y --allow-downgrades --no-install-recommends perl-base/bullseye libasound2-dev pkg-config >/dev/null
    cd /src
    CARGO_TARGET_DIR=/tmp/target cargo build --release --locked
    install -m755 /tmp/target/release/harmony /out/harmony
    chown "$OWNER" /out/harmony
'
wait %1 && wait %2

rm -rf "$appdir"
install -Dm755 "$work/harmony" "$appdir/usr/bin/harmony"
install -m644 assets/harmony.desktop assets/icon.svg "$appdir"
mv "$appdir/icon.svg" "$appdir/harmony.svg"
ln -s harmony.svg "$appdir/.DirIcon"
ln -s usr/bin/harmony "$appdir/AppRun"

chmod +x "$work/tools/appimagetool"
ARCH=x86_64 "$work/tools/appimagetool" --appimage-extract-and-run --no-appstream \
    --runtime-file "$work/tools/runtime" "$appdir" harmony.AppImage
