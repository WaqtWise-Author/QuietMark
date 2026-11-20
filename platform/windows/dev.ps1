$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$watcher = Start-Process -FilePath $env:ComSpec -ArgumentList '/d', '/c', 'pnpm run dev' -WorkingDirectory (Join-Path $root 'frontend') -NoNewWindow -PassThru
try {
    Push-Location (Join-Path $root 'crates/quietmark')
    dx serve
    $result = $LASTEXITCODE
} finally {
    Pop-Location
    # Stop the watcher's entire process tree when the development loop exits.
    if (-not $watcher.HasExited) { taskkill /PID $watcher.Id /T /F | Out-Null }
}
exit $result
