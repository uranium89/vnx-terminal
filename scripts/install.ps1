$ErrorActionPreference = "Stop"

$Repo = "uranium89/vnx-terminal"
$BinName = "vnx.exe"
$InstallDir = if ($env:VNX_INSTALL_DIR) { $env:VNX_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\vnx" }

if ($env:VNX_VERSION) {
  $Tag = $env:VNX_VERSION
} else {
  $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "vnx-installer" }
  $Tag = $Release.tag_name
}

if (-not $Tag) {
  throw "Could not resolve latest release tag for $Repo"
}

$Archive = "vnx-$Tag-windows-x86_64.zip"
$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("vnx-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir | Out-Null

try {
  Write-Host "Downloading $Archive ($Tag)..."
  $ArchivePath = Join-Path $TmpDir $Archive
  $ChecksumPath = Join-Path $TmpDir "checksums.sha256"
  Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath -UseBasicParsing
  Invoke-WebRequest -Uri "$BaseUrl/checksums.sha256" -OutFile $ChecksumPath -UseBasicParsing

  $Expected = (Get-Content $ChecksumPath | Where-Object { $_ -match " $Archive$" } | Select-Object -First 1) -split "\s+" | Select-Object -First 1
  if ($Expected) {
    $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLower()
    if ($Expected.ToLower() -ne $Actual) {
      throw "Checksum mismatch for $Archive (expected $Expected, got $Actual)"
    }
    Write-Host "Checksum verified OK."
  }

  Expand-Archive -Path $ArchivePath -DestinationPath $TmpDir -Force
  New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
  Copy-Item -Path (Join-Path $TmpDir $BinName) -Destination (Join-Path $InstallDir $BinName) -Force

  $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
  if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
    Write-Host "Added $InstallDir to user PATH. Restart your terminal to use 'vnx'."
  }

  Write-Host "Installed vnx $Tag to $(Join-Path $InstallDir $BinName)"
} finally {
  Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
