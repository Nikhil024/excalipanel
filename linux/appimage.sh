#!/bin/bash
# Builds the AppImage, in target/dist. Runs in the environment of the Dockerfile: see build.ps1.
set -euo pipefail
cd /app
cargo build --release --locked

dir=$(mktemp -d)/app
mkdir -p "$dir/lib" "$dir/licenses" "$dir/usr/share/applications" "$dir/usr/share/icons/hicolor/256x256/apps"
cp "$CARGO_TARGET_DIR/release/excalidraw-rs" "$dir/"
ln -s excalidraw-rs "$dir/AppRun"

# what the AppImage looks like, and for tools that put it in the menu
desktop-file-validate linux/excalidraw-rs.desktop
cp linux/excalidraw-rs.desktop linux/excalidraw-rs.png "$dir/"
ln -s excalidraw-rs.png "$dir/.DirIcon"
cp linux/excalidraw-rs.desktop "$dir/usr/share/applications/"
cp linux/excalidraw-rs.png "$dir/usr/share/icons/hicolor/256x256/apps/"

# the same as in src/linux/appimage.rs
for l in libxcb-xkb.so.1 libxkbcommon.so.0 libxkbcommon-x11.so.0 libXrender.so.1 libXfixes.so.3 libXcursor.so.1 \
    libXext.so.6 libXi.so.6 libXrandr.so.2; do
    file=/usr/lib/x86_64-linux-gnu/$l
    cp -L "$file" "$dir/lib/"
    package=$(dpkg -S "$file" | cut -d: -f1)
    cp "/usr/share/doc/$package/copyright" "$dir/licenses/$package.txt"
done

cp LICENSE "$dir/LICENSE.txt"
cp licenses/*.txt "$dir/licenses/"
cp linux/LIBRARIES.txt "$dir/licenses/"
cp /opt/appimage/LICENSE "$dir/licenses/AppImage-runtime.txt"

chmod -R u=rwX,go=rX "$dir"
chmod 755 "$dir/excalidraw-rs"
mksquashfs "$dir" /tmp/app.squashfs -root-owned -noappend -comp zstd -Xcompression-level 19 -quiet -no-progress
out=target/dist/excalidraw-rs-x86_64.AppImage
mkdir -p target/dist
cat /opt/appimage/runtime /tmp/app.squashfs > "$out"
chmod 755 "$out"
sha256sum "$out"
