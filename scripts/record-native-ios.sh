#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=en_US.UTF-8
proof=test-recordings
mkdir -p "$proof"
device="$(xcrun simctl list devices available -j | jq -er '[.devices[][] | select(.isAvailable != false and (.name|startswith("iPhone")))][0].udid')"
case "$(uname -m)" in arm64) rustup target add aarch64-apple-ios-sim ;; x86_64) rustup target add x86_64-apple-ios ;; *) exit 1 ;; esac
xcrun simctl bootstatus "$device" -b
video="$RUNNER_TEMP/so-don-ios-full.mp4"
xcrun simctl io "$device" recordVideo --codec=h264 "$video" >"$proof/ios-recorder.log" 2>&1 &
rec=$!
trap 'kill -INT "$rec" 2>/dev/null || true; wait "$rec" || true' EXIT
sleep 1
result=0
nsh test NativeRecord.test.tsx --target ios --device "$device" 2>&1 | tee "$proof/ios-test.log" || result=$?
kill -INT "$rec" 2>/dev/null || true
wait "$rec" || true
trap - EXIT
[[ "$result" == 0 ]]
test -s "$proof/03-history.png"
ffprobe -v error -select_streams v:0 -show_entries stream=width,height:format=duration -of json "$video" >"$proof/ios-video.json"
jq -e '(.format.duration|tonumber)>5 and .streams[0].width>=300' "$proof/ios-video.json"
ffmpeg -nostdin -v error -y -sseof -28 -i "$video" -c:v libx264 -preset fast -crf 20 -pix_fmt yuv420p -movflags +faststart "$proof/So-Don-iOS-Simulator.mp4"
ffmpeg -v error -i "$proof/So-Don-iOS-Simulator.mp4" -f null -
