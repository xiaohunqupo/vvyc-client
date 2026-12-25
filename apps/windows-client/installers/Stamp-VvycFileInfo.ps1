[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string]$Root,
    [string]$Version = '0.1.0'
)

$ErrorActionPreference = 'Stop'
$resolvedRoot = [IO.Path]::GetFullPath($Root)
if (!(Test-Path -LiteralPath $resolvedRoot -PathType Container)) {
    throw "Package directory was not found: $resolvedRoot"
}

if (-not ('VvycVersionStamp' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class VvycVersionStamp
{
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern IntPtr BeginUpdateResource(string pFileName, bool bDeleteExistingResources);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool UpdateResource(IntPtr hUpdate, IntPtr lpType, IntPtr lpName, ushort wLanguage, byte[] lpData, uint cbData);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool EndUpdateResource(IntPtr hUpdate, bool fDiscard);

    public static void Apply(string path, string description, string product, string company, string version, string original)
    {
        byte[] data = Build(description, product, company, version, original);
        IntPtr update = BeginUpdateResource(path, false);
        if (update == IntPtr.Zero)
        {
            throw new InvalidOperationException("BeginUpdateResource failed for " + path + " (" + Marshal.GetLastWin32Error() + ").");
        }
        bool wroteChinese = UpdateResource(update, (IntPtr)16, (IntPtr)1, 0x0804, data, (uint)data.Length);
        bool wroteEnglish = UpdateResource(update, (IntPtr)16, (IntPtr)1, 0x0409, data, (uint)data.Length);
        if (!wroteChinese || !wroteEnglish || !EndUpdateResource(update, false))
        {
            EndUpdateResource(update, true);
            throw new InvalidOperationException("UpdateResource failed for " + path + " (" + Marshal.GetLastWin32Error() + ").");
        }
    }

    private static byte[] Build(string description, string product, string company, string version, string original)
    {
        ushort major, minor, patch;
        ParseVersion(version, out major, out minor, out patch);
        var root = new List<byte>();
        WriteWord(root, 0);
        WriteWord(root, 52);
        WriteWord(root, 0);
        WriteKey(root, "VS_VERSION_INFO");
        Pad(root);
        WriteDword(root, 0xFEEF04BD);
        WriteDword(root, 0x00010000);
        WriteDword(root, ((uint)major << 16) | minor);
        WriteDword(root, ((uint)patch << 16));
        WriteDword(root, ((uint)major << 16) | minor);
        WriteDword(root, ((uint)patch << 16));
        WriteDword(root, 0x3F);
        WriteDword(root, 0);
        WriteDword(root, 0x00040004);
        WriteDword(root, 1);
        WriteDword(root, 0);
        WriteDword(root, 0);
        WriteDword(root, 0);
        Pad(root);

        var strings = new List<byte>();
        WriteWord(strings, 0);
        WriteWord(strings, 0);
        WriteWord(strings, 1);
        WriteKey(strings, "StringFileInfo");
        Pad(strings);
        AppendTable(strings, "080403A8", description, product, company, version, original);
        AppendTable(strings, "040904B0", description, product, company, version, original);
        WriteLength(strings, 0);

        var vars = new List<byte>();
        WriteWord(vars, 0);
        WriteWord(vars, 0);
        WriteWord(vars, 1);
        WriteKey(vars, "VarFileInfo");
        Pad(vars);
        int translation = vars.Count;
        WriteWord(vars, 0);
        WriteWord(vars, 8);
        WriteWord(vars, 0);
        WriteKey(vars, "Translation");
        Pad(vars);
        WriteWord(vars, 0x0804);
        WriteWord(vars, 936);
        WriteWord(vars, 0x0409);
        WriteWord(vars, 1200);
        WriteLength(vars, translation);
        WriteLength(vars, 0);

        root.AddRange(strings);
        Pad(root);
        root.AddRange(vars);
        WriteLength(root, 0);
        return root.ToArray();
    }

    private static void AppendTable(List<byte> strings, string tableName, string description, string product, string company, string version, string original)
    {
        int table = strings.Count;
        WriteWord(strings, 0);
        WriteWord(strings, 0);
        WriteWord(strings, 1);
        WriteKey(strings, tableName);
        Pad(strings);
        AppendString(strings, "CompanyName", company);
        AppendString(strings, "FileDescription", description);
        AppendString(strings, "FileVersion", version);
        AppendString(strings, "InternalName", original);
        AppendString(strings, "OriginalFilename", original);
        AppendString(strings, "ProductName", product);
        AppendString(strings, "ProductVersion", version);
        WriteLength(strings, table);
        Pad(strings);
    }

    private static void AppendString(List<byte> data, string key, string value)
    {
        int start = data.Count;
        WriteWord(data, 0);
        WriteWord(data, (ushort)(value.Length + 1));
        WriteWord(data, 1);
        WriteKey(data, key);
        Pad(data);
        WriteKey(data, value);
        WriteLength(data, start);
        Pad(data);
    }

    private static void ParseVersion(string version, out ushort major, out ushort minor, out ushort patch)
    {
        string[] parts = version.Split('.');
        if (parts.Length < 3
            || !ushort.TryParse(parts[0], out major)
            || !ushort.TryParse(parts[1], out minor)
            || !ushort.TryParse(parts[2], out patch))
        {
            throw new ArgumentException("Version must be major.minor.patch.");
        }
    }

    private static void WriteKey(List<byte> data, string value)
    {
        foreach (char ch in value)
        {
            WriteWord(data, ch);
        }
        WriteWord(data, 0);
    }

    private static void WriteWord(List<byte> data, ushort value)
    {
        data.Add((byte)(value & 0xff));
        data.Add((byte)(value >> 8));
    }

    private static void WriteDword(List<byte> data, uint value)
    {
        WriteWord(data, (ushort)(value & 0xffff));
        WriteWord(data, (ushort)(value >> 16));
    }

    private static void Pad(List<byte> data)
    {
        while ((data.Count % 4) != 0)
        {
            data.Add(0);
        }
    }

    private static void WriteLength(List<byte> data, int start)
    {
        int length = data.Count - start;
        data[start] = (byte)(length & 0xff);
        data[start + 1] = (byte)(length >> 8);
    }
}
'@
}

$versionText = $Version.Trim()
Get-ChildItem -LiteralPath $resolvedRoot -Recurse -File -Filter '*.exe' | ForEach-Object {
    [VvycVersionStamp]::Apply($_.FullName, 'VV远程', 'VV远程', 'VV远程', $versionText, $_.Name)
    $info = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($_.FullName)
    if ($info.FileDescription -ne 'VV远程' -or $info.ProductName -ne 'VV远程' -or $info.ProductVersion -ne $versionText) {
        throw "Failed to stamp VV远程 file information on $($_.FullName)."
    }
}
