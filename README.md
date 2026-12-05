# ReVIctory

> 简体中文 | [English](README.en.md)

[VIctory](https://github.com/Marvisak/VIctory) 的分支：一个独立的、净室实现的兼容层，用你自己提供的文件，在 Windows 上原生运行一款 Xbox Series 游戏。本分支主要面向 AMD RDNA 4（Radeon RX 9070 XT），目标是**稳定 30+ fps** 与正确的画面，并在检测到 NVIDIA 显卡时**自动启用仍在开发中的 NVIDIA RTX（Wave32）支持**。

> **法律声明与资源政策：** 本仓库**不包含任何受版权保护的游戏文件、专有代码、加密密钥、游戏资源或 DRM 规避工具**。你必须自行提供合法获得的游戏副本。本项目是独立的互操作性与保存性研究项目，与任何主机厂商、游戏开发商或发行商均无关联，也未获其认可或赞助。所有商标归各自所有者所有。

- [状态](#状态)
- [系统要求](#系统要求)
- [快速开始](#快速开始)
- [启动器](#启动器)
- [脚本选项](#脚本选项)
- [便携脚本](#便携脚本)
- [游戏内覆盖层](#游戏内覆盖层)
- [超分与帧生成（AMD FSR 与 NVIDIA DLSS）](#超分与帧生成amd-fsr-与-nvidia-dlss)
- [流送](#流送)
- [显存](#显存)
- [光线追踪](#光线追踪)
- [日志、存档方案、抓帧与排错](#日志存档方案抓帧与排错)
- [工作原理](#工作原理)
- [鸣谢](#鸣谢) · [许可证](#许可证)

---

## 状态

*截至 2026-12-04（启动器 v0.5.0）。*

### AMD（主要目标）

在 Ryzen 9 9950X3D、64 GB 内存、Radeon RX 9070 XT（16 GB）、内置 NVMe SSD 上实测，Series X 配置（渲染 2560×1440、输出 3840×2160），默认预设（`-Fast`、`-Stream`、`-SoftPages`、`-GpuOpt`、`-PcQuality`）：

| | |
|---|---|
| 解锁帧率（`VICTORY_FRAME_INTERVAL_MS=0`） | **平均约 47 fps**（中位数 **47.2 fps**，多点静止 + 巡航基准下为 **33–66 fps**；较轻场景最高 **68 fps**） |
| 锁定帧率（默认 30 fps 上限） | 游玩与驾驶全程**稳定 30 fps**；三重缓冲的 `ALLOW_TEARING` 交换链，并退出 Windows 11 的 EcoQoS |
| 帧时间与 CPU 卸载 | 提交线程准备平均 **约 8.6 ms**；Opus 音频解码（`VICTORY_APU_ASYNC`）与混响卷积（`VICTORY_DSP_ASYNC`）在独立线程上运行；双 CCD 亲和性摆放与屏障/卡片池优化 |
| 稳定性与抗闪烁 | 通过 16 字节 raw-twin 对齐修复树木/道具/场景闪烁，远深度 CPU 遮挡替代（`VICTORY_OCCLUSION_FAR`），录制期 UAV 表快照（`VICTORY_SNAPSHOT_UAV_TABLES`），零宽度摆放剔除缓冲尺寸（`VICTORY_PLACED_BY_VIEW`），DirectStorage 上传竞态保护（`VICTORY_COMING_WAITS`），带保护的采样掩码管线孪生，以及间接参数钳制（过期水面砖块） |
| 光照与画面 | 全面重做的无光追替代方案：模板遮罩室内、G-buffer 法线、夜间灯光弹出修复、BC/灰纹理瑕疵修复、实时四边形着色器回退，以及暗角/景深开关 |
| 分辨率与超宽屏 | 自定义输出尺寸（`VICTORY_OUTPUT`）、Hor+ 超宽屏（`VICTORY_ULTRAWIDE`）、非 4K 输出的屏幕空间 UI 缩放，以及暂停地图准星对齐 |
| 流送与内存 | 不再卡死；常驻多线程管线预热、打包着色器缓存、两级 PSO 库、平滑显存回收、写监听的块分配器，以及可选的只读页回收 |
| 光线追踪（`-RayTracing`） | 可用，约 15 fps；仍在优化 |
| 超分与帧生成 | AMD FSR 4（默认）或 FSR 3.1 超分（画质 / 均衡 / 性能 / 超级性能）与帧生成，HUD 不参与插帧——在 **Series X（4K）** 与 **Series S（1080p）** 两种模式下都可用 |
| 着色器 | 游戏用到的每个着色器都原生翻译（Wave64） |
| 音频 | 卸载的多线程 Opus 解码与混响卷积（音乐、音效、电视与电话扬声器） |

### NVIDIA（开发中）

> **警告：** NVIDIA 显卡支持**仍在开发中**，可能有画面问题、不稳定或性能低于 AMD。所有 NVIDIA 专用规避措施在检测到 NVIDIA 显卡时自动开启（`VICTORY_NVIDIA=1`），在 AMD 显卡上完全关闭。

在 NVIDIA GeForce RTX 4070 SUPER（12 GB 显存）、Series X 配置、diag 构建下实测：

| | |
|---|---|
| 帧率 | 游玩过程中目前**约 20 fps**（完整的 GPU 计时基准测试尚未完成） |
| 着色器兼容性 | Wave32 降低，配合防死锁的 64 lane 计算加宽（`SafeSingleWave`）、Wave32 水面体积砖块重写、符合 D3D12 的网格拆分，以及独立的 NVIDIA 着色器缓存键（`VICTORY_NVIDIA=4`） |
| 显存 | 在 12 GB 卡上约占 Windows 显存预算的 82–84%（约 7.8 / 9.5 GB）：1536 MiB 卡片缓冲上限、ReBAR 支持的窗口（`VICTORY_CARD_WINDOWS_MB=0`），以及不预分配空纹理块（`VICTORY_RIPE_BLOCKS=0`） |
| 描述符与回读稳定性 | 1M 上限描述符堆上的 256 字节直接 CBV（`VICTORY_TITLE_CBV_ALIGN=all`，96 个环页），专用动态槽释放工作线程，按序的直接队列回读（`VICTORY_RELAY_COPY=0`），以及跳过 GPU 只读 / 写合并 / 非一致写回（`VICTORY_WC_NO_BACK=1`、`VICTORY_NONCOHERENT_NO_BACK=1`） |
| 超分与帧生成 | 内置 **NVIDIA Streamline 2.14.1** 提供 **DLSS 超分辨率**、**DLSS 帧生成**（RTX 40+ 为 2 倍，RTX 50+ 支持 3 倍/4 倍多帧生成）+ **NVIDIA Reflex**，并以 FSR 3.1 作为回退 |

**已经可用：** 流送不再卡死，卸载的多线程 Opus 与混响音频，车灯与夜间照明，无光追时基于模板遮罩的室内与室外光照，树木/道具/遮挡的稳定性，自定义与超宽屏输出分辨率及 UI 缩放，Series X 与 Series S 两种模式下的 PC FSR/DLSS 超分与帧生成，存档方案与游戏内账号选择器，Windows 10 上 D3D12 Agility SDK 的自动检测与安装，Wave32 下的水/岸线渲染，以及开场动画（或用 `-SkipIntro` 只跳过启动片头）。

**已知问题：**

- **NVIDIA 仍在开发中：** RTX 4070 SUPER 上帧率约 20 fps，NVIDIA 特有的渲染/稳定性边角问题仍在解决。
- 光线追踪大约会损失一半帧率。
- 部分轿车与卡车在某些角度仍可能丢失车漆而发黑。
- 帧生成在低帧率下可能让移动物体留下淡淡残影。
- 游玩前必须先预翻译着色器并预热用过的管线（启动器会自动强制这一步）。
- 过场与对话中嘴部不会随说话而动（眨眼、眉毛与身体正常）；正在调查。

## 系统要求

- Windows 10 或 11，x64，支持 AVX2 的 CPU。**在 Windows 10 上**，系统自带的 D3D12 运行时只到着色器模型 6.5，会拒绝所有管线（日志：`the D3D12 runtime refuses directly indexed descriptor heaps`）。启动器会自动检测并一键下载/安装 [D3D12 Agility SDK 1.621.0](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.621.0)（也可以手动从 `.nupkg` 压缩包里把 `build\native\bin\x64\D3D12Core.dll` 与 `d3d12SDKLayers.dll` 解到 `victory.exe` 旁边的 `D3D12` 文件夹；`victory.exe` 会延迟加载 `d3d12.dll`，存在本地 SDK 时自动启用）。
- 支持 Direct3D 12、着色器模型 6.6 与 Mesh Shaders 的显卡：
  - **AMD（主要目标）：** Radeon RX 9070 XT（16 GB）/ RDNA 3 与 4
  - **NVIDIA（开发中）：** RTX 20 及以上（建议 12 GB 以上显存；DLSS 需要 RTX 20+，DLSS 帧生成需要 RTX 40+ 并开启 Windows 硬件加速 GPU 调度）
- 至少 32 GB 内存（**建议 64 GB**）
- 建议 **32 GB 以上的 Windows 页面文件**，以免流送卡顿峰值和内存不足崩溃（启动器会检查页面文件大小，并提供引导式/自动设置助手）
- [Rust](https://rustup.rs/)（工具链版本固定在 `rust-toolchain.toml`）与 MSVC 构建工具（Visual Studio Build Tools 的「使用 C++ 的桌面开发」）
- 你自己合法获得的游戏副本（本项目不包含也不提供任何游戏文件、密钥或资源）

## 快速开始

> **开始之前。** 按以下步骤操作即表示你同意只使用合法获得的程序副本，并确认你拥有或有权使用你指向的这份副本。本项目不会帮你获取它，也不支持非法获得的副本。若情况并非如此，请不要继续。

1. **获取代码。**

   ```powershell
   git clone https://github.com/ReTerryDavis/ReVIctory
   cd ReVIctory
   copy victory.example.toml victory.toml
   ```

   编辑 `victory.toml`，把 `[paths].game_dir` 设为你的游戏文件夹（放着游戏可执行文件的那个文件夹）；第 3、4 步会从那里读着色器。运行时写出的一切默认都在 `%LOCALAPPDATA%\revictory`，除非你设置了 `cache_dir` 或 `data_dir`（请把它们放在本仓库**之外**）。

2. **构建**（首次要几分钟，之后两三分钟）：

   ```powershell
   cargo build --locked --release -p victory
   ```

3. **把 `target\release\victory.exe` 放进游戏文件夹并启动它。** 不带参数启动会打开[启动器](#启动器)，它旁边不需要任何其他文件：游戏在那里被找到，AMD FidelityFX 2.4.0 与 NVIDIA Streamline 2.14.1 的 DLL 都已嵌在可执行文件里。

4. **打开「游戏与缓存」并点「翻译着色器」**（几分钟，可以中断再继续），**然后点「预热已用管线」。** 在着色器预翻译完成、用过的管线预热完成之前，启动器会锁定**启动游戏**（显示 `先预热`）。「预热全部管线」会编译记录过的所有管线（首次约一小时）。

5. **点「启动游戏」。** 你的显卡厂商（AMD 或 NVIDIA）会被自动检测，并套用对应的默认设置。

**也可以改用脚本**，并使用 `diag` 构建（日志更详细，所有测量都用它完成）：

```powershell
cargo build --locked --profile diag -p victory --features diagnostics
.\scripts\play.ps1 -Shaders
.\scripts\play.ps1 -WarmAll
.\scripts\play.ps1 -Exe "C:\path\to\your\title.exe" -Log
```

把路径换成你自己的可执行文件；`-Build release` 会运行 release 构建。脚本会自动检测 NVIDIA 显卡并启用 `-Nvidia`（用 `-NoNvidia` 可强制关闭）。输出的第一行会说明它运行的是哪个 `victory.exe`。

请用普通账户窗口运行，不要用管理员身份：这样驱动会照常把着色器缓存放在常规位置。

只在着色器翻译器发生变化时才需要重新翻译（发行说明或提交信息会写明）。换新构建或新显卡驱动后需要重新预热。

**游玩之前，** 关掉占用显卡或大量内存的程序（开了一堆标签页的浏览器、Discord 及其硬件加速、AMD Chat、录屏软件）：它们运行时 Windows 会给游戏更少的显存。每份游戏副本大约会占用 30 GB 内存，所以确认没有早先启动的 `victory.exe` 还在运行。

## 启动器

`victory.exe` 不带参数启动时会打开一个无边框的启动器窗口，它与 `scripts\play.ps1` 的设置完全一致（有单元测试保证两者同步）。鼠标悬停在任意设置上，右侧检查器会解释它的作用；`Q`/`E` 切换标签页，`Enter` 开始游戏（缓存预热完成后），`Esc` 返回主页或关闭窗口。

- **自动检测显卡：** 右上角的显卡胶囊会显示检测到的 AMD/NVIDIA 适配器（多显卡电脑上可点击切换 `VICTORY_D3D12_ADAPTER`）。NVIDIA 显卡会自动启用 NVIDIA 兼容设置——无需手动开关——选中 NVIDIA 显卡时会显示「开发中」提示条。在 AMD 显卡上，NVIDIA 专用的 DLSS 选项会自动隐藏。
- **Windows 10 Agility SDK 助手：** 启动时以及启动/预热之前，启动器会探测当前 D3D12 运行时是否支持着色器模型 6.6 的直接索引堆，并一键把 Agility SDK 1.621.0 下载安装到 `victory.exe` 旁的 `D3D12\` 目录（没有 `D3D12\` 目录的 Windows 11 主机仍通过 `/DELAYLOAD:d3d12.dll` 使用系统自带运行时）。
- **预热缓存闸门：** 在着色器翻译完成、记录在案的已用管线预热完成之前，主按钮显示 **先预热**——点击它会按需自动执行翻译与/或预热已用管线，完成后解锁 **启动游戏**。
- **独立单文件：** AMD FidelityFX 2.4.0 与 NVIDIA Streamline 2.14.1 的 DLL 都以 zlib 压缩在 `victory.exe` 内，解压时用 BLAKE3 校验。

| 标签页 | 里面有什么 |
|---|---|
| **开始游戏** | 当前启动配置概览、NVIDIA 开发中提示（NVIDIA 显卡上），以及 Windows 页面文件低于 32 GB 时的页面文件警告条 |
| **设置 · 显示与输出** | 输出分辨率与 **超宽屏**（`Hor+`）、超分档位（**画质**、**均衡**、**性能**、**超级性能**）、超分引擎（**AMD FSR 4**、**AMD FSR 3.1**、NVIDIA 上的 **NVIDIA DLSS**）、帧生成（**FSR 4**、**FSR 3.1**、NVIDIA 上的 **DLSS FG 2x/3x/4x + Reflex**）、帧率上限、Xbox **Series X / Series S** 配置（Series S 下支持 1080p 的 PC 超分/帧生成）、无边框全屏、光追光照，以及 **PC 高画质预设** |
| **设置 · 超分与画质** | 超分档位与引擎、帧生成与生成方式、光线追踪光照、PC 高画质预设，以及与游戏内 F1 面板的同步说明 |
| **设置 · 引擎与内存** | 快速渲染器、更大流送上限、软件页表、日志、**额外 GPU 优化**、**就地内存**（`ID3D12Device13`）、**工作线程**、**安全模式**、**恢复默认**，以及以分号分隔的 `VICTORY_*` 启动覆盖项 |
| **设置 · 游戏与缓存** | 游戏程序浏览、**启动前自动预热**、**跳过启动片头**、**翻译着色器** / **预热已用管线** / **预热全部管线**（带内嵌实时进度条与取消按钮）、**打开日志文件夹**，以及**页面文件设置**助手 |
| **存档方案** | 创建、切换、重命名与管理相互隔离的本地存档方案（游戏内也可用账号选择器切换） |

游戏运行时窗口会隐藏，结束后带着退出码回来。超分档位/版本、帧生成与帧率上限与游戏内 `F1` 菜单共用（`%LOCALAPPDATA%\revictory\overlay.txt`）；其余设置保存在 `%LOCALAPPDATA%\revictory\launcher.txt`。所有 CLI 命令（`victory run`、`shaders`、`warm`、`replay` 等）照常可用。启动前会清除继承来的 `VICTORY_*` 环境变量，与 `play.ps1` 一致。

## 脚本选项

`scripts\play.ps1` 设置本分支游玩时用到的一切。默认开启 `-Fast`、`-Stream`、`-SoftPages`、`-GpuOpt`、`-PcQuality`，在 NVIDIA 显卡上自动检测 `-Nvidia`，并把游戏限制在 30 fps（或游戏内 `F1` 菜单最后保存的值）。

| 选项 | 作用 |
|---|---|
| `-Exe <path>` | 游戏的可执行文件（游玩必需） |
| `-Log` | 把日志写到 `%LOCALAPPDATA%\revictory\logs\play-<时间>….log` |
| `-Safe` | 不用较新的快速路径：出问题时第一个该试的 |
| `-NoSoftPages` | 使用 2026-11-27 11:55 的流送路径，而不是软件页表（[流送](#流送)） |
| `-NoFast`、`-NoStream`、`-NoGpuOpt`、`-NoPcQuality` | 分别关闭对应的优化/画质预设 |
| `-Nvidia`、`-NoNvidia` | 强制开启/关闭 NVIDIA Wave32 兼容覆盖（默认自动检测） |
| `-RayTracing` | 游戏自带的光追光照（[光线追踪](#光线追踪)） |
| `-Fsr3 quality\|balanced\|performance` | AMD 的 PC FSR 3.1 超分（在 `-Console series-s` 的 1080p 下也可用） |
| `-Fsr4K <profile>`（`-FsrVersion 4\|3`） | 受支持时默认用 AMD FSR 4（否则回退到 FSR 3.1） |
| `-FrameGen` | 配合 `-Fsr3`/`-Fsr4K`：AMD FSR 帧生成（Series X 与 Series S） |
| `-Dlss quality\|balanced\|performance` | 经 Streamline 的 NVIDIA DLSS 超分辨率（RTX 20+） |
| `-DlssFrameGen`（`-DlssFgMult 2\|3\|4`） | NVIDIA DLSS 帧生成 + Reflex（RTX 40+ 2 倍，RTX 50+ 3/4 倍多帧生成） |
| `-SkipIntro` | 只跳过 4K 启动片头（保留游戏内过场、电视与菜单） |
| `-Console series-x\|series-s` | 报告给游戏的机型（决定预算；Series S 输出上限 1920×1080，并支持 PC FSR/帧生成） |
| `-Borderless` | 无边框的全屏窗口 |
| `-Build release` | 运行 `target\release\victory.exe` 而不是 `target\diag` |
| `-Victory <path>` | 用同样设置运行另一个 `victory.exe`（用于对比构建） |
| `-Shaders`、`-Warm`、`-WarmAll` | 只准备着色器与管线，不启动游戏（[快速开始](#快速开始)） |
| `-StreamLog` | 额外记录每个流送请求 |
| `-More @{ NAME = 'value' }` | 任何其他设置。终端里残留的设置会被清除，所以用这个来传它们。 |

对 `-More` 有用的设置：

| 设置 | 作用 |
|---|---|
| `VICTORY_FRAME_INTERVAL_MS = '0'` | 不限制（`'16.667'` 限制到 60）；菜单里也能实时改，并会保留给下次运行 |
| `VICTORY_OUTPUT = '2560x1440'` | 自定义输出分辨率（或 `'native'`；Series S 上限 1920×1080）。非 16:9 会自动启用超宽屏 |
| `VICTORY_ULTRAWIDE = '1'` | 强制启用 Hor+ 超宽屏宽高比补丁 |
| `VICTORY_FSR_4K = 'ultra-performance'` | 选择 PC 超分预设（`quality`、`balanced`、`performance`、`ultra-performance` 或 `0`） |
| `VICTORY_FRAMEGEN_VERSION = '3'` | 用 FSR 3.1 而不是 FSR 4 做帧生成 |
| `VICTORY_APU_ASYNC = '0'` / `VICTORY_DSP_ASYNC = '0'` | 关闭多线程 Opus 解码（`VICTORY_APU_THREADS`，默认 4）或混响卷积（`VICTORY_DSP_THREADS`，默认 2） |
| `VICTORY_OCCLUSION_FAR = '0'` / `VICTORY_SNAPSHOT_UAV_TABLES = '0'` | CPU 远深度遮挡替代与录制期 UAV 表快照的 A/B 开关（默认都开） |
| `VICTORY_COMING_WAITS = '0'` | 关闭「延迟处理那些页面正被 DirectStorage 写入的纹理上传」（默认开） |
| `VICTORY_AMBIENT = '0'` | 关掉光照替代（只保留游戏自身的间接光） |
| `VICTORY_REFLECT_STANDIN = '0'` | 关掉反射替代 |
| `VICTORY_STARTUP_CARD = '1'` | 显示启动进度卡片（默认关） |
| `VICTORY_KBM_GTA = '1'` | 在替代手柄上使用 PC 风格键鼠：`F2` 或 `` 切换鼠标视角。灵敏度：`VICTORY_MOUSE_SENS`；反转：`VICTORY_MOUSE_INVERT_Y = '1'` |
| `VICTORY_D3D12_ADAPTER = 'NVIDIA'` | 按索引或名称片段选择显卡（多显卡电脑） |
| `VICTORY_SAFE_SINGLE_WAVE = '0'` | 关闭 NVIDIA Wave32 的 single-wave64 前向分支加宽（A/B 调试） |
| `VICTORY_GPU_RO_SKIP = '0'` | 关闭 NVIDIA GPU 只读 UAV 的写范围裁剪（A/B 调试） |
| `VICTORY_WATER_LIGHT = '1'` | 重新启用 NVIDIA 上被跳过的水面体积光照计算着色器（A/B 调试） |

每个 `VICTORY_…` 设置在代码读取它的地方都有注释说明。

## 便携脚本

`scripts\portable` 是没有源代码时更老的用法（`victory.exe` 里的启动器已经做了所有这些事）：把 `victory.exe` 和三个 `victory-*.cmd` 文件放到游戏可执行文件旁边。

| 文件 | 用途 |
|---|---|
| `victory-play.cmd` | 用与 `play.ps1` 相同的默认值启动游戏。可任意顺序追加词：`fsr3`（或 `fsr4`）、`balanced`/`performance`、`framegen`、`borderless`、`raytracing`、`nosoftpages` |
| `victory-shaders.cmd` | 翻译着色器并预先生成管线 |
| `victory-settings.cmd` | 两者共用的设置；FSR DLL 文件夹也在这里设置 |

日志写到游戏旁边的 `victory-logs\`。

## 游戏内覆盖层

**`F3`** 显示 HUD：帧率、帧时间（含 p90 与最长值）、GPU 忙碌度、提交线程耗时、显存（超过新纹理停止加载的点后变琥珀色，默认即 93% 以上）、迟到的命令列表，以及有在编译时的管线。

**`F1`** 打开菜单；`F1` 或 `Esc` 关闭。菜单打开时游戏不接受输入，并显示光标。`Q` 与 `E` 切换标签页。右侧面板说明当前聚焦的设置。

| 标签页 | 里面有什么 |
|---|---|
| **性能** | 帧率及其历史、帧内各步骤、命令翻译器、CPU、显存与内存、纹理队列、管线与缓存 |
| **游戏设置** | 超分与帧生成、暗角 / 景深开关，然后是游戏自身的画质档位 |
| **光照** | 间接光替代、折痕阴影与室内反射。`F6`/`F7` 降低或提高光照，`F8` 开关折痕阴影，`F9` 回到本轮开始时的状态 |
| **运行时** | 帧节奏（含 30、40、60 fps 与不限制按钮）、纹理、管线与覆盖层开关，以及本轮的 `VICTORY_…` 变量 |
| **工具** | 存档方案 / 账号切换器，把计数器或显存明细写入日志，保存管线库，以及在用 `VICTORY_RECORD` 启动的 diag 构建中抓取一帧 |
| **作弊** | 只有开启后才有，见下文 |

**游戏设置。** 改一个或多个画质档位后按 **应用**；**还原** 会丢弃尚未应用的改动，**全部还原** 会回到本轮开始时的状态。游戏会在它自己的设置更新流程运行时采纳这些改动，而游玩过程中这一步可能很久都不跑：有改动在等待时会显示 **强制应用**。

**作弊**（剧情模式）。在 运行时 → 覆盖层与界面 → 「作弊标签页」里打开，或用 `VICTORY_CHEATS=1`：治疗、无敌、约 10 万美元、通缉等级、车辆维修、天气、时间，以及游戏里八辆休眠的作弊载具（只有编号：它们的名字不在游戏代码里）。每一项都调用游戏自己的函数，调用前会先比对代码；对不上的会显示为不可用。无敌会重置生命值，所以一击致命仍然会死。护甲与无限弹药不提供。*目前还没有任何作弊在带日志的运行中被确认可用（2026-11-28）。*

菜单选择保存在 `%LOCALAPPDATA%\revictory\overlay.txt`。

## 超分与帧生成（AMD FSR 与 NVIDIA DLSS）

默认使用游戏自带的超分。**AMD FidelityFX（FSR 4 / FSR 3.1）** 与 **NVIDIA Streamline（DLSS 超分辨率 + DLSS 帧生成 + Reflex）** 都可以替换它，并在 HUD 不参与插帧的前提下生成插帧。

**内置 DLL：**

- **AMD FidelityFX SDK 2.4.0**（`bin\fidelityfx-2.4.0`，MIT 许可）：`amd_fidelityfx_loader_dx12.dll`、`amd_fidelityfx_upscaler_dx12.dll` 与 `amd_fidelityfx_framegeneration_dx12.dll`。嵌在 `victory.exe` 内，解压到 `%LOCALAPPDATA%\revictory\fidelityfx-2.4.0`（可用 `VICTORY_FIDELITYFX_DIR`、`victory.toml` 中的 `fidelityfx_dir`，或 `victory.exe` 旁的 `fidelityfx\` 文件夹覆盖）。
- **NVIDIA Streamline SDK 2.14.1**（`bin\streamline`）：`sl.interposer.dll`、`sl.common.dll`、`sl.dlss.dll`、`sl.dlss_g.dll`、`sl.pcl.dll`、`sl.reflex.dll`、`nvngx_dlss.dll`、`nvngx_dlssg.dll`。嵌在 `victory.exe` 内，解压到 `%LOCALAPPDATA%\revictory\streamline`（可用 `VICTORY_STREAMLINE_DIR`、`victory.toml` 中的 `streamline_dir`，或 `victory.exe` 旁的 `streamline\` 文件夹覆盖）。

**在启动器里选择档位**，或用脚本：

```powershell
# AMD FSR 4（默认，不支持时回退到 FSR 3.1）+ 帧生成
.\scripts\play.ps1 -Exe <exe> -Log -Fsr4K quality -FrameGen

# 显式强制 AMD FSR 3.1（在 -Console series-s 的 1080p 下也可用）
.\scripts\play.ps1 -Exe <exe> -Log -Fsr3 quality -FrameGen

# NVIDIA DLSS 超分辨率 + DLSS 帧生成（2 倍 / 3 倍 / 4 倍）
.\scripts\play.ps1 -Exe <exe> -Log -Dlss quality -DlssFrameGen -DlssFgMult 2
```

| 档位 | Series X 渲染 → 输出（4K） | Series S 渲染 → 输出（1080p） |
|---|---|---|
| `quality` | 2560×1440 → 3840×2160 | 1280×720 → 1920×1080 |
| `balanced` | 2258×1270 → 3840×2160 | 1129×635 → 1920×1080 |
| `performance` | 1920×1080 → 3840×2160 | 960×540 → 1920×1080 |
| `ultra-performance` | 1280×720 → 3840×2160 | 640×360 → 1920×1080 |

**AMD FSR 版本：** `-Fsr4K <profile>` 默认等于 `-FsrVersion 4`（受支持时用 FSR 4.1.2，否则回退 FSR 3.1）；`-Fsr3` 即使在 FSR 4 显卡上也强制 FSR 3.1。在 **Series S** 模式下，游戏把 UI 放在单独的覆盖平面上，所以 FidelityFX 与 DLSS 帧生成都直接用基础显示平面作为无 HUD 的画面。

**NVIDIA DLSS 与 Reflex：** DLSS 超分辨率需要 NVIDIA RTX 20+ 显卡。DLSS 帧生成（`-DlssFrameGen`）需要 RTX 40+（2 倍）或 RTX 50+（经 `-DlssFgMult` 的 3/4 倍多帧生成），并开启 Windows 硬件加速 GPU 调度（HAGS），它会自动与 NVIDIA Reflex 配对。

**游玩过程中会改变什么**（`F1` → 游戏设置，帧率上限在 运行时），针对用 PC 超分启动的一轮：

| 设置 | 变化 |
|---|---|
| 帧生成开关 | 立即生效 |
| FSR 3.1 或 4 | 立即生效，会有短暂卡顿；两者共存时多用约 350 MB |
| 帧率上限 | 立即生效，游戏自己的限速与时间步长随之改变；保留给下次运行 |
| 档位，或超分开关 | 下次启动生效：游戏在启动时按它决定纹理尺寸 |

菜单保存的内容会应用到下次启动，除非脚本另外指定（`-Fsr3`、`-Fsr4K`）。要回到游戏自带的超分，在启动器里选择它，或删掉 `%LOCALAPPDATA%\revictory\overlay.txt` 里的 `fsr_` 行。实时 FSR 版本与帧率上限是新做的（2026-11-29），测试不多。

**显存：** 使用 `quality` 加帧生成时实测多用约 0.65 GB，这部分会单独计入预算。16 GB 卡上请留意覆盖层的内存行；其他程序占着显卡时，Windows 的预算会缩水。

**帧率：** 更低的档位能给显卡减负。在处理器成为瓶颈的地方（目前多数繁忙场景都是），帧率不变。

**帧生成：**

- 需要 `-Fsr3` 或 `-Fsr4K`（它要用 PC 超分的深度与运动矢量）以及帧生成 DLL；没有 DLL 时日志会写明文件名，这一轮只做超分。
- 显卡支持时由 FSR 4 生成，否则由 3.1 生成（`VICTORY_FRAMEGEN_VERSION=3`：始终用 3.1）。`VICTORY_FRAMEGEN_DEBUG=1` 显示 AMD 的调试视图。
- 游戏的 HUD 不参与插帧（`VICTORY_FRAMEGEN_HUDLESS`，默认开），所以文字与小地图不会拖影。
- 会增加约一帧延迟。
- 想要更稳的节奏，把游戏限制在显示器刷新率的一半，例如 120 Hz 上用 `-More @{ VICTORY_FRAME_INTERVAL_MS = '16.667' }`（默认上限是 30）。
- 覆盖层显示呈现帧，下面一行是游戏的真实帧。

## 流送

内置两套流送实现，启动时选一次：

- **软件页表（默认）。** 在主机上，游戏在流送时会重映射 64 KiB 的内存页。用 Windows 调用来做每页最多要 2 ms，正是卡死的来源。这条路径把重映射留在自己的表里，只在页被访问时才真正映射，并让每份 GPU 副本与纹理和页里的内容保持一致。流送请求也按最旧的批次优先处理，与游戏回收它们的顺序一致。
- **11:55 路径（`-NoSoftPages`）。** 2026-11-27 11:55 构建的流送代码，它不用页表也能很好地流送，作为回退保留。

## 显存

这一层会为游戏流送进来的内容保留 GPU 副本，所以显卡可能被填满。驻留策略：

1. 超过 Windows 报告预算的 **85%** 就回收，**最多加载到 93%**，预算变化时立即响应。这个间隙让新纹理能在旧纹理释放的同时加载。
2. 超过 **89%** 时，新纹理少用几级细节。空间回来后恢复完整细节。
3. 显卡满了时，**小纹理仍会生成**，塞进现有纹理块的空隙里。
4. 在拒绝任何请求之前先**回收闲置纹理**，并重新打包半空的纹理块，好让整块被释放。
5. **任何槽位都不会显示别的纹理的数据，也不会显示黑色。** 在自己的纹理就绪前显示中性灰（深度、高度这类表示数值而非颜色的纹理读出来是零）。

其他占用显卡的程序（浏览器、聊天软件）花的是同一份预算。关掉它们能给游戏腾出更多空间。

## 光线追踪

`-RayTracing` 打开游戏自带的光追光照、反射与全局光照。主机的加速结构在这一层里重建与遍历。目前会让帧率减半。

不开它时，由替代方案补上游戏本该追踪的间接光与反射（`VICTORY_AMBIENT`、`VICTORY_REFLECT_STANDIN`）：

- 游戏已经算对的地方（例如室外天光）不动它；
- 游戏结果缺失的地方（例如昏暗室内）补上；
- 少数很亮的灯不会把整个场景照亮。

## 日志、存档方案、抓帧与排错

| 内容 | 位置 |
|---|---|
| 运行日志（`-Log`） | `%LOCALAPPDATA%\revictory\logs\play-*.log` |
| 运行时的崩溃记录 | `%LOCALAPPDATA%\revictory\data\<标题 id>\crashes.log` |
| 运行时的 minidump（所有线程；崩溃时，以及 20 秒没有出帧时：`VICTORY_HANG_DUMP`、`VICTORY_DUMP=0\|full`） | `%LOCALAPPDATA%\revictory\data\<标题 id>\dumps\` |
| 菜单设置 | `%LOCALAPPDATA%\revictory\overlay.txt` |
| 着色器与管线缓存 | `victory.toml` 里的 `cache_dir`（默认 `%LOCALAPPDATA%\revictory\cache`） |

**出问题了：**

1. 试试 `-Safe`。
2. 试试 `-NoSoftPages`。
3. 删掉 `overlay.txt`，丢弃已保存的菜单选择。
4. 保留日志；大多数行都会写明是哪个设置在起作用。

要标记画面异常并记录单次呈现间隙，用
`-Log -More @{ VICTORY_PANEL_LOG = '1'; VICTORY_LOG = 'warn,victory_gpu::perf=info' }` 启动。
游戏获得焦点时按 F4 会写一个 `PLAYER_MARK`。两次成功呈现之间间隔至少 150 ms 会写一行 `SLOW_PRESENT`。两者在隐藏 HUD 时也能用。

运行 `scripts\shader-diff.ps1` 可找到已安装的 GDK 与 Windows SDK 着色器编译器，串行跑差分测试，并把输出存到 `target\diagnostics`。用 `-Warp` 走软件适配器，或用 `-List` 只列出测试（两者都不需要）。

**不需要清空着色器缓存。** 翻译按翻译器版本与设置分别存放，所以旧构建永远不会捡到新构建的着色器，反之亦然。

**帧捕获**（给回放器用）：

1. 删掉旧的 `D:\victory-captures\go`。旧的 `capture-<n>` 文件夹现在就清掉，不要等游戏运行时清：每次运行都会在启动时建自己的文件夹并往里录着色器。
2. 用 `-More @{ VICTORY_RECORD = 'D:\victory-captures'; VICTORY_RECORD_FRAMES = '1' }` 启动。
3. 画面到了想要的那一刻，运行 `New-Item D:\victory-captures\go`（或按菜单「工具」页里的按钮；无论哪种，下次启动前都要删掉 `go`）。游戏会暂停几秒，写入约 7 GB。在过场里可能要多等约 3 秒才开始（它会等一帧所有命令列表都被录到，最多等 100 帧）。

之后用 `victory replay <folder> --pixel x,y` 把任意像素追回到每一次绘制。车灯闪烁和黑墙就是这么找到的。

**帧记录**（diag 构建），用于只在一帧里出现的现象：`F11` 开始，再按 `F11` 结束。写到 `%LOCALAPPDATA%\revictory\captures`，含每帧的画面、这一帧跑了什么、期间发生了什么。`VICTORY_REC_GB` 设置它最多占多少内存（4）。

**性能剖析：** `-More @{ VICTORY_PROFILE = '<从 s>,<到 s>,<ms>,<文件>' }` 对最忙的线程栈采样。要保留同一构建的 `target\diag\victory.pdb` 才能读它。

## 工作原理

这一层加载游戏的可执行文件，应答它的系统调用（Xbox OS、离线 Xbox Live、DirectStorage、音频）并翻译它的图形：

- **主机的 D3D12.X 变成 PC 的 Direct3D 12**（`crates/victory-gpu`）。游戏的命令列表在它自己的线程上被记录，再由我们的十二个线程翻译。一个提交线程把游戏的提交合并，把 CPU 改过的共享内存拷到显卡，再把着色器写的结果取回来。
- **RDNA 2 着色器变成 DXIL**（`crates/victory-shader`），提前翻译并放进带版本号的缓存。
- **加载期补丁**（`crates/victory-loader`），每一处都对着游戏代码做字节校验并可开关：更大的常量环与流送环、把描述符写报告给我们、帧率设置、设置菜单。
- **运行时服务**（`crates/victory-hle`）：内存与分页映射、DirectStorage、音频 DSP、输入、存档。

## 重新打包与第三方分发

本项目不与把专有代码、资源、密钥或破解一起重新打包它的组织合作、为其背书或提供支持。附带上述任何内容的包都不是本项目，由它引起的问题不在处理范围内。请不要在这里索要、链接或分发这类包。

如果你分享一个构建，请分享本仓库的源码，让每个用户自己提供副本。不要把专有文件放进发布压缩包。

## 鸣谢

建立在 **[VIctory](https://github.com/Marvisak/VIctory)**（Marvisak 与贡献者）和 **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** 之上，并采用了来自更广社区的修复与改进（完整的提交署名保留在 git 历史里）：

- **上游与社区分支：** [DexNom/VIctory](https://github.com/DexNom/VIctory)、[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)、[myokex/victory-amd](https://github.com/myokex/victory-amd)、[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)、[TrustNo1/Darner](https://codefloe.com/TrustNo1/Darner)（Wave32/NVIDIA 修复），以及 VIda / VIctory-AMD-UM。
- **其他贡献者与参考：** RX 7900 XTX 分支、romainhedouin、Spexivus、joroyt、tightfall、Joshua Odom、Geckomacabre、cxy0072019-sketch，以及所有 ReVIctory 的 PR 贡献者。（[XCL](https://github.com/ivall/xcl) 仅作参考，未包含其中任何代码。）

## 许可证

GPL-3.0-or-later，与 VIctory 相同。见 [LICENSE](LICENSE)。内置的第三方可再分发组件（`bin/fidelityfx-2.4.0/` 与 `bin/streamline/`）与格式表（`crates/victory-formats/src/bcpack-tables.bin`）仍遵循各自的条款。
