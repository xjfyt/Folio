param(
    [Parameter(Mandatory)][string]$PreviousSource,
    [Parameter(Mandatory)][string]$NestedSource,
    [Parameter(Mandatory)][string]$DirectSource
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
            if ($default -ne 'plinth.MD' -or $assoc::Query('.md', 2, 'open') -ne "$dir\Folio.exe" -or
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
foreach ($file in 'icons', 'license.rtf', 'LICENSE', 'NOTICE') {
    Copy-Item -LiteralPath "$bundle/stage/$file" -Destination $stage -Recurse
}
Copy-Item -LiteralPath "$bundle/stage/Folio.ico" -Destination "$stage/plinth.ico"
Copy-Item -LiteralPath "$PreviousSource/path.ps1" -Destination $stage
New-Item -ItemType Directory -Path "$stage/bin" | Out-Null
Copy-Item -LiteralPath "$DirectSource/plinth", "$DirectSource/plinth.cmd" -Destination "$stage/bin"
foreach ($package in 'msi', 'nsis') {
    New-Item -ItemType Directory -Path "$stage/$package" | Out-Null
    [IO.File]::WriteAllText("$stage/$package/plinth-installation", $package + [char]10)
}
# 0.1.3 uses its own helper and markdown-new.nsh for both installation and removal.
& $nsis /V2 /INPUTCHARSET UTF8 "/DOUT_FILE=$stage/markdown-msi.exe" "$DirectSource/markdown-msi.nsi"
if ($LASTEXITCODE) { throw 'makensis failed for 0.1.3 Markdown MSI helper' }
foreach ($file in 'plinth.exe', 'plinth-pty.exe', 'OpenConsole.exe', 'conpty.dll') {
    [IO.File]::WriteAllText("$stage\$file", "old payload for $file")
}
$codes = [ordered]@{
    '0.1.0' = 'D1A01336-29AD-46A8-9568-F7C9323B96E7'
    '0.1.1' = '56FD26ED-E948-4CBC-945A-1634F23AAB83'
    '0.1.2' = '5FB53FBE-0D6C-4088-B8AD-903820EA6A07'
    '0.1.3' = 'BFBFBCA1-1CF7-4529-8436-20F1EB9AC0B6'
}
function New-PreviousInstallers([string]$Old) {
    $folder = switch ($Old) {
        '0.1.3' { $DirectSource }
        '0.1.2' { $NestedSource }
        default { $PreviousSource }
    }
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
        if ($process.ExitCode -notin @(1603, 1638)) { throw "Expected installer conflict, got $($process.ExitCode)" }
    } elseif ($process.ExitCode -notin @(0, 3010)) {
        throw "$file $options failed: $($process.ExitCode)"
    }
}

$hash = (Get-FileHash "$bundle/stage/Folio.exe").Hash
foreach ($old in $codes.Keys) { New-PreviousInstallers $old }
Reset-MarkdownFixture ([Microsoft.Win32.Registry]::CurrentUser)
Reset-MarkdownFixture ([Microsoft.Win32.Registry]::LocalMachine)
foreach ($kind in 'msi', 'nsis') {
    $perUser = $kind -eq 'nsis'
    $hive = if ($perUser) { [Microsoft.Win32.Registry]::CurrentUser } else { [Microsoft.Win32.Registry]::LocalMachine }
    $setup = if ($perUser) { $exe } else { $msi }
    $base = if ($perUser) { "$env:LOCALAPPDATA\Programs" } else { $env:ProgramFiles }
    $shortcut = if ($perUser) { [Environment]::GetFolderPath('Programs') } else { Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Folio' }
    $scope = if ($perUser) { 'HKCU:' } else { 'HKLM:' }
    $pathScope = if ($perUser) { 'User' } else { 'Machine' }
    foreach ($old in @('fresh') + $codes.Keys) {
        Write-Host "Testing $kind $old -> $version"
        $originalDir = switch ($old) {
            '0.1.0' { "$base\plinth" }
            '0.1.1' { "$work\Custom Folio $kind" }
            '0.1.2' { "$work\Folio 0.1.2 $kind" }
            default { "$base\Folio" }
        }
        $dir = if ($old -eq '0.1.0') { "$base\Folio" } else { $originalDir }
        if ((Test-Path $originalDir) -or (Test-Path $dir)) { throw "Unexpected prior installation for $kind $old" }
        if ($old -ne 'fresh') {
            $oldKey = if ($perUser) { $user } else { "HKLM:\$uninstall\{$($codes[$old])}" }
            $custom = $old -in '0.1.1', '0.1.2'
            if ($perUser) {
                $options = if ($custom) { "/D=$originalDir" } else { '' }
                Invoke-Package "$work\$old.exe" "/FILEMENU=1 $options"
            } else {
                $options = if ($custom) { "INSTALLFOLDER=`"$originalDir`"" } else { '' }
                Invoke-Package "$work\$old.msi" "ADDLOCAL=Main,FileMenu $options"
            }
            if ((Get-ItemProperty $oldKey).DisplayVersion -ne $old) { throw "Wrong $kind fixture: $old" }
            if (!(Test-Path "$originalDir\plinth.exe")) { throw "$kind $old fixture in wrong directory" }
            [IO.File]::WriteAllText("$originalDir\keep.md", '文稿')
            if ($old -eq '0.1.0') {
                if ($perUser) { Invoke-Package $msi -Conflict } else { Invoke-Package $exe -Conflict }
                # The new default destination may already contain somebody else's data.
                New-Item -ItemType Directory -Path $dir | Out-Null
                [IO.File]::WriteAllText("$dir\occupied.md", 'unchanged')
                Invoke-Package $setup -Conflict
                if ([IO.File]::ReadAllText("$dir\occupied.md") -cne 'unchanged' -or
                    !(Test-Path "$originalDir\plinth.exe") -or (Get-ItemProperty $oldKey).DisplayVersion -ne $old) {
                    throw "$kind modified an occupied destination or removed the original installation"
                }
                Remove-Item -LiteralPath "$dir\occupied.md"
                [IO.Directory]::Delete($dir, $false)
            }
        }
        # Cover the shared Data template and the reported empty NullFile without
        # a file type separately, reusing our existing install/upgrade test runs.
        if ($old -eq '0.1.2') {
            if (!(Test-Path -LiteralPath 'Registry::HKEY_CLASSES_ROOT\.md\plinth.MD\ShellNew')) {
                throw "$kind 0.1.2 fixture missing nested template"
            }
        } elseif ($old -eq '0.1.3') {
            $classes = "$scope\Software\Classes"
            if ((Get-Item "$classes\.md").GetValue('') -ne 'plinth.MD' -or
                (Get-Item "$classes\.md\ShellNew").GetValue('NullFile') -cne '' -or
                (Get-Item "$classes\plinth.MD\shell\open\command").GetValue('') -ne ('"' + $originalDir + '\plinth.exe" "%1"')) {
                throw "$kind 0.1.3 fixture missing Markdown association or template"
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
            if ((Get-FileHash "$dir\Folio.exe").Hash -ne $hash) { throw "$kind installed the wrong executable" }
            $link = (New-Object -ComObject WScript.Shell).CreateShortcut("$shortcut\Folio.lnk")
            if ($link.TargetPath -ne "$dir\Folio.exe") { throw "$kind changed the shortcut target" }
            if ($perUser) {
                $entry = Get-ItemProperty $user
            } else {
                $entry = @(Get-ChildItem "HKLM:\$uninstall" | Get-ItemProperty | Where-Object DisplayName -eq 'Folio')
                if ($entry.Count -ne 1 -or (Test-Path $user)) { throw 'Duplicate Folio installations' }
                $entry = $entry[0]
            }
            if ($entry.Publisher -cne 'Folio' -or $entry.URLInfoAbout -cne 'https://github.com/xjfyt/Folio') {
                throw "Wrong $kind publisher or homepage"
            }
            if ($entry.InstallLocation.TrimEnd('\') -ne $dir -or $entry.DisplayVersion -ne $version) {
                throw "Wrong $kind installation path or version"
            }
            if ($old -ne 'fresh') {
                if ([IO.File]::ReadAllText("$originalDir\keep.md") -cne '文稿') { throw 'User file changed' }
                foreach ($file in 'plinth.exe', 'plinth-pty.exe', 'plinth.ico', 'plinth-installation', 'bin/plinth', 'bin/plinth.cmd') {
                    if ((Test-Path "$originalDir/$file") -or (Test-Path "$dir/$file")) {
                        throw "$kind $old left $file behind"
                    }
                }
                $pathEntries = [Environment]::GetEnvironmentVariable('Path', $pathScope) -split ';' | ForEach-Object { $_.TrimEnd('\') }
                if ($pathEntries -notcontains "$dir\bin" -or ($dir -ne $originalDir -and $pathEntries -contains "$originalDir\bin")) {
                    throw "$kind $old did not migrate the launcher PATH entry"
                }
                $appPaths = "$scope\Software\Microsoft\Windows\CurrentVersion\App Paths"
                if ((Test-Path "$appPaths\plinth.exe") -or (Get-Item "$appPaths\Folio.exe").GetValue('') -ne "$dir\Folio.exe") {
                    throw "$kind $old did not migrate App Paths"
                }
                $registered = Get-ItemProperty "$scope\Software\RegisteredApplications"
                if ($registered.Plinth -or $registered.Folio -ne 'Software\Plinth\plinth\Capabilities') {
                    throw "$kind $old left a duplicate or missing Default Apps entry"
                }
                # UserChoice may refer to Applications\plinth.exe instead of plinth.MD.
                $legacy = "$scope\Software\Classes\Applications\plinth.exe"
                if ((Get-Item $legacy).GetValueNames() -notcontains 'NoOpenWith' -or
                    (Get-Item "$legacy\shell\open\command").GetValue('') -ne ('"' + $dir + '\Folio.exe" "%1"')) {
                    throw "$kind $old did not preserve the legacy file handler as a hidden alias"
                }
                if (-not (Test-Path "$scope\Software\Classes\SystemFileAssociations\.md\shell\plinth")) {
                    throw "$kind lost the file menu opt-in"
                }
                if (-not $perUser -and (Test-Path $oldKey)) { throw "MSI $old was not replaced" }
            }
        } finally {
            if ($perUser) { Invoke-Package "$dir\uninstall.exe" } else { Invoke-Package $msi -Remove }
        }
        if ($old -ne 'fresh' -and [IO.File]::ReadAllText("$originalDir\keep.md") -cne '文稿') {
            throw "$kind uninstall changed a user file"
        }
        Assert-MarkdownFixture $old $false
        Reset-MarkdownFixture $hive
        if ((Test-Path "$dir\Folio.exe") -or (Test-Path $user) -or (Test-Path $machine) -or
            (Test-Path "$scope\Software\Classes\Applications\plinth.exe\shell\open\command")) {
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
    if ((Get-FileHash "$machineDir\Folio.exe").Hash -ne $hash -or (Get-ItemProperty $user).DisplayVersion -ne '0.1.0') {
        throw 'Mixed installation: machine upgrade failed or changed the per-user installation'
    }
    Invoke-Package $exe
    if ((Get-FileHash "$userDir\Folio.exe").Hash -ne $hash -or (Get-FileHash "$machineDir\Folio.exe").Hash -ne $hash) {
        throw 'Mixed installation: per-user upgrade failed or changed the machine installation'
    }
} finally {
    Invoke-Package $msi -Remove
    Invoke-Package "$userDir\uninstall.exe"
}
