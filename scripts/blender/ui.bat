@echo off
rem Opens Blender with the Track Polish panel (3D view sidebar, N key, "Track Polish" tab).
rem   scripts\blender\ui.bat [DOCUMENT.json]     (BLENDER names blender.exe; default: on PATH)
setlocal
set "REPO=%~dp0..\.."
if "%BLENDER%"=="" set "BLENDER=blender"
if "%~1"=="" (
  "%BLENDER%" --python "%REPO%\scripts\blender\track_polish.py"
) else (
  "%BLENDER%" --python "%REPO%\scripts\blender\track_polish.py" -- --document "%~f1"
)
