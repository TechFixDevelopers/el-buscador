@echo off
rem elBuscador install wrapper. Invokes installer-wrapper.ps1 with execution
rem policy bypass so Windows doesn't block the unsigned PowerShell script.
rem The PS script self-elevates via UAC, adds Defender exclusions, then runs
rem the NSIS installer (elbuscador_*_x64-setup.exe) located in this folder.

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0installer-wrapper.ps1"
