#!/usr/bin/env bash
set -euo pipefail
package=io.github.nazrulfajar.voidwave
trap 'adb logcat -d -t 450 | grep -E "Rune|voidwave|AndroidRuntime|FATAL|linker|Unsatisfied|NoClass|NoSuch|panic" | tail -100 || true' ERR
adb install -r dist/Voidwave-x86_64.apk
adb shell am start -W -n "$package/dev.rune.RuneActivity"
for attempt in {1..40}; do
  if adb logcat -d | grep -F 'Voidwave audio position advanced' >/dev/null; then
    adb shell pidof "$package"
    echo "Rune playback OK on API $(adb shell getprop ro.build.version.sdk)"
    exit 0
  fi
  sleep 1
done
echo 'Audio did not advance on the Android emulator' >&2
false