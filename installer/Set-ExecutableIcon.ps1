param(
    [Parameter(Mandatory = $true)]
    [string]$ExecutablePath,
    [Parameter(Mandatory = $true)]
    [string]$IconPath
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $ExecutablePath -PathType Leaf)) {
    throw "Application executable not found at $ExecutablePath."
}
if (-not (Test-Path -LiteralPath $IconPath -PathType Leaf)) {
    throw "Komtr icon file not found at $IconPath."
}

Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Runtime.InteropServices;

public static class KomtrExecutableIconWriter
{
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr BeginUpdateResource(string fileName, bool deleteExistingResources);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool UpdateResource(
        IntPtr updateHandle,
        IntPtr type,
        IntPtr name,
        ushort language,
        byte[] data,
        uint dataSize);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool EndUpdateResource(IntPtr updateHandle, bool discard);

    public static void Apply(string executablePath, string iconPath)
    {
        byte[] iconFile = File.ReadAllBytes(iconPath);
        if (iconFile.Length < 6 || BitConverter.ToUInt16(iconFile, 0) != 0 || BitConverter.ToUInt16(iconFile, 2) != 1)
            throw new InvalidDataException("The Komtr icon is not a valid Windows icon file.");

        int count = BitConverter.ToUInt16(iconFile, 4);
        if (count < 1 || iconFile.Length < 6 + count * 16)
            throw new InvalidDataException("The Komtr icon file has an invalid image table.");

        IntPtr handle = BeginUpdateResource(executablePath, false);
        if (handle == IntPtr.Zero)
            throw new InvalidOperationException("Could not open the Komtr executable for icon update. Win32 error " + Marshal.GetLastWin32Error());

        bool completed = false;
        try
        {
            byte[] group = new byte[6 + count * 14];
            group[2] = 1;
            group[4] = (byte)(count & 0xff);
            group[5] = (byte)((count >> 8) & 0xff);

            for (int i = 0; i < count; i++)
            {
                int entryOffset = 6 + i * 16;
                int imageLength = BitConverter.ToInt32(iconFile, entryOffset + 8);
                int imageOffset = BitConverter.ToInt32(iconFile, entryOffset + 12);
                if (imageLength < 1 || imageOffset < 0 || imageOffset + imageLength > iconFile.Length)
                    throw new InvalidDataException("The Komtr icon contains an invalid image entry.");

                int resourceId = i + 1;
                byte[] image = new byte[imageLength];
                Buffer.BlockCopy(iconFile, imageOffset, image, 0, imageLength);
                if (!UpdateResource(handle, new IntPtr(3), new IntPtr(resourceId), 0, image, (uint)image.Length))
                    throw new InvalidOperationException("Could not write a Komtr icon image. Win32 error " + Marshal.GetLastWin32Error());

                int groupOffset = 6 + i * 14;
                Buffer.BlockCopy(iconFile, entryOffset, group, groupOffset, 4);
                Buffer.BlockCopy(iconFile, entryOffset + 4, group, groupOffset + 4, 8);
                group[groupOffset + 12] = (byte)(resourceId & 0xff);
                group[groupOffset + 13] = (byte)((resourceId >> 8) & 0xff);
            }

            if (!UpdateResource(handle, new IntPtr(14), new IntPtr(1), 0, group, (uint)group.Length))
                throw new InvalidOperationException("Could not write the Komtr icon group. Win32 error " + Marshal.GetLastWin32Error());

            if (!EndUpdateResource(handle, false))
                throw new InvalidOperationException("Could not finish updating the Komtr executable. Win32 error " + Marshal.GetLastWin32Error());
            completed = true;
        }
        finally
        {
            if (!completed)
                EndUpdateResource(handle, true);
        }
    }
}
'@

[KomtrExecutableIconWriter]::Apply((Resolve-Path -LiteralPath $ExecutablePath).Path, (Resolve-Path -LiteralPath $IconPath).Path)
Write-Host "Komtr icon embedded in application executable: $ExecutablePath"
