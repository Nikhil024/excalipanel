#!/bin/bash
# Builds the AppImage, in target/dist, and its .zsync file if updates are on. Runs in the environment of the Dockerfile: see build.ps1.
set -euo pipefail
owner=Nikhil024 repo=excalipanel name=excalipanel-x86_64.AppImage
cd /app
# Tools that keep AppImages up to date are only told where to look once the app itself looks there too
updates=$(grep -c '^pub const CHANNEL: Option<&str> = Some' src/identity.rs || true)
cargo build --release --locked

dir=$(mktemp -d)/app
mkdir -p "$dir/lib" "$dir/licenses" "$dir/usr/share/applications" "$dir/usr/share/mime/packages" "$dir/usr/share/icons/hicolor/256x256/apps"
cp "$CARGO_TARGET_DIR/release/excalipanel" "$dir/"
ln -s excalipanel "$dir/AppRun"

# what the AppImage looks like, and for tools that put it in the menu
cp linux/excalipanel.desktop linux/excalipanel.png "$dir/"
# and for those that keep AppImages up to date
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
cat >> "$dir/excalipanel.desktop" << END
X-AppImage-Name=Excalipanel
X-AppImage-Version=${version:?}
X-AppImage-Arch=x86_64
X-AppImage-Homepage=https://github.com/$owner/$repo
END
[ "$updates" = 0 ] || echo "X-AppImage-UpdateURL=https://github.com/$owner/$repo" >> "$dir/excalipanel.desktop"
desktop-file-validate "$dir/excalipanel.desktop"
ln -s excalipanel.png "$dir/.DirIcon"
cp "$dir/excalipanel.desktop" "$dir/usr/share/applications/"
cp linux/excalipanel.png "$dir/usr/share/icons/hicolor/256x256/apps/"
cp linux/excalipanel.xml "$dir/usr/share/mime/packages/"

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
chmod 755 "$dir/excalipanel"
mksquashfs "$dir" /tmp/app.squashfs -root-owned -noappend -comp zstd -Xcompression-level 19 -quiet -no-progress
out=target/dist/$name
mkdir -p target/dist
cat /opt/appimage/runtime /tmp/app.squashfs > "$out"
chmod 755 "$out"
if [ "$updates" = 0 ]; then
    sha256sum "$out"
    exit
fi
# where new versions are, in the room there is for that
read -r at size < <(readelf -SW /opt/appimage/runtime | sed -n 's/.* \.upd_info *PROGBITS *[0-9a-f]* \([0-9a-f]*\) \([0-9a-f]*\) .*/\1 \2/p')
where="gh-releases-zsync|$owner|$repo|latest|$name.zsync"
[ ${#where} -lt $((16#$size)) ]
printf %s "$where" | dd of="$out" bs=1 seek=$((16#$at)) conv=notrunc status=none
# its parts, so that only those that changed need downloading. It goes next to it in a release
zsyncmake -u "$name" -o "$out.zsync" "$out"
sha256sum "$out" "$out.zsync"
