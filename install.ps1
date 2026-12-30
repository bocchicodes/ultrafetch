[CmdletBinding()]
param (
    [string]$Version = "",
    [string]$InstallDir = "$env:LOCALAPPDATA\Programs\ultrafetch"
)

$ErrorActionPreference = 'Stop'

if (-not [Environment]::Is64BitOperatingSystem) {
    Write-Error "ultrafetch pre-built Windows binaries require 64-bit Windows."
    exit 1
}

$Repo = "bocchicodes/ultrafetch"
$Headers = @{ "User-Agent" = "ultrafetch-installer" }

try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $Release = Invoke-RestMethod -Uri "https://github.com" -Headers $Headers
    }
    else {
        $Tag = if ($Version.StartsWith("v")) { $Version } else { "v$Version" }
        $Release = Invoke-RestMethod -Uri "https://github.com" -Headers $Headers
    }

    $Asset = $Release.assets | Where-Object { $_.name -match "windows.*(x86_64|amd64).*\.zip$" } | Select-Object -First 1
    if (-not $Asset) {
        $Asset = $Release.assets | Where-Object { $_.name -match "\.zip$" } | Select-Object -First 1
    }
    if (-not $Asset) {
        throw "Could not find a Windows .zip asset in release $($Release.tag_name)."
    }

    $TempDir = Join-Path $env:TEMP ("ultrafetch-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

    $ZipPath = Join-Path $TempDir $Asset.name
    Write-Host "Downloading $($Asset.name) ($($Release.tag_name))..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $Asset.browser_download_url -OutFile $ZipPath -UseBasicParsing

    $ExtractDir = Join-Path $TempDir "extracted"
    Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force

    $ExeFile = Get-ChildItem -Path $ExtractDir -Filter "ultrafetch.exe" -Recurse | Select-Object -First 1
    if (-not $ExeFile) {
        throw "ultrafetch.exe was not found inside $($Asset.name)."
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -Path $ExeFile.FullName -Destination (Join-Path $InstallDir "ultrafetch.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathEntries = if ($UserPath) { $UserPath -split ";" } else { @() }
    if ($PathEntries -notcontains $InstallDir) {
        $NewPath = (($PathEntries + $InstallDir) | Where-Object { $_ }) -join ";"
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to your User PATH." -ForegroundColor Yellow
    }

    Write-Host "Installed ultrafetch $($Release.tag_name) to $InstallDir." -ForegroundColor Green
    Write-Host "Restart your terminal and run 'ultrafetch --version' to verify." -ForegroundColor Green
}
catch {
    Write-Error "Installation failed: $_"
    exit 1
}
finally {
    if ($TempDir -and (Test-Path $TempDir)) {
        Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
