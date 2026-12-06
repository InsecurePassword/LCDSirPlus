#Requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$WorkDir,
    [Parameter(Mandatory)][string]$OutputRoot
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'Package.Common.ps1')
$component = Join-Path (Split-Path $PSScriptRoot -Parent) 'components/lcdsirplus_thermal'
$work = Assert-SafeLocalDirectory -Path $WorkDir
$output = Assert-SafeLocalDirectory -Path $OutputRoot
$thermal = Join-Path $output 'thermal'
if (Test-Path -LiteralPath $thermal) { throw 'Thermal output already exists' }

$builds = @(foreach ($label in 'thermal-a', 'thermal-b') {
    $stage = Join-Path $work $label
    if (Test-Path -LiteralPath $stage) { throw "Thermal build directory already exists: $stage" }
    [void][IO.Directory]::CreateDirectory($stage)
    foreach ($file in 'LCDSirPlus.Thermal.csproj', 'Program.cs', 'Startup.cs', 'packages.lock.json') {
        [IO.File]::Copy((Join-Path $component $file), (Join-Path $stage $file))
    }
    $bin = Join-Path $stage 'out'
    & dotnet build (Join-Path $stage 'LCDSirPlus.Thermal.csproj') -c Release -o $bin -m:1 `
        --packages (Join-Path $work 'thermal-packages') `
        --source https://api.nuget.org/v3/index.json -p:RestoreLockedMode=true -p:UseSharedCompilation=false `
        "-p:PathMap=$stage=/_/thermal" -warnaserror | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "Thermal build failed: $label" }
    [IO.File]::Copy((Join-Path $component 'THIRD_PARTY.txt'), (Join-Path $bin 'THIRD_PARTY.txt'))
    $bin
})

$members = @(Get-ThermalPayloadMembers)
foreach ($bin in $builds) {
    $names = @(Get-SafeTreeFiles $bin | ForEach-Object { 'thermal/' + (Get-RelativePackagePath -Root $bin -Path $_.FullName) })
    if (@(Compare-Object $members $names -CaseSensitive).Count) { throw 'Unexpected thermal payload inventory' }
}
foreach ($member in $members) {
    $name = [IO.Path]::GetFileName($member)
    if ((Get-FileHash -LiteralPath (Join-Path $builds[0] $name)).Hash -cne
        (Get-FileHash -LiteralPath (Join-Path $builds[1] $name)).Hash) {
        throw "Thermal builds differ: $name"
    }
}
[void][IO.Directory]::CreateDirectory($thermal)
foreach ($member in $members) {
    $name = [IO.Path]::GetFileName($member)
    [IO.File]::Copy((Join-Path $builds[0] $name), (Join-Path $thermal $name))
}
Write-Host 'Thermal collector: two locked builds match'
