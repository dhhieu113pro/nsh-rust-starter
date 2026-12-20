#!/usr/bin/env bash
set -euo pipefail
platform="$1"
proof=qa-recordings
mkdir -p "$proof"
if [[ "$platform" = android ]]; then
  device="${ANDROID_SERIAL:-$(adb devices | awk '$2=="device"{print $1;exit}')}"
  test -n "$device"
  a=(adb -s "$device")
  remote=/sdcard/vie-pos-main-e2e.mp4
  "${a[@]}" shell rm -f "$remote"
  "${a[@]}" shell settings put system show_touches 1
else
  export LC_ALL=en_US.UTF-8
  device="$(xcrun simctl list devices available -j | jq -er '[.devices[][] | select(.isAvailable != false and (.name|startswith("iPhone")))][0].udid')"
  if [[ "$(uname -m)" = arm64 ]]; then rustup target add aarch64-apple-ios-sim; else rustup target add x86_64-apple-ios; fi
  xcrun simctl bootstatus "$device" -b
fi
raw="$proof/raw.mp4"
rec=
cleanup() {
  [[ -n "$rec" ]] || return 0
  if [[ "$platform" = android ]]; then "${a[@]}" shell pkill -INT screenrecord 2>/dev/null || true
  else kill -INT "$rec" 2>/dev/null || true
  fi
  wait "$rec" || true
  rec=
}
trap cleanup EXIT
nsh test QaCrossMain.test.ts --target "$platform" --device "$device" >"$proof/e2e.log" 2>&1 &
pid=$!
while kill -0 "$pid" 2>/dev/null && [[ ! -s "$proof/00-welcome.png" ]]; do sleep .2; done
if [[ -s "$proof/00-welcome.png" ]]; then
  if [[ "$platform" = android ]]; then
    "${a[@]}" shell screenrecord --time-limit 180 --bit-rate 4000000 "$remote" >"$proof/recorder.log" 2>&1 &
  else
    xcrun simctl io "$device" recordVideo --codec=h264 "$raw" >"$proof/recorder.log" 2>&1 &
  fi
  rec=$!
fi
result=0
wait "$pid" || result=$?
cleanup
cat "$proof/e2e.log"
if [[ "$platform" = android ]]; then
  "${a[@]}" shell settings put system show_touches 0 || true
  "${a[@]}" pull "$remote" "$raw" || true
  if [[ "$result" != 0 ]]; then "${a[@]}" logcat -d -b crash -t 300 >"$proof/crash.log" 2>&1 || true; fi
fi
if [[ -s "$raw" ]]; then
  out="$proof/Vie-POS-main-$platform.mp4"
  ffmpeg -nostdin -v error -y -i "$raw" -map 0:v:0 -vf 'setpts=PTS-STARTPTS,fps=24,scale=min(720\,iw):-2,format=yuv420p' -c:v libx264 -threads 4 -preset fast -crf 23 -movflags +faststart "$out"
  ffmpeg -v error -xerror -i "$out" -f null -
  ffprobe -v error -select_streams v:0 -show_entries stream=width,height,nb_frames:format=duration -of json "$out" >"$proof/video.json"
  rm "$raw"
fi
[[ "$result" == 0 ]]
test -s "$proof/10-done.png"
test -s "$proof/video.json"
jq -e '(.format.duration|tonumber)>10 and (.streams[0].nb_frames|tonumber)>200' "$proof/video.json"
