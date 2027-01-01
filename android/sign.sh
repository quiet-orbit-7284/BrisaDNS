#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:?Informe ANDROID_HOME}}
bt="$sdk/build-tools/35.0.0"
path=build/BrisaDNS-Android-0.1.0-beta.apk
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
umask 077
if [[ -n "${BRISA_KEYSTORE_B64:-}" && -n "${BRISA_STORE_PASS:-}" ]]; then
    printf '%s' "$BRISA_KEYSTORE_B64" | base64 -d > "$tmp/key.p12"
elif [[ -n "${BRISA_KEYSTORE:-}" && -n "${BRISA_STORE_PASS:-}" ]]; then
    cp "$BRISA_KEYSTORE" "$tmp/key.p12"
elif [[ "${1:-}" == "--beta-temporaria" ]]; then
    export BRISA_STORE_PASS=$(openssl rand -hex 32)
    keytool -genkeypair -alias brisa -keystore "$tmp/key.p12" -storetype PKCS12 \
        -storepass:env BRISA_STORE_PASS -keyalg RSA -keysize 3072 -validity 10000 \
        -dname "CN=Brisa DNS Android Beta" >/dev/null
    echo "Assinatura temporária desta beta."
else
    echo "Informe BRISA_KEYSTORE e BRISA_STORE_PASS ou use --beta-temporaria." >&2
    exit 1
fi
"$bt/apksigner" sign --ks "$tmp/key.p12" --ks-pass env:BRISA_STORE_PASS --ks-key-alias brisa \
    --v4-signing-enabled false --out "$path" build/unsigned.apk
"$bt/apksigner" verify --verbose --print-certs "$path" | tee build/assinatura.txt
"$bt/zipalign" -c 4 "$path"
"$bt/aapt" dump badging "$path" | head -n 26 || true
(cd build; sha256sum "$(basename "$path")" > SHA256.txt; cat SHA256.txt)
