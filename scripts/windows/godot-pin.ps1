<#
Shared by the Windows launchers: finds the pinned Godot (scripts\godot\pins.env), downloading and
checking it once into <repo>\.tools\godot. Dot-source it, then call Get-PinnedGodot.
#>

# Reads one KEY=value line from the pins file.
function Pin($key) {
  $line = Select-String -Path $script:Pins -Pattern "^$key=(.*)$" | Select-Object -First 1
  if (-not $line) { throw "Pin $key not found in $script:Pins" }
  $line.Matches[0].Groups[1].Value.Trim()
}

# Returns the path of the pinned Godot (windowed, or the console build), fetching it if needed.
# Needs $Repo and $Pins set by the caller.
function Get-PinnedGodot([switch]$Console) {
  $Tools = Join-Path $Repo '.tools\godot'
  # Downloads and verifies the pinned Godot once.
  $zipName = Pin 'GODOT_WINDOWS_ZIP'
  $exeName = $zipName -replace '\.zip$', ''
  $godot = Join-Path $Tools $(if ($Console) { $exeName -replace '\.exe$', '_console.exe' } else { $exeName })
  if (-not (Test-Path $godot)) {
    New-Item -ItemType Directory -Force $Tools | Out-Null
    $url = "$(Pin 'GODOT_DOWNLOAD_BASE')/$(Pin 'GODOT_VERSION')/$zipName"
    $zip = Join-Path $Tools $zipName
    Write-Host "Downloading $url"
    # curl.exe ships with Windows 10+; it follows redirects, shows progress and does not hit the
    # Windows PowerShell 5.1 Invoke-WebRequest slowdown. Download to .part, then rename, so a
    # stopped download is never mistaken for a finished one.
    $part = "$zip.part"
    & curl.exe -L --fail --retry 3 -o $part $url
    if ($LASTEXITCODE -ne 0) { Remove-Item $part -ErrorAction SilentlyContinue; throw 'Godot download failed.' }
    Move-Item -Force $part $zip
    $want = (Pin 'GODOT_WINDOWS_SHA512').ToLower()
    $got = (Get-FileHash -Algorithm SHA512 $zip).Hash.ToLower()
    if ($got -ne $want) { Remove-Item $zip; throw 'Godot download failed its SHA-512 check.' }
    Expand-Archive -Path $zip -DestinationPath $Tools -Force
    Remove-Item $zip
  }
  if (-not (Test-Path $godot)) { throw "Godot not found at $godot" }
  return $godot
}
