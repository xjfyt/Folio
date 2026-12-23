; Embedded MSI commit action. The command line selects one of two fixed
; operations only. Never interpret a per-user choice as a machine default.
Unicode true
RequestExecutionLevel user
SilentInstall silent
AutoCloseWindow true
Name "Folio Markdown registration"
OutFile "${OUT_FILE}"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "markdown-new.nsh"

!define MD "Software\Classes\.md"
!define STATE "Software\Plinth\plinth\MSI"

Function RestoreDefault
  ReadRegDWORD $0 HKLM "${STATE}" "DefaultMd"
  ReadRegStr $1 HKLM "${MD}" ""
  ${If} $1 == "plinth.MD"
    ${If} $0 == 1
      DeleteRegValue HKLM "${MD}" ""
    ${ElseIf} $0 == 2
      WriteRegStr HKLM "${MD}" "" ""
    ${EndIf}
  ${EndIf}
  DeleteRegValue HKLM "${STATE}" "DefaultMd"
FunctionEnd

Section
  SetRegView 64
  ${GetParameters} $0
  ${If} $0 == "/register"
    !insertmacro CheckMissingMarkdownDefault HKLM "${MD}"
    StrCpy $5 $2
    ${If} $2 != 0
      ClearErrors
      WriteRegDWORD HKLM "${STATE}" "DefaultMd" $2
      IfErrors failed
      WriteRegStr HKLM "${MD}" "" "plinth.MD"
      IfErrors restore
    ${EndIf}
    !insertmacro CheckMarkdownTemplates HKLM "${MD}"
    ${If} $0 == 0
      WriteRegDWORD HKLM "${STATE}" "NullFileMd" 1
      IfErrors restore
      WriteRegStr HKLM "${MD}\ShellNew" "NullFile" ""
      ${If} ${Errors}
        DeleteRegValue HKLM "${STATE}" "NullFileMd"
        GoTo restore
      ${EndIf}
    ${EndIf}
  ${ElseIf} $0 == "/unregister"
    Call RestoreDefault
    ReadRegDWORD $0 HKLM "${STATE}" "NullFileMd"
    ${If} $0 == 1
      !insertmacro CheckBlankMarkdownNew HKLM "${MD}\ShellNew"
      ${If} $0 == 1
        DeleteRegValue HKLM "${MD}\ShellNew" "NullFile"
        DeleteRegKey /ifempty HKLM "${MD}\ShellNew"
      ${EndIf}
    ${EndIf}
    DeleteRegValue HKLM "${STATE}" "NullFileMd"
    DeleteRegKey /ifempty HKLM "${STATE}"
    DeleteRegKey /ifempty HKLM "${MD}"
  ${Else}
    GoTo failed
  ${EndIf}
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  SetErrorLevel 0
  Quit
  restore:
  ; A commit action's own writes are outside Windows Installer's rollback.
  ; Only undo the fallback if this invocation introduced it.
  ${If} $5 != 0
    Call RestoreDefault
  ${EndIf}
  failed:
  SetErrorLevel 1
SectionEnd
