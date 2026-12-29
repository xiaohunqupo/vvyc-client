[CmdletBinding()]
param(
    [ValidateSet('Debug', 'Release')]
    [string]$Configuration = 'Release',
    [ValidateSet('win-x64', 'win-arm64', 'win-x86')]
    [string]$Runtime = 'win-x64',
    [string]$OutputDirectory,
    [switch]$SkipArchive,
    [switch]$ClientOnly
)

$ErrorActionPreference = 'Stop'
$clientRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$repoRoot = [IO.Path]::GetFullPath((Join-Path $clientRoot '..\..'))
if (!$OutputDirectory) {
    $OutputDirectory = Join-Path $repoRoot "artifacts\windows-client\$Runtime"
}
$resolvedOutput = [IO.Path]::GetFullPath($OutputDirectory)
$resolvedRepo = $repoRoot.TrimEnd('\') + '\'
if (!$resolvedOutput.StartsWith($resolvedRepo, [StringComparison]::OrdinalIgnoreCase)) {
    throw "Output directory must remain inside the PiuLink repository: $resolvedOutput"
}

$rustTarget = switch ($Runtime) {
    'win-x64' { 'x86_64-pc-windows-msvc' }
    'win-arm64' { 'aarch64-pc-windows-msvc' }
    'win-x86' { 'i686-pc-windows-msvc' }
}
$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
if (!$cargo) { $cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
$rustStage = if (-not [string]::IsNullOrWhiteSpace($env:PIULINK_RUST_CACHE_ROOT)) {
    Join-Path $env:PIULINK_RUST_CACHE_ROOT 'windows-client'
} elseif (-not [string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR)) {
    $env:CARGO_TARGET_DIR
} else {
    Join-Path $repoRoot 'artifacts\windows-rust-shell-target'
}
$controller = Join-Path $clientRoot 'rust-client'
$player = Join-Path $repoRoot 'engines\rust\integration\windows-player'
$artifacts = [ordered]@{
    'piulink-windows-client.exe' = 'vvyc.exe'
    'piulink.exe' = 'vvyc-cli.exe'
    'piulink-stream-rust.exe' = 'vvyc-stream.exe'
}
$stagedNames = @($artifacts.Values | ForEach-Object { $_.ToLowerInvariant() })
if (($stagedNames | Select-Object -Unique).Count -ne $stagedNames.Count) {
    throw "Packaged client filenames must be unique on Windows, including letter case."
}
$cargoProfile = $Configuration.ToLowerInvariant()
foreach ($project in $controller, $player) {
    $manifest = Join-Path $project 'Cargo.toml'
    $cargoArguments = @('--config', "target.$rustTarget.rustflags=['-C','target-feature=+crt-static']",
                        'build', '--locked', '--manifest-path', $manifest, '--target', $rustTarget,
                        '--target-dir', $rustStage)
    if ($Configuration -eq 'Release') { $cargoArguments += '--release' }
    & $cargo @cargoArguments
    if ($LASTEXITCODE) { throw "PiuLink Rust build failed for $manifest (exit code $LASTEXITCODE)." }
}

if (Test-Path -LiteralPath $resolvedOutput) {
    for ($node = $resolvedOutput; $node.StartsWith($resolvedRepo, [StringComparison]::OrdinalIgnoreCase); $node = [IO.Path]::GetDirectoryName($node)) {
        if ((Get-Item -LiteralPath $node -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "The client output contains a redirected path: $node"
        }
    }
    Remove-Item -LiteralPath $resolvedOutput -Recurse -Force
}
New-Item -ItemType Directory -Path $resolvedOutput | Out-Null
foreach ($artifact in $artifacts.GetEnumerator()) {
    $built = Join-Path $rustStage "$rustTarget\$cargoProfile\$($artifact.Key)"
    $dest = Join-Path $resolvedOutput $artifact.Value
    Copy-Item -LiteralPath $built -Destination $dest
    $fileVersion = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($dest).FileVersion
    if ([string]::IsNullOrWhiteSpace($fileVersion) -or $fileVersion -eq '0.0.0.0') {
        Write-Warning "Built executable $($artifact.Value) has empty or 0.0.0.0 FileVersion ('$fileVersion'). Ensure rc.exe is available so Windows VERSIONINFO is embedded."
    }
}
Copy-Item -LiteralPath (Join-Path $repoRoot 'assets\brand\exports\windows\vv-remote.ico') `
    -Destination (Join-Path $resolvedOutput 'vv-remote.ico')
Copy-Item -LiteralPath (Join-Path $repoRoot 'LICENSE.md') -Destination $resolvedOutput
Copy-Item -LiteralPath (Join-Path $repoRoot 'LICENSE-vvyc.md') -Destination $resolvedOutput

function Copy-HostCodecs {
    param([Parameter(Mandatory)][string]$CodecDir)

    $cache = Join-Path $repoRoot 'artifacts\windows-codecs'
    $official = Join-Path ${env:ProgramFiles} 'ATIPiu Labs\PiuLink Host\engine\codecs'
    if (!(Test-Path -LiteralPath (Join-Path $cache 'ffmpeg.exe') -PathType Leaf)) {
        if (!(Test-Path -LiteralPath (Join-Path $official 'ffmpeg.exe') -PathType Leaf)) {
            throw "Host codec payload is missing ffmpeg.exe. Place the built codec runtime in $cache."
        }
        New-Item -ItemType Directory -Path $cache -Force | Out-Null
        Get-ChildItem -LiteralPath $official -Force |
            Where-Object { $_.Name -notin @('piulink-dxgi-sdr.exe', 'vvyc-dxgi-sdr.exe') } |
            ForEach-Object {
                Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $cache $_.Name) -Recurse -Force
            }
    }
    foreach ($required in @('ffmpeg.exe', 'opus.dll', 'libx264-164.dll', 'vendor\ffmpeg-vendor.exe')) {
        if (!(Test-Path -LiteralPath (Join-Path $cache $required) -PathType Leaf)) {
            throw "Host codec payload is missing $required in $cache."
        }
    }
    New-Item -ItemType Directory -Path $CodecDir -Force | Out-Null
    Get-ChildItem -LiteralPath $cache -Force | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $CodecDir $_.Name) -Recurse -Force
    }
}

if (!$ClientOnly) {
    $hostStage = Join-Path $repoRoot 'apps\windows-host\installers\staging\vvyc.Host.Rust'
    $hostExe = Join-Path $hostStage 'vvyc-host.exe'
    $engineExe = Join-Path $hostStage 'engine\vvyc-stream-host.exe'
    if (!(Test-Path -LiteralPath $hostExe -PathType Leaf) -or !(Test-Path -LiteralPath $engineExe -PathType Leaf)) {
        $stageScript = Join-Path $repoRoot 'apps\windows-host\installers\Stage-RustHost.ps1'
        $hostTarget = Join-Path $repoRoot 'artifacts\windows-host-rename-target'
        $stageArgs = @{
            Profile = $Configuration.ToLowerInvariant()
            OutputDir = $hostStage
        }
        if (Test-Path -LiteralPath $hostTarget -PathType Container) {
            $stageArgs.TargetDir = $hostTarget
        }
        & $stageScript @stageArgs
        if (!(Test-Path -LiteralPath $hostExe -PathType Leaf)) {
            throw "Host staging did not produce vvyc-host.exe: $hostStage"
        }
    }
    $engineDir = Join-Path $hostStage 'engine'
    $codecDir = Join-Path $engineDir 'codecs'
    New-Item -ItemType Directory -Path $codecDir -Force | Out-Null
    Copy-HostCodecs -CodecDir $codecDir
    foreach ($name in 'vvyc-stream-host.exe', 'vvyc-stream-service.exe') {
        $rootFile = Join-Path $hostStage $name
        if (Test-Path -LiteralPath $rootFile -PathType Leaf) {
            Move-Item -LiteralPath $rootFile -Destination (Join-Path $engineDir $name) -Force
        }
    }
    $dxgiRoot = Join-Path $hostStage 'vvyc-dxgi-sdr.exe'
    if (Test-Path -LiteralPath $dxgiRoot -PathType Leaf) {
        Move-Item -LiteralPath $dxgiRoot -Destination (Join-Path $codecDir 'vvyc-dxgi-sdr.exe') -Force
    }
    if (!(Test-Path -LiteralPath $engineExe -PathType Leaf)) {
        throw "Host staging did not produce engine\vvyc-stream-host.exe: $hostStage"
    }
    $marker = Join-Path $engineDir 'piulink-device-access.required'
    if (!(Test-Path -LiteralPath $marker -PathType Leaf)) {
        New-Item -ItemType File -Path $marker | Out-Null
    }
    Get-ChildItem -LiteralPath $hostStage -Force | Where-Object { $_.Name -ne 'manifest.json' } | ForEach-Object {
        $destination = Join-Path $resolvedOutput $_.Name
        if ($_.PSIsContainer) {
            Copy-Item -LiteralPath $_.FullName -Destination $destination -Recurse -Force
        } elseif (!(Test-Path -LiteralPath $destination)) {
            Copy-Item -LiteralPath $_.FullName -Destination $destination
        }
    }

    $serverRoot = [IO.Path]::GetFullPath((Join-Path $repoRoot '..\vvyc-server'))
    $serverManifest = Join-Path $serverRoot 'Cargo.toml'
    if (!(Test-Path -LiteralPath $serverManifest -PathType Leaf)) {
        throw "vvyc-agent sources were not found: $serverManifest"
    }
    $agentTarget = Join-Path $serverRoot 'target'
    $previousTarget = $env:CARGO_TARGET_DIR
    $env:CARGO_TARGET_DIR = $agentTarget
    try {
        $agentArgs = @('build', '--locked', '--manifest-path', $serverManifest, '--bin', 'vvyc-agent', '--target', $rustTarget)
        if ($Configuration -eq 'Release') { $agentArgs += '--release' }
        & $cargo @agentArgs
        if ($LASTEXITCODE) { throw "vvyc-agent build failed (exit code $LASTEXITCODE)." }
    } finally {
        if ($null -eq $previousTarget) { Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue }
        else { $env:CARGO_TARGET_DIR = $previousTarget }
    }
    $agentBuilt = Join-Path $agentTarget "$rustTarget\$cargoProfile\vvyc-agent.exe"
    if (!(Test-Path -LiteralPath $agentBuilt -PathType Leaf)) {
        throw "vvyc-agent.exe was not produced: $agentBuilt"
    }
    Copy-Item -LiteralPath $agentBuilt -Destination (Join-Path $resolvedOutput 'vvyc-agent.exe') -Force
}

function Resolve-VirtualDisplayPackage {
    $preferred = Join-Path $repoRoot 'artifacts\PiuLinkDisplay-signed-x64'
    if (Test-Path -LiteralPath (Join-Path $preferred 'MttVDD.inf') -PathType Leaf) {
        return $preferred
    }
    $storeRoot = Join-Path $env:SystemRoot 'System32\DriverStore\FileRepository'
    $store = Get-ChildItem -LiteralPath $storeRoot -Directory -Filter 'mttvdd.inf_amd64_*' -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if ($store -and (Test-Path -LiteralPath (Join-Path $store.FullName 'MttVDD.inf') -PathType Leaf)) {
        return $store.FullName
    }
    throw 'Virtual display driver package was not found. Place MttVDD.inf, MttVDD.dll, MttVDD.cat and vdd_settings.xml in artifacts\PiuLinkDisplay-signed-x64.'
}

$displaySource = Resolve-VirtualDisplayPackage
$displayDest = Join-Path $resolvedOutput 'drivers\display'
New-Item -ItemType Directory -Path $displayDest -Force | Out-Null
foreach ($name in 'MttVDD.inf', 'MttVDD.dll', 'MttVDD.cat') {
    $sourceFile = Get-ChildItem -LiteralPath $displaySource -File | Where-Object { $_.Name -ieq $name } | Select-Object -First 1
    if (!$sourceFile) { throw "Virtual display package is missing $name." }
    Copy-Item -LiteralPath $sourceFile.FullName -Destination (Join-Path $displayDest $name) -Force
}
$settingsSource = @(
    (Join-Path $displaySource 'vdd_settings.xml'),
    'C:\VirtualDisplayDriver\vdd_settings.xml'
) | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
if (!$settingsSource) { throw 'Virtual display package is missing vdd_settings.xml.' }
Copy-Item -LiteralPath $settingsSource -Destination (Join-Path $displayDest 'vdd_settings.xml') -Force
Copy-Item -LiteralPath (Join-Path $repoRoot 'apps\windows-host\display-driver\Virtual-Display-Driver-MIT.txt') `
    -Destination (Join-Path $displayDest 'Virtual-Display-Driver-MIT.txt') -Force

$clientVersion = (Get-Content -LiteralPath (Join-Path $controller 'vvyc-version.txt') -Raw).Trim()
& (Join-Path $PSScriptRoot 'Stamp-VvycFileInfo.ps1') -Root $resolvedOutput -Version $clientVersion

Write-Output "PiuLink Rust Client $Configuration build published to $resolvedOutput"

if (!$SkipArchive) {
    $archivePath = Join-Path (Split-Path -Parent $resolvedOutput) "vvyc-$clientVersion-$Runtime.zip"
    Compress-Archive -Path (Join-Path $resolvedOutput '*') -DestinationPath $archivePath -CompressionLevel Optimal -Force
    Write-Output "Portable archive created at $archivePath"
}
