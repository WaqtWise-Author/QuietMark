# Preserve native exit codes while retaining complete check output for diagnostics.
param(
    [Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Name,
    [Parameter(Mandatory)][string]$Program,
    [string[]]$CommandArguments = @()
)
$ErrorActionPreference = 'Stop'
# A nonzero native exit is handled explicitly after Tee-Object finishes.
$PSNativeCommandUseErrorActionPreference = $false
$dir = Join-Path $env:RUNNER_TEMP 'quietmark-diagnostics'
New-Item -ItemType Directory -Force $dir | Out-Null
$log = Join-Path $dir "$Name.log"
$global:LASTEXITCODE = $null
& $Program @CommandArguments 2>&1 | Tee-Object -FilePath $log
$code = $LASTEXITCODE
if ($null -eq $code) { throw "No native exit code was returned by $Program." }
exit $code
