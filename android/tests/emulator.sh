#!/usr/bin/env bash
set -euo pipefail
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/emulator:$ANDROID_HOME/platform-tools:$PATH"
image="system-images;android-35;google_apis;x86_64"
sdkmanager --install 'emulator' 'platform-tools' "$image" >/dev/null
if [[ ! -w /dev/kvm ]]; then sudo chown "$(id -u)" /dev/kvm; fi
echo no | avdmanager create avd --force -n brisa -k "$image" --device pixel_5
emulator -avd brisa -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect -camera-back none -camera-front none -cores 2 -memory 2500 > build/emulator.log 2>&1 &
pid=$!
trap 'adb emu kill >/dev/null 2>&1 || true; tail -n 8 build/emulator.log' EXIT
adb start-server
for attempt in {1..150}; do
    kill -0 "$pid"
    if [[ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" == "1" ]]; then break; fi
    sleep 2
done
adb shell getprop sys.boot_completed | grep 1
adb shell input keyevent 82
adb shell settings put global window_animation_scale 0
adb shell settings put global transition_animation_scale 0
adb shell settings put global animator_duration_scale 0
adb install build/BrisaDNS-Android-0.1.0-beta.apk
adb shell pm grant io.github.brisadns.android android.permission.POST_NOTIFICATIONS
adb shell am start -W -n io.github.brisadns.android/.MainActivity
sleep 2
adb shell uiautomator dump /sdcard/ui.xml
adb exec-out cat /sdcard/ui.xml > build/ui.xml
python3 -c 'import xml.etree.ElementTree as e; print([n.get("text") for n in e.parse("build/ui.xml").iter() if n.get("text")])'
adb logcat -d -s AndroidRuntime:E | tail -n 20
grep -q 'Configurar DNS privado' build/ui.xml
