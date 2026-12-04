@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
set NODE=C:\Users\Administrator\.dsh\dsh-runtimes\dsh-primary-runtime\dependencies\node\bin\node.exe
if not exist "%NODE%" set NODE=node
echo ============================================
echo  Utalk 口语自动跑 - 本地控制台
echo  页面: http://127.0.0.1:8787
echo  关闭此窗口即停止服务
echo ============================================
start "" http://127.0.0.1:8787
"%NODE%" server.mjs 8787
pause
