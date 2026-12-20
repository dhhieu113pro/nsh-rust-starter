$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
$root = (Get-Location).Path
$proof = Join-Path $root "qa-recordings"
$mp4 = Join-Path $proof "Vie-POS-main-windows.mp4"
$out = Join-Path $proof "e2e.log"
$err = Join-Path $proof "e2e-stderr.log"
New-Item -ItemType Directory -Force $proof | Out-Null
$nsh = (Get-Command nsh -ErrorAction Stop).Source
$ffmpeg = (Get-Command ffmpeg -ErrorAction Stop).Source
$test = Start-Process -FilePath $nsh -ArgumentList @("test","QaCrossMain.test.ts","--target","windows","--foreground") -WorkingDirectory $root -RedirectStandardOutput $out -RedirectStandardError $err -NoNewWindow -PassThru
$recorder = $null
try {
  while (-not $test.HasExited -and -not (Test-Path (Join-Path $proof "00-welcome.png"))) { Start-Sleep -Milliseconds 200; $test.Refresh() }
  if (Test-Path (Join-Path $proof "00-welcome.png")) {
    $info = [System.Diagnostics.ProcessStartInfo]::new()
    $info.FileName = $ffmpeg
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $true
    foreach ($arg in @("-hide_banner","-loglevel","error","-y","-f","gdigrab","-framerate","12","-draw_mouse","1","-i","desktop","-vf","pad=ceil(iw/2)*2:ceil(ih/2)*2","-an","-c:v","libx264","-threads","4","-preset","veryfast","-crf","23","-pix_fmt","yuv420p","-movflags","+faststart",$mp4)) { $info.ArgumentList.Add($arg) }
    $recorder = [System.Diagnostics.Process]::Start($info)
  }
  $test.WaitForExit()
  Get-Content $out, $err
  if ($recorder -and -not $recorder.HasExited) {
    $recorder.StandardInput.WriteLine("q")
    if (-not $recorder.WaitForExit(20000)) { throw "Windows recorder did not finalize" }
  }
  if ($test.ExitCode -ne 0) { throw "Native Windows E2E failed" }
  if (-not $recorder -or $recorder.ExitCode -ne 0) { throw "Hosted Windows desktop capture failed" }
  if (-not (Test-Path (Join-Path $proof "10-done.png"))) { throw "No final UI checkpoint" }
  & $ffmpeg -v error -xerror -i $mp4 -f null -
  if ($LASTEXITCODE -ne 0) { throw "Video cannot be decoded" }
  $probe = & ffprobe -v error -select_streams v:0 -show_entries stream=width,height:format=duration -of json $mp4
  $probe | Set-Content (Join-Path $proof "video.json")
  $meta = $probe | ConvertFrom-Json
  if ([double]$meta.format.duration -le 10 -or [int]$meta.streams[0].width -lt 300) { throw "Incomplete Windows video" }
} finally {
  if ($recorder -and -not $recorder.HasExited) {
    try { $recorder.StandardInput.WriteLine("q"); if (-not $recorder.WaitForExit(10000)) { $recorder.Kill() } } catch {}
  }
}
