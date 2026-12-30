param(
    [Parameter(Mandatory)][ValidateSet('installers', 'portable')][string]$Phase,
    [string]$Target = 'x86_64-pc-windows-msvc'
)
$ErrorActionPreference = 'Stop'
$targets = @{
    'x86_64-pc-windows-msvc'  = @{ Platform = 'windows-x64'; WixArch = 'x64' }
    'aarch64-pc-windows-msvc' = @{ Platform = 'windows-arm64'; WixArch = 'arm64' }
}
$targetInfo = $targets[$Target]
if (-not $targetInfo) { throw "unsupported Windows target: $Target" }
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$version = (& node "$PSScriptRoot/../common/version.mjs").Trim()
if ($LASTEXITCODE -ne 0) { throw 'cannot read the VERSION file' }
$config = Get-Content "$env:RUNNER_TEMP/build-config.json" -Raw | ConvertFrom-Json
if ($config.version -ne $version) { throw 'build configuration does not match the VERSION file' }
$release = "$root/target/$Target/release"
$bundle = "$release/bundle"
$stage = "$bundle/stage"
# The signed upstream feed uses this bundle stem. The Folio workflow names downloads separately.
$stem = "Plinth-$version-$($targetInfo.Platform)"
New-Item -ItemType Directory -Force $stage | Out-Null
foreach ($name in @('folio.exe', 'folio-pty.exe', 'conpty.dll', 'OpenConsole.exe')) {
    if (-not (Test-Path "$release/$name")) { throw "missing $name" }
    $installedName = $name -creplace '^folio', 'Folio'
    Copy-Item "$release/$name" "$stage/$installedName" -Force
}
Copy-Item "$root/LICENSE", "$root/NOTICE" $stage -Force
Copy-Item "$bundle/icons/folio.ico" "$stage/Folio.ico" -Force
# WSL runs bin/Folio with sh, which rejects CRLF line endings however the source was checked out.
New-Item -ItemType Directory -Force "$stage/bin" | Out-Null
$launcher = [IO.File]::ReadAllText("$PSScriptRoot/folio").Replace("`r`n", "`n")
[IO.File]::WriteAllText("$stage/bin/Folio", $launcher, (New-Object Text.UTF8Encoding $false))
Copy-Item "$PSScriptRoot/folio.cmd" "$stage/bin/Folio.cmd" -Force
Copy-Item "$PSScriptRoot/path.ps1", "$PSScriptRoot/close-folio.ps1" $stage -Force
# Document icons for the file types, one per group of types (see installer.nsi).
New-Item -ItemType Directory -Force "$stage/icons" | Out-Null
Copy-Item "$PSScriptRoot/icons/*.ico" "$stage/icons" -Force
if ($Phase -eq 'portable') {
    $portable = "$bundle/portable"
    New-Item -ItemType Directory -Force $portable | Out-Null
    # A data folder beside Folio.exe keeps settings and state out of the user profile; the readme
    # inside also keeps Compress-Archive from dropping the folder as empty.
    New-Item -ItemType Directory -Force "$stage/data" | Out-Null
    Copy-Item "$PSScriptRoot/portable-data-readme.txt" "$stage/data/README.txt" -Force
    # Never ship stale launchers or personal data from a previously used stage.
    foreach ($dir in 'bin', 'data') {
        $expected = if ($dir -eq 'bin') { @('Folio', 'Folio.cmd') } else { @('README.txt') }
        foreach ($item in Get-ChildItem -LiteralPath "$stage/$dir" -Force) {
            if ($item.PSIsContainer -or $item.Name -cnotin $expected) {
                throw "unexpected portable file: $($item.FullName)"
            }
        }
    }
    # Enumerate the files: installer markers never enter a portable archive.
    Compress-Archive -Path "$stage/Folio.exe", "$stage/Folio-pty.exe", "$stage/conpty.dll", "$stage/OpenConsole.exe", "$stage/bin", "$stage/data", "$stage/LICENSE", "$stage/NOTICE", "$stage/Folio.ico" -DestinationPath "$portable/$stem-portable.zip" -Force
    return
}

New-Item -ItemType Directory -Force "$stage/nsis", "$stage/msi", "$bundle/nsis", "$bundle/msi" | Out-Null
[IO.File]::WriteAllText("$stage/nsis/Folio-installation", "nsis`n")
[IO.File]::WriteAllText("$stage/msi/Folio-installation", "msi`n")
$makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
$wix = "${env:ProgramFiles(x86)}\WiX Toolset v3.14\bin"
if (-not (Test-Path $makensis) -or -not (Test-Path "$wix/candle.exe")) { throw 'NSIS 3.11 and WiX 3.14.1 are required' }
$numericVersion = (($config.msiVersion.Split('.') + @('0', '0', '0', '0'))[0..3] -join '.')
$nsis = "$bundle/nsis/$stem-setup.exe"
$nsisArgs = @('/V2', '/INPUTCHARSET', 'UTF8', "/DVERSION=$version", "/DVIVERSION=$numericVersion", "/DSOURCE=$stage", "/DOUT_FILE=$nsis")
if ($env:WINDOWS_CERTIFICATE_THUMBPRINT) {
    $nsisArgs += @("/DSIGN_SCRIPT=$PSScriptRoot/sign.ps1", "/DTARGET=$Target")
}
& $makensis @nsisArgs "$root/release/windows/installer.nsi"
if ($LASTEXITCODE -ne 0) { throw "makensis failed with $LASTEXITCODE" }
& $makensis /V2 /INPUTCHARSET UTF8 "/DOUT_FILE=$stage/markdown-msi.exe" "$PSScriptRoot/markdown-msi.nsi"
if ($LASTEXITCODE -ne 0) { throw "Markdown registration helper compilation failed: $LASTEXITCODE" }
& "$PSScriptRoot/sign.ps1" -Target $Target -FilePath "$stage/markdown-msi.exe"

# WiX's license dialog consumes RTF; escape the plain-ASCII LICENSE file without a new dependency.
$license = (Get-Content "$root/LICENSE" -Raw).Replace('\', '\\').Replace('{', '\{').Replace('}', '\}').Replace("`r", '').Replace("`n", '\par ')
[IO.File]::WriteAllText("$stage/license.rtf", "{\rtf1\ansi $license}")
$msi = "$bundle/msi/$stem.msi"
& "$wix/candle.exe" -nologo -arch $targetInfo.WixArch "-dVersion=$($config.msiVersion)" "-dSource=$stage" -out "$stage/installer.wixobj" "$root/release/windows/installer.wxs"
if ($LASTEXITCODE -ne 0) { throw "candle failed with $LASTEXITCODE" }
& "$wix/light.exe" -nologo -ext WixUIExtension -cultures:zh-cn -out $msi "$stage/installer.wixobj"
if ($LASTEXITCODE -ne 0) { throw "light failed with $LASTEXITCODE" }
& "$PSScriptRoot/sign.ps1" -Target $Target -FilePath @($nsis, $msi)
