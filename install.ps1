#Requires -Version 5.1
<#
.SYNOPSIS
Installs ultrafetch for the current Windows user.

.DESCRIPTION
Downloads a Windows release of ultrafetch from GitHub, installs ultrafetch.exe,
and adds the install folder to the user PATH. Administrator rights are not
needed.

.PARAMETER Version
Release tag to install, such as v0.5.0-beta. Defaults to the latest release.

.PARAMETER InstallDir
Folder where ultrafetch.exe is installed. Defaults to
%LOCALAPPDATA%\Programs\ultrafetch.

.EXAMPLE
irm https://raw.githubusercontent.com/bocchicodes/ultrafetch/main/install.ps1 | iex

.EXAMPLE
.\install.ps1 -Version v0.5.0-beta

.EXAMPLE
.\install.ps1 -InstallDir C:\Tools\ultrafetch
#>
[CmdletBinding()]
param(
    [string]$Version,
    [string]$InstallDir = (Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Programs\ultrafetch')
)

function Install-Ultrafetch {
    [CmdletBinding()]
    param(
        [string]$Version,
        [string]$InstallDir
    )

    Set-StrictMode -Version Latest
    $ErrorActionPreference = 'Stop'

    function Get-UltrafetchRelease {
        param([string]$Tag)

        $headers = @{
            'User-Agent' = 'ultrafetch-installer'
            'Accept'     = 'application/vnd.github+json'
        }
        $uri = 'https://api.github.com/repos/bocchicodes/ultrafetch/releases?per_page=30'

        try {
            $response = Invoke-RestMethod -Uri $uri -Headers $headers
            $releases = @($response)
        } catch {
            throw "Could not get the release list from GitHub: $($_.Exception.Message)"
        }

        $candidates = @($releases | Where-Object { $_ -and -not $_.draft })

        if ($Tag) {
            $wanted = $Tag.Trim()
            if (-not $wanted.StartsWith('v')) {
                $wanted = "v$wanted"
            }
            $matching = @($candidates | Where-Object { $_.tag_name -eq $wanted })
            if ($matching.Count -eq 0) {
                throw "Release '$Tag' was not found. See https://github.com/bocchicodes/ultrafetch/releases for valid tags."
            }
            $candidates = $matching
        }

        foreach ($release in $candidates) {
            $asset = @($release.assets) |
                Where-Object { $_ -and $_.name -match '(?i)windows.*\.zip$' } |
                Select-Object -First 1
            if ($asset) {
                return [pscustomobject]@{
                    Tag  = $release.tag_name
                    Name = $asset.name
                    Url  = $asset.browser_download_url
                }
            }
        }

        if ($Tag) {
            throw "Release '$Tag' has no Windows .zip download."
        }
        throw 'Could not find a Windows release to install.'
    }

    function Test-SamePath {
        param(
            [string]$Left,
            [string]$Right
        )

        $a = $Left.Trim().Trim('"')
        $b = $Right.Trim().Trim('"')
        if ($a.Length -gt 3) {
            $a = $a.TrimEnd('\')
        }
        if ($b.Length -gt 3) {
            $b = $b.TrimEnd('\')
        }
        return [string]::Equals($a, $b, [StringComparison]::OrdinalIgnoreCase)
    }

    function Add-ToUserPath {
        param([string]$Directory)

        $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
        $entries = @()
        if (-not [string]::IsNullOrWhiteSpace($userPath)) {
            $entries = @($userPath.Split(';') | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
        }

        $inUserPath = $false
        foreach ($entry in $entries) {
            if (Test-SamePath -Left $entry -Right $Directory) {
                $inUserPath = $true
                break
            }
        }

        $changed = $false
        if (-not $inUserPath) {
            $newPath = if ($entries.Count -gt 0) {
                "$Directory;$($entries -join ';')"
            } else {
                $Directory
            }
            [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
            $changed = $true
        }

        $inCurrentPath = $false
        foreach ($entry in @($env:Path -split ';')) {
            if (Test-SamePath -Left $entry -Right $Directory) {
                $inCurrentPath = $true
                break
            }
        }
        if (-not $inCurrentPath) {
            $env:Path = if ([string]::IsNullOrEmpty($env:Path)) {
                $Directory
            } else {
                "$Directory;$env:Path"
            }
        }

        return $changed
    }

    if (-not [Environment]::Is64BitOperatingSystem) {
        throw 'ultrafetch only provides 64-bit Windows builds. 32-bit Windows is not supported.'
    }

    try {
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    } catch {
        # Newer PowerShell versions already enable TLS 1.2+.
    }

    $release = Get-UltrafetchRelease -Tag $Version

    $InstallDir = [IO.Path]::GetFullPath($InstallDir)
    if ($InstallDir.Length -gt 3 -and $InstallDir.EndsWith('\')) {
        $InstallDir = $InstallDir.TrimEnd('\')
    }
    if ($InstallDir.Contains(';')) {
        throw 'The install folder cannot contain a semicolon (;).'
    }

    $target = Join-Path $InstallDir 'ultrafetch.exe'
    $tempDir = Join-Path ([IO.Path]::GetTempPath()) ('ultrafetch-install-' + [Guid]::NewGuid().ToString('N'))

    try {
        New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
        $zipPath = Join-Path $tempDir $release.Name

        Write-Host "Downloading ultrafetch $($release.Tag) ($($release.Name))..."
        $oldProgress = $ProgressPreference
        $ProgressPreference = 'SilentlyContinue'
        try {
            Invoke-WebRequest -Uri $release.Url -OutFile $zipPath -UseBasicParsing
        } catch {
            throw "Could not download $($release.Name): $($_.Exception.Message)"
        } finally {
            $ProgressPreference = $oldProgress
        }

        $extractDir = Join-Path $tempDir 'extract'
        Expand-Archive -LiteralPath $zipPath -DestinationPath $extractDir -Force

        $exe = Get-ChildItem -LiteralPath $extractDir -Filter 'ultrafetch.exe' -Recurse -File |
            Select-Object -First 1
        if (-not $exe) {
            throw "The downloaded archive ($($release.Name)) does not contain ultrafetch.exe."
        }

        if (-not (Test-Path -LiteralPath $InstallDir -PathType Container)) {
            New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
        }

        Write-Host "Installing to $target..."
        try {
            Copy-Item -LiteralPath $exe.FullName -Destination $target -Force
        } catch {
            $running = @(Get-Process -Name 'ultrafetch' -ErrorAction SilentlyContinue)
            if ($running.Count -gt 0) {
                throw 'ultrafetch is running. Close all ultrafetch windows and run the installer again.'
            }
            throw
        }

        if (Get-Command Unblock-File -ErrorAction SilentlyContinue) {
            try {
                Unblock-File -LiteralPath $target -ErrorAction SilentlyContinue
            } catch {
                # Unblocking is optional; some hosts do not support it.
            }
        }
    } finally {
        Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    $pathChanged = Add-ToUserPath -Directory $InstallDir

    $installedVersion = $null
    try {
        $output = (& $target --version 2>&1 | Out-String).Trim()
        if ($LASTEXITCODE -eq 0) {
            $installedVersion = $output
        }
    } catch {
        $installedVersion = $null
    }

    Write-Host ''
    Write-Host "ultrafetch $($release.Tag) is installed." -ForegroundColor Green
    Write-Host "  Location: $target"
    if ($installedVersion) {
        Write-Host "  Version:  $installedVersion"
    } else {
        Write-Warning "The version check failed. Run '$target --version' to test the install."
    }
    if ($pathChanged) {
        Write-Host "  PATH:     added $InstallDir to your user PATH"
        Write-Host ''
        Write-Host 'Restart your terminal, then run: ultrafetch'
    } else {
        Write-Host ''
        Write-Host 'Run: ultrafetch'
    }
}

Install-Ultrafetch -Version $Version -InstallDir $InstallDir
