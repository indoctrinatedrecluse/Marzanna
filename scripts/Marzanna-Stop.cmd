@echo off
cd /d "%~dp0"
if exist "%~dp0scripts\stop.ps1" (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\stop.ps1"
) else (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0stop.ps1"
)
