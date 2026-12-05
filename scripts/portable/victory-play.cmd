@echo off
chcp 65001 >nul
rem 用 scripts\play.ps1 -Fast -Stream 的设置启动游戏。
rem 把 victory.exe 和 victory-*.cmd 放进游戏文件夹（与 game_scarlett_master.exe 同级），
rem 然后运行本文件。日志写到 victory-logs\。
rem   victory-play.cmd raytracing    同时打开游戏的光线追踪（更慢）
rem   victory-play.cmd fsr3          AMD 的 PC 超分 FSR 3.1，替代游戏自带的超分
rem                                  （输出 3840x2160；加 balanced 或 performance 可换取
rem                                  低于 quality 的 2560x1440 的渲染分辨率）。只做超分
rem                                  （帧生成：framegen）。需要 AMD 的 DLL：见 victory-settings.cmd。
rem   victory-play.cmd fsr4          同上，显卡支持时用 FSR 4（否则 FSR 3.1）
rem   victory-play.cmd fsr3 framegen 再叠加 AMD 的 FSR 帧生成（配合 fsr3 或 fsr4）：
rem                                  在游戏每两帧之间生成一帧。需要超分 DLL 旁边有
rem                                  amd_fidelityfx_framegeneration_dx12.dll（AMD FSR SDK 2.4.0，
rem                                  Kits\FidelityFX\signedbin）；没有它就只做超分（日志会说明）。
rem                                  菜单（F1 → 游戏设置）里可以开关。游戏 HUD 不参与插帧。
rem   victory-play.cmd borderless    整屏无边框，画面按自身尺寸居中（屏幕更宽时两侧留黑）
rem   流送默认走软件页表，和 scripts\play.ps1 一样
rem   （VICTORY_SOFT_PAGES=1，并配合游戏的映射表、宽钳制批次与合并发送）。
rem   victory-play.cmd nosoftpages   改用 2026-11-27 11:55 构建的流送路径
rem                                  （docs/streaming-paths.md）；softpages 仍然可用。
rem 这些词可以任意顺序组合：victory-play.cmd fsr3 balanced borderless
setlocal
if not exist "%~dp0victory.exe" (
    echo 这个文件夹里没有 victory.exe。
    pause
    exit /b 1
)
if not exist "%~dp0game_scarlett_master.exe" (
    echo 这个文件夹里没有 game_scarlett_master.exe：请把这些文件放进游戏文件夹。
    pause
    exit /b 1
)
call "%~dp0victory-settings.cmd"
set "FSR_PROFILE=quality"
set "VICTORY_FSR_VERSION="
set "VICTORY_FSR_4K="
set "VICTORY_FSR_FRAMEGEN="
set "SOFT_PAGES=1"
:words
if "%~1"=="" goto words_done
if /i "%~1"=="raytracing" set VICTORY_BVH_BUILDER=1
if /i "%~1"=="borderless" set VICTORY_BORDERLESS=1
if /i "%~1"=="softpages" set "SOFT_PAGES=1"
if /i "%~1"=="nosoftpages" set "SOFT_PAGES="
if /i "%~1"=="fsr3" set "VICTORY_FSR_VERSION=3"
if /i "%~1"=="fsr4" set "VICTORY_FSR_VERSION=4"
if /i "%~1"=="framegen" set "VICTORY_FSR_FRAMEGEN=1"
if /i "%~1"=="quality" set "FSR_PROFILE=quality"
if /i "%~1"=="balanced" set "FSR_PROFILE=balanced"
if /i "%~1"=="performance" set "FSR_PROFILE=performance"
rem /1：%0（本文件所在的文件夹，%~dp0）保持不变。
shift /1
goto words
:words_done
if not defined SOFT_PAGES goto soft_done
set VICTORY_SOFT_PAGES=1
set VICTORY_SOFT_TITLE_MAPS=2
set VICTORY_SOFT_WRITE_PAGES=1
set VICTORY_INDIRECT_BATCH_WIDE=1
set VICTORY_CLAMP_SCAN=1
set VICTORY_JOIN_SEND=1
echo 流送走软件页表（softpages）
:soft_done
if not defined VICTORY_FSR_VERSION goto fsr_done
set "VICTORY_FSR_4K=%FSR_PROFILE%"
if defined VICTORY_FIDELITYFX_DIR echo FSR %VICTORY_FSR_VERSION% %FSR_PROFILE%，AMD 的 DLL 来自 %VICTORY_FIDELITYFX_DIR%
if not defined VICTORY_FIDELITYFX_DIR echo FSR %VICTORY_FSR_VERSION% %FSR_PROFILE%：AMD 的 DLL 文件夹取自 victory.toml 的 [paths].fidelityfx_dir，见 victory-settings.cmd
if defined VICTORY_FSR_FRAMEGEN echo 帧生成已开启（需要同一文件夹里有 amd_fidelityfx_framegeneration_dx12.dll）
:fsr_done
if defined VICTORY_FSR_FRAMEGEN if not defined VICTORY_FSR_4K (
    echo framegen 需要 fsr3 或 fsr4：帧生成要用 PC 超分的深度与运动矢量。
    pause
    exit /b 1
)

for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "STAMP=%%i"
if not exist "%~dp0victory-logs" mkdir "%~dp0victory-logs"
set "VICTORY_LOG_FILE=%~dp0victory-logs\play-%STAMP%.log"
if defined SOFT_PAGES set "VICTORY_LOG_FILE=%~dp0victory-logs\play-%STAMP%-softpages.log"
echo 日志：%VICTORY_LOG_FILE%

pushd "%~dp0"
"%~dp0victory.exe" run "%~dp0game_scarlett_master.exe" --execute
set "CODE=%ERRORLEVEL%"
popd
echo victory.exe 已结束，退出码 %CODE%（0 为正常）。
>>"%VICTORY_LOG_FILE%" echo victory-play.cmd: victory.exe exited with %CODE%
pause
endlocal
