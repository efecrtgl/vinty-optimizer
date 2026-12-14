; Vinty Optimizer yükleyici kancaları (Tauri NSIS).
;
; 0.2.x sürümleri "Ivily Optimizer" adıyla kuruluyordu. Ürün adı değiştiği için
; yeni sürüm ayrı bir klasöre kurulur. Bu kanca, kurulumdan sonra eski
; kurulumun programını, kısayollarını, kaldırma ve başlangıç kayıtlarını
; temizler; böylece Başlat menüsünde ve "Yüklü uygulamalar" listesinde iki
; kopya görünmez.
;
; Kullanıcı verilerine (%LOCALAPPDATA%\IvilyOptimizer) DOKUNULMAZ: Vinty
; Optimizer, eski kurulumdan gelen kullanıcılar için bu klasörü kullanmaya
; devam eder (bkz. src-tauri/src/paths.rs).

!macro NSIS_HOOK_POSTINSTALL
  Push $0
  ReadRegStr $0 HKCU "Software\efecrtgl\Ivily Optimizer" ""
  StrCmp $0 "" 0 +2
    StrCpy $0 "$LOCALAPPDATA\Ivily Optimizer"
  StrCmp $0 $INSTDIR vinty_legacy_done
  IfFileExists "$0\ivily-optimizer.exe" 0 vinty_legacy_links
    ; Güncelleme sırasında eski uygulama kapanıyor olabilir.
    Sleep 1500
    Delete /REBOOTOK "$0\ivily-optimizer.exe"
    Delete /REBOOTOK "$0\uninstall.exe"
    RMDir /REBOOTOK "$0"
  vinty_legacy_links:
  Delete "$SMPROGRAMS\Ivily Optimizer\Ivily Optimizer.lnk"
  RMDir "$SMPROGRAMS\Ivily Optimizer"
  Delete "$SMPROGRAMS\Ivily Optimizer.lnk"
  Delete "$DESKTOP\Ivily Optimizer.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ivily Optimizer"
  DeleteRegKey HKCU "Software\efecrtgl\Ivily Optimizer"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Ivily Optimizer"
  vinty_legacy_done:
  Pop $0
!macroend
