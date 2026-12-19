#!/usr/bin/env bash
set -euo pipefail
out=test-recordings
mkdir -p "$out"
device="${ANDROID_SERIAL:-$(adb devices | awk '$2=="device"{print $1;exit}')}"
test -n "$device"
a=(adb -s "$device")
remote=/sdcard/so-don-three-roles.mp4
"${a[@]}" shell rm -f "$remote"
"${a[@]}" shell settings put system show_touches 1
nsh test AndroidRecord.test.tsx --target android --device "$device" >"$out/android-role-test.log" 2>&1 &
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
[[ "$result" == "0" ]]
test -s "$out/03e-prebill-printed.png"
test -s "$out/04c-paid-printed.png"
test -s "$out/09-manager-reconcile.png"
test -s "$out/08-accountant-readonly.png"
"${a[@]}" pull "$remote" "$out/So-Don-Android-3-vai-tro.mp4"
ffprobe -v error -select_streams v:0 -show_entries stream=width,height:format=duration -of json "$out/So-Don-Android-3-vai-tro.mp4" >"$out/video.json"
jq -e '(.format.duration|tonumber)>9 and .streams[0].width>=300' "$out/video.json"
ffmpeg -v error -i "$out/So-Don-Android-3-vai-tro.mp4" -f null -
