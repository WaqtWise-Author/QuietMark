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
$diagnostics = Join-Path $env:RUNNER_TEMP 'quietmark-diagnostics'
New-Item -ItemType Directory -Force $diagnostics | Out-Null
$reader = $null
$probe = $null
$firstFile = Join-Path $diagnostics 'first.md'
$secondFile = Join-Path $diagnostics 'second.md'
Set-Content -LiteralPath $firstFile -Value '# Quiet Mark first smoke document' -Encoding utf8
Set-Content -LiteralPath $secondFile -Value '# Quiet Mark second smoke document' -Encoding utf8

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

function Invoke-Setup([string[]]$Arguments) {
    $process = Start-Process -FilePath $installers[0].FullName -ArgumentList $Arguments -Wait -PassThru
    return $process.ExitCode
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
    # Start the actual installed GUI, then use the existing --wait-ready
    # handoff contract to verify that a second file gets rendered in its reader.
    $exe = Join-Path $installDir 'quietmark.exe'
    # Retain a stack trace if the native reader panics in an event callback.
    $env:RUST_BACKTRACE = '1'
    $reader = Start-Process -FilePath $exe -ArgumentList ('"' + $firstFile + '"') `
        -PassThru -RedirectStandardOutput (Join-Path $diagnostics 'reader.stdout.log') `
        -RedirectStandardError (Join-Path $diagnostics 'reader.stderr.log')
    $deadline = [DateTime]::UtcNow.AddSeconds(90)
    do {
        $reader.Refresh()
        if ($reader.HasExited) { throw "Installed reader exited during startup: $($reader.ExitCode)." }
        if ($reader.MainWindowHandle -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 500
    } while ([DateTime]::UtcNow -lt $deadline)
    if ($reader.MainWindowHandle -eq [IntPtr]::Zero) { throw 'Reader has no visible main window.' }
    $index = 0
    foreach ($document in @($firstFile, $secondFile, $firstFile)) {
        $index++
        $probe = Start-Process -FilePath $exe -ArgumentList ('--wait-ready "' + $document + '"') `
            -PassThru -RedirectStandardOutput (Join-Path $diagnostics "probe-$index.stdout.log") `
            -RedirectStandardError (Join-Path $diagnostics "probe-$index.stderr.log")
        if (-not $probe.WaitForExit(60000)) { throw "Reader IPC readiness probe $index timed out." }
        $reader.Refresh()
        if ($reader.HasExited) {
            Get-Content -LiteralPath (Join-Path $diagnostics 'reader.stderr.log') -Tail 80
            throw "Installed reader exited during probe $index (reader exit $($reader.ExitCode), probe exit $($probe.ExitCode))."
        }
        if ($probe.ExitCode -ne 0) {
            Get-Content -LiteralPath (Join-Path $diagnostics "probe-$index.stderr.log") -Tail 30
            throw "Reader probe $index failed: $($probe.ExitCode)."
        }
        $probe.Dispose()
        $probe = $null
    }
    if (-not $reader.CloseMainWindow() -or -not $reader.WaitForExit(30000)) {
        throw 'Installed reader did not close normally.'
    }
    if ($reader.ExitCode -ne 0) { throw "Reader exit code: $($reader.ExitCode)." }

    # Setup run again, told nothing, has to update the copy where it is.
    $installedAt = (Get-Item -LiteralPath $exe).LastWriteTimeUtc
    (Get-Item -LiteralPath $exe).LastWriteTimeUtc = $installedAt.AddYears(-1)
    $code = Invoke-Setup @('/S')
    if ($code -ne 0) { throw "Quiet Mark update failed with exit code $code." }
    if ((Get-Item -LiteralPath $exe).LastWriteTimeUtc -ne $installedAt) {
        throw 'Setup did not update the installed copy in its own folder.'
    }

    # Sent to another folder, it takes the copy there and leaves none behind.
    $movedDir = $installDir + '-moved'
    $code = Invoke-Setup @('/S', "/D=$movedDir")
    if ($code -ne 0) { throw "Quiet Mark move failed with exit code $code." }
    if (-not (Test-Path -LiteralPath (Join-Path $movedDir 'quietmark.exe') -PathType Leaf)) {
        throw 'Setup did not install into the newly chosen folder.'
    }
    if (Test-Path -LiteralPath $exe) { throw 'Setup left the earlier copy behind.' }
    $installDir = $movedDir
    $uninstaller = Join-Path $installDir 'uninstall.exe'
    Write-Host 'Quiet Mark installation and reader readiness smoke test passed.' 
} finally {
    foreach ($child in @($probe, $reader)) {
        if ($null -ne $child) {
            $child.Refresh()
            if (-not $child.HasExited) {
                Stop-Process -Id $child.Id -Force -ErrorAction SilentlyContinue
                $child.WaitForExit(10000) | Out-Null
            }
            $child.Dispose()
        }
    }
    if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
        # A file of the user's own in the chosen folder has to outlive the app.
        $ownFile = Join-Path $installDir 'my notes.md'
        Set-Content -LiteralPath $ownFile -Value '# Mine' -Encoding utf8
        $process = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
        if ($process.ExitCode -ne 0) {
            throw "Quiet Mark test uninstall failed with exit code $($process.ExitCode)."
        }
        if (Test-Path -LiteralPath (Join-Path $installDir 'quietmark.exe')) {
            throw 'Uninstall left the installed executable behind.'
        }
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        while ((Test-Path -LiteralPath $uninstaller) -and [DateTime]::UtcNow -lt $deadline) {
            Start-Sleep -Milliseconds 250
        }
        if (Test-Path -LiteralPath $uninstaller) { throw 'Uninstall left its executable behind.' }
        if (-not (Test-Path -LiteralPath $ownFile -PathType Leaf)) {
            throw 'Uninstall removed a file it did not install.'
        }
        if (-not (Find-WebView2Version)) {
            throw 'WebView2 Runtime is missing after the Quiet Mark uninstall.'
        }
    }
}
