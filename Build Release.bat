@echo off
setlocal
cd /d "%~dp0"

echo ================================================
echo   PoE 2 Companion - Build Release Executable
echo ================================================
echo.

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

if exist "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
) else if exist "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
) else if exist "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
) else (
    echo [ERROR] Could not find Visual Studio vcvars64.bat.
    pause
    exit /b 1
)

call npm run tauri build -- --no-bundle
if errorlevel 1 (
    echo.
    echo [ERROR] Build failed! Check the messages above.
    pause
    exit /b 1
)

echo.
echo ================================================
echo   SUCCESS! Built:
echo   src-tauri\target\release\poe2-companion.exe
echo ================================================
echo.
pause
