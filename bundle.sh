#!/bin/bash
# macOS counterpart of bundle.ps1. Builds the release version and puts the ready-to-install
# files in dist/:
#   dist/Ritmo-6.app          standalone app (CoreAudio, CoreMIDI)   -> /Applications
#   dist/Ritmo-6.vst3         VST3 plugin                            -> ~/Library/Audio/Plug-Ins/VST3
#   dist/Ritmo-6.clap         CLAP plugin                            -> ~/Library/Audio/Plug-Ins/CLAP
#   dist/Ritmo-6-macOS.zip    the three above, for a GitHub release (the in-app updater picks it)
#
# Universal binaries (Apple Silicon + Intel) when the x86_64-apple-darwin target is installed
# (rustup target add x86_64-apple-darwin), else for this Mac only.
# Signed "ad hoc" (no Apple developer account): fine on the Mac that built it. On another Mac,
# Gatekeeper blocks files downloaded from the web until they are signed with a Developer ID and
# notarized; set SIGN_ID="Developer ID Application: …" to sign with yours.
#
#   ./bundle.sh            build + bundle
#   ./bundle.sh --install  also copy the three bundles to their places
set -euo pipefail
cd "$(dirname "$0")"

NAME="Ritmo-6"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
SIGN_ID="${SIGN_ID:--}"
DIST=dist
HOST=$(rustc -vV | sed -n 's/^host: //p')

TARGETS=("$HOST")
if rustup target list --installed 2>/dev/null | grep -q x86_64-apple-darwin && [ "$HOST" = aarch64-apple-darwin ]; then
    TARGETS+=(x86_64-apple-darwin)
elif rustup target list --installed 2>/dev/null | grep -q aarch64-apple-darwin && [ "$HOST" = x86_64-apple-darwin ]; then
    TARGETS+=(aarch64-apple-darwin)
fi
# the oldest macOS the binaries run on
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"

for t in "${TARGETS[@]}"; do
    echo "==> cargo build --release ($t)"
    cargo build --release --workspace --target "$t"
done

# one file from all targets (lipo), or a plain copy for one target
merge() { # merge <file in target/<t>/release> <out>
    local inputs=()
    for t in "${TARGETS[@]}"; do inputs+=("target/$t/release/$1"); done
    if [ ${#inputs[@]} -gt 1 ]; then lipo -create "${inputs[@]}" -output "$2"; else cp "${inputs[0]}" "$2"; fi
}

plist() { # plist <out> <executable> <bundle id> <package type> [extra keys]
    cat > "$1" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleExecutable</key><string>$2</string>
    <key>CFBundleIdentifier</key><string>$3</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>$NAME</string>
    <key>CFBundleDisplayName</key><string>$NAME</string>
    <key>CFBundlePackageType</key><string>$4</string>
    <key>CFBundleSignature</key><string>????</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>NSHumanReadableCopyright</key><string>© Geranium — GPL-3.0</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>NSHighResolutionCapable</key><true/>
${5:-}
</dict>
</plist>
EOF
}

rm -rf "$DIST"
mkdir -p "$DIST"

# --- icons: a PNG -> .icns, with every size the PNG is big enough for
icns() { # icns <png> <out.icns>
    local set="target/$(basename "$2" .icns).iconset" big
    big=$(sips -g pixelWidth "$1" | sed -n 's/.*pixelWidth: //p')
    rm -rf "$set"; mkdir -p "$set"
    for s in 16 32 128 256 512; do
        [ $s -le "$big" ] && sips -z $s $s "$1" --out "$set/icon_${s}x${s}.png" >/dev/null
        [ $((s * 2)) -le "$big" ] && sips -z $((s * 2)) $((s * 2)) "$1" --out "$set/icon_${s}x${s}@2x.png" >/dev/null
    done
    iconutil -c icns "$set" -o "$2"
}
icns assets/icon.png target/AppIcon.icns
# bank (.ritmoj) and module (.ritmom) files: the program's icon with their badge, as on Windows
icns assets/icon-bank.png target/BankIcon.icns
icns assets/icon-module.png target/ModuleIcon.icns

# --- standalone app
APP="$DIST/$NAME.app/Contents"
mkdir -p "$APP/MacOS" "$APP/Resources"
merge ritmo6 "$APP/MacOS/$NAME"
cp target/AppIcon.icns target/BankIcon.icns target/ModuleIcon.icns "$APP/Resources/"
# .ritmoj / .ritmom: declared as Ritmo-6's own file types (their icons in the Finder, a
# double-click opens them in the app, see src/macos.rs). The Finder learns them when the app is
# first copied to /Applications (or opened).
doctype() { # doctype <name> <uti> <icon> <extension>
    cat <<EOF
        <dict>
            <key>CFBundleTypeName</key><string>$1</string>
            <key>CFBundleTypeRole</key><string>Editor</string>
            <key>CFBundleTypeIconFile</key><string>$3</string>
            <key>LSHandlerRank</key><string>Owner</string>
            <key>LSItemContentTypes</key><array><string>$2</string></array>
        </dict>
EOF
}
utype() { # utype <name> <uti> <icon> <extension>
    cat <<EOF
        <dict>
            <key>UTTypeIdentifier</key><string>$2</string>
            <key>UTTypeDescription</key><string>$1</string>
            <key>UTTypeIconFile</key><string>$3</string>
            <key>UTTypeConformsTo</key><array><string>public.data</string><string>public.content</string></array>
            <key>UTTypeTagSpecification</key><dict>
                <key>public.filename-extension</key><array><string>$4</string></array>
            </dict>
        </dict>
EOF
}
BANK=("Ritmo-6 bank" com.geranium.ritmo6.bank BankIcon ritmoj)
MODULE=("Ritmo-6 module sound" com.geranium.ritmo6.module ModuleIcon ritmom)
plist "$APP/Info.plist" "$NAME" com.geranium.ritmo6.app APPL \
"    <key>CFBundleIconFile</key><string>AppIcon</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.music</string>
    <key>NSMicrophoneUsageDescription</key><string>Ritmo-6 opens the audio device to play its sound.</string>
    <key>CFBundleDocumentTypes</key>
    <array>
$(doctype "${BANK[@]}")
$(doctype "${MODULE[@]}")
    </array>
    <key>UTExportedTypeDeclarations</key>
    <array>
$(utype "${BANK[@]}")
$(utype "${MODULE[@]}")
    </array>"
printf 'APPL????' > "$APP/PkgInfo"

# --- plugins: the same dylib in a VST3 and in a CLAP bundle
for kind in vst3 clap; do
    B="$DIST/$NAME.$kind/Contents"
    mkdir -p "$B/MacOS"
    merge libritmo6_vst3.dylib "$B/MacOS/$NAME"
    plist "$B/Info.plist" "$NAME" "com.geranium.ritmo6.$kind" BNDL
    printf 'BNDL????' > "$B/PkgInfo"
done

# --- sign (ad hoc unless SIGN_ID is set)
for b in "$DIST/$NAME.vst3" "$DIST/$NAME.clap" "$DIST/$NAME.app"; do
    if [ "$SIGN_ID" = "-" ]; then
        codesign --force --sign - "$b"
    else
        codesign --force --options runtime --timestamp --sign "$SIGN_ID" "$b"
    fi
done

# --- zip for a release
(cd "$DIST" && zip -qry "$NAME-macOS.zip" "$NAME.app" "$NAME.vst3" "$NAME.clap")

echo
echo "Built for: ${TARGETS[*]}"
for f in "$DIST"/*; do echo "  $f"; done

if [ "${1:-}" = "--install" ]; then
    mkdir -p ~/Library/Audio/Plug-Ins/VST3 ~/Library/Audio/Plug-Ins/CLAP
    rm -rf ~/Library/Audio/Plug-Ins/VST3/"$NAME.vst3" ~/Library/Audio/Plug-Ins/CLAP/"$NAME.clap" "/Applications/$NAME.app"
    cp -R "$DIST/$NAME.vst3" ~/Library/Audio/Plug-Ins/VST3/
    cp -R "$DIST/$NAME.clap" ~/Library/Audio/Plug-Ins/CLAP/
    cp -R "$DIST/$NAME.app" /Applications/
    # the Finder shows .ritmoj / .ritmom with their icons at once
    /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "/Applications/$NAME.app" || true
    echo "Installed in /Applications and ~/Library/Audio/Plug-Ins."
fi
