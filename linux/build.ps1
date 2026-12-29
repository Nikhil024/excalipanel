# Builds the AppImage, target\dist\excalipanel-x86_64.AppImage, and the .zsync file that goes with it if updates are on. Needs Docker.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
docker build -q -t excalipanel-linux $PSScriptRoot
if ($LASTEXITCODE) { throw 'The build environment failed' }
# what's downloaded and compiled is kept for the next time
docker run --rm --init -v "${root}:/app" -v excalipanel-release:/target -v excalipanel-cargo:/opt/cargo/registry `
    -e EXCALIPANEL_UPDATES excalipanel-linux bash linux/appimage.sh
if ($LASTEXITCODE) { throw 'The build failed' }
