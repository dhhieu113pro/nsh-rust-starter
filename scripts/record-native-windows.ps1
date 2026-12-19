$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
$port = 8790
$proof = Join-Path $PWD "test-recordings"
New-Item -ItemType Directory -Force $proof | Out-Null
$nsh = (Get-Command nsh -ErrorAction Stop).Source
$ffmpeg = (Get-Command ffmpeg -ErrorAction Stop).Source
$ffprobe = (Get-Command ffprobe -ErrorAction Stop).Source
if (-not ((& $ffmpeg -hide_banner -devices 2>&1 | Out-String).Contains("gdigrab"))) { throw "FFmpeg has no Windows gdigrab capture device" }
$hostProc = $null
$recorder = $null
try {
  $options = @{
    FilePath = $nsh
    ArgumentList = @("run","--target","windows","--port","$port","--window-size","900x760")
    PassThru = $true
    RedirectStandardOutput = (Join-Path $proof "windows-host.log")
    RedirectStandardError = (Join-Path $proof "windows-host-error.log")
  }
  $hostProc = Start-Process @options
  $deadline = (Get-Date).AddMinutes(18)
  $appWindow = $null
  do {
    $hostProc.Refresh()
    if ($hostProc.HasExited) { Get-Content (Join-Path $proof "windows-host-error.log") -Tail 80; throw "NSH development host exited" }
    $appWindow = Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -match 'So Don|Sổ Đơn' } | Select-Object -First 1
    if ($appWindow) {
      'await app.waitFor("id:CF02", { timeout: 5000 });' | & $nsh test "--attach=$port" *> (Join-Path $proof "windows-ready.log")
      if ($LASTEXITCODE -eq 0) { break }
      $appWindow = $null
    }
    Start-Sleep -Seconds 6
  } while ((Get-Date) -lt $deadline)
  if (-not $appWindow) { Get-Content (Join-Path $proof "windows-host-error.log") -Tail 80; throw "No ready Windows app window" }
  $video = Join-Path $proof "So-Don-Windows.mp4"
  $info = [System.Diagnostics.ProcessStartInfo]::new()
  $info.FileName = $ffmpeg
  $info.UseShellExecute = $false
  $info.RedirectStandardInput = $true
  foreach ($arg in @("-hide_banner","-loglevel","error","-y","-f","gdigrab","-framerate","15","-draw_mouse","1","-i","hwnd=$($appWindow.MainWindowHandle.ToInt64())","-vf","pad=ceil(iw/2)*2:ceil(ih/2)*2","-an","-c:v","libx264","-preset","ultrafast","-pix_fmt","yuv420p","-movflags","+faststart",$video)) { $info.ArgumentList.Add($arg) }
  $recorder = [System.Diagnostics.Process]::Start($info)
  Start-Sleep -Seconds 1
  if ($recorder.HasExited) { throw "Windows window could not be recorded" }
  & $nsh test NativeRecord.test.tsx "--attach=$port" 2>&1 | Tee-Object -FilePath (Join-Path $proof "windows-test.log")
  $testExit = $LASTEXITCODE
  $recorder.StandardInput.WriteLine("q")
  if (-not $recorder.WaitForExit(20000)) { throw "FFmpeg did not finalize recording" }
  if ($testExit -ne 0 -or $recorder.ExitCode -ne 0) { throw "Native Windows test or recording failed" }
  if (-not (Test-Path (Join-Path $proof "03-history.png"))) { throw "No verified UI checkpoint" }
  $probe = & $ffprobe -v error -select_streams v:0 -show_entries stream=width,height,codec_name:format=duration -of json $video
  if ($LASTEXITCODE -ne 0) { throw "ffprobe could not read the recording" }
  $probe | Set-Content (Join-Path $proof "windows-video.json")
  $meta = $probe | ConvertFrom-Json
  if ([double]$meta.format.duration -le 5 -or [int]$meta.streams[0].width -lt 300) { throw "Incomplete Windows recording" }
  & $ffmpeg -v error -i $video -f null -
  if ($LASTEXITCODE -ne 0) { throw "Windows recording did not decode cleanly" }
} finally {
  if ($recorder -and -not $recorder.HasExited) {
    try { $recorder.StandardInput.WriteLine("q"); if (-not $recorder.WaitForExit(10000)) { $recorder.Kill() } } catch {}
  }
  if ($hostProc -and -not $hostProc.HasExited) { Stop-Process -Id $hostProc.Id -ErrorAction SilentlyContinue }
}
