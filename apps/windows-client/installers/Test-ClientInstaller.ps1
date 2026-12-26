[CmdletBinding()]
param([Parameter(Mandatory)][string]$InstallerPath)
$ErrorActionPreference = 'Stop'
$path = (Resolve-Path -LiteralPath $InstallerPath).Path
$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $installer.OpenDatabase($path, 0)
$view = $database.OpenView("SELECT ``Property``, ``Value`` FROM ``Property``")
$view.Execute()
$properties = @{}
while ($row = $view.Fetch()) { $properties[$row.StringData(1)] = $row.StringData(2) }
$view.Close()
if ($properties['ProductName'] -ne 'VV远程' -or $properties['Manufacturer'] -ne 'VV远程') {
    throw "Expected the VV远程 installer: $path"
}
$expectedVersion = (Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\rust-client\vvyc-version.txt') -Raw).Trim()
if ($properties['ProductVersion'] -ne $expectedVersion) {
    throw "Expected VV远程 version $expectedVersion, found $($properties['ProductVersion'])."
}

$view = $database.OpenView('SELECT `FileName` FROM `File`')
$view.Execute()
$files = @()
while ($record = $view.Fetch()) { $files += ($record.StringData(1) -split '\|')[-1] }
$view.Close()
foreach ($file in @(
    'vvyc.exe', 'vvyc-stream.exe', 'vvyc-cli.exe', 'vvyc-host.exe', 'vvyc-host-cli.exe',
    'vvyc-agent.exe', 'vvyc-direct.exe', 'vvyc-web-host.exe', 'vvyc-stream-host.exe',
    'vvyc-stream-service.exe', 'vvyc-dxgi-sdr.exe', 'ffmpeg.exe', 'LICENSE-vvyc.md',
    'MttVDD.inf', 'MttVDD.dll', 'MttVDD.cat', 'vdd_settings.xml'
)) {
    if ($file -notin $files) { throw "Client MSI is missing $file." }
}

$view = $database.OpenView('SELECT `Action`, `Type` FROM `CustomAction`')
$view.Execute()
$actions = @{}
while ($row = $view.Fetch()) { $actions[$row.StringData(1)] = [int]$row.StringData(2) }
$view.Close()
foreach ($action in 'InstallBundledVirtualDisplay', 'RollbackBundledVirtualDisplay', 'CommitBundledVirtualDisplay', 'RemoveOwnedVirtualDisplay') {
    if (-not $actions.ContainsKey($action)) { throw "Client MSI is missing custom action $action." }
}

$fwTable = $null
foreach ($candidate in 'Wix6FirewallException', 'Wix5FirewallException', 'Wix4FirewallException', 'WixFirewallException') {
    $checkView = $database.OpenView(('SELECT `Name` FROM `_Tables` WHERE `Name`=''{0}''' -f $candidate))
    $checkView.Execute()
    if ($checkView.Fetch()) { $fwTable = $candidate }
    $checkView.Close()
    if ($fwTable) { break }
}
if (-not $fwTable) {
    throw 'Client MSI is missing WixFirewallException table for inbound firewall rules.'
}

$fwView = $database.OpenView(('SELECT `Name`, `Program`, `Port`, `Protocol` FROM `{0}`' -f $fwTable))
$fwView.Execute()
$rules = @()
while ($row = $fwView.Fetch()) {
    $rules += [pscustomobject]@{
        Name = $row.StringData(1)
        Program = $row.StringData(2)
        Port = $row.StringData(3)
        Protocol = $row.StringData(4)
    }
}
$fwView.Close()
$requiredRules = @(
    @{ Name = 'VV远程 native file transfer'; Program = 'vvyc.exe'; Port = '58012-58013'; Protocol = '6' }
    @{ Name = 'VV远程 client discovery'; Program = 'vvyc.exe'; Port = ''; Protocol = '17' }
    @{ Name = 'VV远程 stream player'; Program = 'vvyc-stream.exe'; Port = ''; Protocol = '17' }
)
foreach ($required in $requiredRules) {
    $matched = @($rules | Where-Object {
        $_.Name -eq $required.Name -and
        $_.Program -like ('*' + $required.Program) -and
        $_.Port -eq $required.Port -and
        $_.Protocol -eq $required.Protocol
    })
    if ($matched.Count -lt 1) {
        throw "Client MSI is missing inbound firewall rule '$($required.Name)' for $($required.Program) port '$($required.Port)'."
    }
}
$sequenceView = $database.OpenView('SELECT `Action`, `Sequence` FROM `InstallExecuteSequence`')
$sequenceView.Execute()
$sequence = @{}
while ($row = $sequenceView.Fetch()) { $sequence[$row.StringData(1)] = [int]$row.StringData(2) }
$sequenceView.Close()
foreach ($action in 'CreateFolders', 'SecureClientInstallFolder', 'InstallFiles') {
    if (-not $sequence.ContainsKey($action)) { throw "Client MSI is missing execute action $action." }
}
if (-not ($sequence['CreateFolders'] -lt $sequence['SecureClientInstallFolder'] -and $sequence['SecureClientInstallFolder'] -lt $sequence['InstallFiles'])) {
    throw 'SecureClientInstallFolder must run after CreateFolders and before InstallFiles.'
}
$folderView = $database.OpenView('SELECT `Directory_` FROM `CreateFolder`')
$folderView.Execute()
$createFolders = @()
while ($row = $folderView.Fetch()) { $createFolders += $row.StringData(1) }
$folderView.Close()
if ('INSTALLFOLDER' -notin $createFolders) {
    throw 'Client MSI must create INSTALLFOLDER before SecureClientInstallFolder runs icacls.'
}
$serviceView = $database.OpenView('SELECT `Name`, `DisplayName` FROM `ServiceInstall`')
$serviceView.Execute()
$services = @()
while ($row = $serviceView.Fetch()) {
    $services += [pscustomobject]@{ Name = $row.StringData(1); DisplayName = $row.StringData(2) }
}
$serviceView.Close()
if (@($services | Where-Object { $_.Name -eq 'vvyc-host' -and $_.DisplayName -eq 'VV远程 Streaming Service' }).Count -ne 1) {
    throw 'Client MSI does not install the vvyc-host streaming service.'
}
Write-Output 'PASS client files, inbound firewall rules, install folder creation, and streaming service.'
