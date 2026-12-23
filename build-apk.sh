#!/bin/sh
# Packs dist/ into an Android package. Run build-app.sh first.
# Needs aapt2, dx, zipalign, apksigner, a JDK, and in ANDROID_JAR any
# android.jar of API 34 or newer.
set -eu
cd "$(dirname "$0")"
: "${ANDROID_JAR:?path to android.jar}"
: "${KEYSTORE:?path to the signing key; keep it, updates need the same key}"
: "${KEYSTORE_PASS:?password of the signing key}"
export KEYSTORE_PASS
out=target/android
rm -rf "$out"
mkdir -p "$out/classes" "$out/assets"
cp -r dist "$out/assets/www"
aapt2 compile --dir android/res -o "$out/res.zip"
aapt2 link -I "$ANDROID_JAR" --manifest android/AndroidManifest.xml -A "$out/assets" -o "$out/app.apk" "$out/res.zip"
javac -nowarn --release 8 -Xlint:-options -cp "$ANDROID_JAR" -d "$out/classes" android/src/ua/bioresonator/*.java
"${DX:-dalvik-exchange}" --dex --min-sdk-version=26 --output="$out/classes.dex" "$out/classes"
(cd "$out" && zip -q app.apk classes.dex)
zipalign -f 4 "$out/app.apk" "$out/aligned.apk"
apksigner sign --ks "$KEYSTORE" --ks-pass env:KEYSTORE_PASS --min-sdk-version 26 --out "$out/bioresonator.apk" "$out/aligned.apk"
apksigner verify --min-sdk-version 26 "$out/bioresonator.apk"
