@echo off
rem Compila e instala o WorldBox 2 desta pasta (precisa do Rust e do Python).
rem Rodar de novo atualiza a instalacao. Os mundos salvos ficam.
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File tools\build.ps1 || goto fim
python tools\package.py || goto fim
powershell -NoProfile -ExecutionPolicy Bypass -File tools\install.ps1 %*
:fim
pause
