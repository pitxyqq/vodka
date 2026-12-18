@echo off
setlocal EnableDelayedExpansion
title vodka-slim - build from source
rem Builds vodka-slim from source. To just play, download a release instead.
rem This script:
rem  - finds this fork's source folder (this script's folder when run from
rem    a clone, otherwise %LOCALAPPDATA%\AmericasLauncher\sources\vodka,
rem    cloning https://github.com/pitxyqq/vodka-slim.git there if needed)
rem  - updates it to the latest fork main (upstream sync + curated,
rem    test-checked PR integrations already included in this repo)
rem  - builds it exactly as Americas Launcher does and leaves the result
rem    in target\release\vodka.exe for Americas Launcher / the Vodka
rem    launcher to run. Close the game first. Takes several minutes.

set "FORK=https://github.com/pitxyqq/vodka-slim.git"
set "SCRIPTDIR=%~dp0"
if exist "%SCRIPTDIR%.git" (
    set "REPO=%SCRIPTDIR:~0,-1%"
) else (
    set "REPO=%LOCALAPPDATA%\AmericasLauncher\sources\vodka"
)

tasklist /FI "IMAGENAME eq larp.exe" 2>nul | find /I "larp.exe" >nul && (echo Close the game first - larp.exe is running. & pause & exit /b 1)

where git >nul 2>&1 || (echo git was not found. Install Git for Windows from https://git-scm.com and run this again. & pause & exit /b 1)
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo >nul 2>&1 || (echo cargo was not found. Install Rust from https://rustup.rs and run this again. & pause & exit /b 1)

if not exist "%REPO%\.git" (
    echo Cloning vodka-slim into %REPO% ...
    git clone --branch main "%FORK%" "%REPO%" || goto :fail
)
cd /d "%REPO%" || goto :fail

git remote get-url fork >nul 2>&1 || git remote add fork "%FORK%"
echo Fetching latest vodka-slim main ...
git fetch fork main || goto :fail
git checkout -B main fork/main || goto :fail
git reset --hard fork/main || goto :fail
echo Updated to: & git log --oneline -1

if defined CARGO_HOME if exist "%CARGO_HOME%\bin\rustup.exe" set "PATH=%CARGO_HOME%\bin;%PATH%"
set "CL=%CL% /source-charset:utf-8"
set "RUSTFLAGS=-C target-cpu=x86-64-v3"
set "CARGO_ENCODED_RUSTFLAGS="

echo Building (several minutes) ...
cargo build --release --locked -p larp || goto :fail
if not exist "target\release\shader-replace" mkdir "target\release\shader-replace"
if exist "target\shader-replace" xcopy "target\shader-replace" "target\release\shader-replace" /E /I /Y >nul

echo.
echo Done. Built: %REPO%\target\release\vodka.exe
echo Launch it from Americas Launcher or the Vodka launcher as usual.
echo Note: if you use the Medal shim setup, re-apply the shim after this build
echo ^(cargo replaces vodka.exe^); with the Vodka launcher, the larp.exe alias
echo toggle in #1822 needs no shim.
pause
exit /b 0

:fail
echo.
echo FAILED - see output above. Nothing was deployed over a running install.
pause
exit /b 1
