param(
    [string]$ReleaseDirectory = (Join-Path $PSScriptRoot '../target/release'),
    [switch]$VersionOnly,
    [string]$Version
)
$ErrorActionPreference = 'Stop'
if (!$Version) {
    $gui = Join-Path $ReleaseDirectory 'mousekey-studio.exe'
    $product = (Get-Item -LiteralPath $gui).VersionInfo.ProductVersion
    if ($product -notmatch '^(\d+\.\d+\.\d+)') { throw 'GUI has no numeric product version.' }
    $Version = $Matches[1]
}
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid package version.' }
if ($VersionOnly) { return $Version }
"MouseKeyStudio-$Version-windows-x64"
