param([string]$PayloadDirectory)
$ErrorActionPreference = 'Stop'
if (!$PayloadDirectory) { throw 'Supply the signed share payload directory.' }
$target = Join-Path $env:ProgramFiles 'VVRemote\VVRemote Host'
New-Item -ItemType Directory -Force $target | Out-Null
if (!(Test-Path -LiteralPath (Join-Path $target 'ShareTarget\vvyc-share-target.exe'))) {
    throw 'Install the ShareTarget payload alongside VVRemote Host first (requires administrator rights).'
}
Add-AppxPackage -Path (Join-Path ([IO.Path]::GetFullPath($PayloadDirectory)) 'PiuLink.Share.msix') -ExternalLocation $target
Get-AppxPackage -Name VVRemote.Share | Select-Object Name,Version,Status
