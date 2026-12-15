$ErrorActionPreference = "Stop"

$projectDirectory = Split-Path -Parent $PSScriptRoot
$resourcesDirectory = Join-Path $projectDirectory "Resources"
$sourcePath = Join-Path $resourcesDirectory "KomtrIcon-source.png"
$icoPath = Join-Path $PSScriptRoot "Komtr.ico"
$pngPath = Join-Path $resourcesDirectory "KomtrIcon.png"
$rgbaPath = Join-Path $resourcesDirectory "KomtrIcon.rgba"

if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
    throw "The supplied Komtr icon image is missing at $sourcePath."
}

Add-Type -AssemblyName System.Drawing
$source = [System.Drawing.Bitmap]::FromFile($sourcePath)
$frames = @()
try {
    if ($source.Width -ne $source.Height) {
        throw "The supplied Komtr icon must be square."
    }

    foreach ($size in @(16, 24, 32, 48, 64, 128, 256)) {
        $bitmap = [System.Drawing.Bitmap]::new(
            $size,
            $size,
            [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.Clear([System.Drawing.Color]::Transparent)
            $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
            $graphics.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
            $graphics.DrawImage($source, 0, 0, $size, $size)
        }
        finally {
            $graphics.Dispose()
        }

        $memory = New-Object System.IO.MemoryStream
        $bitmap.Save($memory, [System.Drawing.Imaging.ImageFormat]::Png)
        $frames += [pscustomobject]@{ Size = $size; Png = $memory.ToArray() }

        if ($size -eq 256) {
            $bitmap.Save($pngPath, [System.Drawing.Imaging.ImageFormat]::Png)
            $rgba = New-Object byte[] (256 * 256 * 4)
            $offset = 0
            for ($y = 0; $y -lt 256; $y++) {
                for ($x = 0; $x -lt 256; $x++) {
                    $pixel = $bitmap.GetPixel($x, $y)
                    $rgba[$offset++] = $pixel.R
                    $rgba[$offset++] = $pixel.G
                    $rgba[$offset++] = $pixel.B
                    $rgba[$offset++] = $pixel.A
                }
            }
            [System.IO.File]::WriteAllBytes($rgbaPath, $rgba)
        }

        $memory.Dispose()
        $bitmap.Dispose()
    }

    $stream = [System.IO.File]::Open($icoPath, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write)
    $writer = New-Object System.IO.BinaryWriter($stream)
    try {
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]$frames.Count)

        $imageOffset = 6 + (16 * $frames.Count)
        foreach ($frame in $frames) {
            $dimension = if ($frame.Size -eq 256) { [byte]0 } else { [byte]$frame.Size }
            $writer.Write($dimension)
            $writer.Write($dimension)
            $writer.Write([byte]0)
            $writer.Write([byte]0)
            $writer.Write([uint16]1)
            $writer.Write([uint16]32)
            $writer.Write([uint32]$frame.Png.Length)
            $writer.Write([uint32]$imageOffset)
            $imageOffset += $frame.Png.Length
        }

        foreach ($frame in $frames) {
            $writer.Write([byte[]]$frame.Png)
        }
    }
    finally {
        $writer.Dispose()
        $stream.Dispose()
    }
}
finally {
    $source.Dispose()
}

Write-Host "Komtr icon generated from the supplied image: $icoPath"
