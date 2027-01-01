#!/usr/bin/env bash
# Somente para o emulador. Nenhum destes arquivos entra no APK do Brisa.
set -euo pipefail
bt="$ANDROID_HOME/build-tools/35.0.0"
api="$ANDROID_HOME/platforms/android-35/android.jar"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp"/{classes,dex}
"$bt/aapt2" link --manifest tests/vpn/AndroidManifest.xml -I "$api" -o "$tmp/lab.apk"
javac --release 8 -classpath "$api" -d "$tmp/classes" tests/vpn/*.java
"$bt/d8" --release --min-api 28 --lib "$api" --output "$tmp/dex" $(find "$tmp/classes" -name '*.class')
(cd "$tmp/dex" && zip -q -X "$tmp/lab.apk" classes*.dex)
"$bt/zipalign" -f 4 "$tmp/lab.apk" "$tmp/test.apk"
keytool -genkeypair -alias teste -keystore "$tmp/lab.p12" -storepass apenasTeste \
    -storetype PKCS12 -keyalg RSA -validity 1 -dname CN=Emulador
"$bt/apksigner" sign --ks "$tmp/lab.p12" --ks-pass pass:apenasTeste --out build/lab.apk "$tmp/test.apk"
