Add-Type -AssemblyName System.Drawing

$pngPath = Resolve-Path "src-tauri\icons\icon.png"
$icoPath = Join-Path (Get-Location) "src-tauri\icons\icon.ico"

$img = [System.Drawing.Image]::FromFile($pngPath)
$bitmap = New-Object System.Drawing.Bitmap($img)
$icon = [System.Drawing.Icon]::FromHandle($bitmap.GetHicon())

$stream = [System.IO.FileStream]::new($icoPath, 'Create')
$icon.Save($stream)
$stream.Close()
$bitmap.Dispose()
$img.Dispose()

Write-Host "Icon created successfully at $icoPath"
