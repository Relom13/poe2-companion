@echo off
setlocal
cd /d "%~dp0"

echo Starting PoE 2 Companion in Dev Mode (Hot-Reload)...
echo.

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\dev.ps1"
if errorlevel 1 (
    echo.
    echo Dev mode exited with an error.
    pause
)
