$ErrorActionPreference="Stop"
Set-Location $PSScriptRoot
if(Test-Path ".cargo-local\bin\cargo.exe"){. .\local.ps1}
cargo build --release --locked
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
Copy-Item target\release\terrasprite.exe .\TerraSprite.exe -Force
Compress-Archive -LiteralPath .\TerraSprite.exe -DestinationPath .\TerraSprite-Windows-x64.zip -Force
