; Native current-user installation. Updater invocations use /S and /D=<installation directory>.
Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "Sections.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "Win\COM.nsh"
!include "markdown-new.nsh"

Name "Folio"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Folio"
InstallDirRegKey HKCU "Software\Plinth\plinth" "InstallDir"
Icon "${SOURCE}\plinth.ico"
UninstallIcon "${SOURCE}\plinth.ico"
VIProductVersion "${VIVERSION}"
VIAddVersionKey /LANG=1033 "ProductName" "Folio"
VIAddVersionKey /LANG=1033 "FileDescription" "Folio installer"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Plinth Contributors"
VIAddVersionKey /LANG=2052 "ProductName" "Folio"
VIAddVersionKey /LANG=2052 "FileDescription" "Folio 安装程序"
VIAddVersionKey /LANG=2052 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=2052 "LegalCopyright" "Plinth Contributors"
!ifdef SIGN_SCRIPT
  !ifndef TARGET
    !define TARGET "x86_64-pc-windows-msvc"
  !endif
  !uninstfinalize 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "${SIGN_SCRIPT}" -Target "${TARGET}" -FilePath "%1"' = 0
!endif
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE}\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\plinth.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

; Explorer commands are independent of Open With and are opt-in, including on upgrades.
LangString FileMenuSection ${LANG_SIMPCHINESE} "在文件右键菜单中添加「用 Folio 打开」"
LangString FileMenuText ${LANG_SIMPCHINESE} "为支持的文件添加快捷入口，保留现有默认应用。"
LangString FolderMenuSection ${LANG_SIMPCHINESE} "在文件夹右键菜单中添加「在 Folio 中打开」"
LangString FolderMenuText ${LANG_SIMPCHINESE} "右键点击文件夹或文件夹内的空白区域，即可在 Folio 中打开该目录。"
LangString FileTypesSection ${LANG_SIMPCHINESE} "在其他文件的「打开方式」中显示 Folio"
LangString FileTypesText ${LANG_SIMPCHINESE} "将 Folio 列为其他源代码和文本文件的可选程序。设为默认程序的类型会显示各自的文档图标。Windows 可能会询问一次用哪个程序打开这些文件。"

; Explorer context menu labels, in the installer's language.
LangString OpenFileVerb ${LANG_SIMPCHINESE} "用 Folio 打开"
LangString OpenFolderVerb ${LANG_SIMPCHINESE} "在 Folio 中打开"

; Types plinth can open, listed under Applications\plinth.exe\SupportedTypes: plinth appears in
; "Open with" > "Choose another app" for them. Only Markdown types get OpenWithProgids unless
; the optional file types section is selected, so Windows keeps their default program and icon and
; does not ask which program to use; scripts still run on double-click. Keep this list the same as
; FileTypes in installer.wxs.
; Registry keys ignore case; upper case gives the "JSON File" name the shell shows for a type.
; The second argument names the type's document icon in the icons folder (release/windows/icons).
!macro ForEachFileType Action
  !insertmacro ${Action} ASTRO markup
  !insertmacro ${Action} BASH script
  !insertmacro ${Action} C c
  !insertmacro ${Action} CC c
  !insertmacro ${Action} CFG config
  !insertmacro ${Action} CJS javascript
  !insertmacro ${Action} CLJ code
  !insertmacro ${Action} CONF config
  !insertmacro ${Action} CPP c
  !insertmacro ${Action} CS code
  !insertmacro ${Action} CSS style
  !insertmacro ${Action} CSV table
  !insertmacro ${Action} CXX c
  !insertmacro ${Action} DART code
  !insertmacro ${Action} ENV config
  !insertmacro ${Action} ERL code
  !insertmacro ${Action} EX code
  !insertmacro ${Action} EXS code
  !insertmacro ${Action} FISH script
  !insertmacro ${Action} FS code
  !insertmacro ${Action} GO go
  !insertmacro ${Action} GQL code
  !insertmacro ${Action} GRADLE code
  !insertmacro ${Action} GRAPHQL code
  !insertmacro ${Action} H c
  !insertmacro ${Action} HH c
  !insertmacro ${Action} HPP c
  !insertmacro ${Action} HS code
  !insertmacro ${Action} HTM markup
  !insertmacro ${Action} HTML markup
  !insertmacro ${Action} INI config
  !insertmacro ${Action} JAVA code
  !insertmacro ${Action} JS javascript
  !insertmacro ${Action} JSON json
  !insertmacro ${Action} JSON5 json
  !insertmacro ${Action} JSONC json
  !insertmacro ${Action} JSX javascript
  !insertmacro ${Action} KT code
  !insertmacro ${Action} KTS code
  !insertmacro ${Action} LESS style
  !insertmacro ${Action} LOG text
  !insertmacro ${Action} LUA code
  !insertmacro ${Action} M code
  !insertmacro ${Action} MARKDOWN markdown
  !insertmacro ${Action} MD markdown
  !insertmacro ${Action} MJS javascript
  !insertmacro ${Action} MM code
  !insertmacro ${Action} PHP code
  !insertmacro ${Action} PL code
  !insertmacro ${Action} PROTO code
  !insertmacro ${Action} PS1 script
  !insertmacro ${Action} PSM1 script
  !insertmacro ${Action} PY python
  !insertmacro ${Action} PYI python
  !insertmacro ${Action} R code
  !insertmacro ${Action} RB code
  !insertmacro ${Action} RS rust
  !insertmacro ${Action} SASS style
  !insertmacro ${Action} SCALA code
  !insertmacro ${Action} SCSS style
  !insertmacro ${Action} SH script
  !insertmacro ${Action} SQL code
  !insertmacro ${Action} SVELTE markup
  !insertmacro ${Action} SWIFT code
  !insertmacro ${Action} TF code
  !insertmacro ${Action} TOML config
  !insertmacro ${Action} TS typescript
  !insertmacro ${Action} TSV table
  !insertmacro ${Action} TSX typescript
  !insertmacro ${Action} TXT text
  !insertmacro ${Action} VUE markup
  !insertmacro ${Action} XML markup
  !insertmacro ${Action} YAML config
  !insertmacro ${Action} YML config
  !insertmacro ${Action} ZIG code
  !insertmacro ${Action} ZSH script
!macroend

; Types earlier versions registered: unregistered on install and uninstall, so upgrading also repairs
; them. Installing over an older version leaves its registry entries for types no longer listed.
!macro ForEachRetiredFileType Action
  !insertmacro ${Action} BAT file
  !insertmacro ${Action} CMD file
!macroend

; Both extensions are offered in Open With. Only .md gets a New menu entry.
!macro ForEachMarkdownType Action
  !insertmacro ${Action} MARKDOWN markdown
  !insertmacro ${Action} MD markdown
!macroend

; The plinth.<type> ProgID is not listed under any non-Markdown type by default. Earlier versions
; listed it in the type's OpenWithProgids, and a user who then chose plinth as the default program
; has a choice that names this ProgID; keeping it keeps that choice working.
; The verb under SystemFileAssociations adds "Open with Folio" to the type's context menu without
; changing its default program. Windows 11 shows it under "Show more options".
; Keep the application icon independent of the document icons. Refer only to the local
; Typora asset when present, never to an arbitrary file from a user-controlled registry key.
!macro RegisterFileType Type Icon
  WriteRegStr HKCU "Software\Classes\Applications\plinth.exe\SupportedTypes" ".${Type}" ""
  StrCpy $0 "$INSTDIR\icons\${Icon}.ico"
  !if "${Icon}" == "markdown"
    WriteRegStr HKCU "Software\Classes\plinth.${Type}" "" "Markdown 文档"
    ${If} ${FileExists} "$PROGRAMFILES64\Typora\resources\assets\file.ico"
      StrCpy $0 "$PROGRAMFILES64\Typora\resources\assets\file.ico"
    ${EndIf}
    WriteRegStr HKCU "Software\Plinth\plinth\Capabilities\FileAssociations" ".${Type}" "plinth.${Type}"
  !else
    WriteRegStr HKCU "Software\Classes\plinth.${Type}" "" "${Type} File"
  !endif
  WriteRegStr HKCU "Software\Classes\plinth.${Type}\DefaultIcon" "" "$0,0"
  WriteRegStr HKCU "Software\Classes\plinth.${Type}\shell\open\command" "" '"$INSTDIR\plinth.exe" "%1"'
!macroend

!macro RegisterFileVerb Type Icon
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth" "" "$(OpenFileVerb)"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth" "Position" "Bottom"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth" "Icon" "$INSTDIR\plinth.exe,0"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth\command" "" '"$INSTDIR\plinth.exe" "%1"'
!macroend

; Removes the entry earlier versions added to the type's OpenWithProgids. A new handler listed there
; makes Windows ask which program to use the next time such a file is opened.
!macro UnlistFileType Type Icon
  DeleteRegValue HKCU "Software\Classes\.${Type}\OpenWithProgids" "plinth.${Type}"
  DeleteRegKey /ifempty HKCU "Software\Classes\.${Type}\OpenWithProgids"
  DeleteRegKey /ifempty HKCU "Software\Classes\.${Type}"
!macroend

; List the ProgID for Markdown or an explicitly selected additional file type. The
; type's default program is not changed; choosing plinth for it then shows the type's document icon.
!macro ListFileType Type Icon
  WriteRegStr HKCU "Software\Classes\.${Type}\OpenWithProgids" "plinth.${Type}" ""
!macroend

!macro ListOtherFileType Type Icon
  !if "${Icon}" != "markdown"
    !insertmacro ListFileType ${Type} ${Icon}
  !endif
!macroend

!macro UnlistOtherFileType Type Icon
  !if "${Icon}" != "markdown"
    !insertmacro UnlistFileType ${Type} ${Icon}
  !endif
!macroend

; Version 0.1.2 put a blank NullFile under the ProgID. Only migrate that exact
; entry, leaving user-provided templates and any other values untouched.
Function MigrateMarkdownNew
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "DisplayVersion"
  ${If} $0 == "0.1.2"
    !insertmacro CheckBlankMarkdownNew HKCU "Software\Classes\.md\plinth.MD\ShellNew"
    ${If} $0 == 1
      ClearErrors
      EnumRegValue $1 HKCU "Software\Classes\.md\plinth.MD\ShellNew" 1
      ${If} ${Errors}
        EnumRegKey $1 HKCU "Software\Classes\.md\plinth.MD\ShellNew" 0
        ${If} $1 == ""
          DeleteRegValue HKCU "Software\Classes\.md\plinth.MD\ShellNew" "NullFile"
          DeleteRegKey /ifempty HKCU "Software\Classes\.md\plinth.MD\ShellNew"
          DeleteRegKey /ifempty HKCU "Software\Classes\.md\plinth.MD"
        ${EndIf}
      ${EndIf}
    ${EndIf}
  ${EndIf}
  ClearErrors
FunctionEnd

; Explorer needs an extension -> ProgID mapping for the New menu title even
; when double-click already works via an explicit per-user choice.
Function RegisterMarkdownNew
  !insertmacro CheckMissingMarkdownDefault HKLM "Software\Classes\.md"
  StrCpy $5 $2
  !insertmacro CheckMissingMarkdownDefault HKCU "Software\Classes\.md"
  ${If} $5 != 0
  ${AndIf} $2 != 0
    ; Never write Windows' protected choices. If present, ask the shell which
    ; one is effective; newer Windows builds may keep both records.
    ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\UserChoiceLatest\ProgId" "ProgId"
    ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\UserChoice" "ProgId"
    StrCpy $5 "plinth.MD"
    ${If} $0 != ""
    ${OrIf} $1 != ""
      ; ASSOCSTR_PROGID. A missing file association may return "Unknown".
      System::Call 'shlwapi::AssocQueryStringW(i 0, i 20, w ".md", p 0, w .r3, *i ${NSIS_MAX_STRLEN}) i.r4'
      ${If} $4 == 0
      ${AndIf} $3 != ""
      ${AndIf} $3 != "Unknown"
        StrCpy $5 $3
      ${EndIf}
    ${EndIf}
    ClearErrors
    WriteRegStr HKCU "Software\Classes\.md" "" "$5"
    ${IfNot} ${Errors}
    ${AndIf} $5 == "plinth.MD"
      WriteRegDWORD HKCU "Software\Plinth\plinth" "OwnsMarkdownDefault" $2
    ${EndIf}
  ${EndIf}

  ; Check the merged view before adding an entry to the current user's hive.
  !insertmacro CheckMarkdownTemplates HKCR ".md"
  ${If} $0 == 0
    ClearErrors
    WriteRegStr HKCU "Software\Classes\.md\ShellNew" "NullFile" ""
    ${IfNot} ${Errors}
      WriteRegDWORD HKCU "Software\Plinth\plinth" "OwnsMarkdownNew" 1
    ${EndIf}
  ${EndIf}
  ClearErrors
FunctionEnd

Function un.RemoveMarkdownNew
  ReadRegDWORD $0 HKCU "Software\Plinth\plinth" "OwnsMarkdownNew"
  ${If} $0 == 1
    !insertmacro CheckBlankMarkdownNew HKCU "Software\Classes\.md\ShellNew"
    ${If} $0 == 1
      DeleteRegValue HKCU "Software\Classes\.md\ShellNew" "NullFile"
      DeleteRegKey /ifempty HKCU "Software\Classes\.md\ShellNew"
    ${EndIf}
  ${EndIf}
  ReadRegDWORD $0 HKCU "Software\Plinth\plinth" "OwnsMarkdownDefault"
  ReadRegStr $1 HKCU "Software\Classes\.md" ""
  ${If} $1 == "plinth.MD"
    ${If} $0 == 1
      DeleteRegValue HKCU "Software\Classes\.md" ""
    ${ElseIf} $0 == 2
      WriteRegStr HKCU "Software\Classes\.md" "" ""
    ${EndIf}
  ${EndIf}
  ClearErrors
FunctionEnd

!macro UnassociateMarkdownType Type Icon
  !insertmacro UnlistFileType ${Type} ${Icon}
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.${Type}\OpenWithProgids" "plinth.${Type}"
  ClearErrors
!macroend

; Registers App Paths so `plinth` can be launched from Win+R.
!macro RegisterAppPath
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\plinth.exe" "" "$INSTDIR\plinth.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\plinth.exe" "Path" "$INSTDIR"
!macroend

!macro UnregisterFileType Type Icon
  !insertmacro UnlistFileType ${Type} ${Icon}
  DeleteRegKey HKCU "Software\Classes\plinth.${Type}"
  !insertmacro UnregisterFileVerb ${Type} ${Icon}
!macroend

!macro UnregisterFileVerb Type Icon
  DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth"
  DeleteRegKey /ifempty HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell"
  DeleteRegKey /ifempty HKCU "Software\Classes\SystemFileAssociations\.${Type}"
!macroend

; "Open in Folio" on a folder and on the empty space inside one (also the desktop); %V is that folder.
!macro RegisterFolderVerb Key
  WriteRegStr HKCU "Software\Classes\${Key}\shell\plinth" "" "$(OpenFolderVerb)"
  WriteRegStr HKCU "Software\Classes\${Key}\shell\plinth" "Position" "Bottom"
  WriteRegStr HKCU "Software\Classes\${Key}\shell\plinth" "Icon" "$INSTDIR\plinth.exe,0"
  WriteRegStr HKCU "Software\Classes\${Key}\shell\plinth\command" "" '"$INSTDIR\plinth.exe" "%V"'
!macroend

!macro UnregisterFolderVerb Key
  DeleteRegKey HKCU "Software\Classes\${Key}\shell\plinth"
!macroend

; The plinth: URL scheme: plinth://file/<absolute path>[:line[:column]] opens a file or folder in plinth,
; which receives the whole link as its argument.
!macro RegisterUrlScheme
  WriteRegStr HKCU "Software\Classes\plinth" "" "URL:Folio"
  WriteRegStr HKCU "Software\Classes\plinth" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\plinth\DefaultIcon" "" "$INSTDIR\plinth.exe,0"
  WriteRegStr HKCU "Software\Classes\plinth\shell\open\command" "" '"$INSTDIR\plinth.exe" "%1"'
!macroend

; SHCNE_ASSOCCHANGED: the shell refreshes its icons and "Open with" lists.
!macro NotifyAssociationsChanged
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

; Adds the command-line launchers to the user's Path or removes them. A failure leaves plinth usable.
!macro UpdateUserPath ACTION
  InitPluginsDir
  File "/oname=$PLUGINSDIR\path.ps1" "${SOURCE}\path.ps1"
  nsExec::Exec 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\path.ps1" -Action ${ACTION} -Directory "$INSTDIR\bin"'
  Pop $0
!macroend

; These files belong to processes that exit shortly after plinth does, so they can still be open:
; OpenConsole.exe and conpty.dll with a closing terminal.
; Waits up to 5 s; a file that stays open keeps the old copy until the next update.
!macro InstallRetrying NAME
  !define /redef RETRY ${__COUNTER__}
  SetOverwrite try
  StrCpy $1 0
  retry_install_${RETRY}:
    ClearErrors
    File "${SOURCE}\${NAME}"
    IfErrors 0 retry_installed_${RETRY}
    IntOp $1 $1 + 1
    IntCmp $1 20 retry_installed_${RETRY}
    Sleep 250
    Goto retry_install_${RETRY}
  retry_installed_${RETRY}:
  SetOverwrite on
!macroend

!macro DeleteRetrying NAME
  !define /redef RETRY ${__COUNTER__}
  StrCpy $1 0
  retry_delete_${RETRY}:
    Delete "$INSTDIR\${NAME}"
    IfFileExists "$INSTDIR\${NAME}" 0 retry_deleted_${RETRY}
    IntOp $1 $1 + 1
    IntCmp $1 20 retry_deleted_${RETRY}
    Sleep 250
    Goto retry_delete_${RETRY}
  retry_deleted_${RETRY}:
!macroend

; A matching shortcut name alone does not prove ownership. Read the stored path without
; resolving the target and preserve custom shortcuts that supply their own arguments.
!macro RemoveOwnedShortcut Link
  ${If} ${FileExists} "${Link}"
    !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
    ${If} $0 P<> 0
      ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
      ${If} $1 P<> 0
        ${IPersistFile::Load} $1 '("${Link}",${STGM_READ}).r2'
        ${If} $2 = 0
          ${IShellLink::GetPath} $0 '(.r3,${NSIS_MAX_STRLEN},0,4).r2'
          ${If} $2 = 0
          ${AndIf} $3 == "$INSTDIR\plinth.exe"
            ${IShellLink::GetArguments} $0 '(.r3,${NSIS_MAX_STRLEN}).r2'
            ${If} $2 = 0
            ${AndIf} $3 == ""
              Delete "${Link}"
            ${EndIf}
          ${EndIf}
        ${EndIf}
        ${IUnknown::Release} $1 ""
      ${EndIf}
      ${IUnknown::Release} $0 ""
    ${EndIf}
  ${EndIf}
!macroend

Section "Folio" SEC_MAIN
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${SOURCE}\plinth.exe"
  File "${SOURCE}\plinth-pty.exe"
  !insertmacro InstallRetrying "OpenConsole.exe"
  !insertmacro InstallRetrying "conpty.dll"
  File "${SOURCE}\plinth.ico"
  File "${SOURCE}\LICENSE"
  File "${SOURCE}\NOTICE"
  File "${SOURCE}\nsis\plinth-installation"
  SetOutPath "$INSTDIR\bin"
  File "${SOURCE}\bin\plinth"
  File "${SOURCE}\bin\plinth.cmd"
  SetOutPath "$INSTDIR\icons"
  File "${SOURCE}\icons\*.ico"
  SetOutPath "$INSTDIR"
  !insertmacro UpdateUserPath "Add"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  Call MigrateMarkdownNew
  WriteRegStr HKCU "Software\Plinth\plinth" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "DisplayName" "Folio"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "Publisher" "Plinth"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "DisplayIcon" "$INSTDIR\plinth.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "UninstallString" '$\"$INSTDIR\uninstall.exe$\"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "QuietUninstallString" '$\"$INSTDIR\uninstall.exe$\" /S'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "NoRepair" 1
  ${IfNot} ${FileExists} "$SMPROGRAMS\Folio.lnk"
    ClearErrors
    CreateShortcut "$SMPROGRAMS\Folio.lnk" "$INSTDIR\plinth.exe" "" "$INSTDIR\plinth.ico"
    ${IfNot} ${Errors}
      !insertmacro RemoveOwnedShortcut "$SMPROGRAMS\Plinth.lnk"
    ${EndIf}
  ${EndIf}
  WriteRegStr HKCU "Software\Classes\Applications\plinth.exe" "FriendlyAppName" "Folio"
  WriteRegStr HKCU "Software\Classes\Applications\plinth.exe\DefaultIcon" "" "$INSTDIR\plinth.exe,0"
  WriteRegStr HKCU "Software\Classes\Applications\plinth.exe\shell\open\command" "" '"$INSTDIR\plinth.exe" "%1"'
  !insertmacro ForEachRetiredFileType UnregisterFileType
  ; Offer the per-type ProgIDs in Windows Default Apps without changing the user's choices.
  WriteRegStr HKCU "Software\RegisteredApplications" "Plinth" "Software\Plinth\plinth\Capabilities"
  WriteRegStr HKCU "Software\Plinth\plinth\Capabilities" "ApplicationName" "Folio"
  WriteRegStr HKCU "Software\Plinth\plinth\Capabilities" "ApplicationDescription" "Folio Markdown 编辑器"
  WriteRegStr HKCU "Software\Plinth\plinth\Capabilities" "ApplicationIcon" "$INSTDIR\plinth.exe,0"
  !insertmacro ForEachFileType RegisterFileType
  !insertmacro ForEachMarkdownType ListFileType
  Call RegisterMarkdownNew
  !insertmacro RegisterUrlScheme
  !insertmacro RegisterAppPath
  DeleteRegValue HKCU "Software\Plinth\plinth" "Markdown"
SectionEnd

Section /o "$(FileMenuSection)" SEC_FILE_MENU
  !insertmacro ForEachFileType RegisterFileVerb
  WriteRegDWORD HKCU "Software\Plinth\plinth" "FileMenu" 1
SectionEnd

Section /o "$(FolderMenuSection)" SEC_FOLDER_MENU
  !insertmacro RegisterFolderVerb "Directory"
  !insertmacro RegisterFolderVerb "Directory\Background"
  WriteRegDWORD HKCU "Software\Plinth\plinth" "FolderMenu" 1
SectionEnd

; Off by default: a handler listed under a type makes Windows ask which program to use.
Section /o "$(FileTypesSection)" SEC_FILE_TYPES
  !insertmacro ForEachFileType ListOtherFileType
  WriteRegDWORD HKCU "Software\Plinth\plinth" "FileTypes" 1
SectionEnd

Section -RefreshShell
  ; Remove old mandatory commands and options the user has since turned off.
  ${IfNot} ${SectionIsSelected} ${SEC_FILE_MENU}
    !insertmacro ForEachFileType UnregisterFileVerb
    DeleteRegValue HKCU "Software\Plinth\plinth" "FileMenu"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SEC_FOLDER_MENU}
    !insertmacro UnregisterFolderVerb "Directory"
    !insertmacro UnregisterFolderVerb "Directory\Background"
    DeleteRegValue HKCU "Software\Plinth\plinth" "FolderMenu"
  ${EndIf}
  ${IfNot} ${SectionIsSelected} ${SEC_FILE_TYPES}
    !insertmacro ForEachFileType UnlistOtherFileType
    DeleteRegValue HKCU "Software\Plinth\plinth" "FileTypes"
  ${EndIf}
  !insertmacro NotifyAssociationsChanged
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_FILE_MENU} "$(FileMenuText)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_FOLDER_MENU} "$(FolderMenuText)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_FILE_TYPES} "$(FileTypesText)"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; Silent updates inherit only explicit choices. A 0 or 1 before /D overrides each switch.
!macro RestoreOption Name Switch SectionId
  StrCpy $0 "0"
  ClearErrors
  ReadRegDWORD $0 HKCU "Software\Plinth\plinth" "${Name}"
  ClearErrors
  ${GetOptions} $1 "/${Switch}=" $2
  IfErrors +2
  StrCpy $0 $2
  StrCmp $0 "1" 0 done_${Name}
  !insertmacro SelectSection ${SectionId}
  done_${Name}:
  ClearErrors
!macroend

Function .onInit
  ; Never turn a machine installation into a second, shadowing per-user copy.
  ; If both exist already, keep allowing this user's in-place upgrade.
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth" "UninstallString"
  ${If} $0 == ""
    SetRegView 64
    ReadRegDWORD $0 HKLM "Software\Plinth\plinth\MSI" "Markdown Candidates"
    SetRegView 32
    ${If} $0 == 1
      MessageBox MB_OK|MB_ICONINFORMATION "已安装所有用户版 Folio。请使用 .msi 安装包直接升级，避免同时安装两个版本。" /SD IDOK
      SetErrorLevel 1638
      Abort
    ${EndIf}
  ${EndIf}
  ${GetParameters} $1
  !insertmacro RestoreOption FileMenu FILEMENU ${SEC_FILE_MENU}
  !insertmacro RestoreOption FolderMenu FOLDERMENU ${SEC_FOLDER_MENU}
  !insertmacro RestoreOption FileTypes FILETYPES ${SEC_FILE_TYPES}
FunctionEnd

Section "Uninstall"
  SetShellVarContext current
  !insertmacro RemoveOwnedShortcut "$SMPROGRAMS\Folio.lnk"
  Delete "$INSTDIR\plinth.exe"
  Delete "$INSTDIR\plinth-pty.exe"
  !insertmacro DeleteRetrying "OpenConsole.exe"
  !insertmacro DeleteRetrying "conpty.dll"
  Delete "$INSTDIR\plinth.ico"
  Delete "$INSTDIR\plinth-installation"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\uninstall.exe"
  !insertmacro UpdateUserPath "Remove"
  Delete "$INSTDIR\bin\plinth"
  Delete "$INSTDIR\bin\plinth.cmd"
  RMDir "$INSTDIR\bin"
  Delete "$INSTDIR\icons\*.ico"
  RMDir "$INSTDIR\icons"
  RMDir "$INSTDIR"
  DeleteRegValue HKCU "Software\RegisteredApplications" "Plinth"
  Call un.RemoveMarkdownNew
  DeleteRegKey HKCU "Software\Plinth\plinth"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth"
  !insertmacro ForEachMarkdownType UnassociateMarkdownType
  !insertmacro ForEachFileType UnregisterFileType
  !insertmacro ForEachRetiredFileType UnregisterFileType
  !insertmacro UnregisterFolderVerb "Directory"
  !insertmacro UnregisterFolderVerb "Directory\Background"
  DeleteRegKey HKCU "Software\Classes\Applications\plinth.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\plinth.exe"
  DeleteRegKey HKCU "Software\Classes\plinth"
  !insertmacro NotifyAssociationsChanged
SectionEnd
