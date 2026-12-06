@echo off
cd /d "%~dp0"
echo Demarrage du serveur local Abyssal Wake sur http://localhost:8080 ...
where py >nul 2>nul
if %errorlevel%==0 (
    py serve_preview.py
) else (
    python serve_preview.py
)
pause
