[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$HostMsi,
    [Parameter(Mandatory)][string]$ClientMsi,
    [version]$SuiteVersion,
    [string]$OutputDirectory,
    [switch]$WithMicrophone,
    [switch]$WithVirtualDisplay
)
$ErrorActionPreference = 'Stop'
$HostMsi = (Resolve-Path -LiteralPath $HostMsi).Path
$ClientMsi = (Resolve-Path -LiteralPath $ClientMsi).Path
$installer = New-Object -ComObject WindowsInstaller.Installer
function Read-Product($file, $expectedName) {
    $db = $installer.OpenDatabase($file, 0)
    $view = $db.OpenView("SELECT ``Property``, ``Value`` FROM ``Property``")
    $null = $view.Execute()
    $properties = @{}
    while ($row = $view.Fetch()) { $properties[$row.StringData(1)] = $row.StringData(2) }
    $null = $view.Close()
    $expectedPublisher = if ($expectedName -eq 'VV远程') { 'VV远程' } else { 'vvyc' }
    if ($properties['ProductName'] -ne $expectedName -or $properties['Manufacturer'] -ne $expectedPublisher) {
        throw "Expected the $expectedName installer: $file"
    }
    return $properties
}
$hostProduct = Read-Product $HostMsi 'vvyc Host'
$hostVersion = [version]$hostProduct['ProductVersion']
$version = if ($SuiteVersion) { $SuiteVersion } else { $hostVersion }
$clientProduct = Read-Product $ClientMsi 'VV远程'
$clientVersion = [version]$clientProduct['ProductVersion']
$rustHost = [int]($hostProduct['PIULINK_RUST_SUNSHINE_COEXISTENCE'] -eq '1')
$standaloneHost = $HostMsi
$standaloneClient = $ClientMsi
$global:LASTEXITCODE = 0
& "$PSScriptRoot/../windows-host/installers/Test-HostInstaller.ps1" -InstallerPath $HostMsi -PublicPreview -WithPreviewMicrophone:$WithMicrophone -WithVirtualDisplay:$WithVirtualDisplay -RequireCli -RequireEngineRuntime:($hostVersion -ge [version]'0.2.182') -RequireVendorCodecs:($version -ge [version]'0.2.226' -or $hostVersion -ge [version]'0.2.226')
if ($LASTEXITCODE) { throw "Test-HostInstaller.ps1 failed with exit code $LASTEXITCODE." }
& "$PSScriptRoot/../windows-client/installers/Test-ClientInstaller.ps1" -InstallerPath $ClientMsi
if ($LASTEXITCODE) { throw "Test-ClientInstaller.ps1 failed with exit code $LASTEXITCODE." }
if (!$OutputDirectory) { $OutputDirectory = Join-Path $PSScriptRoot "../../artifacts/vvyc-Windows-$version" }
$out = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName
$project = Join-Path $PSScriptRoot 'PiuLink.Windows.wixproj'
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$stage = Join-Path $tempRoot ('PiuLink-Suite-' + [guid]::NewGuid())
$null = New-Item -ItemType Directory -Path $stage
try {
    $cache = @()
    $signed = @($HostMsi, $ClientMsi | Get-AuthenticodeSignature | Where-Object Status -ne 'NotSigned')
    if (!$signed.Count -and !$rustHost) {
        $targets = & dotnet msbuild $project -nologo -getProperty:WixTargetsPath
        if ($LASTEXITCODE -or !(Test-Path -LiteralPath $targets)) { throw 'Cannot locate the project WiX SDK.' }
        $media = & "$PSScriptRoot/New-SuiteMedia.ps1" -HostMsi $HostMsi -ClientMsi $ClientMsi -Stage $stage -WixTools (Join-Path (Split-Path $targets) 'net472')
        if ($media) {
            $HostMsi = $media.Host.Msi
            $ClientMsi = $media.Client.Msi
            $cache = @("-p:HostCacheId=$($media.Host.CacheId)", "-p:ClientCacheId=$($media.Client.CacheId)")
        }
    } else {
        Write-Host 'Preserving the original MSI packages and product identities in the bundle.'
    }
    $file = "vvyc-Windows-$version-win-x64.exe"
    $buildOut = Join-Path $stage 'bundle'
    $cmakeGenerator = 'Visual Studio 17 2022'
    $probe = Join-Path $stage 'cmake-probe'
    $null = New-Item -ItemType Directory -Path $probe
    Set-Content -LiteralPath (Join-Path $probe 'CMakeLists.txt') -Value "cmake_minimum_required(VERSION 3.15)`nproject(probe LANGUAGES CXX)`nadd_library(probe SHARED probe.cpp)`n"
    Set-Content -LiteralPath (Join-Path $probe 'probe.cpp') -Value 'int probe(){return 0;}'
    $cmakeExe = @(Get-Command cmake.exe -CommandType Application | Where-Object { $_.Source -notmatch '(?i)mingw|WinLibs' } | Select-Object -ExpandProperty Source -First 1)
    if (!$cmakeExe) { $cmakeExe = @((Get-Command cmake.exe -CommandType Application | Select-Object -First 1).Source) }
    $cmakeExe = $cmakeExe[0]
    & $cmakeExe -S $probe -B (Join-Path $probe 'build-2022') -G 'Visual Studio 17 2022' -A x64 *> $null
    if ($LASTEXITCODE) {
        $cmakeGenerator = 'Visual Studio 18 2026'
        & $cmakeExe -S $probe -B (Join-Path $probe 'build-2026') -G $cmakeGenerator -A x64 *> $null
        if ($LASTEXITCODE) { throw 'Cannot locate a Visual Studio CMake generator for the suite resume library.' }
    }
    & dotnet build $project -c Release -o $buildOut "-p:IntermediateOutputPath=$stage/obj/" "-p:ResumeBuildDir=$stage/native" "-p:CMakeExe=$cmakeExe" "-p:CMakeGenerator=$cmakeGenerator" "-p:SuiteVersion=$version" "-p:HostMsi=$HostMsi" "-p:ClientMsi=$ClientMsi" "-p:RustHost=$rustHost" @cache -p:NuGetAudit=false
    if ($LASTEXITCODE) { throw 'Windows suite build failed.' }
    Copy-Item -LiteralPath (Join-Path $buildOut $file) -Destination (Join-Path $out $file)
    Copy-Item -LiteralPath $standaloneHost -Destination (Join-Path $out "vvyc-host-$hostVersion-win-x64.msi")
    Copy-Item -LiteralPath $standaloneClient -Destination (Join-Path $out "vvyc-client-$clientVersion-win-x64.msi")
} finally {
    $resolved = (Resolve-Path -LiteralPath $stage).Path
    if ((Split-Path $resolved -Parent) -eq $tempRoot.TrimEnd('\') -and (Split-Path $resolved -Leaf) -match '^PiuLink-Suite-[0-9a-f-]{36}$') {
        Remove-Item -LiteralPath $resolved -Recurse -Force -ErrorAction Continue
    }
}
