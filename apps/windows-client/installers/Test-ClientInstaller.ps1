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
if ($properties['ProductName'] -ne 'VVRemote Client' -or $properties['Manufacturer'] -ne 'VVRemote') {
    throw "Expected the VVRemote Client installer: $path"
}

$view = $database.OpenView('SELECT `FileName` FROM `File`')
$view.Execute()
$files = @()
while ($record = $view.Fetch()) { $files += ($record.StringData(1) -split '\|')[-1] }
$view.Close()
foreach ($file in 'vvyc.exe', 'vvyc-stream.exe', 'vvyc-cli.exe') {
    if ($file -notin $files) { throw "Client MSI is missing $file." }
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
    if ($matched.Count -ne 1) {
        throw "Client MSI is missing inbound firewall rule '$($required.Name)' for $($required.Program) port '$($required.Port)'."
    }
}
Write-Output 'PASS client files and inbound firewall rules.'
