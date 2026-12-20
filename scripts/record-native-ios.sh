#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=en_US.UTF-8
proof=test-recordings
mkdir -p "$proof"
device="$(xcrun simctl list devices available -j | jq -er '[.devices[][] | select(.isAvailable != false and (.name|startswith("iPhone")))][0].udid')"
case "$(uname -m)" in arm64) rustup target add aarch64-apple-ios-sim ;; x86_64) rustup target add x86_64-apple-ios ;; *) exit 1 ;; esac
xcrun simctl bootstatus "$device" -b
raw="$proof/Vie-POS-iOS-Raw.mp4"
out="$proof/Vie-POS-iOS-Simulator.mp4"
nsh test NativeRecord.test.tsx --target ios --device "$device" >"$proof/ios-test.log" 2>&1 &
test_pid=$!
rec=
cleanup() {
    if [[ -n "$rec" ]]; then kill -INT "$rec" 2>/dev/null || true; wait "$rec" || true; fi
}
trap cleanup EXIT
while kill -0 "$test_pid" 2>/dev/null && [[ ! -s "$proof/01-menu.png" ]]; do sleep 0.25; done
if [[ -s "$proof/01-menu.png" ]]; then
    xcrun simctl io "$device" recordVideo --codec=h264 "$raw" >"$proof/ios-recorder.log" 2>&1 &
    rec=$!
fi
result=0
wait "$test_pid" || result=$?
cleanup
rec=
tail -100 "$proof/ios-test.log"
[[ "$result" == 0 ]]
test -s "$proof/03-history.png"
test -s "$raw"
# Decode from the beginning; seeking in the variable-frame-rate capture can drop almost the whole flow.
ffmpeg -nostdin -v error -y -i "$raw" -map 0:v:0 -vf 'setpts=PTS-STARTPTS,fps=30,format=yuv420p' -c:v libx264 -preset fast -crf 20 -movflags +faststart "$out"
ffmpeg -v error -xerror -i "$out" -f null -
ffprobe -v error -select_streams v:0 -show_entries stream=width,height,nb_frames:format=duration -of json "$out" >"$proof/ios-video.json"
jq -e '(.format.duration|tonumber)>5 and .streams[0].width>=300 and (.streams[0].nb_frames|tonumber)>150' "$proof/ios-video.json"
ffmpeg -v error -y -i "$out" -vf fps=2,scale=180:-2 -f framemd5 "$proof/frames.md5"
test "$(awk -F', ' '!/^#/ {print $NF}' "$proof/frames.md5" | sort -u | wc -l | tr -d ' ')" -ge 5
