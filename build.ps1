param(
    [string]$Target,
    [string]$OutputDirectory = $PSScriptRoot
)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (Test-Path '.cargo-local\bin\cargo.exe') { . .\local.ps1 }

# Use the exact executable and generated artwork from this Cargo invocation.
# The target directory can also contain older builds for other toolchains.
$buildArgs = @('build', '--release', '--locked', '--message-format=json-render-diagnostics')
if ($Target) { $buildArgs += @('--target', $Target) }
$scriptOutputs = @{}
$application = $null
cargo @buildArgs | ForEach-Object {
    $message = ConvertFrom-Json -InputObject $_
    if ($message.reason -eq 'build-script-executed') {
        $scriptOutputs[$message.package_id] = $message.out_dir
    } elseif ($message.reason -eq 'compiler-artifact' -and $message.target.name -eq 'terrasprite' -and $message.executable) {
        $application = $message
    }
}
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
if (!$application -or !$scriptOutputs[$application.package_id]) { throw 'Missing TerraSprite build output.' }
$generated = $scriptOutputs[$application.package_id]

# Package only distribution files. Never collect a user's icons, atlas or project files.
$runtime = [ordered]@{
    'TerraSprite.exe' = $application.executable
    'assets/icons/application.png' = Join-Path $generated 'application.png'
    'assets/TerraSprite.ico' = Join-Path $generated 'TerraSprite.ico'
    'assets/TerraSpriteLogo.png' = Join-Path $generated 'TerraSpriteLogo.png'
    'assets/TerraSprite.resources.json' = Join-Path $generated 'TerraSprite.resources.json'
}
$sources = [ordered]@{}
foreach ($name in 'README.md', 'PIXELARTICONS-LICENSE.txt', 'locales/ui.txt', 'fonts/words.txt') {
    $runtime.Add($name, (Join-Path $PSScriptRoot $name))
    $sources.Add("source/$name", $runtime[$name])
}
foreach ($category in 'menus', 'tools', 'ui') {
    foreach ($icon in Get-ChildItem -LiteralPath "src/default-icons/$category" -File -Filter '*.png') {
        $runtime.Add("assets/icons/$category/$($icon.Name)", $icon.FullName)
        $sources.Add("source/src/default-icons/$category/$($icon.Name)", $icon.FullName)
    }
}
foreach ($font in Get-ChildItem -LiteralPath 'fonts' -File) {
    if ($font.Extension -eq '.ttf' -or $font.Name -like '*-OFL.txt') {
        $runtime.Add("fonts/$($font.Name)", $font.FullName)
        $sources.Add("source/fonts/$($font.Name)", $font.FullName)
    }
}
foreach ($name in '.github/workflows/windows.yml', '.gitignore', 'Cargo.lock', 'Cargo.toml',
    'TerraSpriteLogo.aseprite', 'build.ps1', 'build.rs', 'local.ps1',
    'fonts/build_scripts.py', 'fonts/build_ui_font.py', 'src/resources-59c12d6.json') {
    $sources.Add("source/$name", (Join-Path $PSScriptRoot $name))
}
foreach ($file in Get-ChildItem -LiteralPath src -File -Recurse -Filter '*.rs') {
    $relative = $file.FullName.Substring($PSScriptRoot.Length + 1).Replace('\', '/')
    $sources.Add("source/$relative", $file.FullName)
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
function Write-TerraSpriteZip([string]$Path, [System.Collections.IDictionary]$Files) {
    $buffer = [IO.MemoryStream]::new()
    try {
        $zip = [IO.Compression.ZipArchive]::new($buffer, [IO.Compression.ZipArchiveMode]::Create, $true)
        try {
            foreach ($item in $Files.GetEnumerator()) {
                [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $item.Value, $item.Key)
            }
        } finally {
            $zip.Dispose()
        }
        [IO.File]::WriteAllBytes($Path, $buffer.ToArray())
    } finally {
        $buffer.Dispose()
    }
    Write-Host "Created $Path ($($Files.Count) files)"
}

$output = [IO.Directory]::CreateDirectory($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory))
Copy-Item -LiteralPath $application.executable -Destination (Join-Path $output.FullName 'TerraSprite.exe') -Force
Write-TerraSpriteZip (Join-Path $output.FullName 'TerraSprite-Windows-x64.zip') $runtime
Write-TerraSpriteZip (Join-Path $output.FullName 'TerraSprite-Windows-x64-with-source.zip') ($runtime + $sources)
