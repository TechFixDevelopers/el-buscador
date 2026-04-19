<#
.SYNOPSIS
Pre-install wrapper for elBuscador. Configures Windows Defender exclusions
needed to work around a known false-positive (Trojan:Win32/Vigorf.A) that
affects unsigned Rust/Tauri binaries, then runs the NSIS installer.

.DESCRIPTION
This wrapper is a temporary measure. A code-signed release via SignPath
Foundation will eliminate the need for local exclusions once approved.

Expected usage (double-clicked by end user):

    1. Double-click Instalar-elBuscador.cmd (which invokes this script).
    2. Accept the UAC prompt (requires admin to edit Defender preferences).
    3. The script adds exclusions for:
         - %LocalAppData%\elbuscador (install directory)
         - elbuscador.exe (installed process)
         - elbuscador_*_x64-setup.exe (installer process)
    4. The NSIS installer launches automatically.
    5. On completion, the console window closes on Enter.
#>

[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

# ------------------------------------------------------------------------------
# Locate the NSIS installer next to this script.
# ------------------------------------------------------------------------------
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

$candidates = @(
    (Join-Path $scriptDir 'elbuscador_0.1.0_x64-setup.exe'),
    (Get-ChildItem -Path $scriptDir -Filter 'elbuscador_*_x64-setup.exe' -ErrorAction SilentlyContinue |
        Select-Object -First 1 -ExpandProperty FullName)
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1

$installer = $candidates

if (-not $installer) {
    Write-Host ""
    Write-Host "ERROR: No se encontro el instalador de elBuscador." -ForegroundColor Red
    Write-Host "El archivo 'elbuscador_*_x64-setup.exe' debe estar en la misma carpeta que este script:" -ForegroundColor Red
    Write-Host "  $scriptDir" -ForegroundColor Red
    Write-Host ""
    Read-Host "Presiona Enter para cerrar"
    exit 1
}

# ------------------------------------------------------------------------------
# Self-elevate to Administrator if needed.
# Add-MpPreference requires admin.
# ------------------------------------------------------------------------------
$currentUser = [Security.Principal.WindowsIdentity]::GetCurrent()
$isAdmin = (New-Object Security.Principal.WindowsPrincipal $currentUser).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host ""
    Write-Host "Se necesita permiso de administrador para configurar Windows Defender." -ForegroundColor Cyan
    Write-Host "Aparecera una ventana de UAC: decile SI para continuar." -ForegroundColor Cyan
    Write-Host ""
    Start-Sleep -Seconds 2

    $selfPath = $MyInvocation.MyCommand.Path
    $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$selfPath`"")
    try {
        Start-Process -FilePath 'powershell.exe' -ArgumentList $arguments -Verb RunAs -Wait
    } catch {
        Write-Host "Cancelaste el UAC. La instalacion fue abortada." -ForegroundColor Yellow
    }
    exit
}

# ------------------------------------------------------------------------------
# Elevated from here on. Add exclusions + run installer.
# ------------------------------------------------------------------------------
Write-Host ""
Write-Host "============================================" -ForegroundColor Cyan
Write-Host "  elBuscador - Preparando la instalacion" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

$installDir = Join-Path $env:LocalAppData 'elbuscador'
$installedExe = Join-Path $installDir 'elbuscador.exe'

$pathsToExclude = @($installDir)
$processesToExclude = @($installer, $installedExe)

Write-Host "Agregando exclusiones de Windows Defender..." -ForegroundColor Cyan
Write-Host "(esto evita un falso positivo conocido en binarios Rust no firmados)"
Write-Host ""

foreach ($p in $pathsToExclude) {
    try {
        Add-MpPreference -ExclusionPath $p -ErrorAction Stop
        Write-Host ("  [OK] Carpeta excluida : " + $p) -ForegroundColor Green
    } catch {
        Write-Host ("  [!!] Fallo exclusion carpeta " + $p + " : " + $_.Exception.Message) -ForegroundColor Yellow
    }
}

foreach ($p in $processesToExclude) {
    try {
        Add-MpPreference -ExclusionProcess $p -ErrorAction Stop
        Write-Host ("  [OK] Proceso excluido : " + $p) -ForegroundColor Green
    } catch {
        Write-Host ("  [!!] Fallo exclusion proceso " + $p + " : " + $_.Exception.Message) -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "Lanzando instalador NSIS de elBuscador..." -ForegroundColor Cyan
Write-Host "(Windows puede mostrar SmartScreen - click en 'Mas informacion' -> 'Ejecutar de todas formas')" -ForegroundColor DarkGray
Write-Host ""

try {
    Start-Process -FilePath $installer -Wait
    Write-Host ""
    Write-Host "Instalador cerrado." -ForegroundColor Cyan

    if (Test-Path $installedExe) {
        Write-Host "elBuscador instalado correctamente en:" -ForegroundColor Green
        Write-Host "  $installDir" -ForegroundColor Green
        Write-Host ""
        Write-Host "Para abrirlo, presiona Alt + Espacio." -ForegroundColor Green
    } else {
        Write-Host "ATENCION: el archivo $installedExe no existe." -ForegroundColor Red
        Write-Host "La instalacion puede haber fallado. Revisa los mensajes de arriba." -ForegroundColor Red
    }
} catch {
    Write-Host ("Error lanzando el instalador: " + $_.Exception.Message) -ForegroundColor Red
}

Write-Host ""
Read-Host "Presiona Enter para cerrar"
