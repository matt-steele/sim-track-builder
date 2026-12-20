<#
Driver's-camera benchmark for the .stbg viewer on Windows (STBG-23): drives the racing line of a
package at 180 km/h with vsync off at the given resolution, saves the fixed bookmark pictures and
writes bench.json (average and 1% low fps, GPU frame times, draw calls) to the output folder.
The window must stay in front: a covered window is throttled and reads slow.

  bench-viewer.ps1 -Package <folder.stbg> -Out <folder> [-Seconds 60] [-Resolution 5120x1440]
#>
param(
  [Parameter(Mandatory)][string]$Package,
  [Parameter(Mandatory)][string]$Out,
  [double]$Seconds = 60,
  [string]$Resolution = '5120x1440'
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$Repo   = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Pins   = Join-Path $Repo 'scripts\godot\pins.env'
$Viewer = Join-Path $Repo 'viewer'

. (Join-Path $PSScriptRoot 'godot-pin.ps1')
$godot = Get-PinnedGodot -Console

# Same add-on links as launch-viewer.ps1 (VIEWER_ADDONS in scripts/lib/viewer.sh).
foreach ($addon in 'stbg_runtime', 'stbg_viewer') {
  $link = Join-Path $Viewer "addons\$addon"
  New-Item -ItemType Directory -Force (Split-Path $link) | Out-Null
  if (Test-Path $link) { (Get-Item $link).Delete() }
  New-Item -ItemType Junction -Path $link -Target (Join-Path $Repo "godot\addons\$addon") | Out-Null
}
New-Item -ItemType Directory -Force $Out | Out-Null
# Godot writes warnings to stderr, which Windows PowerShell 5.1 would treat as fatal.
$ErrorActionPreference = 'Continue'
# Import once so the bench never times first-use imports.
& $godot --headless --path $Viewer --import *> (Join-Path $Out 'import.log')
& $godot --path $Viewer --resolution $Resolution --position 0,0 --script 'res://addons/stbg_viewer/drive_bench.gd' -- $Package $Out $Seconds *> (Join-Path $Out 'godot.log')
Get-Content (Join-Path $Out 'bench.json')
