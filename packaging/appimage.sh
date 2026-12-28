#!/usr/bin/env bash
# Assemble a Type 2 AppImage from the already packaged Linux tree.
set -euo pipefail
archive=$(realpath "$1")
name=$(basename "$archive" .tar.gz)
out="$PWD/dist/$name.AppImage"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
tar -xzf "$archive" -C "$tmp"
app="$tmp/$name"
cp packaging/licenses/appimage.txt "$app/"
cp assets/icons/voltspace.svg "$app/voltspace.svg"
cat > "$app/voltspace.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=VoltSpace
Exec=voltspace
Icon=voltspace
Categories=Education;Science;Electronics;
Terminal=false
EOF
cat > "$app/AppRun" <<'EOF'
#!/bin/sh
set -eu
here=$(dirname "$(readlink -f "$0")")
work="${XDG_DATA_HOME:-$HOME/.local/share}/voltspace"
mkdir -p "$work"
cd "$work"
exec "$here/voltspace" "$@"
EOF
chmod +x "$app/AppRun"
curl --fail --location --retry 3 -H 'Accept: application/octet-stream' \
  https://api.github.com/repos/AppImage/type2-runtime/releases/assets/657374641 -o "$tmp/runtime"
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  $tmp/runtime" | sha256sum -c
mksquashfs "$app" "$tmp/root.squashfs" -noappend -all-root -comp gzip
cat "$tmp/runtime" "$tmp/root.squashfs" > "$out"
chmod +x "$out"
(cd "$tmp" && "$out" --appimage-extract >/dev/null && cmp squashfs-root/voltspace "$app/voltspace")
(cd dist && sha256sum "$name.AppImage" > "$name.AppImage.sha256")
