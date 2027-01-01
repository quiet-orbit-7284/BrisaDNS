#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:?Informe ANDROID_HOME}}
bt="$sdk/build-tools/35.0.0"
api="$sdk/platforms/android-35/android.jar"
dest=build
mkdir -p "$dest"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp"/{classes,gen,dex,test}
javac -encoding UTF-8 -d "$tmp/test" src/io/github/brisadns/android/Dns.java tests/DnsTest.java tests/TlsTest.java \
    src/io/github/brisadns/android/DnsChange.java tests/DnsChangeTest.java
java -ea -cp "$tmp/test" io.github.brisadns.android.DnsChangeTest
java -ea -cp "$tmp/test" io.github.brisadns.android.DnsTest
keytool -genkeypair -alias teste -keystore "$tmp/test.p12" -storepass apenasTeste \
    -storetype PKCS12 -keyalg RSA -validity 1 -dname CN=dns.example -ext SAN=dns:dns.example
java -ea -Djavax.net.ssl.keyStore="$tmp/test.p12" -Djavax.net.ssl.keyStorePassword=apenasTeste \
    -Djavax.net.ssl.trustStore="$tmp/test.p12" -Djavax.net.ssl.trustStorePassword=apenasTeste \
    -cp "$tmp/test" io.github.brisadns.android.TlsTest
"$bt/aapt2" compile --dir res -o "$tmp/res.zip"
"$bt/aapt2" link --manifest AndroidManifest.xml -I "$api" --java "$tmp/gen" -o "$tmp/base.apk" "$tmp/res.zip"
javac -encoding UTF-8 --release 8 -classpath "$api" -d "$tmp/classes" $(find src "$tmp/gen" -name '*.java' | sort)
"$bt/d8" --release --min-api 28 --lib "$api" --output "$tmp/dex" $(find "$tmp/classes" -name '*.class' | sort)
cp "$tmp/base.apk" "$tmp/out.apk"
(cd "$tmp/dex" && zip -q -X "$tmp/out.apk" classes*.dex)
"$bt/zipalign" -f 4 "$tmp/out.apk" "$dest/unsigned.apk"
echo "APK sem assinatura em android/build/unsigned.apk"
