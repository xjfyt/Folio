param([Parameter(Mandatory)][string]$Directory)
$ErrorActionPreference = 'Stop'
$target = Join-Path $Directory 'Folio.exe'
# WM_CLOSE goes through the editor's normal closing path, which backs up unsaved drafts
# before releasing Folio.exe. This also works when upgrading from a release that does not
# understand the --quit single-instance request.
Get-Process -Name Folio -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $target } |
    ForEach-Object { $_.CloseMainWindow() | Out-Null }
