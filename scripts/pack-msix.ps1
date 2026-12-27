# scripts/pack-msix.ps1 — stage and pack the MSIX, shared by ci.yml's "pack MSIX
# (unsigned, not installed)" step and release.yml's `msix` job (HANDOFF-068 §1:
# "move that step's body into one script used by both, so they cannot drift").
#
# Usage: pwsh -File scripts/pack-msix.ps1 -OutFile <path to the .msix to write>
#
# Builds nothing itself — the caller runs `cargo build --release` first.
# Unsigned, never installed here: running the packaged app needs a signature
# and a real machine (docs/src/maintainers/release_readiness.md).
param(
    [Parameter(Mandatory = $true)]
    [string]$OutFile
)
$ErrorActionPreference = "Stop"

$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
    Select-Object -First 1
if (-not $makeappx) {
    Write-Error "makeappx.exe not found under Windows Kits\10\bin on this runner (Task 061 section 7: report it, do not install an SDK)"
    exit 1
}
Write-Host "using $($makeappx.FullName)"

$stage = Join-Path $env:RUNNER_TEMP "orbok-msix"
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory $stage | Out-Null
Copy-Item target\release\orbok.exe $stage
Copy-Item packaging\windows\AppxManifest.xml $stage
Copy-Item -Recurse packaging\windows\Assets (Join-Path $stage "Assets")

$outDir = Split-Path -Parent $OutFile
if ($outDir -and -not (Test-Path $outDir)) {
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null
}

& $makeappx.FullName pack /d $stage /p $OutFile /o
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
