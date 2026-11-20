# CI smoke test of the real NSIS artifact. Run only on an isolated Windows runner.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or -not $env:RUNNER_TEMP) {
    throw 'This smoke test must run on an isolated GitHub Actions Windows runner.'
}
$root = Join-Path $PSScriptRoot '../..'
$bundle = Join-Path $root 'target/dx/quietmark/bundle'
$installers = @(Get-ChildItem -LiteralPath $bundle -Filter '*-setup.exe' -Recurse -File)
if ($installers.Count -ne 1) {
    throw "Expected one Quiet Mark setup executable; found $($installers.Count)."
}
$installDir = Join-Path $env:RUNNER_TEMP ('quietmark-install-test-' + [guid]::NewGuid().ToString('N'))
$uninstaller = Join-Path $installDir 'uninstall.exe'

# Independently verify the prerequisite using .NET registry APIs.
function Find-WebView2Version {
    $keyName = 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    foreach ($hive in @('LocalMachine', 'CurrentUser')) {
        foreach ($view in @('Registry32', 'Registry64')) {
            $base = [Microsoft.Win32.RegistryKey]::OpenBaseKey($hive, $view)
            try {
                $key = $base.OpenSubKey($keyName)
                if ($null -eq $key) { continue }
                try {
                    $version = $null
                    if ([version]::TryParse([string]$key.GetValue('pv'), [ref]$version) -and
                        $version -gt [version]'0.0.0.0') {
                        return $version
                    }
                } finally { $key.Dispose() }
            } finally { $base.Dispose() }
        }
    }
}

$before = Find-WebView2Version
Write-Host "WebView2 before setup: $before"
try {
    # NSIS requires /D to be the final argument, without quotation marks.
    $process = Start-Process -FilePath $installers[0].FullName `
        -ArgumentList "/S /D=$installDir" -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "Quiet Mark installer failed with exit code $($process.ExitCode)."
    }
    if (-not (Test-Path -LiteralPath (Join-Path $installDir 'quietmark.exe') -PathType Leaf) -or
        -not (Test-Path -LiteralPath $uninstaller -PathType Leaf)) {
        throw 'Setup reported success without installing its binary and uninstaller.'
    }
    $after = Find-WebView2Version
    if (-not $after) { throw 'WebView2 Runtime is not registered after successful setup.' }
    Write-Host "WebView2 after setup: $after"
    Write-Host 'Quiet Mark installer smoke test passed.'
} finally {
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        $process = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
        if ($process.ExitCode -ne 0) {
            throw "Quiet Mark test uninstall failed with exit code $($process.ExitCode)."
        }
        if (-not (Find-WebView2Version)) {
            throw 'WebView2 Runtime is missing after the Quiet Mark uninstall.'
        }
    }
}
