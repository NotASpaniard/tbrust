@echo off
rem Installs the ready-made smooth.exe for the current user. No administrator rights, no Rust.
setlocal
title Cai dat tbrust
set "APP=%~dp0smooth.exe"
set "DONE=%LOCALAPPDATA%\Programs\Smooth\smooth.exe"

if not exist "%APP%" goto nofile
if /i not "%PROCESSOR_ARCHITECTURE%"=="AMD64" if /i not "%PROCESSOR_ARCHITEW6432%"=="AMD64" goto oldpc
set "BUILD=0"
for /f "tokens=1,3" %%a in ('%SystemRoot%\System32\reg.exe query "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion" /v CurrentBuildNumber') do if "%%a"=="CurrentBuildNumber" set "BUILD=%%b"
if %BUILD% LSS 22000 goto oldpc

echo Dang cai dat...
start "" /wait "%APP%" --install
if errorlevel 1 goto failed
if not exist "%DONE%" goto failed

echo.
echo Da cai xong va dang mo. Lan sau tim "Smooth" trong Start.
echo Go cai dat: Settings - Apps - Installed apps - Smooth.
echo.
pause
exit /b 0

:nofile
echo Khong thay smooth.exe canh file nay. Hay tai lai ca repo.
goto bad
:oldpc
echo Can Windows 11 ban 64-bit (x64).
goto bad
:failed
echo Cai dat khong thanh cong. Neu Smooth dang chay, hay tat no roi thu lai.
:bad
echo.
pause
exit /b 1
