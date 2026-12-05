@echo off
chcp 65001 >nul
rem scripts\play.ps1 默认游玩用的设置（-Fast -Stream；请与它保持一致）；victory-play.cmd
rem 会在此之上加上 -SoftPages 的效果，除非传了 nosoftpages。
rem 由 victory-play.cmd 与 victory-shaders.cmd 调用，不建议单独运行。

rem 游戏在哪里：这些文件所在的文件夹。
set "VICTORY_GAME_DIR=%~dp0."

rem 放着 AMD 的 amd_fidelityfx_upscaler_dx12.dll 的文件夹（FidelityFX SDK，
rem Kits\FidelityFX\signedbin），供 "victory-play.cmd fsr3" 使用：如果这些文件旁边
rem 有 fidelityfx 文件夹就用它；或者在这里写你自己的，例如
rem   set "VICTORY_FIDELITYFX_DIR=C:\victory-data\fidelityfx-2.4.0"
rem （否则用这些文件旁边 victory.toml 里的 [paths].fidelityfx_dir）。
rem 对 "victory-play.cmd fsr3 framegen"，同一文件夹还要有同一 SDK 版本里的
rem amd_fidelityfx_framegeneration_dx12.dll。
if not defined VICTORY_FIDELITYFX_DIR if exist "%~dp0fidelityfx\amd_fidelityfx_upscaler_dx12.dll" set "VICTORY_FIDELITYFX_DIR=%~dp0fidelityfx"

rem 基础设置。
set VICTORY_TEXTURE_NO_WAIT=1
set VICTORY_RELAY_COPY=1
set VICTORY_AMBIENT=0.8
rem 游戏自带的 30 fps 上限（0 为不限制，60 fps 用 16.667）。
set VICTORY_FRAME_INTERVAL_MS=33.333

rem 较新的快速路径（-Safe 会关掉的部分）。
set VICTORY_THIN=1
set VICTORY_JOIN_PARTS=8
set VICTORY_UPLOAD_AHEAD=1

rem -Fast。
set VICTORY_PORT_GUARD=1
set VICTORY_PORT_JOURNAL=1
set VICTORY_PORT_DESCRIPTORS=1
set VICTORY_PORT_CONSTANTS=1
set VICTORY_CARD_BUFFERS_MIN_KB=1024
set VICTORY_UP_QUEUE=1
set VICTORY_JOIN_BARRIERS=1
set VICTORY_WIDE_SPIN=200
set VICTORY_THIN_THREADS=12
set VICTORY_PLACED_ORDER=1
set VICTORY_GPU_ONLY=1
set VICTORY_ASYNC_ALIAS=1
set VICTORY_PIPELINE_WAIT_MS=5
set VICTORY_PIPELINE_BOOK=1
set VICTORY_DSTORAGE_PRIORITY=below
set VICTORY_PICKED_WRITES=2
set VICTORY_PRECISE_BARRIERS=1
set VICTORY_TITLE_CBV_ALIGN=256
set VICTORY_TITLE_RING_PAGES=64
set VICTORY_TITLE_PUMP_RETIRE=1
set VICTORY_TITLE_PUMP_POLL=1
set VICTORY_TITLE_PUMP_WAIT_US=1500
set VICTORY_TITLE_POLL_MID=1
rem 每次提交的收尾放到独立线程上。
set VICTORY_SEND_STAGE=1
set VICTORY_TITLE_SUBMIT_MERGE=1
rem （VICTORY_INDIRECT_BATCH_WIDE、VICTORY_CLAMP_SCAN 与 VICTORY_JOIN_SEND：只在
rem 软件页表下使用，由 "victory-play.cmd softpages" 设置它们。）
set "VICTORY_INDIRECT_BATCH_WIDE="
set "VICTORY_CLAMP_SCAN="
set "VICTORY_JOIN_SEND="
rem 设备移除时的数据只保留到出错地址（诊断构建）。
set VICTORY_D3D12_DRED=faults

rem -Stream。
set VICTORY_TITLE_STREAM_RING=32
set VICTORY_TITLE_TEX_JOB_CAPS=2

rem 2026-11-27 11:55 的流送路径（docs/streaming-paths.md）：软件页表关闭。
rem "victory-play.cmd softpages"（scripts\play.ps1 -SoftPages）会打开页表，并带上
rem 一起游玩时用的五个开关。
set "VICTORY_SOFT_PAGES="
set "VICTORY_SOFT_TITLE_MAPS="
set "VICTORY_SOFT_WRITE_PAGES="
