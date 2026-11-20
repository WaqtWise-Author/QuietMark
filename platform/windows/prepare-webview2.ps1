# Stage the official, signed Evergreen bootstrapper for the NSIS template.
$ErrorActionPreference = 'Stop'
$directory = Join-Path $PSScriptRoot '.webview2'
$bootstrapper = Join-Path $directory 'MicrosoftEdgeWebview2Setup.exe'
New-Item -ItemType Directory -Path $directory -Force | Out-Null

function Test-MicrosoftSignature([string]$Path) {
    $signature = Get-AuthenticodeSignature -LiteralPath $Path
    return ($signature.Status -eq 'Valid' -and
        $null -ne $signature.SignerCertificate -and
        $signature.SignerCertificate.GetNameInfo(
            [System.Security.Cryptography.X509Certificates.X509NameType]::SimpleName,
            $false) -eq 'Microsoft Corporation')
}

# Use a fresh download on each build. Never embed an unsigned or invalid binary.
$temporary = Join-Path $directory ('bootstrapper-' + [guid]::NewGuid().ToString('N') + '.exe')
try {
    Invoke-WebRequest -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' `
        -OutFile $temporary -TimeoutSec 120
    if (-not (Test-MicrosoftSignature $temporary)) {
        throw 'WebView2 bootstrapper is not signed by a trusted Microsoft Corporation publisher.'
    }
    Move-Item -LiteralPath $temporary -Destination $bootstrapper -Force
    Write-Host "Verified Microsoft WebView2 bootstrapper: $bootstrapper"
} finally {
    if (Test-Path -LiteralPath $temporary) {
        Remove-Item -LiteralPath $temporary -Force
    }
}
