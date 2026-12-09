# Builds Tadpole Spider and installs it on Windows (Start Menu + Desktop shortcut).
# Run in PowerShell:  powershell -ExecutionPolicy Bypass -File .\install.ps1
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  $cargoBin = "$env:USERPROFILE\.cargo\bin"
  if (-not (Test-Path "$cargoBin\cargo.exe")) {
    Write-Host "Installing Visual Studio Build Tools (C++) and Rust..."
    winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
    winget install -e --id Rustlang.Rustup
  }
  $env:Path += ";$cargoBin"
}

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Build failed" }

$dest = "$env:LOCALAPPDATA\TadpoleSpider"
New-Item -ItemType Directory -Force $dest | Out-Null
Copy-Item target\release\tadpole-spider.exe $dest -Force
Copy-Item assets\icon.png $dest -Force

$shell = New-Object -ComObject WScript.Shell
foreach ($dir in @([Environment]::GetFolderPath("Programs"), [Environment]::GetFolderPath("Desktop"))) {
  $lnk = $shell.CreateShortcut("$dir\Tadpole Spider.lnk")
  $lnk.TargetPath = "$dest\tadpole-spider.exe"
  $lnk.WorkingDirectory = $dest
  $lnk.Save()
}
Write-Host "Installed: $dest  (Start Menu and Desktop shortcut 'Tadpole Spider' created)"
