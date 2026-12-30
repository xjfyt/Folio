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

Var LegacyDir
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\plinth"
!define LEGACY_APP "Software\Classes\Applications\plinth.exe"
!define LEGACY_PATH "Software\Microsoft\Windows\CurrentVersion\App Paths\plinth.exe"

Name "Folio"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Folio"
InstallDirRegKey HKCU "Software\Plinth\plinth" "InstallDir"
Icon "${SOURCE}\Folio.ico"
UninstallIcon "${SOURCE}\Folio.ico"
VIProductVersion "${VIVERSION}"
VIAddVersionKey /LANG=1033 "ProductName" "Folio"
VIAddVersionKey /LANG=1033 "FileDescription" "Folio installer"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Folio contributors"
VIAddVersionKey /LANG=2052 "ProductName" "Folio"
VIAddVersionKey /LANG=2052 "FileDescription" "Folio 安装程序"
VIAddVersionKey /LANG=2052 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=2052 "LegalCopyright" "Folio contributors"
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
!define MUI_FINISHPAGE_RUN "$INSTDIR\Folio.exe"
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

; Types Folio can open, listed under Applications\Folio.exe\SupportedTypes: Folio appears in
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
; listed it in the type's OpenWithProgids, and a user who then chose Folio as the default program
; has a choice that names this ProgID; keeping it keeps that choice working.
; The verb under SystemFileAssociations adds "Open with Folio" to the type's context menu without
; changing its default program. Windows 11 shows it under "Show more options".
; Keep the application icon independent of the document icons. Refer only to the local
; Typora asset when present, never to an arbitrary file from a user-controlled registry key.
!macro RegisterFileType Type Icon
  WriteRegStr HKCU "Software\Classes\Applications\Folio.exe\SupportedTypes" ".${Type}" ""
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
  WriteRegStr HKCU "Software\Classes\plinth.${Type}\shell\open\command" "" '"$INSTDIR\Folio.exe" "%1"'
!macroend

!macro RegisterFileVerb Type Icon
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth" "" "$(OpenFileVerb)"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth" "Position" "Bottom"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth" "Icon" "$INSTDIR\Folio.exe,0"
  WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.${Type}\shell\plinth\command" "" '"$INSTDIR\Folio.exe" "%1"'
!macroend

; Removes the entry earlier versions added to the type's OpenWithProgids. A new handler listed there
; makes Windows ask which program to use the next time such a file is opened.
!macro UnlistFileType Type Icon
  DeleteRegValue HKCU "Software\Classes\.${Type}\OpenWithProgids" "plinth.${Type}"
  DeleteRegKey /ifempty HKCU "Software\Classes\.${Type}\OpenWithProgids"
  DeleteRegKey /ifempty HKCU "Software\Classes\.${Type}"
!macroend

; List the ProgID for Markdown or an explicitly selected additional file type. The
; type's default program is not changed; choosing Folio for it then shows the type's document icon.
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
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "DisplayVersion"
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

; Registers App Paths so `Folio` can be launched from Win+R.
!macro RegisterAppPath
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\Folio.exe" "" "$INSTDIR\Folio.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\Folio.exe" "Path" "$INSTDIR"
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
  WriteRegStr HKCU "Software\Classes\${Key}\shell\plinth" "Icon" "$INSTDIR\Folio.exe,0"
  WriteRegStr HKCU "Software\Classes\${Key}\shell\plinth\command" "" '"$INSTDIR\Folio.exe" "%V"'
!macroend

!macro UnregisterFolderVerb Key
  DeleteRegKey HKCU "Software\Classes\${Key}\shell\plinth"
!macroend

; The plinth: URL scheme: plinth://file/<absolute path>[:line[:column]] opens a file or folder in Folio,
; which receives the whole link as its argument.
!macro RegisterUrlScheme
  WriteRegStr HKCU "Software\Classes\plinth" "" "URL:Folio"
  WriteRegStr HKCU "Software\Classes\plinth" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\plinth\DefaultIcon" "" "$INSTDIR\Folio.exe,0"
  WriteRegStr HKCU "Software\Classes\plinth\shell\open\command" "" '"$INSTDIR\Folio.exe" "%1"'
!macroend

; SHCNE_ASSOCCHANGED: the shell refreshes its icons and "Open with" lists.
!macro NotifyAssociationsChanged
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

; Adds the command-line launchers to the user's Path or removes them. A failure leaves Folio usable.
!macro UpdateUserPath ACTION Directory
  InitPluginsDir
  File "/oname=$PLUGINSDIR\path.ps1" "${SOURCE}\path.ps1"
  nsExec::Exec 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\path.ps1" -Action ${ACTION} -Directory "${Directory}\bin"'
  Pop $0
!macroend

; These files belong to processes that exit shortly after Folio does, so they can still be open:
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
!macro UpdateOwnedShortcut Link Action
  ${If} ${FileExists} "${Link}"
    !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
    ${If} $0 P<> 0
      ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
      ${If} $1 P<> 0
        ${IPersistFile::Load} $1 '("${Link}",${STGM_READ}).r2'
        ${If} $2 = 0
          ${IShellLink::GetPath} $0 '(.r3,${NSIS_MAX_STRLEN},0,4).r2'
          ${If} $2 = 0
            StrCpy $4 0
            !if "${Action}" == "uninstall"
              ${If} $3 == "$INSTDIR\Folio.exe"
                StrCpy $4 1
              ${EndIf}
            !else
              ${If} $LegacyDir != ""
              ${AndIf} $3 == "$LegacyDir\plinth.exe"
                StrCpy $4 1
              ${EndIf}
              !if "${Action}" == "retire"
                ${If} $3 == "$INSTDIR\plinth.exe"
                  StrCpy $4 1
                ${EndIf}
              !endif
            !endif
            ${IShellLink::GetArguments} $0 '(.r3,${NSIS_MAX_STRLEN}).r2'
            ${If} $4 = 1
            ${AndIf} $2 = 0
            ${AndIf} $3 == ""
              !if "${Action}" == "redirect"
                ; Keep the link (including its pin and shell properties) in place.
                ${IShellLink::SetPath} $0 '("$INSTDIR\Folio.exe").r2'
                ${If} $2 = 0
                  ${IShellLink::SetIconLocation} $0 '("$INSTDIR\Folio.ico",0)'
                  ${IShellLink::SetWorkingDirectory} $0 '("$INSTDIR")'
                  ${IPersistFile::Save} $1 '("${Link}",1)'
                ${EndIf}
              !else
                Delete "${Link}"
              !endif
            ${EndIf}
          ${EndIf}
        ${EndIf}
        ${IUnknown::Release} $1 ""
      ${EndIf}
      ${IUnknown::Release} $0 ""
    ${EndIf}
  ${EndIf}
!macroend

!macro RemoveDocumentIcons Directory
  ; No wildcard deletion: users may have added their own icon files.
  Delete "${Directory}\icons\c.ico"
  Delete "${Directory}\icons\code.ico"
  Delete "${Directory}\icons\config.ico"
  Delete "${Directory}\icons\file.ico"
  Delete "${Directory}\icons\go.ico"
  Delete "${Directory}\icons\javascript.ico"
  Delete "${Directory}\icons\json.ico"
  Delete "${Directory}\icons\markdown.ico"
  Delete "${Directory}\icons\markup.ico"
  Delete "${Directory}\icons\python.ico"
  Delete "${Directory}\icons\rust.ico"
  Delete "${Directory}\icons\script.ico"
  Delete "${Directory}\icons\style.ico"
  Delete "${Directory}\icons\table.ico"
  Delete "${Directory}\icons\text.ico"
  Delete "${Directory}\icons\typescript.ico"
  RMDir "${Directory}\icons"
!macroend

; A path alone is insufficient to identify a previous installation. Check
; the registered uninstaller and the packaging marker as well.
Function DetectLegacyInstall
  ReadRegStr $0 HKCU "Software\Plinth\plinth" "InstallDir"
  ReadRegStr $1 HKCU "${UNINSTALL_KEY}" "UninstallString"
  ${If} $0 != ""
  ${AndIf} $1 == '"$0\uninstall.exe"'
  ${AndIf} ${FileExists} "$0\plinth.exe"
    ClearErrors
    FileOpen $1 "$0\plinth-installation" r
    ${IfNot} ${Errors}
      FileRead $1 $2
      FileClose $1
      ${If} $2 == "nsis$\n"
      ${OrIf} $2 == "nsis$\r$\n"
      ${OrIf} $2 == "nsis"
        StrCpy $LegacyDir "$0"
        ${If} $LegacyDir == "$LOCALAPPDATA\Programs\plinth"
        ${AndIf} $INSTDIR == $LegacyDir
          StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Folio"
        ${EndIf}
      ${EndIf}
    ${EndIf}
  ${EndIf}
  ClearErrors
FunctionEnd

; The renamed exe would otherwise install successfully while the old process
; still holds its files open. OPEN_EXISTING checks without writing or truncating.
!macro CheckLegacyProcess Name
  ${If} ${FileExists} "$LegacyDir\${Name}"
    System::Call 'kernel32::CreateFileW(w "$LegacyDir\${Name}", i 0x40000000, i 7, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 P= -1
      Goto busy
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r0)'
  ${EndIf}
!macroend

; 当前 Folio 正在运行时会锁住可执行文件。用 OPEN_EXISTING 检测占用，不写入或截断文件。
Function FolioFilesBusy
  StrCpy $1 0
  ${If} ${FileExists} "$INSTDIR\Folio.exe"
    System::Call 'kernel32::CreateFileW(w "$INSTDIR\Folio.exe", i 0x40000000, i 7, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 P= -1
      StrCpy $1 1
    ${Else}
      System::Call 'kernel32::CloseHandle(p r0)'
    ${EndIf}
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\Folio-pty.exe"
    System::Call 'kernel32::CreateFileW(w "$INSTDIR\Folio-pty.exe", i 0x40000000, i 7, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 P= -1
      StrCpy $1 1
    ${Else}
      System::Call 'kernel32::CloseHandle(p r0)'
    ${EndIf}
  ${EndIf}
FunctionEnd

; 覆盖文件前请求运行中的 Folio 保存文稿并优雅退出，等待锁释放；超时才提示用户手动关闭。
; 先用新版支持的 --quit，再退回 WM_CLOSE（兼容不认识 --quit 的旧版 Folio）。
Function CloseRunningFolio
  ${If} "$INSTDIR" == ""
    Return
  ${EndIf}
  Call FolioFilesBusy
  ${If} $1 != 1
    Return
  ${EndIf}
  close_ask:
    ExecWait '"$INSTDIR\Folio.exe" --quit' $0
    StrCpy $2 0
  close_wait:
    Call FolioFilesBusy
    ${If} $1 != 1
      Return
    ${EndIf}
    IntOp $2 $2 + 1
    ${If} $2 < 8
      Sleep 500
      Goto close_wait
    ${EndIf}
    InitPluginsDir
    File "/oname=$PLUGINSDIR\close-folio.ps1" "${SOURCE}\close-folio.ps1"
    nsExec::Exec 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$PLUGINSDIR\close-folio.ps1" -Directory "$INSTDIR"'
    Pop $0
    StrCpy $2 0
  close_wait_legacy:
    Call FolioFilesBusy
    ${If} $1 != 1
      Return
    ${EndIf}
    IntOp $2 $2 + 1
    ${If} $2 < 16
      Sleep 500
      Goto close_wait_legacy
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Folio 仍在运行，请先保存文稿并关闭 Folio，然后重试。" /SD IDCANCEL IDRETRY close_ask
    SetErrorLevel 1603
    Abort
FunctionEnd

Function CheckDestination
  ${If} $LegacyDir == ""
    Return
  ${EndIf}
  check_running:
    !insertmacro CheckLegacyProcess "plinth.exe"
    !insertmacro CheckLegacyProcess "plinth-pty.exe"
  ${If} $LegacyDir == $INSTDIR
    ; The old package never owned any of the new names.
    IfFileExists "$INSTDIR\Folio.exe" occupied
    IfFileExists "$INSTDIR\Folio-pty.exe" occupied
    IfFileExists "$INSTDIR\Folio.ico" occupied
    IfFileExists "$INSTDIR\Folio-installation" occupied
    IfFileExists "$INSTDIR\bin\Folio" occupied
    IfFileExists "$INSTDIR\bin\Folio.cmd" occupied
  ${Else}
    ; Do not merge two installations when changing the default directory.
    FindFirst $0 $1 "$INSTDIR\*"
    ${DoWhile} $1 != ""
      ${If} $1 != "."
      ${AndIf} $1 != ".."
        FindClose $0
        Goto occupied
      ${EndIf}
      FindNext $0 $1
    ${Loop}
    FindClose $0
  ${EndIf}
  ClearErrors
  Return
  busy:
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "请先关闭旧版 Folio 及其终端，然后重试。" /SD IDCANCEL IDRETRY check_running
    SetErrorLevel 1603
    Abort
  occupied:
    MessageBox MB_OK|MB_ICONSTOP "目标目录已有文件，升级已停止。请指定空目录或先备份并移走已有文件。" /SD IDOK
    SetErrorLevel 1638
    Abort
FunctionEnd

Function RetireLegacyInstall
  ${If} $LegacyDir == ""
    Return
  ${EndIf}
  ReadRegStr $0 HKCU "${LEGACY_PATH}" ""
  ${If} $0 == "$LegacyDir\plinth.exe"
    DeleteRegKey HKCU "${LEGACY_PATH}"
  ${EndIf}
  ReadRegStr $0 HKCU "Software\RegisteredApplications" "Plinth"
  ${If} $0 == "Software\Plinth\plinth\Capabilities"
    DeleteRegValue HKCU "Software\RegisteredApplications" "Plinth"
  ${EndIf}
  ; Preserve old UserChoice entries that refer to Applications\plinth.exe,
  ; without adding a second application to the Open With list.
  ReadRegStr $0 HKCU "${LEGACY_APP}\shell\open\command" ""
  ${If} $0 == '"$LegacyDir\plinth.exe" "%1"'
    DeleteRegKey HKCU "${LEGACY_APP}\SupportedTypes"
    WriteRegStr HKCU "${LEGACY_APP}" "NoOpenWith" ""
    WriteRegStr HKCU "${LEGACY_APP}" "FriendlyAppName" "Folio"
    WriteRegStr HKCU "${LEGACY_APP}\DefaultIcon" "" "$INSTDIR\Folio.exe,0"
    WriteRegStr HKCU "${LEGACY_APP}\shell\open\command" "" '"$INSTDIR\Folio.exe" "%1"'
  ${EndIf}

  Delete "$LegacyDir\plinth.exe"
  Delete "$LegacyDir\plinth-pty.exe"
  Delete "$LegacyDir\plinth.ico"
  Delete "$LegacyDir\plinth-installation"
  Delete "$LegacyDir\bin\plinth"
  Delete "$LegacyDir\bin\plinth.cmd"
  ${If} $LegacyDir != $INSTDIR
    !insertmacro UpdateUserPath "Remove" "$LegacyDir"
    RMDir "$LegacyDir\bin"
    !insertmacro RemoveDocumentIcons "$LegacyDir"
    Delete "$LegacyDir\OpenConsole.exe"
    Delete "$LegacyDir\conpty.dll"
    Delete "$LegacyDir\LICENSE"
    Delete "$LegacyDir\NOTICE"
    Delete "$LegacyDir\uninstall.exe"
    RMDir "$LegacyDir"
  ${EndIf}
  ClearErrors
FunctionEnd

Section "Folio" SEC_MAIN
  SectionIn RO
  Call CloseRunningFolio
  Call CheckDestination
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${SOURCE}\Folio.exe"
  File "${SOURCE}\Folio-pty.exe"
  !insertmacro InstallRetrying "OpenConsole.exe"
  !insertmacro InstallRetrying "conpty.dll"
  File "${SOURCE}\Folio.ico"
  File "${SOURCE}\LICENSE"
  File "${SOURCE}\NOTICE"
  File "${SOURCE}\nsis\Folio-installation"
  SetOutPath "$INSTDIR\bin"
  File "${SOURCE}\bin\Folio"
  File "${SOURCE}\bin\Folio.cmd"
  SetOutPath "$INSTDIR\icons"
  File "${SOURCE}\icons\*.ico"
  SetOutPath "$INSTDIR"
  !insertmacro UpdateUserPath "Add" "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  Call MigrateMarkdownNew
  WriteRegStr HKCU "Software\Plinth\plinth" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "Folio"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Folio"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "https://github.com/xjfyt/Folio"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLUpdateInfo" "https://github.com/xjfyt/Folio/releases/latest"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "HelpLink" "https://github.com/xjfyt/Folio/issues"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\Folio.ico"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '$\"$INSTDIR\uninstall.exe$\"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '$\"$INSTDIR\uninstall.exe$\" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  !insertmacro UpdateOwnedShortcut "$SMPROGRAMS\Folio.lnk" redirect
  !insertmacro UpdateOwnedShortcut "$APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\Folio.lnk" redirect
  !insertmacro UpdateOwnedShortcut "$APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\Plinth.lnk" redirect
  ${IfNot} ${FileExists} "$SMPROGRAMS\Folio.lnk"
    ClearErrors
    CreateShortcut "$SMPROGRAMS\Folio.lnk" "$INSTDIR\Folio.exe" "" "$INSTDIR\Folio.ico"
    ${IfNot} ${Errors}
      !insertmacro UpdateOwnedShortcut "$SMPROGRAMS\Plinth.lnk" retire
    ${EndIf}
  ${EndIf}
  WriteRegStr HKCU "Software\Classes\Applications\Folio.exe" "FriendlyAppName" "Folio"
  WriteRegStr HKCU "Software\Classes\Applications\Folio.exe\DefaultIcon" "" "$INSTDIR\Folio.exe,0"
  WriteRegStr HKCU "Software\Classes\Applications\Folio.exe\shell\open\command" "" '"$INSTDIR\Folio.exe" "%1"'
  !insertmacro ForEachRetiredFileType UnregisterFileType
  ; Offer the per-type ProgIDs in Windows Default Apps without changing the user's choices.
  WriteRegStr HKCU "Software\RegisteredApplications" "Folio" "Software\Plinth\plinth\Capabilities"
  WriteRegStr HKCU "Software\Plinth\plinth\Capabilities" "ApplicationName" "Folio"
  WriteRegStr HKCU "Software\Plinth\plinth\Capabilities" "ApplicationDescription" "Folio Markdown 编辑器"
  WriteRegStr HKCU "Software\Plinth\plinth\Capabilities" "ApplicationIcon" "$INSTDIR\Folio.exe,0"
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
  Call RetireLegacyInstall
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
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "UninstallString"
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
  Call DetectLegacyInstall
  ${GetParameters} $1
  !insertmacro RestoreOption FileMenu FILEMENU ${SEC_FILE_MENU}
  !insertmacro RestoreOption FolderMenu FOLDERMENU ${SEC_FOLDER_MENU}
  !insertmacro RestoreOption FileTypes FILETYPES ${SEC_FILE_TYPES}
FunctionEnd

Section "Uninstall"
  SetShellVarContext current
  !insertmacro UpdateOwnedShortcut "$SMPROGRAMS\Folio.lnk" uninstall
  Delete "$INSTDIR\Folio.exe"
  Delete "$INSTDIR\Folio-pty.exe"
  !insertmacro DeleteRetrying "OpenConsole.exe"
  !insertmacro DeleteRetrying "conpty.dll"
  Delete "$INSTDIR\Folio.ico"
  Delete "$INSTDIR\Folio-installation"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\uninstall.exe"
  !insertmacro UpdateUserPath "Remove" "$INSTDIR"
  Delete "$INSTDIR\bin\Folio"
  Delete "$INSTDIR\bin\Folio.cmd"
  RMDir "$INSTDIR\bin"
  !insertmacro RemoveDocumentIcons "$INSTDIR"
  RMDir "$INSTDIR"
  DeleteRegValue HKCU "Software\RegisteredApplications" "Folio"
  Call un.RemoveMarkdownNew
  DeleteRegKey HKCU "Software\Plinth\plinth"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  !insertmacro ForEachMarkdownType UnassociateMarkdownType
  !insertmacro ForEachFileType UnregisterFileType
  !insertmacro ForEachRetiredFileType UnregisterFileType
  !insertmacro UnregisterFolderVerb "Directory"
  !insertmacro UnregisterFolderVerb "Directory\Background"
  ReadRegStr $0 HKCU "${LEGACY_APP}\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\Folio.exe" "%1"'
    DeleteRegKey HKCU "${LEGACY_APP}"
  ${EndIf}
  DeleteRegKey HKCU "Software\Classes\Applications\Folio.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\Folio.exe"
  DeleteRegKey HKCU "Software\Classes\plinth"
  !insertmacro NotifyAssociationsChanged
SectionEnd
