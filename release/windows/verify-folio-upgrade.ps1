param(
    [Parameter(Mandatory)][string]$PreviousSource,
    [Parameter(Mandatory)][string]$NestedSource
)
$ErrorActionPreference = 'Stop'
# These tests exercise real machine and user installations. Never run on a developer PC.
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Folio upgrade verification requires a disposable GitHub-hosted runner'
}
$version = (& node "$PSScriptRoot/../common/version.mjs").Trim()
if ($LASTEXITCODE) { throw 'cannot read the VERSION file' }
$bundle = (Resolve-Path "$PSScriptRoot/../../target/x86_64-pc-windows-msvc/release/bundle").Path
$msi = (Resolve-Path "$bundle/msi/Plinth-$version-windows-x64.msi").Path
$exe = (Resolve-Path "$bundle/nsis/Plinth-$version-windows-x64-setup.exe").Path
$work = Join-Path $env:RUNNER_TEMP 'folio-upgrades'
$stage = Join-Path $work 'stage'
$wix = "${env:ProgramFiles(x86)}\WiX Toolset v3.14\bin"
$nsis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
$uninstall = 'Software\Microsoft\Windows\CurrentVersion\Uninstall'
$user = "HKCU:\$uninstall\plinth"
$machine = 'HKLM:\Software\Plinth\plinth\MSI'
if ((Test-Path $machine) -or (Test-Path $user)) { throw 'Expected a clean runner' }

# Read the effective Shell handler, not just the registration written by the installer.
$assoc = Add-Type -Name Association -Namespace PlinthVerify -PassThru -MemberDefinition @'
[DllImport("shlwapi.dll", CharSet = CharSet.Unicode)]
private static extern int AssocQueryString(uint flags, uint kind, string extension, string verb, System.Text.StringBuilder output, ref uint length);
public static string Query(string extension, uint kind, string verb) {
    uint length = 32768;
    var output = new System.Text.StringBuilder((int)length);
    int hr = AssocQueryString(0, kind, extension, verb, output, ref length);
    if (hr != 0) Marshal.ThrowExceptionForHR(hr);
    return output.ToString();
}
'@

# Only the disposable hosted runner above can exercise these .md fixtures. Retain the
# runner's OpenWithProgids; several candidates must not prevent a missing default.
function Reset-MarkdownFixture([Microsoft.Win32.RegistryKey]$Hive) {
    $md = $Hive.CreateSubKey('Software\Classes\.md')
    $md.DeleteValue('', $false)
    $new = $md.OpenSubKey('ShellNew', $true)
    if ($new) {
        foreach ($name in 'NullFile', 'FileName', 'Data', 'Command') { $new.DeleteValue($name, $false) }
        $empty = $new.ValueCount -eq 0 -and $new.SubKeyCount -eq 0
        $new.Dispose()
        if ($empty) { $md.DeleteSubKey('ShellNew') }
    }
    $md.Dispose()
}

function Assert-MarkdownFixture([string]$Case, [bool]$Installed) {
    $md = [Microsoft.Win32.Registry]::ClassesRoot.OpenSubKey('.md')
    $default = if ($md) { $md.GetValue('') }
    $new = if ($md) { $md.OpenSubKey('ShellNew') }
    try {
        if ($Case -eq '0.1.0') {
            if ($default -cne 'txtfile' -or !$new -or $new.ValueCount -ne 1 -or
                $new.GetValueKind('Data') -ne 'Binary' -or ($new.GetValue('Data') -join ',') -ne '35,32') {
                throw "$kind changed an existing .md handler or Markdown template"
            }
            return
        }
        if ($Installed) {
            if (Test-Path -LiteralPath 'Registry::HKEY_CLASSES_ROOT\.md\plinth.MD\ShellNew') {
                throw "$kind did not retire the 0.1.2 nested template"
            }
            # ASSOCSTR_EXECUTABLE = 2 and ASSOCSTR_FRIENDLYDOCNAME = 3.
            if ($default -ne 'plinth.MD' -or $assoc::Query('.md', 2, 'open') -ne "$dir\plinth.exe" -or
                $assoc::Query('.md', 3, $null) -cne 'Markdown 文档') {
                throw "$kind did not provide a resolvable Markdown document type"
            }
        } elseif ($default) {
            throw "$kind left a dangling Markdown ProgID"
        }
        if ($Installed -or $Case -eq '0.1.1') {
            if (!$new -or $new.GetValueKind('NullFile') -ne 'String' -or $new.GetValue('NullFile') -cne '') {
                throw "$kind did not preserve or install the direct Markdown NullFile"
            }
        } elseif ($new -and $new.GetValueNames() -contains 'NullFile') {
            throw "$kind left a broken Markdown template"
        }
    } finally {
        if ($new) { $new.Dispose() }
        if ($md) { $md.Dispose() }
    }
}

# Rebuild the historical installers. 0.1.0 and 0.1.1 used identical sources. Keep the released
# ProductCodes and replace only large payloads with small stand-ins that are never run.
New-Item -ItemType Directory -Path $stage -Force | Out-Null
foreach ($file in 'icons', 'bin', 'msi', 'nsis', 'license.rtf', 'LICENSE', 'NOTICE', 'plinth.ico') {
    Copy-Item -LiteralPath "$bundle/stage/$file" -Destination $stage -Recurse
}
Copy-Item -LiteralPath "$PreviousSource/path.ps1" -Destination $stage
foreach ($file in 'plinth.exe', 'plinth-pty.exe', 'OpenConsole.exe', 'conpty.dll') {
    [IO.File]::WriteAllText("$stage\$file", "old payload for $file")
}
$codes = [ordered]@{
    '0.1.0' = 'D1A01336-29AD-46A8-9568-F7C9323B96E7'
    '0.1.1' = '56FD26ED-E948-4CBC-945A-1634F23AAB83'
    '0.1.2' = '5FB53FBE-0D6C-4088-B8AD-903820EA6A07'
}
function New-PreviousInstallers([string]$Old) {
    $folder = if ($Old -eq '0.1.2') { $NestedSource } else { $PreviousSource }
    $source = Get-Content -LiteralPath "$folder/installer.wxs" -Raw
    $source.Replace('<Product Id="*"', ('<Product Id="' + $codes[$Old] + '"')) |
        Set-Content "$work/$Old.wxs" -Encoding utf8
    & "$wix/candle.exe" -nologo -arch x64 "-dVersion=$Old" "-dSource=$stage" -out "$work\$Old.wixobj" "$work\$Old.wxs"
    if ($LASTEXITCODE) { throw "candle failed for $Old" }
    & "$wix/light.exe" -nologo -sw1076 -ext WixUIExtension -cultures:zh-cn -out "$work\$Old.msi" "$work\$Old.wixobj"
    if ($LASTEXITCODE) { throw "light failed for $Old" }
    & $nsis /V2 /INPUTCHARSET UTF8 "/DVERSION=$Old" "/DVIVERSION=$Old.0" "/DSOURCE=$stage" "/DOUT_FILE=$work\$Old.exe" "$folder/installer.nsi"
    if ($LASTEXITCODE) { throw "makensis failed for $Old" }
}
function Invoke-Package([string]$File, [string]$Options = '', [switch]$Remove, [switch]$Conflict) {
    if ($File.EndsWith('.msi')) {
        $command = if ($Remove) { '/x' } else { '/i' }
        $options = "$command `"$File`" /qn /norestart $Options"
        $file = 'msiexec.exe'
    } else {
        $options = "/S $Options"
    }
    $process = Start-Process $file -ArgumentList $options.Trim() -Wait -PassThru
    if ($Conflict) {
        if ($process.ExitCode -notin @(1603, 1638)) { throw "Expected cross-installer rejection, got $($process.ExitCode)" }
    } elseif ($process.ExitCode -notin @(0, 3010)) {
        throw "$file $options failed: $($process.ExitCode)"
    }
}

$hash = (Get-FileHash "$bundle/stage/plinth.exe").Hash
foreach ($old in $codes.Keys) { New-PreviousInstallers $old }
Reset-MarkdownFixture ([Microsoft.Win32.Registry]::CurrentUser)
Reset-MarkdownFixture ([Microsoft.Win32.Registry]::LocalMachine)
foreach ($kind in 'msi', 'nsis') {
    $perUser = $kind -eq 'nsis'
    $hive = if ($perUser) { [Microsoft.Win32.Registry]::CurrentUser } else { [Microsoft.Win32.Registry]::LocalMachine }
    $setup = if ($perUser) { $exe } else { $msi }
    $base = if ($perUser) { "$env:LOCALAPPDATA\Programs" } else { $env:ProgramFiles }
    $shortcut = if ($perUser) { [Environment]::GetFolderPath('Programs') } else { Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Folio' }
    foreach ($old in 'fresh', '0.1.0', '0.1.1', '0.1.2') {
        Write-Host "Testing $kind $old -> $version"
        $dir = switch ($old) {
            'fresh' { "$base\Folio" }
            '0.1.0' { "$base\plinth" }
            '0.1.1' { "$work\Custom Folio $kind" }
            '0.1.2' { "$work\Folio 0.1.2 $kind" }
        }
        if (Test-Path $dir) { throw "Unexpected prior installation at $dir" }
        if ($old -ne 'fresh') {
            $oldKey = if ($perUser) { $user } else { "HKLM:\$uninstall\{$($codes[$old])}" }
            if ($perUser) {
                $options = if ($old -ne '0.1.0') { "/D=$dir" } else { '' }
                Invoke-Package "$work\$old.exe" "/FILEMENU=1 $options"
            } else {
                $options = if ($old -ne '0.1.0') { "INSTALLFOLDER=`"$dir`"" } else { '' }
                Invoke-Package "$work\$old.msi" "ADDLOCAL=Main,FileMenu $options"
            }
            if ((Get-ItemProperty $oldKey).DisplayVersion -ne $old) { throw "Wrong $kind fixture: $old" }
            [IO.File]::WriteAllText("$dir\keep.md", '文稿')
            if ($old -eq '0.1.0') {
                if ($perUser) { Invoke-Package $msi -Conflict } else { Invoke-Package $exe -Conflict }
            }
        }
        # Cover the shared Data template and the reported empty NullFile without
        # a file type separately, reusing our existing install/upgrade test runs.
        if ($old -eq '0.1.2') {
            if (!(Test-Path -LiteralPath 'Registry::HKEY_CLASSES_ROOT\.md\plinth.MD\ShellNew')) {
                throw "$kind 0.1.2 fixture missing nested template"
            }
        } elseif ($old -ne 'fresh') {
            $md = $hive.CreateSubKey('Software\Classes\.md')
            $new = $md.CreateSubKey('ShellNew')
            if ($old -eq '0.1.0') {
                $md.SetValue('', 'txtfile')
                $new.SetValue('Data', [byte[]](35, 32), 'Binary')
            } else {
                $new.SetValue('NullFile', '')
            }
            $new.Dispose()
            $md.Dispose()
        }
        # Deliberately omit /D and INSTALLFOLDER, as when opening a downloaded installer.
        Invoke-Package $setup
        try {
            Assert-MarkdownFixture $old $true
            if ((Get-FileHash "$dir\plinth.exe").Hash -ne $hash) { throw "$kind installed the wrong executable" }
            $link = (New-Object -ComObject WScript.Shell).CreateShortcut("$shortcut\Folio.lnk")
            if ($link.TargetPath -ne "$dir\plinth.exe") { throw "$kind changed the shortcut target" }
            if ($perUser) {
                $entry = Get-ItemProperty $user
            } else {
                $entry = @(Get-ChildItem "HKLM:\$uninstall" | Get-ItemProperty | Where-Object DisplayName -eq 'Folio')
                if ($entry.Count -ne 1 -or (Test-Path $user)) { throw 'Duplicate Folio installations' }
                $entry = $entry[0]
            }
            if ($entry.InstallLocation.TrimEnd('\') -ne $dir -or $entry.DisplayVersion -ne $version) {
                throw "Wrong $kind installation path or version"
            }
            if ($old -ne 'fresh') {
                if ([IO.File]::ReadAllText("$dir\keep.md") -cne '文稿') { throw 'User file changed' }
                $scope = if ($perUser) { 'HKCU:' } else { 'HKLM:' }
                if (-not (Test-Path "$scope\Software\Classes\SystemFileAssociations\.md\shell\plinth")) {
                    throw "$kind lost the file menu opt-in"
                }
                if (-not $perUser -and (Test-Path $oldKey)) { throw "MSI $old was not replaced" }
            }
        } finally {
            if ($perUser) { Invoke-Package "$dir\uninstall.exe" } else { Invoke-Package $msi -Remove }
        }
        Assert-MarkdownFixture $old $false
        Reset-MarkdownFixture $hive
        if ((Test-Path "$dir\plinth.exe") -or (Test-Path $user) -or (Test-Path $machine)) {
            throw "Incomplete $kind uninstall"
        }
    }
}

# The reported machine already had both scopes installed. Neither version should
# prevent updating the other, and upgrading one must leave the other untouched.
Write-Host "Testing coexisting per-user 0.1.0 and machine 0.1.1 -> $version"
$userDir = "$work\Mixed user"
$machineDir = "$work\Mixed machine"
Invoke-Package "$work\0.1.0.exe" "/D=$userDir"
Invoke-Package "$work\0.1.1.msi" "INSTALLFOLDER=`"$machineDir`""
try {
    Invoke-Package $msi
    if ((Get-FileHash "$machineDir\plinth.exe").Hash -ne $hash -or (Get-ItemProperty $user).DisplayVersion -ne '0.1.0') {
        throw 'Mixed installation: machine upgrade failed or changed the per-user installation'
    }
    Invoke-Package $exe
    if ((Get-FileHash "$userDir\plinth.exe").Hash -ne $hash -or (Get-FileHash "$machineDir\plinth.exe").Hash -ne $hash) {
        throw 'Mixed installation: per-user upgrade failed or changed the machine installation'
    }
} finally {
    Invoke-Package $msi -Remove
    Invoke-Package "$userDir\uninstall.exe"
}
