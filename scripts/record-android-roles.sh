#!/usr/bin/env bash
set -euo pipefail
out=test-recordings
mkdir -p "$out"
device="${ANDROID_SERIAL:-$(adb devices | awk '$2=="device"{print $1;exit}')}"
test -n "$device"
a=(adb -s "$device")
test_file=AndroidRecord.test.tsx
video=Vie-POS-Android-3-vai-tro.mp4
stages=(03e-prebill-printed 04c-paid-printed 09-manager-reconcile 08-accountant-readonly)
if [[ "${RECORD_CATALOG:-}" == true ]]; then
  test_file=AndroidCatalogRecord.test.tsx
  video=Vie-POS-Android-Quan-ly-thuc-don.mp4
  stages=(01-catalog 02-toppings 03-preview 04-edited 05-staff-options 06-paid-bill 07-hidden-topping 08-original-receipt)
fi
if [[ "${RECORD_OPERATIONS:-}" == true ]]; then
  test_file=AndroidOperationsRecord.test.tsx
  video=Vie-POS-Android-Huy-Hoan-Doi-Soat.mp4
  stages=(01-void 02-change 03-count 04-refund 05-refund-drawer 06-accountant)
fi
if [[ "${RECORD_HELD:-}" == true ]]; then
  test_file=AndroidHeldRecord.test.tsx
  video=Vie-POS-Android-Giu-Don.mp4
  stages=(01-hold 02-no-overwrite 03-next-sale 04-held-list 05-restored 06-receipt 07-cleared)
fi
if [[ "${RECORD_DISCOUNT:-}" == true ]]; then
  test_file=AndroidDiscountRecord.test.tsx
  video=Vie-POS-Android-Giam-Gia.mp4
  stages=(01-fixed 02-percent 03-quote 04-receipt 05-cash 06-refund)
fi
if [[ "${RECORD_OWNER:-}" == true ]]; then
  test_file=NativeRecord.test.tsx
  video=Vie-POS-Android-Owner-Checkout.mp4
  stages=(01-menu 02-cart 03-history)
fi
remote=/sdcard/vie-pos-test.mp4
"${a[@]}" shell rm -f "$remote"
"${a[@]}" shell settings put system show_touches 1
nsh test "$test_file" --target android --device "$device" >"$out/android-role-test.log" 2>&1 &
test_pid=$!
rec=
cleanup() {
  if [[ -n "$rec" ]]; then "${a[@]}" shell pkill -INT screenrecord 2>/dev/null || true; wait "$rec" || true; fi
}
trap cleanup EXIT
while kill -0 "$test_pid" 2>/dev/null && [[ ! -s "$out/00-login.png" ]]; do sleep 0.25; done
if [[ -s "$out/00-login.png" ]]; then
  "${a[@]}" shell screenrecord --time-limit 180 --bit-rate 4000000 "$remote" >"$out/screenrecord.log" 2>&1 &
  rec=$!
fi
result=0
wait "$test_pid" || result=$?
cleanup
rec=
tail -120 "$out/android-role-test.log"
if [[ "$result" != "0" ]]; then
  # Preserve the platform crash report before the emulator is torn down.
  "${a[@]}" logcat -d -b crash -t 300 >"$out/android-crash.log" 2>&1 || true
  exit "$result"
fi
for stage in "${stages[@]}"; do test -s "$out/$stage.png"; done
"${a[@]}" pull "$remote" "$out/$video"
ffprobe -v error -select_streams v:0 -show_entries stream=width,height:format=duration -of json "$out/$video" >"$out/video.json"
jq -e '(.format.duration|tonumber)>9 and .streams[0].width>=300' "$out/video.json"
ffmpeg -v error -i "$out/$video" -f null -
