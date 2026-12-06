#Requires -Version 7.0
[CmdletBinding()]
param([switch]$VerifyOnly)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'Package.Common.ps1')
$manifest = Get-PawnIOManifest
$repo = Split-Path $PSScriptRoot -Parent
$cache = Join-Path $repo "third_party/PawnIO/cache/$($manifest.version)"
$installer = Join-Path $cache $manifest.file
if (-not $VerifyOnly -and -not (Test-Path -LiteralPath $installer)) {
    Assert-SafeLocalDirectory -Path $cache -AllowMissing | Out-Null
    [void][IO.Directory]::CreateDirectory($cache)
    $temporary = Join-Path $cache ([guid]::NewGuid().ToString('N') + '.exe')
    try {
        Invoke-WebRequest -Uri $manifest.url -OutFile $temporary -TimeoutSec 60 -SslProtocol Tls12,Tls13
        Assert-PawnIOInstaller $temporary
        [IO.File]::Move($temporary, $installer)
    } finally {
        if ([IO.File]::Exists($temporary)) { [IO.File]::Delete($temporary) }
    }
}
Assert-PawnIOInstaller $installer
Write-Host "Verified PawnIO $($manifest.version): $installer"
