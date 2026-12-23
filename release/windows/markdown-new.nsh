; Shared with the machine installer's helper. Caller includes LogicLib.nsh.
; $0 = 1 if Explorer already has a creation method, 0 otherwise. Uses $1..$4.
; Enumerate names, not string data: NullFile is empty and Data is binary.
!macro CheckMarkdownTemplates Hive Extension
  StrCpy $0 0
  StrCpy $1 "${Extension}\ShellNew"
  StrCpy $2 0
  ${Do}
    StrCpy $3 0
    ${Do}
      ClearErrors
      EnumRegValue $4 ${Hive} "$1" $3
      ${If} ${Errors}
        ${ExitDo}
      ${EndIf}
      ${If} $4 == "NullFile"
      ${OrIf} $4 == "FileName"
      ${OrIf} $4 == "Data"
      ${OrIf} $4 == "Command"
      ${OrIf} $4 == "Handler"
        StrCpy $0 1
        ${ExitDo}
      ${EndIf}
      IntOp $3 $3 + 1
    ${Loop}
    ${If} $0 == 1
      ${ExitDo}
    ${EndIf}
    ; Some editors use .md\<ProgID>\ShellNew instead of .md\ShellNew.
    EnumRegKey $1 ${Hive} "${Extension}" $2
    ${If} $1 == ""
      ${ExitDo}
    ${EndIf}
    StrCpy $1 "${Extension}\$1\ShellNew"
    IntOp $2 $2 + 1
  ${Loop}
  ClearErrors
!macroend

; Use the native view even in the 32-bit NSIS bootstrapper. Read at most the
; UTF-16 terminator, rejecting expanded strings, other types and larger values.
!macro ReadMarkdownString Hive Key Value
  !if "${Hive}" == "HKCU"
    StrCpy $1 0x80000001
  !else if "${Hive}" == "HKLM"
    StrCpy $1 0x80000002
  !else
    !error "Expected HKCU or HKLM"
  !endif
  ; RRF_NOEXPAND | RRF_SUBKEY_WOW6464KEY | RRF_RT_REG_SZ
  System::Call 'advapi32::RegGetValueW(p r1, w "${Key}", w "${Value}", i 0x10010002, p 0, w .r2, *i 2) i.r0'
!macroend

; $2 = 1 when absent, 2 for an explicit empty string. Preserve the distinction
; on uninstall. $2 = 0 for all other values, including unreadable ones.
!macro CheckMissingMarkdownDefault Hive Extension
  !insertmacro ReadMarkdownString ${Hive} "${Extension}" ""
  ${If} $0 == 2
    StrCpy $2 1
  ${ElseIf} $0 == 0
  ${AndIf} $2 == ""
    StrCpy $2 2
  ${Else}
    StrCpy $2 0
  ${EndIf}
!macroend

; $0 = 1 only for an unchanged empty REG_SZ.
!macro CheckBlankMarkdownNew Hive Key
  !insertmacro ReadMarkdownString ${Hive} "${Key}" "NullFile"
  ${If} $0 == 0
  ${AndIf} $2 == ""
    StrCpy $0 1
  ${Else}
    StrCpy $0 0
  ${EndIf}
!macroend
