@echo off
chcp 65001 >nul
rem 可选，只需一次：提前翻译游戏的所有着色器，这样第一次游玩不必停下来翻译。
rem 需要几分钟，会用上所有核心。请像 victory-play.cmd 一样在游戏文件夹里运行。
setlocal
if not exist "%~dp0victory.exe" (
    echo 这个文件夹里没有 victory.exe。
    pause
    exit /b 1
)
call "%~dp0victory-settings.cmd"
pushd "%~dp0"
"%~dp0victory.exe" shaders
popd
echo 完成。现在可以运行 victory-play.cmd。
pause
endlocal
