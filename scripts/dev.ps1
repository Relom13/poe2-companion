# Helper launcher for PoE 2 Companion on Windows.
# Ensures Cargo and Visual Studio MSVC linker (`link.exe`) are available in PATH,
# then starts `npm run tauri dev`.

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $cargoBin) -and ($env:PATH -notlike "*$cargoBin*")) {
    $env:PATH = "$cargoBin;$env:PATH"
}

if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $vcvars = @(
        "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat",
        "C:\Program Files\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1

    if ($vcvars) {
        Write-Host "Initializing MSVC environment from $vcvars..." -ForegroundColor Cyan
        cmd /c "`"$vcvars`" && npm run tauri dev"
        exit $LASTEXITCODE
    } else {
        Write-Warning "MSVC link.exe / vcvars64.bat not found. Run from a Visual Studio Developer Prompt."
    }
}

npm run tauri dev
