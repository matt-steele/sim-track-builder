<#
Starts the .stbg viewer on Windows (STBG-23): opens a .stbg package folder and lets you fly
around it. Runs on the pinned Godot (4.8), fetched once into <repo>\.tools\godot (shared with the editor) and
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
$Pins   = Join-Path $Repo 'scripts\godot\pins.env'
$Viewer = Join-Path $Repo 'viewer'

. (Join-Path $PSScriptRoot 'godot-pin.ps1')
$godot = Get-PinnedGodot -Console:$Console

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
