# Stage the existing release GUI binary for GitHub's direct executable download.
# Run after `just build`; no second compilation or installer extraction is needed.
[CmdletBinding()]
param(
    [string]$AppPath = (Join-Path $PSScriptRoot '../../target/dx/quietmark/release/windows/app/quietmark.exe'),
    [string]$Destination = (Join-Path $PSScriptRoot '../../dist/portable')
)

$ErrorActionPreference = 'Stop'

# Reuse the installer application's checks: x64 only, GUI subsystem, static
# CRT, and the original icon. Never package the optional console executable.
& (Join-Path $PSScriptRoot 'verify-bundle.ps1') -Path $AppPath -Expect gui -Icon (Join-Path $PSScriptRoot 'QuietMark.ico')

New-Item -ItemType Directory -Force -Path $Destination | Out-Null
$binary = Join-Path $Destination 'QuietMark.exe'
Copy-Item -LiteralPath $AppPath -Destination $binary -Force
# Clean up the obsolete companion from an earlier local staging run.
$oldReadme = Join-Path $Destination 'README.txt'
if (Test-Path -LiteralPath $oldReadme -PathType Leaf) {
    Remove-Item -LiteralPath $oldReadme -Force
}

if ((Get-FileHash -LiteralPath $AppPath -Algorithm SHA256).Hash -ne
    (Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash) {
    throw 'The portable executable does not match the verified release application'
}

Write-Host "Portable Windows x64 application prepared in '$Destination'"
