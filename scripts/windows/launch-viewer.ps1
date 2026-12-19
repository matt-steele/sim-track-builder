<#
Starts the .stbg viewer on Windows (STBG-23): opens a .stbg package folder and lets you fly
around it. Runs on the runtime Godot (4.8), fetched once into <repo>\.tools\godot-runtime and
checked against the SHA-512 pinned in scripts\godot\pins.env. Pure GDScript: no Rust build.

  launch-viewer.ps1                    opens the viewer, then pick a .stbg folder
  launch-viewer.ps1 -Package <folder>  opens that package straight away
  launch-viewer.ps1 -Console           shows Godot's console window, to see errors
#>
param([string]$Package = '', [switch]$Console)
$ErrorActionPreference = 'Stop'
# Progress bars make Windows PowerShell 5.1 file work very slow.
$ProgressPreference = 'SilentlyContinue'
# The repo is two folders above this script (scripts\windows).
$Repo   = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Tools  = Join-Path $Repo '.tools\godot-runtime'
$Pins   = Join-Path $Repo 'scripts\godot\pins.env'
$Viewer = Join-Path $Repo 'viewer'

# Reads one KEY=value line from the pins file.
function Pin($key) {
  $line = Select-String -Path $Pins -Pattern "^$key=(.*)$" | Select-Object -First 1
  if (-not $line) { throw "Pin $key not found in $Pins" }
  $line.Matches[0].Groups[1].Value.Trim()
}

# Downloads and verifies the pinned runtime Godot once.
$zipName = Pin 'GODOT_RUNTIME_WINDOWS_ZIP'
$exeName = $zipName -replace '\.zip$', ''
$godot = Join-Path $Tools $(if ($Console) { $exeName -replace '\.exe$', '_console.exe' } else { $exeName })
if (-not (Test-Path $godot)) {
  New-Item -ItemType Directory -Force $Tools | Out-Null
  $url = "$(Pin 'GODOT_RUNTIME_DOWNLOAD_BASE')/$(Pin 'GODOT_RUNTIME_VERSION')/$zipName"
  $zip = Join-Path $Tools $zipName
  Write-Host "Downloading $url"
  # curl.exe ships with Windows 10+; it follows redirects, shows progress and does not hit the
  # Windows PowerShell 5.1 Invoke-WebRequest slowdown. Download to .part, then rename, so a
  # stopped download is never mistaken for a finished one.
  $part = "$zip.part"
  & curl.exe -L --fail --retry 3 -o $part $url
  if ($LASTEXITCODE -ne 0) { Remove-Item $part -ErrorAction SilentlyContinue; throw 'Godot download failed.' }
  Move-Item -Force $part $zip
  $want = (Pin 'GODOT_RUNTIME_WINDOWS_SHA512').ToLower()
  $got = (Get-FileHash -Algorithm SHA512 $zip).Hash.ToLower()
  if ($got -ne $want) { Remove-Item $zip; throw 'Godot download failed its SHA-512 check.' }
  Expand-Archive -Path $zip -DestinationPath $Tools -Force
  Remove-Item $zip
}
if (-not (Test-Path $godot)) { throw "Godot not found at $godot" }

# Links the add-ons into the viewer project (junctions need no admin rights); the list is
# VIEWER_ADDONS in scripts/lib/viewer.sh.
foreach ($addon in 'stbg_runtime', 'stbg_viewer') {
  $link = Join-Path $Viewer "addons\$addon"
  New-Item -ItemType Directory -Force (Split-Path $link) | Out-Null
  if (Test-Path $link) { (Get-Item $link).Delete() }
  New-Item -ItemType Junction -Path $link -Target (Join-Path $Repo "godot\addons\$addon") | Out-Null
}

$argList = @('--path', $Viewer)
if ($Package) { $argList += @('--', $Package) }
if ($Console) { & $godot @argList; return }
# Start-Process does not quote array items in Windows PowerShell 5.1, so quote each one.
Start-Process -FilePath $godot -ArgumentList ($argList | ForEach-Object { "`"$_`"" })
