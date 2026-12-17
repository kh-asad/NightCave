# Builds the installer. The compiler leaves source paths in what it builds, and those include the
# Windows user name; this takes it out, and stops if any is left.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$env:USERPROFILE\.rustup" }
$env:PATH += ";$cargo\bin"
$env:CARGO_TARGET_DIR = "$PWD\target\installer"
# the last match wins, so the widest comes first
$env:CARGO_ENCODED_RUSTFLAGS = @("$env:USERPROFILE=home", "$PWD=nightcave", "$rustup=rustup", "$cargo=cargo" |
    ForEach-Object { "--remap-path-prefix=$_" }) -join [char]0x1f

npx tauri build
if ($LASTEXITCODE) { exit $LASTEXITCODE }

$out = "$env:CARGO_TARGET_DIR\release"
$bytes = [IO.File]::ReadAllBytes("$out\nightcave.exe")
foreach ($text in [Text.Encoding]::GetEncoding(28591).GetString($bytes), [Text.Encoding]::Unicode.GetString($bytes)) {
    if ($text.IndexOf("Users\$env:USERNAME", [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw 'The app still contains your user name.' }
}
Get-ChildItem "$out\bundle\nsis\*-setup.exe" | ForEach-Object {
    "$($_.FullName)`n$([math]::Round($_.Length / 1MB, 1)) MB, SHA-256 $((Get-FileHash $_.FullName).Hash)"
}
