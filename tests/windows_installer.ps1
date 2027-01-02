#requires -Version 7.0
param([Parameter(Mandatory)][string]$InstallerPath)

# Run in an expendable Windows CI account. Refuse an existing installation/profile.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows -or $env:CI -ne 'true') { throw 'Use an isolated Windows CI account.' }
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;

namespace NexusInstallerTests {
    public static class Paths {
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, ExactSpelling = true, SetLastError = true)]
        private static extern uint GetLongPathNameW(string path, StringBuilder buffer, uint size);

        public static string LongPath(string path) {
            var buffer = new StringBuilder(32768);
            uint length = GetLongPathNameW(path, buffer, (uint)buffer.Capacity);
            if (length == 0)
                throw new Win32Exception(Marshal.GetLastWin32Error(), "Cannot expand path: " + path);
            if (length >= buffer.Capacity)
                throw new InvalidOperationException("Expanded path is too long: " + path);
            return buffer.ToString();
        }
    }
}
'@
$installer = (Resolve-Path -LiteralPath $InstallerPath).Path
$state = 'HKCU:\Software\Nexus FM\Installer'
$appId = '{8E73292D-4EB4-4708-AE86-498B8AD53891}_is1'
$uninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$appId"
$config = Join-Path $env:APPDATA 'NFM'
$legacy = Join-Path $env:APPDATA 'nexus-fm'
$desktop = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Nexus FM.lnk'
$start = Join-Path ([Environment]::GetFolderPath('Programs')) 'Nexus FM/Nexus FM.lnk'
$menus = @('Directory', 'Directory\Background', 'Drive') | ForEach-Object {
    "HKCU:\Software\Classes\$_\shell\NexusFM.Open"
}
foreach ($path in @($state, $uninstallKey, $config, $legacy, $desktop, (Split-Path $start)) + $menus) {
    if (Test-Path -LiteralPath $path) { throw "Refusing to overwrite an existing user installation: $path" }
}
$root = Join-Path $env:TEMP "Nexus installer test $([guid]::NewGuid().ToString('N'))"
$installDir = Join-Path $root 'Nexus FM žluťoučký'
$environmentKey = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
$hadPath = $environmentKey.GetValueNames() -contains 'Path'
$originalPath = $environmentKey.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
$originalKind = if ($hadPath) { $environmentKey.GetValueKind('Path') } else { [Microsoft.Win32.RegistryValueKind]::ExpandString }

function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}
function Invoke-Setup([string[]]$Extra = @(), [switch]$ExpectFailure) {
    $setupArgs = @('/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/LANG=czech',
        "/DIR=`"$installDir`"", "/LOG=`"$(Join-Path $root "setup-$([guid]::NewGuid().ToString('N')).log")`"") + $Extra
    $process = Start-Process -FilePath $installer -ArgumentList $setupArgs -PassThru -Wait
    Assert-True ($ExpectFailure -eq ($process.ExitCode -ne 0)) "Unexpected Setup exit code: $($process.ExitCode)"
}
function Invoke-Uninstall {
    $process = Start-Process -FilePath (Join-Path $installDir 'unins000.exe') `
        -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -PassThru -Wait
    Assert-True ($process.ExitCode -eq 0) "Uninstall failed: $($process.ExitCode)"
    $deadline = [DateTime]::UtcNow.AddSeconds(15)
    while ((Test-Path -LiteralPath $uninstallKey) -and [DateTime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 100
    }
    Assert-True (-not (Test-Path -LiteralPath $uninstallKey)) 'Uninstall registration remained.'
}
function User-Path {
    return $environmentKey.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
}
function Path-Count {
    return @((User-Path) -split ';' | Where-Object { $_ -ieq $installDir }).Count
}

try {
    New-Item -ItemType Directory -Path $root, $config | Out-Null
    $manifestText = [Text.Encoding]::UTF8.GetString([IO.File]::ReadAllBytes($installer))
    Assert-True ($manifestText -match 'requestedExecutionLevel[^>]+asInvoker') 'Setup does not request asInvoker execution.'
    $settings = Join-Path $config 'favorites.txt'
    $sentinel = "C:\Moje data\žluťoučký`n"
    [IO.File]::WriteAllText($settings, $sentinel)
    $baseline = '%USERPROFILE%\Nexus test sentinel;;' + $originalPath
    $environmentKey.SetValue('Path', $baseline, [Microsoft.Win32.RegistryValueKind]::ExpandString)

    $mutex = [Threading.Mutex]::new($false, 'Local\NexusFM.Running')
    try { Invoke-Setup -ExpectFailure } finally { $mutex.Dispose() }
    Assert-True (-not (Test-Path -LiteralPath $state)) 'A running application did not block Setup.'

    Invoke-Setup -Extra @('/TASKS="desktopicon,addpath,contextmenu"')
    $exe = Join-Path $installDir 'NFM.exe'
    Assert-True (Test-Path -LiteralPath $exe) 'NFM.exe was not installed.'
    Assert-True (Test-Path -LiteralPath (Join-Path $installDir 'LICENSE')) 'Missing license.'
    Assert-True (Test-Path -LiteralPath (Join-Path $installDir 'docs/UZIVATELSKA-PRIRUCKA.md')) 'Missing documentation.'
    foreach ($document in @('README.md', 'README.cs.md', 'CHANGELOG.md', 'CHANGELOG.cs.md', 'docs/USER-GUIDE.md')) {
        Assert-True (Test-Path -LiteralPath (Join-Path $installDir $document)) "Missing bilingual documentation: $document"
    }
    Assert-True ((Path-Count) -eq 1) 'PATH entry missing or duplicated.'
    Assert-True ((User-Path).StartsWith($baseline + ';')) 'Existing PATH content changed.'
    Assert-True ($environmentKey.GetValueKind('Path') -eq 'ExpandString') 'PATH type changed.'
    Assert-True (Test-Path -LiteralPath $desktop) 'Desktop shortcut missing.'
    Assert-True (Test-Path -LiteralPath $start) 'Start shortcut missing.'
    # Read the Unicode target from the Shell property store. The runner's TEMP
    # can use RUNNER~1 while the Shell returns runneradmin: expand 8.3 aliases
    # before comparing, without weakening checks for the file or its arguments.
    $expectedTarget = [NexusInstallerTests.Paths]::LongPath($exe)
    $shell = New-Object -ComObject Shell.Application
    foreach ($shortcutPath in @($start, $desktop)) {
        $folder = $shell.NameSpace((Split-Path -LiteralPath $shortcutPath))
        Assert-True ($null -ne $folder) "Cannot read shortcut folder: $shortcutPath"
        $item = $folder.ParseName([IO.Path]::GetFileName($shortcutPath))
        Assert-True ($null -ne $item) "Cannot read shortcut: $shortcutPath"
        $target = $item.ExtendedProperty('System.Link.TargetParsingPath')
        $arguments = $item.GetLink.Arguments
        $sameTarget = -not [string]::IsNullOrWhiteSpace($target) -and
            (Test-Path -LiteralPath $target -PathType Leaf) -and
            [string]::Equals([NexusInstallerTests.Paths]::LongPath($target), $expectedTarget, [StringComparison]::OrdinalIgnoreCase)
        Assert-True $sameTarget "Incorrect shortcut target in '${shortcutPath}': expected '$exe' (long form '$expectedTarget'), got '$target'."
        Assert-True ($arguments -eq '--gui') "Incorrect shortcut arguments in '${shortcutPath}': expected '--gui', got '$arguments'."
    }
    foreach ($menu in $menus) {
        $command = (Get-Item -LiteralPath "$menu\command").GetValue('')
        $token = if ($menu -like '*Background*') { '%V' } else { '%1' }
        Assert-True ($command -eq "`"$exe`" --gui -- `"$token\.`"") 'Incorrect context command quoting.'
    }
    Assert-True (-not (Test-Path -LiteralPath "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$appId")) 'Machine installation was created.'
    $version = & $exe --version
    Assert-True ($LASTEXITCODE -eq 0 -and $version -match '^Nexus FM \d+\.\d+\.\d+$') 'Installed executable failed.'

    $extra = ';C:\Unrelated added after install'
    $environmentKey.SetValue('Path', (User-Path) + $extra, [Microsoft.Win32.RegistryValueKind]::ExpandString)
    Invoke-Setup  # Same AppId: exercise update without changing the remembered tasks.
    Assert-True ((Path-Count) -eq 1) 'Update duplicated PATH.'
    Assert-True ([IO.File]::ReadAllText($settings) -eq $sentinel) 'Update changed settings.'
    $installedVersion = Get-ItemPropertyValue -LiteralPath $state -Name Version
    Set-ItemProperty -LiteralPath $state -Name Version -Value '999.0.0'
    try { Invoke-Setup -ExpectFailure }
    finally { Set-ItemProperty -LiteralPath $state -Name Version -Value $installedVersion }
    Invoke-Setup -Extra @('/TASKS=""')
    Assert-True ((User-Path) -eq $baseline + $extra) 'Disabling PATH removed unrelated entries.'
    Assert-True (-not (Test-Path -LiteralPath $desktop)) 'Disabling desktop shortcut failed.'
    foreach ($menu in $menus) { Assert-True (-not (Test-Path -LiteralPath $menu)) 'Disabling context menu failed.' }

    Invoke-Setup -Extra @('/TASKS="desktopicon,addpath,contextmenu"')
    $userFile = Join-Path $installDir 'user-note.txt'
    [IO.File]::WriteAllText($userFile, 'Keep untracked user files.')
    Invoke-Uninstall
    Assert-True ((User-Path) -eq $baseline + $extra) 'Uninstall changed unrelated PATH content.'
    Assert-True (-not (Test-Path -LiteralPath $exe)) 'Program remained after uninstall.'
    Assert-True (Test-Path -LiteralPath $userFile) 'Uninstall removed an untracked user file.'
    Assert-True ([IO.File]::ReadAllText($settings) -eq $sentinel) 'Uninstall changed settings.'
    foreach ($path in @($state, $desktop, $start) + $menus) {
        Assert-True (-not (Test-Path -LiteralPath $path)) "Integration remained after uninstall: $path"
    }

    # A PATH entry that was already present is not owned by the installer.
    $preexisting = $baseline + ';"' + $installDir.ToUpperInvariant() + '\"'
    $environmentKey.SetValue('Path', $preexisting, [Microsoft.Win32.RegistryValueKind]::String)
    Invoke-Setup -Extra @('/TASKS="addpath"')
    Assert-True ((User-Path) -eq $preexisting) 'Equivalent PATH entry was duplicated.'
    Invoke-Uninstall
    Assert-True ((User-Path) -eq $preexisting) 'A preexisting PATH entry was removed.'
    Assert-True ($environmentKey.GetValueKind('Path') -eq 'String') 'REG_SZ PATH type changed.'

    $environmentKey.DeleteValue('Path', $false)
    Invoke-Setup -Extra @('/TASKS="addpath"')
    Invoke-Uninstall
    Assert-True (-not ($environmentKey.GetValueNames() -contains 'Path')) 'An installer-created empty PATH value remained.'
    Write-Output 'PASS: installer, update, task changes, PATH ownership, shortcuts, context menus and uninstall.'
} finally {
    try {
        if (Test-Path -LiteralPath (Join-Path $installDir 'unins000.exe')) { Invoke-Uninstall }
    } finally {
        try {
            if ($hadPath) { $environmentKey.SetValue('Path', $originalPath, $originalKind) }
            else { $environmentKey.DeleteValue('Path', $false) }
        } finally { $environmentKey.Dispose() }
        if (Test-Path -LiteralPath $config) { Remove-Item -LiteralPath $config -Recurse -Force }
    }
    # Keep logs in the test root for CI diagnostics; remove only on a successful run externally.
}
