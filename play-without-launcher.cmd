@echo off
setlocal DisableDelayedExpansion
title vodka-slim (no launcher)
rem Plays vodka-slim without the launcher. Keep this file beside vodka.exe.
rem
rem   play-without-launcher.cmd           play
rem   play-without-launcher.cmd folder    choose the game folder again
rem   play-without-launcher.cmd update    open the download page for a newer version
rem
rem If the vodka-slim launcher has been set up, this uses its game, save, cache,
rem key binding and mod folders, so you can switch between the two.
rem Its other options apply only in the launcher. Press F10 in the game for
rem graphics options. Any LARP_ variable you set yourself is kept.

chcp 65001 >nul
set "DIR=%~dp0"
set "DIR=%DIR:~0,-1%"
set "SYS=%SystemRoot%\System32"
set "PS=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
set "SAVED=%DIR%\game-folder.txt"
set "CONFIG=%APPDATA%\app.pitxyqq.vodka-slim\launcher-config.json"

if /I "%~1"=="update" goto :update
if not exist "%DIR%\vodka.exe" (
    echo vodka.exe is not beside this file. Extract the whole ZIP to one folder.
    goto :fail
)
for %%P in (vodka.exe larp.exe) do "%SYS%\tasklist.exe" /FI "IMAGENAME eq %%P" 2>nul | "%SYS%\find.exe" /I "%%P" >nul && (
    echo The game is already running ^(%%P^). Close it first.
    goto :fail
)

rem The launcher's Runtimes page installs the same files.
if exist "%DIR%\D3D12\D3D12Core.dll" goto :settings
echo The free runtimes ^(Direct3D, DLSS, frame generation, FSR, controllers^) are missing.
echo scripts\get-runtimes.ps1 gets them from their publishers and checks each file.
"%SYS%\choice.exe" /C YN /M "Get them now"
if errorlevel 2 goto :fail
"%PS%" -NoProfile -ExecutionPolicy Bypass -File "%DIR%\scripts\get-runtimes.ps1" -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3 || goto :fail

:settings
set "GAME="
set "DATA="
set "CACHE="
set "KEYS="
set "MODS="
if exist "%CONFIG%" for /f "tokens=1,* delims==" %%A in ('%PS% -NoProfile -Command "[Console]::OutputEncoding = [Text.Encoding]::UTF8; $p = (Get-Content -Raw -Encoding UTF8 -LiteralPath $env:CONFIG | ConvertFrom-Json).paths; 'GAME=' + $p.gameDir; 'DATA=' + $p.dataDir; 'CACHE=' + $p.cacheDir; 'KEYS=' + $p.bindings; 'MODS=' + $p.modsDir"') do set "%%A=%%B"
if exist "%SAVED%" for /f "usebackq delims=" %%A in ("%SAVED%") do set "GAME=%%A"
if /I "%~1"=="folder" goto :ask
if not defined GAME goto :ask
if exist "%GAME%\game_scarlett_master.exe" goto :play
echo The game is not in "%GAME%" any more.

:ask
set "GAME="
echo.
echo Paste the folder that contains game_scarlett_master.exe and press Enter.
set /p "GAME=Game folder: "
if not defined GAME goto :fail
set "GAME=%GAME:"=%"
if not defined GAME goto :fail
if "%GAME:~-1%"=="\" set "GAME=%GAME:~0,-1%"
if not exist "%GAME%\game_scarlett_master.exe" (
    echo game_scarlett_master.exe is not in that folder.
    goto :ask
)
rem Delayed expansion writes a folder name with an & in it as it is.
setlocal EnableDelayedExpansion
>"%SAVED%" echo(!GAME!
endlocal

:play
if not defined LARP_DATA_DIR if defined DATA set "LARP_DATA_DIR=%DATA%"
if not defined LARP_CACHE_DIR if defined CACHE set "LARP_CACHE_DIR=%CACHE%"
if not defined LARP_MNK_BINDINGS if defined KEYS set "LARP_MNK_BINDINGS=%KEYS%"
if not defined LARP_MODS_DIR if defined MODS set "LARP_MODS_DIR=%MODS%"
if not defined LARP_DLSS_PATH set "LARP_DLSS_PATH=%DIR%\dlss"
if not defined LARP_STREAMLINE_DIR set "LARP_STREAMLINE_DIR=%DIR%\streamline"
if not defined LARP_FSR_PATH set "LARP_FSR_PATH=%DIR%\fsr"
if not defined LARP_XESS_PATH set "LARP_XESS_PATH=%DIR%\xess"
if not defined LARP_MFG_UNLOCKER if exist "%DIR%\mfg\MFGUnlocker.dll" set "LARP_MFG_UNLOCKER=%DIR%\mfg\MFGUnlocker.dll"
echo Starting the game. In the game, F10 opens graphics options and F9 shows performance.
cd /d "%DIR%"
"%DIR%\vodka.exe" run "%GAME%\game_scarlett_master.exe" --execute --console series-s -- -skipToIIS
if not errorlevel 1 exit /b 0
echo.
echo The game ended with an error. To report it: https://github.com/pitxyqq/vodka-slim/issues

goto :fail

:update
echo Opening the download page. Close the game, download vodka-win64.zip and extract
echo all of it over this folder:
echo "%DIR%"
start "" "https://github.com/pitxyqq/vodka-slim/releases"
pause
exit /b 0

:fail
echo.
pause
exit /b 1
