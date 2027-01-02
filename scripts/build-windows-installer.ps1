#requires -Version 7.0
[CmdletBinding()]
param(
    [string]$BinaryPath,
    [string]$IsccPath,
    [string]$OutputDirectory = 'dist/windows',
    [switch]$SkipBuild,
    [switch]$Sign
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows) { throw 'Build the Windows installer on Windows with PowerShell 7.' }
$repoRoot = Split-Path $PSScriptRoot -Parent
$output = [IO.Path]::GetFullPath($OutputDirectory, $repoRoot)
$work = Join-Path $repoRoot "target/windows-installer/$([guid]::NewGuid().ToString('N'))"
$stage = Join-Path $work 'payload'
$compiled = Join-Path $work 'output'
$signCache = Join-Path $work 'signed-uninstaller'

Push-Location $repoRoot
try {
    $metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo package metadata.' }
    $package = @($metadata.packages | Where-Object name -EQ 'NFM')
    if ($package.Count -ne 1) { throw 'Expected exactly one NFM package.' }
    $version = $package[0].version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'The installer requires a numeric major.minor.patch version.' }

    if (-not $SkipBuild) {
        cargo build --release --locked --target x86_64-pc-windows-msvc `
            --config "target.x86_64-pc-windows-msvc.rustflags=['-C','target-feature=+crt-static']"
        if ($LASTEXITCODE -ne 0) { throw 'Windows MSVC release build failed.' }
    }
    if (-not $BinaryPath) { $BinaryPath = 'target/x86_64-pc-windows-msvc/release/NFM.exe' }
    $binary = [IO.Path]::GetFullPath($BinaryPath, $repoRoot)
    $binaryInfo = (Get-Item -LiteralPath $binary).VersionInfo
    if ($binaryInfo.ProductName -ne 'Nexus FM' -or $binaryInfo.FileVersion -ne $version) {
        throw 'NFM.exe identity/version does not match Cargo.toml. Rebuild before packaging.'
    }
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($binary))
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw 'NFM.exe is not a PE executable.' }
        $reader.BaseStream.Position = 0x3c
        $peOffset = $reader.ReadUInt32()
        $reader.BaseStream.Position = $peOffset
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw 'The installer requires an x86-64 Windows executable.'
        }
    } finally { $reader.Dispose() }

    if (-not $IsccPath) {
        $iscc = Get-Command ISCC.exe -ErrorAction SilentlyContinue
        if ($iscc) { $IsccPath = $iscc.Source }
        else {
            foreach ($base in @(${env:ProgramFiles}, ${env:ProgramFiles(x86)}, $env:LOCALAPPDATA)) {
                if (-not $base) { continue }
                foreach ($relative in @('Inno Setup 7/ISCC.exe', 'Programs/Inno Setup 7/ISCC.exe')) {
                    $candidate = Join-Path $base $relative
                    if (Test-Path -LiteralPath $candidate) { $IsccPath = $candidate; break }
                }
                if ($IsccPath) { break }
            }
        }
    }
    if (-not $IsccPath) { throw 'Install Inno Setup 7 or supply -IsccPath.' }
    $IsccPath = (Resolve-Path -LiteralPath $IsccPath).Path
    New-Item -ItemType Directory -Path $stage, $compiled, $signCache, $output -Force | Out-Null
    Copy-Item -LiteralPath $binary -Destination (Join-Path $stage 'NFM.exe')
    foreach ($name in @('README.md', 'README.cs.md', 'CHANGELOG.md', 'CHANGELOG.cs.md', 'LICENSE', 'docs', 'notices')) {
        Copy-Item -LiteralPath (Join-Path $repoRoot $name) -Destination $stage -Recurse
    }
    $compilerLicense = Join-Path (Split-Path $IsccPath) 'license.txt'
    if (-not (Test-Path -LiteralPath $compilerLicense)) {
        throw 'Inno Setup license.txt is missing beside ISCC.exe.'
    }
    Copy-Item -LiteralPath $compilerLicense -Destination (Join-Path $stage 'notices/InnoSetup.txt') -Force
    $compilerVersion = (Get-Item -LiteralPath $IsccPath).VersionInfo.ProductVersion
    $assets = New-Item -ItemType Directory -Path (Join-Path $stage 'assets')
    Get-ChildItem -LiteralPath (Join-Path $repoRoot 'assets') -Filter 'nexus-fm*' |
        Where-Object Extension -In @('.ico', '.svg', '.png') |
        Copy-Item -Destination $assets.FullName

    $sysroot = (rustc --print sysroot).Trim()
    if ($LASTEXITCODE -ne 0) { throw 'Cannot determine the Rust toolchain.' }
    $toolchain = rustc --version
    if ($LASTEXITCODE -ne 0) { throw 'Cannot determine the Rust version.' }
    $rustNotices = Join-Path $sysroot 'share/doc/rust/COPYRIGHT-library.html'
    if (-not (Test-Path -LiteralPath $rustNotices)) {
        throw 'Rust standard-library notices are missing. Run: rustup component add rust-docs'
    }
    Copy-Item -LiteralPath $rustNotices `
        -Destination (Join-Path $stage 'notices/COPYRIGHT-library.html') -Force
    "Rust standard-library notices copied from: $toolchain" |
        Set-Content -LiteralPath (Join-Path $stage 'notices/RUST-TOOLCHAIN.txt') -Encoding utf8NoBOM

    $compilerArgs = @("/DAppVersion=$version", "/DPayloadDir=$stage", "/DOutputDir=$compiled")
    if ($Sign) {
        $signScript = Join-Path $repoRoot 'packaging/windows/Sign.ps1'
        & $signScript -FilePath (Join-Path $stage 'NFM.exe')
        $pwsh = (Get-Command pwsh.exe).Source.Replace('$', '$$')
        $escapedScript = $signScript.Replace('$', '$$')
        $hook = '$q' + $pwsh + '$q -NoProfile -File $q' + $escapedScript + '$q -FilePath $f'
        $compilerArgs += @('/DSignedBuild=1', "/DSignCacheDir=$signCache", "/Snexusfm=$hook")
    }
    $compilerArgs += (Join-Path $repoRoot 'packaging/windows/nexus-fm.iss')
    & $IsccPath @compilerArgs
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compilation failed.' }
    $fileName = "NexusFM-$version-windows-x64-setup.exe"
    $generated = Join-Path $compiled $fileName
    if ($Sign -and (Get-AuthenticodeSignature -LiteralPath $generated).Status -ne 'Valid') {
        throw 'The final installer signature is not valid.'
    }
    $installer = Join-Path $output $fileName
    Copy-Item -LiteralPath $generated -Destination $installer -Force
    $hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $([IO.Path]::GetFileName($installer))" |
        Set-Content -LiteralPath "$installer.sha256" -Encoding ascii
    [ordered]@{
        product = 'Nexus FM'; version = $version; architecture = 'x64'
        signed = [bool]$Sign; sha256 = $hash; rust = $toolchain; installer_compiler = $compilerVersion
    } | ConvertTo-Json | Set-Content -LiteralPath "$installer.json" -Encoding utf8NoBOM
    Write-Output "Installer: $installer"
} finally {
    Pop-Location
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
