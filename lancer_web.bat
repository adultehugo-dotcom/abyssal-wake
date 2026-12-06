@echo off
title ABYSSAL WAKE - Serveur Local
cd /d "%~dp0"
echo Demarrage du serveur local Abyssal Wake (aucune installation Python requise)...
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0serve_preview.ps1"
if %errorlevel% neq 0 (
    echo.
    echo Une erreur est survenue lors du lancement du serveur local.
    pause
)
