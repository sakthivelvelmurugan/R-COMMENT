# Create Desktop Shortcut for AI Code Commenter

$SourceExe = "C:\Users\Sakthivel\Desktop\R-COMMENT\target\release\r-comment.exe"
$DebugExe = "C:\Users\Sakthivel\Desktop\R-COMMENT\target\debug\r-comment.exe"
$IconFile = "C:\Users\Sakthivel\Desktop\R-COMMENT\assets\rc.ico"
$DesktopPath = [Environment]::GetFolderPath("Desktop")
$ShortcutPath = "$DesktopPath\R-COMMENT.lnk"
$WorkingDir = "C:\Users\Sakthivel\Desktop\R-COMMENT"

# Use release if available, otherwise use debug
if (Test-Path $SourceExe) {
    $ExeToUse = $SourceExe
    Write-Host "Using release executable" -ForegroundColor Green
} elseif (Test-Path $DebugExe) {
    $ExeToUse = $DebugExe
    Write-Host "Using debug executable (release not built yet)" -ForegroundColor Yellow
} else {
    Write-Host "ERROR: r-comment.exe not found!" -ForegroundColor Red
    Write-Host "Please run: cargo build --release"
    exit 1
}

# Create the shortcut
$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($ShortcutPath)
$Shortcut.TargetPath = $ExeToUse
$Shortcut.WorkingDirectory = $WorkingDir
$Shortcut.IconLocation = $IconFile
$Shortcut.Description = "R-COMMENT - Add AI comments to your code"
$Shortcut.Save()

Write-Host "Desktop shortcut created successfully!" -ForegroundColor Green
Write-Host "Location: $ShortcutPath"
Write-Host ""
Write-Host "You can now:"
Write-Host "  - Double-click the shortcut to run the app"
Write-Host "  - Right-click to pin to Start Menu or Taskbar"
