$src = "C:\Users\Sakthivel\Desktop\R-COMMENT\assets\rc.jpg"
$dst = "C:\Users\Sakthivel\Desktop\R-COMMENT\assets\rc.ico"
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($src)
$icon = [System.Drawing.Icon]::FromHandle($img.GetHicon())
$fs = [System.IO.File]::Open($dst, 'Create')
$icon.Save($fs)
$fs.Close()
$icon.Dispose()
$img.Dispose()
Write-Host "ICON_SAVED"
