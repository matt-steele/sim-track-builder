@echo off
rem Starts the Sim Track Builder app from this folder (Windows).
for %%f in ("%~dp0godot-app\Godot_v*_win64.exe") do (
  "%%f" --path "%~dp0project"
  goto :eof
)
