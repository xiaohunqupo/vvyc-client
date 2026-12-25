#Requires -Version 7.2
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('Baseline', 'Upgraded', 'Rebooted')][string]$Phase,
    [Parameter(Mandatory)][string]$StatePath,
    [string]$SuiteCheckDirectory,
    [ValidateRange(1, 65535)][int]$ServerInfoPort = 47989
)
$ErrorActionPreference = 'Stop'
$stateFile = [IO.Path]::GetFullPath($StatePath)
$programRoot = Join-Path $env:ProgramFiles 'vvyc'
$rustProfile = Join-Path $env:LOCALAPPDATA 'vvyc/RustHost'
$qtSettings = 'HKCU:/Software/Moonlight Game Streaming Project/Moonlight'

function Get-JsonDigest($Value) {
    $json = ConvertTo-Json -InputObject $Value -Depth 10 -Compress
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($json)))
}

function Get-ExecutableDigests($HostRoot, $ClientRoot) {
    $paths = [ordered]@{
        RustHost = (Join-Path $HostRoot 'engine/vvyc-stream-host.exe')
        RustService = (Join-Path $HostRoot 'engine/vvyc-stream-service.exe')
        CaptureHelper = (Join-Path $HostRoot 'engine/codecs/vvyc-dxgi-sdr.exe')
    }
    if (Test-Path -LiteralPath (Join-Path $ClientRoot 'vvyc-stream.exe') -PathType Leaf) {
        $paths.NativeController = Join-Path $ClientRoot 'vvyc.exe'
        $paths.NativeReceiver = Join-Path $ClientRoot 'vvyc-stream.exe'
        $paths.NativeClientCli = Join-Path $ClientRoot 'vvyc-cli.exe'
    } else {
        $paths.QtReceiver = Join-Path $ClientRoot 'moonlight-qt/PiuLink-Stream.exe'
    }
    $digests = [ordered]@{}
    foreach ($item in $paths.GetEnumerator()) {
        $digests[$item.Key] = (Get-FileHash -LiteralPath $item.Value).Hash
    }
    $digests
}

function Get-InstalledProducts {
    $keys = @(
        'HKLM:/Software/Microsoft/Windows/CurrentVersion/Uninstall/*',
        'HKLM:/Software/WOW6432Node/Microsoft/Windows/CurrentVersion/Uninstall/*'
    )
    $matches = @(Get-ItemProperty $keys -ErrorAction SilentlyContinue)
    $products = [ordered]@{}
    $bundle = @($matches | Where-Object {
        $_.DisplayName -eq 'VV远程' -and $_.BundleUpgradeCode -contains '{A7C4E2B1-6D90-4F38-9C15-2E8B7A4D6F01}'
    })
    $host = @($matches | Where-Object { $_.DisplayName -eq 'vvyc Host' })
    $client = @($matches | Where-Object {
        ($_.DisplayName -eq 'VV远程' -and $_.Publisher -eq 'VV远程' -and -not $_.BundleUpgradeCode) -or
        $_.DisplayName -eq 'vvyc Client'
    })
    foreach ($pair in @(
        @{ Name = 'VV远程'; Entries = $bundle }
        @{ Name = 'vvyc Host'; Entries = $host }
        @{ Name = 'VV远程 Client'; Entries = $client }
    )) {
        if ($pair.Entries.Count -ne 1) { throw "Expected one installed $($pair.Name) entry, found $($pair.Entries.Count)." }
        $products[$pair.Name] = $pair.Entries[0].DisplayVersion
    }
    $products
}

function Get-PairingFingerprints {
    $result = [ordered]@{}
    foreach ($name in 'state.json', 'host.pem', 'host-key.pem', 'apps.json') {
        $result[$name] = (Get-FileHash -LiteralPath (Join-Path $rustProfile $name)).Hash
    }
    # The Rust Host can use built-in defaults. A machine used only as a Host
    # may also have no saved Windows Client identity or destinations yet.
    $config = Join-Path $rustProfile 'host.conf'
    $result['host.conf'] = if (Test-Path -LiteralPath $config) { (Get-FileHash -LiteralPath $config).Hash }
    if (Test-Path -LiteralPath $qtSettings) {
        $settings = Get-Item -LiteralPath $qtSettings
        $client = [ordered]@{ certificate = $settings.GetValue('certificate'); key = $settings.GetValue('key') }
        if ([bool]$client.certificate -ne [bool]$client.key) { throw 'Incomplete Windows client identity.' }
        foreach ($entry in @(Get-ChildItem -LiteralPath "$qtSettings/hosts" -ErrorAction SilentlyContinue | Sort-Object PSChildName)) {
            $values = [ordered]@{}
            foreach ($item in ($entry.GetValueNames() | Sort-Object)) { $values[$item] = $entry.GetValue($item) }
            $client[$entry.PSChildName] = $values
        }
        $result.QtPairings = Get-JsonDigest $client
    } else { $result.QtPairings = $null }
    $hostsFile = "$env:LOCALAPPDATA/vvyc/Client/hosts.json"
    # First launch materializes an empty list on a Host-only installation.
    $result.SavedHosts = $null
    if (Test-Path -LiteralPath $hostsFile) {
        $contents = Get-Content -LiteralPath $hostsFile -Raw
        if ($contents -notmatch '^\s*\[\s*\]\s*$') { $result.SavedHosts = (Get-FileHash -LiteralPath $hostsFile).Hash }
    }
    $result
}

function Get-LocalState {
    [xml]$info = (Invoke-WebRequest -Uri "http://127.0.0.1:$ServerInfoPort/serverinfo" -TimeoutSec 5).Content
    if ($info.root.state -ne 'SUNSHINE_SERVER_FREE' -or $info.root.currentgame -ne '0') { throw 'Host is not idle.' }
    if (Test-Path -LiteralPath "$env:LOCALAPPDATA/vvyc/DisplayRecovery/transaction.json") {
        throw 'A display recovery transaction is still pending.'
    }
    if (Get-Service -Name SunshineService -ErrorAction SilentlyContinue) { throw 'SunshineService is still registered.' }
    $hostRoot = Join-Path $programRoot 'vvyc Host'
    $clientRoot = Join-Path $programRoot 'vvyc Client'
    $engineRoot = Join-Path $hostRoot 'engine'
    $legacyFiles = 'sunshine.exe', 'PiuLink.Engine.exe', 'piulink_nvenc_rate.dll',
        'tools/sunshinesvc.exe', 'tools/PiuLink.Engine.Service.exe'
    foreach ($name in $legacyFiles) {
        if (Test-Path -LiteralPath (Join-Path $engineRoot $name)) { throw "Legacy engine file still installed: $name." }
    }
    $service = Get-CimInstance Win32_Service -Filter "Name='vvyc-host'"
    if ($null -eq $service -or $service.State -ne 'Running' -or $service.StartMode -ne 'Auto') {
        throw 'The Rust service must be running with automatic startup.'
    }
    $worker = @(Get-CimInstance Win32_Process -Filter "Name='vvyc-stream-host.exe'" |
        Where-Object { $_.ExecutablePath -eq (Join-Path $hostRoot 'engine/vvyc-stream-host.exe') })
    if ($worker.Count -ne 1 -or $worker[0].ParentProcessId -ne $service.ProcessId) {
        throw 'Expected one installed worker started by the Rust service.'
    }
    $boot = (Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToUniversalTime()
    $id = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $machine = (Get-ItemProperty -LiteralPath 'HKLM:/Software/Microsoft/Cryptography' -Name MachineGuid).MachineGuid
    [ordered]@{
        ComputerUser = Get-JsonDigest @($machine, $id)
        Boot = $boot.ToString('o')
        BootUtcTicks = $boot.Ticks
        Products = Get-InstalledProducts
        Executables = Get-ExecutableDigests $hostRoot $clientRoot
        Fingerprints = Get-PairingFingerprints
        PairedDevices = (Get-Content -Raw -LiteralPath (Join-Path $rustProfile 'state.json') | ConvertFrom-Json).root.named_devices.Count
    }
}

function Confirm-Matches($Actual, $Expected, $Label) {
    foreach ($key in $Expected.Keys) {
        if ($Actual[$key] -cne $Expected[$key]) { throw "$Label mismatch for $key." }
    }
}

function ConvertTo-ProductVersion([string]$Value) {
    $version = [version]$Value
    # MSI displays three components for products whose file version ends in zero.
    [version]::new($version.Major, $version.Minor, $version.Build, [Math]::Max(0, $version.Revision))
}

$snapshot = Get-LocalState
if ($Phase -eq 'Baseline') {
    if (Test-Path -LiteralPath $stateFile) { throw 'Select a new baseline state file.' }
    if (!$SuiteCheckDirectory) { throw 'Baseline needs the output directory from Test-WindowsSuite.ps1.' }
    $layout = (Resolve-Path -LiteralPath $SuiteCheckDirectory).Path
    [xml]$manifest = Get-Content -Raw -LiteralPath (Join-Path $layout 'ba/manifest.xml')
    [xml]$bundlePackages = Get-Content -Raw -LiteralPath (Join-Path $layout 'ba/BootstrapperApplicationData.xml')
    $suite = $manifest.SelectSingleNode("//*[local-name()='Registration']").Version
    $hostRoot = Join-Path $layout 'bundle-Host/PFiles64/vvyc/vvyc Host'
    $clientRoot = Join-Path $layout 'bundle-Client/PFiles64/vvyc/Client'
    $expectedProducts = [ordered]@{
        'VV远程' = $suite
        'vvyc Host' = $bundlePackages.SelectSingleNode("//*[local-name()='WixPackageProperties' and @Package='Host']").Version
        'VV远程 Client' = $bundlePackages.SelectSingleNode("//*[local-name()='WixPackageProperties' and @Package='Client']").Version
    }
    if ([version]$expectedProducts['VV远程'] -le [version]$snapshot.Products['VV远程']) {
        throw 'The candidate suite does not upgrade the installed suite.'
    }
    $evidence = [ordered]@{
        Schema = 1
        Baseline = $snapshot
        ExpectedProducts = $expectedProducts
        ExpectedExecutables = Get-ExecutableDigests $hostRoot $clientRoot
    }
} else {
    $evidence = Get-Content -Raw -LiteralPath $stateFile | ConvertFrom-Json -AsHashtable
    if ($evidence.Schema -ne 1 -or $evidence.Baseline.ComputerUser -ne $snapshot.ComputerUser) {
        throw 'The baseline belongs to a different machine, Windows account or schema.'
    }
    if ([version]$evidence.ExpectedProducts['VV远程'] -le [version]$evidence.Baseline.Products['VV远程']) {
        throw 'The recorded candidate does not upgrade the baseline suite.'
    }
    foreach ($key in $evidence.ExpectedProducts.Keys) {
        $actual = $snapshot.Products[$key]
        $expected = $evidence.ExpectedProducts[$key]
        if ((ConvertTo-ProductVersion $actual) -ne (ConvertTo-ProductVersion $expected)) {
            throw "Installed version mismatch for $key. Expected $expected, observed $actual."
        }
    }
    Confirm-Matches $snapshot.Executables $evidence.ExpectedExecutables 'Installed executable'
    Confirm-Matches $snapshot.Fingerprints $evidence.Baseline.Fingerprints 'Pairing or profile fingerprint'
    if ($snapshot.PairedDevices -ne $evidence.Baseline.PairedDevices) { throw 'The pairing count changed.' }
    if ($Phase -eq 'Rebooted') {
        if (!$evidence.Upgraded.BootUtcTicks -or $snapshot.BootUtcTicks -le $evidence.Upgraded.BootUtcTicks) {
            throw 'Capture the installed upgrade phase and then verify after a new Windows boot.'
        }
    } elseif ($evidence.Upgraded) {
        throw 'This evidence already contains a successful upgrade phase.'
    }
    $evidence[$Phase] = $snapshot
}

$temporary = Join-Path (Split-Path $stateFile -Parent) ('.upgrade-' + [guid]::NewGuid() + '.tmp')
try {
    $evidence | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $temporary -Encoding utf8
    [IO.File]::Move($temporary, $stateFile, $Phase -ne 'Baseline')
} finally {
    if (Test-Path -LiteralPath $temporary) { Remove-Item -LiteralPath $temporary }
}

[pscustomobject]@{
    Phase = $Phase
    InstalledSuite = $snapshot.Products['VV远程']
    CandidateSuite = $evidence.ExpectedProducts['VV远程']
    PairedDevices = $snapshot.PairedDevices
    WindowsBoot = $snapshot.Boot
    State = $stateFile
} | ConvertTo-Json -Compress
