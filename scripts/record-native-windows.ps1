$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
$proof = Join-Path $PWD "test-recordings"
New-Item -ItemType Directory -Force $proof | Out-Null
$ffmpeg = (Get-Command ffmpeg -ErrorAction Stop).Source
$ffprobe = (Get-Command ffprobe -ErrorAction Stop).Source
$video = Join-Path $env:RUNNER_TEMP "vie-pos-windows-full.mp4"
$clip = Join-Path $proof "Vie-POS-Windows.mp4"
$info = [System.Diagnostics.ProcessStartInfo]::new()
$info.FileName = $ffmpeg
$info.UseShellExecute = $false
$info.RedirectStandardInput = $true
foreach ($arg in @("-hide_banner","-loglevel","error","-y","-f","gdigrab","-framerate","10","-draw_mouse","1","-i","desktop","-vf","pad=ceil(iw/2)*2:ceil(ih/2)*2","-an","-c:v","libx264","-preset","ultrafast","-pix_fmt","yuv420p",$video)) { $info.ArgumentList.Add($arg) }
$recorder = [System.Diagnostics.Process]::Start($info)
try {
  Start-Sleep -Seconds 1
  if ($recorder.HasExited) { throw "The hosted Windows runner has no capturable desktop" }
  & nsh test NativeRecord.test.tsx --target windows --foreground 2>&1 | Tee-Object -FilePath (Join-Path $proof "windows-test.log")
  $testExit = $LASTEXITCODE
  if ($recorder.HasExited) { throw "Windows capture ended before the app test completed" }
  $recorder.StandardInput.WriteLine("q")
  if (-not $recorder.WaitForExit(20000)) { throw "FFmpeg did not finalize recording" }
  if ($testExit -ne 0 -or $recorder.ExitCode -ne 0) { throw "Native Windows test or recording failed" }
  if (-not (Test-Path (Join-Path $proof "03-history.png"))) { throw "No verified UI checkpoint" }
  $probe = & $ffprobe -v error -select_streams v:0 -show_entries stream=width,height:format=duration -of json $video
  $probe | Set-Content (Join-Path $proof "windows-video.json")
  $meta = $probe | ConvertFrom-Json
  if ([double]$meta.format.duration -le 5 -or [int]$meta.streams[0].width -lt 300) { throw "Incomplete Windows recording" }
  & $ffmpeg -nostdin -v error -y -sseof -28 -i $video -c:v libx264 -preset fast -crf 20 -pix_fmt yuv420p -movflags +faststart $clip
  if ($LASTEXITCODE -ne 0) { throw "Windows recording trim failed" }
  & $ffmpeg -v error -i $clip -f null -
  if ($LASTEXITCODE -ne 0) { throw "Windows recording did not decode cleanly" }
} finally {
  if (-not $recorder.HasExited) {
    try { $recorder.StandardInput.WriteLine("q"); if (-not $recorder.WaitForExit(10000)) { $recorder.Kill() } } catch {}
  }
}
