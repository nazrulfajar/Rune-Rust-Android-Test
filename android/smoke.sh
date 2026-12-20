#!/usr/bin/env bash
set -euo pipefail
package=io.github.nazrulfajar.voidwave
trap 'timeout 10 adb logcat -d | grep -E "Rune|voidwave|AndroidRuntime|FATAL|linker|Unsatisfied|NoClass|NoSuch|panic" | tail -100 || true' ERR
timeout 80 adb install --no-streaming -r dist/Voidwave-x86_64.apk
timeout 20 adb shell am start -n "$package/dev.rune.RuneActivity"
for attempt in {1..40}; do
  if timeout 5 adb logcat -d | grep -F 'Voidwave audio position advanced' >/dev/null; then
    adb shell pidof "$package"
    echo "Rune playback OK on API $(adb shell getprop ro.build.version.sdk)"
    exit 0
  fi
  if ((attempt >= 6)) && ! timeout 6 adb shell pidof "$package" >/dev/null; then break; fi
  sleep 1
done
echo 'Audio did not advance on the Android emulator' >&2
false