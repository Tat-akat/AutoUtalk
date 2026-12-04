@echo off
chcp 65001 >nul
start "" "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe" --user-data-dir="%~dp0.browser-utalk" --load-extension="%~dp0extension" --disable-extensions-except="%~dp0extension" https://utalk.unipus.cn
