# Official prebuilt dx, avoiding a separate cargo release build of the CLI.
param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
$version = '0.7.10'
$expected = '45eb4f87b7f86fdba8508ee7e0ef1f9e13cf8f2ffcc6a2d5858d0e8ea7dd1531'
$binary = Join-Path $Destination 'dx.exe'
if (-not (Test-Path $binary)) {
    $archive = Join-Path $env:RUNNER_TEMP 'quietmark-dx.zip'
    $url = "https://github.com/DioxusLabs/dioxus/releases/download/v$version/dx-x86_64-pc-windows-msvc.zip"
    Invoke-WebRequest $url -OutFile $archive
    if ((Get-FileHash $archive -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) {
        throw 'The Dioxus CLI archive does not match its pinned SHA-256.'
    }
    New-Item -ItemType Directory -Force -Path $Destination | Out-Null
    Expand-Archive $archive -DestinationPath $Destination -Force
    Remove-Item $archive
}
$reported = & $binary --version
if ($LASTEXITCODE -ne 0 -or $reported -notmatch [regex]::Escape($version)) {
    throw "Unexpected Dioxus CLI version: $reported"
}
$Destination | Out-File -FilePath $env:GITHUB_PATH -Append -Encoding utf8
