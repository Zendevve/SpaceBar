# Create a simple 32x32 icon (minimal valid .ico format)
Add-Type -AssemblyName System.Drawing

# Create a 32x32 blue square with "OB" text
$size = 32
$bmp = New-Object System.Drawing.Bitmap($size, $size)
$graphics = [System.Drawing.Graphics]::FromImage($bmp)

# Fill with blue background
$blueBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(59, 130, 246))
$graphics.FillRectangle($blueBrush, 0, 0, $size, $size)

# Draw white text
$font = New-Object System.Drawing.Font("Arial", 12, [System.Drawing.FontStyle]::Bold)
$whiteBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::White)
$sf = New-Object System.Drawing.StringFormat
$sf.Alignment = [System.Drawing.StringAlignment]::Center
$sf.LineAlignment = [System.Drawing.StringAlignment]::Center
$graphics.DrawString("OB", $font, $whiteBrush, ($size / 2), ($size / 2), $sf)

$graphics.Dispose()

# Save to multiple sizes for proper .ico format
$sizes = @(16, 32, 48, 256)
$icons = New-Object 'System.Collections.Generic.List[System.Drawing.Icon]'

foreach ($s in $sizes) {
    $resized = New-Object System.Drawing.Bitmap($s, $s)
    $g = [System.Drawing.Graphics]::FromImage($resized)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.DrawImage($bmp, 0, 0, $s, $s)
    $g.Dispose()

    # Convert to icon
    $iconHandle = $resized.GetHicon()
    $icon = [System.Drawing.Icon]::FromHandle($iconHandle)
    $icons.Add($icon)
    $resized.Dispose()
}

# Save as .ico using the first icon (Windows will use the appropriate size)
$icoPath = "src-tauri\icons\icon.ico"
$fileStream = [System.IO.FileStream]::new($icoPath, [System.IO.FileMode]::Create)
$icons[0].Save($fileStream)
$fileStream.Close()

$bmp.Dispose()
$blueBrush.Dispose()
$whiteBrush.Dispose()
$font.Dispose()

Write-Host "Icon created at $icoPath"
