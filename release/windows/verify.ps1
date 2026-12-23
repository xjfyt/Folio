param([string]$Target = 'x86_64-pc-windows-msvc')
$ErrorActionPreference = 'Stop'
$platform = switch ($Target) {
    'x86_64-pc-windows-msvc'  { 'windows-x64' }
    'aarch64-pc-windows-msvc' { 'windows-arm64' }
    default { throw "unsupported Windows target: $Target" }
}
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$version = (& node "$PSScriptRoot/../common/version.mjs").Trim()
if ($LASTEXITCODE -ne 0) { throw 'cannot read the VERSION file' }
$bundle = "$root/target/$Target/release/bundle"
$work = Join-Path $env:RUNNER_TEMP 'plinth-installer-verification'
New-Item -ItemType Directory -Force $work | Out-Null
$update = "$root/crates/plinth-app/src/updates/installer/update.ps1"
# The NSIS installer changes the user's Path and the MSI changes the machine's.
function Get-CommandPath([string]$Kind) {
    $scope = if ($Kind -eq 'nsis') { 'User' } else { 'Machine' }
    @([Environment]::GetEnvironmentVariable('Path', $scope) -split ';' | ForEach-Object { $_.TrimEnd('\') })
}
$payloadFiles = @('Folio.ico', 'Folio.exe', 'Folio-pty.exe', 'conpty.dll', 'OpenConsole.exe', 'bin/Folio', 'bin/Folio.cmd')
function Assert-FolioPayload([string]$Path, [string]$Package) {
    $required = $payloadFiles
    if ($Package -eq 'portable') { $required += 'data/README.txt' } else { $required += 'Folio-installation' }
    foreach ($file in $required) {
        if (!(Test-Path -LiteralPath "$Path/$file" -PathType Leaf) -or
            (Get-Item -LiteralPath "$Path/$file").Name -cne (Split-Path $file -Leaf)) {
            throw "${Package}: missing or incorrectly named $file"
        }
    }
    foreach ($file in 'plinth.exe', 'plinth-pty.exe', 'plinth.ico', 'plinth-installation', 'bin/plinth', 'bin/plinth.cmd') {
        if (Test-Path -LiteralPath "$Path/$file") { throw "${Package}: unexpected legacy file $file" }
    }
    foreach ($file in 'bin/Folio', 'bin/Folio.cmd') {
        $launcher = Get-Content -LiteralPath "$Path/$file" -Raw
        if ($launcher -cnotmatch 'Folio\.exe" --launcher' -or $launcher -match 'plinth\.exe') {
            throw "${Package}: incorrect executable in $file"
        }
        if ($file -eq 'bin/Folio' -and $launcher.Contains([char]13)) { throw "${Package}: $file has CRLF line endings" }
    }
}
# Snapshot native registrations before installing. Controlled fixtures run separately.
function Get-ExtensionDefault([string]$Type) {
    $key = Get-Item -LiteralPath "$classes\.$Type" -ErrorAction SilentlyContinue
    if ($key) { $key.GetValue('') }
}
function Get-SharedMarkdownTemplate {
    # Preserve existing templates, including a NullFile with an empty string.
    $key = Get-Item -LiteralPath "$classes\.md\ShellNew" -ErrorAction SilentlyContinue
    if (-not $key -or !$key.ValueCount) { return }
    $values = foreach ($name in ($key.GetValueNames() | Sort-Object)) {
        [ordered]@{ name = $name; kind = $key.GetValueKind($name); data = $key.GetValue($name, $null, 'DoNotExpandEnvironmentNames') }
    }
    ConvertTo-Json -Compress -Depth 4 -InputObject @($values)
}
function Assert-ShellIntegration([bool]$FileMenu, [bool]$FolderMenu) {
    if ($sharedTemplate -and (Get-SharedMarkdownTemplate) -cne $sharedTemplate) {
        throw "${kind}: changed a shared Markdown template"
    }
    if (Test-Path -LiteralPath "$classes\.md\plinth.MD\ShellNew") {
        throw "${kind}: obsolete nested Markdown template"
    }
    $merged = Get-Item -LiteralPath 'Registry::HKEY_CLASSES_ROOT\.md'
    if (-not $merged.GetValue('')) { throw "${kind}: Explorer New needs a Markdown ProgID" }
    if (-not $existingNew) {
        $new = Get-Item -LiteralPath 'Registry::HKEY_CLASSES_ROOT\.md\ShellNew'
        if ($new.GetValueKind('NullFile') -ne 'String' -or $new.GetValue('NullFile') -cne '') {
            throw "${kind}: Explorer New must create an empty .md document"
        }
    }
    if ((Get-Item -LiteralPath "$classes\plinth.MD").GetValue('') -cne 'Markdown 文档') {
        throw "${kind}: wrong name for a new Markdown document"
    }
    foreach ($type in @('md', 'markdown')) {
        $current = Get-ExtensionDefault $type
        if (($type -ne 'md' -or $defaults[$type]) -and $current -cne $defaults[$type]) {
            throw "${kind}: default for .$type changed"
        }
        $listed = Get-ItemProperty -LiteralPath "$classes\.$type\OpenWithProgids" -ErrorAction SilentlyContinue
        if ($null -eq $listed."plinth.$type") { throw "${kind}: Folio absent from Open With for .$type" }
    }
    foreach ($path in @('SystemFileAssociations\.json', 'SystemFileAssociations\.md', 'SystemFileAssociations\.markdown', 'Directory', 'Directory\Background')) {
        $key = "$classes\$path\shell\plinth"
        $folder = $path.StartsWith('Directory')
        $enabled = if ($folder) { $FolderMenu } else { $FileMenu }
        if ((Test-Path -LiteralPath $key) -ne $enabled) { throw "${kind}: unexpected context menu state under $path" }
        if (-not $enabled) { continue }
        $verb = Get-ItemProperty -LiteralPath $key
        $label = if ($folder) { '在 Folio 中打开' } else { '用 Folio 打开' }
        if ($verb.'(default)' -cne $label -or $verb.Position -ne 'Bottom') { throw "${kind}: invalid label or position under $path" }
        if ($verb.Icon -ne "$directory\Folio.exe,0") { throw "${kind}: wrong icon under ${path}: $($verb.Icon)" }
        $argument = if ($folder) { '%V' } else { '%1' }
        $command = (Get-ItemProperty -LiteralPath "$key\command").'(default)'
        if ($command -ne "`"$directory\Folio.exe`" `"$argument`"") { throw "${kind}: wrong command under ${path}: $command" }
    }
}
function Assert-StartMenuShortcut {
    $path = Join-Path $menu 'Folio.lnk'
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "${kind}: missing shortcut at $path"
    }
    # WScript.Shell converts the link filename through the system ANSI code page.
    # Explorer reads Unicode link names even on the English Windows runner.
    $target = $explorer.NameSpace($menu).ParseName('Folio.lnk').GetLink.Path
    if ($target -ne "$directory\Folio.exe") {
        throw "${kind}: shortcut at $path points to '$target', expected '$directory\Folio.exe'"
    }
    if (Test-Path -LiteralPath $legacy) { throw "${kind}: duplicate shortcut at $legacy" }
}
$explorer = New-Object -ComObject Shell.Application
# File associations and the file manager take the icon from the executable itself.
$shell = Add-Type -Name Shell -Namespace PlinthVerify -PassThru -MemberDefinition '[DllImport("shell32.dll", CharSet = CharSet.Unicode)] public static extern uint ExtractIconEx(string file, int index, IntPtr large, IntPtr small, uint count);'
if ($shell::ExtractIconEx("$bundle/stage/Folio.exe", -1, [IntPtr]::Zero, [IntPtr]::Zero, 0) -lt 1) { throw 'Folio.exe has no embedded icon' }
# The taskbar can fall back to the executable's version resource instead of the window title.
$info = (Get-Item -LiteralPath "$bundle/stage/Folio.exe").VersionInfo
if ($info.FileDescription -cne 'Folio' -or $info.ProductName -cne 'Folio' -or $info.OriginalFilename -cne 'Folio.exe') {
    throw 'Folio.exe has incorrect Windows Shell metadata'
}
if ($info.FileVersion -cne $version -or $info.ProductVersion -cne $version) { throw 'Folio.exe version differs from VERSION' }
foreach ($kind in @('nsis', 'msi')) {
    $directory = Join-Path $work "$kind installation with spaces"
    $suffix = if ($kind -eq 'nsis') { '-setup.exe' } else { '.msi' }
    # msiexec cannot open a package path written with forward slashes (error 1619).
    $setup = (Resolve-Path "$bundle/$kind/Plinth-$version-$platform$suffix").Path
    $classes = if ($kind -eq 'nsis') { 'HKCU:\Software\Classes' } else { 'HKLM:\Software\Classes' }
    $software = Split-Path $classes
    $registered = "$software\RegisteredApplications"
    $capabilities = 'Software\Plinth\plinth\Capabilities'
    $associations = "$software\Plinth\plinth\Capabilities\FileAssociations"
    $defaults = @{}
    $sharedTemplate = Get-SharedMarkdownTemplate
    $mergedKey = 'Registry::HKEY_CLASSES_ROOT\.md'
    $existingNew = (Test-Path -LiteralPath "$mergedKey\ShellNew") -or
        (Test-Path -Path "$mergedKey\*\ShellNew")
    foreach ($type in @('md', 'markdown')) {
        $defaults[$type] = Get-ExtensionDefault $type
    }
    # An earlier NSIS version listed plinth in each type's OpenWithProgids; installing must remove it.
    # `New-Item -Force` also creates missing parent keys, but it would recreate an existing key and
    # drop other programs' entries, so it runs only when the key is missing.
    $menu = if ($kind -eq 'nsis') { [Environment]::GetFolderPath('Programs') } else { Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Folio' }
    $legacy = if ($kind -eq 'nsis') { Join-Path $menu 'plinth.lnk' } else { Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Plinth\Plinth.lnk' }
    if ($kind -eq 'nsis') {
        # Upgrade from an old Setup with mandatory verbs. The old Markdown flag isn't consent.
        $prefs = 'HKCU:\Software\Plinth\plinth'
        if (-not (Test-Path -LiteralPath $prefs)) { New-Item -Force -Path $prefs | Out-Null }
        New-ItemProperty -Force -LiteralPath $prefs -Name Markdown -PropertyType DWord -Value 1 | Out-Null
        foreach ($path in @('SystemFileAssociations\.md', 'Directory', 'Directory\Background')) {
            $old = "$classes\$path\shell\plinth"
            if (-not (Test-Path -LiteralPath $old)) { New-Item -Path $old -Force | Out-Null }
        }
        if (Test-Path -LiteralPath $legacy) { throw "Expected a clean runner, found $legacy" }
        $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($legacy)
        $shortcut.TargetPath = "$directory\plinth.exe"
        $shortcut.Save()
        $listing = "$classes\.json\OpenWithProgids"
        if (-not (Test-Path -LiteralPath $listing)) { New-Item -Force -Path $listing | Out-Null }
        New-ItemProperty -Force -LiteralPath $listing -Name 'plinth.JSON' -Value '' | Out-Null
    }
    try {
        if ($kind -eq 'nsis') {
            $process = Start-Process -FilePath $setup -ArgumentList "/S /D=$directory" -Wait -PassThru
        } else {
            $process = Start-Process msiexec.exe -ArgumentList "/i `"$setup`" /qn /norestart INSTALLFOLDER=`"$directory`"" -Wait -PassThru
        }
        if ($process.ExitCode -notin @(0, 1641, 3010)) { throw "$kind installation failed: $($process.ExitCode)" }
        Assert-FolioPayload $directory $kind
        if ((Get-CommandPath $kind) -notcontains "$directory\bin") { throw "${kind}: bin is not on the Path" }
        if ((Get-Content "$directory/Folio-installation" -Raw).Trim() -ne $kind) { throw 'incorrect installation marker' }
        # Windows Default Apps should use document ProgIDs and leave the app icon alone.
        if ((Get-ItemProperty -LiteralPath $registered).Folio -ne $capabilities) { throw "${kind}: missing Folio capabilities" }
        if ((Get-ItemProperty -LiteralPath "$classes\Applications\Folio.exe\DefaultIcon").'(default)' -ne "$directory\Folio.exe,0") {
            throw "${kind}: application icon changed"
        }
        $typoraIcon = "$env:ProgramFiles\Typora\resources\assets\file.ico"
        foreach ($pair in @(@('JSON', 'json'), @('MARKDOWN', 'markdown'), @('MD', 'markdown'), @('RS', 'rust'), @('SQL', 'code'))) {
            $icon = (Get-ItemProperty -LiteralPath "$classes\plinth.$($pair[0])\DefaultIcon").'(default)'
            $icoPath = "$directory\icons\$($pair[1]).ico"
            if (-not (Test-Path -LiteralPath $icoPath)) { throw "${kind}: missing $icoPath" }
            if ($pair[1] -eq 'markdown') {
                $ext = ".$($pair[0])"
                if ((Get-ItemProperty -LiteralPath $associations).$ext -ne "plinth$ext") { throw "${kind}: wrong ProgID for $ext" }
                if (Test-Path -LiteralPath $typoraIcon -PathType Leaf) { $icoPath = $typoraIcon }
            }
            if ($icon -ne "$icoPath,0") { throw "${kind}: wrong icon for $($pair[0]): $icon" }
        }
        $command = (Get-ItemProperty -LiteralPath "$classes\plinth.JSON\shell\open\command").'(default)'
        if ($command -ne "`"$directory\Folio.exe`" `"%1`"") { throw "${kind}: wrong open command: $command" }
        foreach ($ext in @('.json', '.md', '.markdown')) {
            if ($null -eq (Get-ItemProperty -LiteralPath "$classes\Applications\Folio.exe\SupportedTypes").$ext) { throw "${kind}: $ext is not a supported type" }
        }
        if ((Get-ItemProperty -LiteralPath "$classes\Applications\Folio.exe").FriendlyAppName -cne 'Folio') { throw "${kind}: wrong application name" }
        if ((Get-ItemProperty -LiteralPath "$software\Plinth\plinth\Capabilities").ApplicationName -cne 'Folio') { throw "${kind}: wrong Default Apps name" }
        $appPaths = if ($kind -eq 'nsis') { 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\Folio.exe' } else { 'HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths\Folio.exe' }
        if ((Get-ItemProperty -LiteralPath $appPaths).'(default)' -ne "$directory\Folio.exe") { throw "${kind}: wrong App Paths executable" }
        if ((Get-ItemProperty -LiteralPath $appPaths).Path.TrimEnd('\') -ne $directory) { throw "${kind}: wrong App Paths directory" }
        Assert-ShellIntegration $false $false
        # The plinth: URL scheme hands the whole link to Folio.exe.
        if ($null -eq (Get-ItemProperty -LiteralPath "$classes\plinth").'URL Protocol') { throw "${kind}: plinth is not a URL scheme" }
        $command = (Get-ItemProperty -LiteralPath "$classes\plinth\shell\open\command").'(default)'
        if ($command -ne "`"$directory\Folio.exe`" `"%1`"") { throw "${kind}: wrong URL scheme command: $command" }
        Assert-StartMenuShortcut
        if ($kind -eq 'nsis' -and (Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth').DisplayName -cne 'Folio') { throw 'nsis: wrong installed app name' }
        # A handler listed under a type makes Windows ask which program to use, and for types it runs
        # on double-click (BAT, CMD) the question replaces running the script.
        foreach ($type in @('json', 'txt', 'bat', 'cmd')) {
            $listed = Get-ItemProperty -LiteralPath "$classes\.$type\OpenWithProgids" -ErrorAction SilentlyContinue
            if ($null -ne $listed -and $null -ne $listed."plinth.$type") { throw "${kind}: plinth is listed under .$type" }
        }
        foreach ($type in @('bat', 'cmd')) {
            if (Test-Path -LiteralPath "$classes\plinth.$type") { throw "${kind}: $type must not be registered" }
        }
        # Listing plinth under the types is the user's choice. Once chosen it survives a later silent
        # installation, which is how updates run; /FILETYPES=0 turns it off again.
        if ($kind -eq 'nsis') {
            $listed = { $null -ne (Get-ItemProperty -LiteralPath "$classes\.json\OpenWithProgids" -ErrorAction SilentlyContinue).'plinth.JSON' }
            foreach ($step in @(
                @('/FILEMENU=1 /FILETYPES=1', $true, $false, $true),
                @('', $true, $false, $true),
                @('/FILEMENU=0 /FOLDERMENU=1 /FILETYPES=0', $false, $true, $false),
                @('', $false, $true, $false),
                @('/FOLDERMENU=0', $false, $false, $false),
                @('/FILEMENU=1 /FOLDERMENU=1', $true, $true, $false)
            )) {
                $process = Start-Process -FilePath $setup -ArgumentList "/S $($step[0]) /D=$directory" -Wait -PassThru
                if ($process.ExitCode -ne 0) { throw "nsis installation with '$($step[0])' failed: $($process.ExitCode)" }
                if ((& $listed) -ne $step[3]) { throw "nsis: after '$($step[0])' the json listing is not $($step[3])" }
                Assert-ShellIntegration $step[1] $step[2]
            }
        } else {
            foreach ($step in @(
                @('ADDLOCAL=FileMenu', $true, $false),
                @('ADDLOCAL=FolderMenu REMOVE=FileMenu', $false, $true),
                @('REMOVE=FolderMenu', $false, $false),
                @('ADDLOCAL=FileMenu,FolderMenu', $true, $true)
            )) {
                $process = Start-Process msiexec.exe -ArgumentList "/i `"$setup`" /qn /norestart INSTALLFOLDER=`"$directory`" $($step[0])" -Wait -PassThru
                if ($process.ExitCode -notin @(0, 1641, 3010)) { throw "msi '$($step[0])' failed: $($process.ExitCode)" }
                Assert-ShellIntegration $step[1] $step[2]
            }
        }
        # Tampered or mismatched SHA-256 must be rejected before running the installer (anti-TOCTOU).
        $tampered = Join-Path $work "tampered-$kind$suffix"
        Copy-Item -LiteralPath $setup -Destination $tampered -Force
        $env:PLINTH_UPDATE_PARENT = '0'
        $env:PLINTH_UPDATE_SETUP = $tampered
        $env:PLINTH_UPDATE_SHA256 = '0' * 64
        $env:PLINTH_UPDATE_EXE = "$directory/Folio.exe"
        $env:PLINTH_UPDATE_KIND = $kind
        $env:PLINTH_UPDATE_RELAUNCH = '0'
        & powershell.exe -NoProfile -NonInteractive -Command (Get-Content -LiteralPath $update -Raw)
        $tamperedStatus = $LASTEXITCODE
        Remove-Item Env:PLINTH_UPDATE_* -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $tampered, (Join-Path $work 'install-error.log') -Force -ErrorAction SilentlyContinue
        if ($tamperedStatus -eq 0) { throw "$kind updater accepted mismatched SHA-256" }
        # A short-lived parent exercises the updater's wait before reinstalling.
        $parent = Start-Process powershell.exe -ArgumentList '-NoProfile -Command "Start-Sleep -Seconds 2"' -PassThru -WindowStyle Hidden
        # The updater is started the way the application starts it: `-Command` with the script
        # inlined, and its parameters in `PLINTH_UPDATE_*` environment variables. Passing them as
        # `-File` arguments would reach a script that no longer declares `param`, leaving every
        # parameter empty.
        $env:PLINTH_UPDATE_PARENT = "$($parent.Id)"
        $env:PLINTH_UPDATE_SETUP = $setup
        $env:PLINTH_UPDATE_SHA256 = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
        $env:PLINTH_UPDATE_EXE = "$directory/Folio.exe"
        $env:PLINTH_UPDATE_KIND = $kind
        $env:PLINTH_UPDATE_RELAUNCH = '0'
        & powershell.exe -NoProfile -NonInteractive -Command (Get-Content -LiteralPath $update -Raw)
        $status = $LASTEXITCODE
        Remove-Item Env:PLINTH_UPDATE_* -ErrorAction SilentlyContinue
        if ($status -ne 0) {
            $errLog = Join-Path (Split-Path -Parent $setup) 'install-error.log'
            $detail = if (Test-Path -LiteralPath $errLog) { (Get-Content -LiteralPath $errLog -Raw).Trim() } else { "exit $status" }
            throw "$kind updater failed: $detail"
        }
        Assert-ShellIntegration $true $true
        Assert-StartMenuShortcut
        foreach ($file in @('Folio.exe', 'Folio-pty.exe')) {
            if ((Get-FileHash "$directory/$file").Hash -ne (Get-FileHash "$bundle/stage/$file").Hash) {
                throw "$kind update changed $file"
            }
        }
    } finally {
        if ($kind -eq 'nsis' -and (Test-Path "$directory/uninstall.exe")) {
            $uninstall = Start-Process "$directory/uninstall.exe" -ArgumentList '/S' -Wait -PassThru
        } elseif ($kind -eq 'msi') {
            $uninstall = Start-Process msiexec.exe -ArgumentList "/x `"$setup`" /qn /norestart" -Wait -PassThru
        }
    }
    foreach ($file in $payloadFiles + 'Folio-installation') {
        if (Test-Path "$directory/$file") { throw "${kind}: uninstall left $file behind" }
    }
    if ((Get-CommandPath $kind) -contains "$directory\bin") { throw "${kind}: uninstall left bin on the Path" }
    if (Test-Path -LiteralPath "$classes\.md\plinth.MD\ShellNew") { throw "${kind}: uninstall left Markdown ShellNew behind" }
    if ((Get-SharedMarkdownTemplate) -cne $sharedTemplate) { throw "${kind}: uninstall changed a shared Markdown template" }
    foreach ($type in @('JSON', 'MD', 'MARKDOWN')) {
        if (Test-Path -LiteralPath "$classes\plinth.$type") { throw "${kind}: uninstall left plinth.$type behind" }
    }
    foreach ($type in @('md', 'markdown')) {
        $upper = $type.ToUpperInvariant()
        if ((Get-ExtensionDefault $type) -ne $defaults[$type]) {
            throw "${kind}: uninstall changed the default for .$type"
        }
        $listed = Get-ItemProperty -LiteralPath "$classes\.$type\OpenWithProgids" -ErrorAction SilentlyContinue
        if ($null -ne $listed -and $null -ne $listed."plinth.$upper") {
            throw "${kind}: uninstall left plinth.$upper under .$type OpenWithProgids"
        }
    }
    if (Test-Path "$directory/icons") { throw "${kind}: uninstall left the icons behind" }
    if ((Get-ItemProperty -LiteralPath $registered -ErrorAction SilentlyContinue).Folio) { throw "${kind}: uninstall left Folio in Default Apps" }
    if (Test-Path -LiteralPath $associations) { throw "${kind}: uninstall left Markdown capabilities behind" }
    if (Test-Path -LiteralPath "$classes\Applications\Folio.exe") { throw "${kind}: uninstall left the application behind" }
    if (Test-Path -LiteralPath $appPaths) { throw "${kind}: uninstall left App Paths behind" }
    foreach ($key in @('SystemFileAssociations\.json', 'SystemFileAssociations\.md', 'SystemFileAssociations\.markdown', 'Directory', 'Directory\Background')) {
        if (Test-Path -LiteralPath "$classes\$key\shell\plinth") { throw "${kind}: uninstall left the context menu under $key" }
    }
    if (Test-Path -LiteralPath "$classes\plinth") { throw "${kind}: uninstall left the URL scheme behind" }
    if (Test-Path -LiteralPath (Join-Path $menu 'Folio.lnk')) { throw "${kind}: uninstall left the Start menu shortcut behind" }
    if ($kind -eq 'msi' -and $Target -eq 'x86_64-pc-windows-msvc') {
        & "$PSScriptRoot/verify-msi-migration.ps1" -Setup $setup -Work $work -Directory $directory
    }
}
# Both installers must be verified even when this track has no portable download.
if ($env:PLINTH_VERIFY_PORTABLE -ne 'false') {
    Expand-Archive "$bundle/portable/Plinth-$version-$platform-portable.zip" "$work/portable" -Force
    if (Test-Path "$work/portable/Folio-installation") { throw 'portable package contains an installation marker' }
    Assert-FolioPayload "$work/portable" portable
}
