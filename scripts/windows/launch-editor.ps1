<#
Starts the Sim Track Builder editor (Windows). Build the extension first with update.bat.
Runs on the pinned Godot (scripts\godot\pins.env), fetched once into <repo>\.tools\godot and shared
with the viewer.

  launch-editor.ps1            starts the editor
  launch-editor.ps1 -Console   starts it with Godot's console window, to see errors
#>
param([switch]$Console)
$ErrorActionPreference = 'Stop'
# Progress bars make Windows PowerShell 5.1 file work very slow.
$ProgressPreference = 'SilentlyContinue'
# The repo is two folders above this script (scripts\windows).
$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Pins = Join-Path $Repo 'scripts\godot\pins.env'
. (Join-Path $PSScriptRoot 'godot-pin.ps1')
$godot = Get-PinnedGodot -Console:$Console
if (-not (Test-Path (Join-Path $Repo 'godot\bin\stb_godot.dll'))) {
  throw 'The extension is not built yet. Run update.bat first.'
}
Write-Host "Starting commit $((git -C $Repo rev-parse --short HEAD).Trim())..."
$project = Join-Path $Repo 'godot'
if ($Console) { & $godot --path $project; return }
Start-Process -FilePath $godot -ArgumentList '--path', "`"$project`""
