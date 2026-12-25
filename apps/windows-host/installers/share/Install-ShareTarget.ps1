param([string]$PayloadDirectory)
$ErrorActionPreference = 'Stop'
if (!$PayloadDirectory) { throw 'Supply the signed share payload directory.' }
$target = Join-Path $env:ProgramFiles 'vvyc\vvyc Host'
New-Item -ItemType Directory -Force $target | Out-Null
if (!(Test-Path -LiteralPath (Join-Path $target 'ShareTarget\vvyc-share-target.exe'))) {
    throw 'Install the ShareTarget payload alongside vvyc Host first (requires administrator rights).'
}
Add-AppxPackage -Path (Join-Path ([IO.Path]::GetFullPath($PayloadDirectory)) 'PiuLink.Share.msix') -ExternalLocation $target
Get-AppxPackage -Name vvyc.Share | Select-Object Name,Version,Status
