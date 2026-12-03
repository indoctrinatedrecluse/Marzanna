@echo off
cd /d "%~dp0"
if exist "%~dp0scripts\run.ps1" (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\run.ps1" -DaemonOnly
) else (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0run.ps1" -DaemonOnly
)
