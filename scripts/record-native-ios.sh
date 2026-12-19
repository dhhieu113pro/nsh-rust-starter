#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=en_US.UTF-8
port=8791
proof=test-recordings
mkdir -p "$proof"
xcodebuild -version
xcrun simctl list runtimes
device="$(xcrun simctl list devices available -j | jq -er '[.devices[][] | select(.isAvailable != false and (.name|startswith("iPhone")))][0].udid')"
case "$(uname -m)" in arm64) rustup target add aarch64-apple-ios-sim ;; x86_64) rustup target add x86_64-apple-ios ;; *) exit 1 ;; esac
xcrun simctl bootstatus "$device" -b
xcrun simctl status_bar "$device" override --time "09:41" --dataNetwork wifi --wifiMode active --wifiBars 3 --batteryState unplugged --batteryLevel 100
host= rec=
cleanup() {
  if [[ -n "$rec" ]]; then kill -INT "$rec" 2>/dev/null || true; wait "$rec" || true; fi
  if [[ -n "$host" ]]; then kill "$host" 2>/dev/null || true; wait "$host" || true; fi
}
trap cleanup EXIT
nsh run --target ios --device "$device" --port "$port" >"$proof/ios-host.log" 2>&1 &
host=$!
ready=false
for _ in $(seq 1 140); do
  if ! kill -0 "$host" 2>/dev/null; then tail -80 "$proof/ios-host.log"; exit 1; fi
  if nc -z 127.0.0.1 "$port" 2>/dev/null &&
    printf '%s\n' 'await app.waitFor("id:CF02", { timeout: 5000 });' | nsh test "--attach=$port" >"$proof/ios-ready.log" 2>&1; then ready=true; break; fi
  sleep 6
done
if [[ "$ready" != true ]]; then tail -80 "$proof/ios-host.log"; tail -40 "$proof/ios-ready.log" 2>/dev/null || true; exit 1; fi
xcrun simctl io "$device" recordVideo --codec=h264 "$proof/So-Don-iOS-Simulator.mp4" >"$proof/ios-recorder.log" 2>&1 &
rec=$!
sleep 1
set +e
nsh test NativeRecord.test.tsx "--attach=$port" 2>&1 | tee "$proof/ios-test.log"
result=${PIPESTATUS[0]}
set -e
kill -INT "$rec" 2>/dev/null || true
wait "$rec" || true
rec=
[[ "$result" == 0 ]]
test -s "$proof/03-history.png"
ffprobe -v error -select_streams v:0 -show_entries stream=width,height,codec_name:format=duration -of json "$proof/So-Don-iOS-Simulator.mp4" > "$proof/ios-video.json"
jq -e '(.format.duration|tonumber)>5 and .streams[0].width>=300 and .streams[0].height>=300' "$proof/ios-video.json"
ffmpeg -v error -i "$proof/So-Don-iOS-Simulator.mp4" -f null -
