# ReVIctory

> 简体中文 | [English](README.en.md)

<p align="center">
  <img src=".github/assets/hero.svg" alt="ReVIctory — Windows x64 原生兼容层" width="880" />
</p>

> **法律声明与资源政策：** 本仓库**不包含任何受版权保护的游戏文件、专有代码、加密密钥、游戏资源或 DRM 规避工具**。你必须自行提供合法获得的游戏副本。ReVIctory 是独立的兼容性项目，与任何主机厂商、游戏开发商或发行商均无关联，也未获其认可或赞助。所有商标归各自所有者所有。

- [状态](#状态)
- [系统要求](#系统要求)
- [快速开始](#快速开始)
- [启动器](#启动器)
- [脚本选项](#脚本选项)
- [PlayStation 手柄](#playstation-手柄)
- [游戏内覆盖层](#游戏内覆盖层)
- [超分与帧生成（AMD FSR 与 NVIDIA DLSS）](#超分与帧生成amd-fsr-与-nvidia-dlss)
- [流送与显存](#流送与显存)
- [光线追踪](#光线追踪)
- [日志、存档方案、抓帧与排错](#日志存档方案抓帧与排错)
- [工作原理](#工作原理)
- [重新打包与第三方分发](#重新打包与第三方分发)
- [鸣谢](#鸣谢) · [许可证](#许可证)

---

## 状态

<p align="center">
  <img src=".github/assets/status-amd.svg" alt="AMD 主要目标状态" width="880" />
</p>

<p align="center">
  <img src=".github/assets/status-nvidia.svg" alt="NVIDIA RTX 开发中状态" width="880" />
</p>

<p align="center">
  <img src=".github/assets/status-systems.svg" alt="已可用与已知问题" width="880" />
</p>

---

## 系统要求

- **系统与 CPU：** Windows 10 或 Windows 11（x64），CPU 需支持 **AVX2**。
  - **Windows 10 用户：** 系统自带的 D3D12 运行时只到着色器模型 6.5，会拒绝直接索引描述符堆。启动器会在启动时自动检测，并提供**一键下载安装** [D3D12 Agility SDK 1.621.0](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.621.0) 到 `victory.exe` 旁的 `D3D12\` 目录（`victory.exe` 通过 `/DELAYLOAD:d3d12.dll` 延迟加载，所以 Windows 10 用本地 SDK，Windows 11 继续用系统自带运行时）。
- **显卡：** 支持 Direct3D 12、**着色器模型 6.6** 与 **Mesh Shaders**：
  - **AMD（主要目标）：** Radeon RX 9070 XT / RDNA 3 与 4（建议 16 GB；内置 **8–12 GB 显存档位缩放**，**显存 ≤ 8 GB 的显卡自动默认 Series S** 模式）。
  - **NVIDIA（开发中）：** RTX 20 及以上（建议 12 GB 以上；DLSS 超分辨率 / DLAA 需要 RTX 20+，DLSS 帧生成需要 RTX 40+（2 倍）或 RTX 50+（3/4 倍多帧生成），且需开启 Windows 硬件加速 GPU 调度）。
- **内存：** 至少 32 GB（**建议 64 GB**；最近的裁剪把工作集降低约 10 GiB、私有提交降低约 7.5 GiB）。
- **Windows 页面文件：** 建议 **32 GB 以上**，以免提交上限导致的卡顿峰值和内存不足崩溃。启动器会检查当前生效与已配置的页面文件（`REG_MULTI_SZ`、`REG_SZ`、`REG_EXPAND_SZ`），并提供自动设置助手。
- **构建工具（从源码构建时）：** [Rust](https://rustup.rs/)（版本固定在 `rust-toolchain.toml`）与 Visual Studio Build Tools（*使用 C++ 的桌面开发*）。
- **游戏文件：** 你自己合法获得的游戏副本（本项目不包含也不提供任何游戏文件、密钥或资源）。

---

## 快速开始

> **开始之前。** 使用本项目即表示你确认：你拥有或有权合法使用你指向的那份游戏副本。本项目不会帮你获取游戏文件，也不支持非法获得的副本。

### 方式 A —— 独立启动器（推荐）

1. **克隆并配置：**

   ```powershell
   git clone https://github.com/ReTerryDavis/ReVIctory
   cd ReVIctory
   copy victory.example.toml victory.toml
   ```

   把 `victory.toml` 里的 `[paths].game_dir` 设为你的游戏文件夹（放着游戏可执行文件的地方）。所有缓存、日志与存档默认都写在仓库之外的 `%LOCALAPPDATA%\revictory`。

2. **构建 release 可执行文件：**

   ```powershell
   cargo build --locked --release -p victory
   ```

3. **启动 `victory.exe`：** 把 `target\release\victory.exe` 放进游戏文件夹，双击运行（不需要额外的 DLL——AMD FidelityFX 2.4.0 与 NVIDIA Streamline 2.14.1 都压在这个可执行文件里）。
   - **Windows 10：** 弹出 Agility SDK 1.621.0 提示时选「是」。
   - **页面文件 < 32 GB：** 想让它自动配置 32 GB+ 页面文件，就点首页的页面文件提示条。
4. **预热缓存：** 在**开始游戏**页点 **先预热**（或 **设置 → 游戏与缓存** 里的 **翻译着色器** → **预热已用管线**）。这会把着色器预翻译进打包缓存，并在常驻工作进程里编译用过的管线。
5. **点「启动游戏」：** 显卡厂商（AMD/NVIDIA）与显存档位的默认值会自动应用。

### 方式 B —— PowerShell 脚本（`diag` / CLI）

```powershell
cargo build --locked --profile diag -p victory --features diagnostics
.\scripts\play.ps1 -Shaders
.\scripts\play.ps1 -WarmAll
.\scripts\play.ps1 -Exe "C:\path\to\your\title.exe" -Log
```

用 `-Build release` 让 `play.ps1` 运行 release 构建。请在普通（非管理员）窗口里运行，这样显卡驱动会把着色器缓存放回标准位置。只在着色器翻译器版本变化时重新翻译；换新构建或新驱动后重新预热。

**提示：** 游玩前关掉占用显卡/内存的程序（大量标签页的浏览器、Discord 硬件加速、录屏软件），并确认没有之前残留的 `victory.exe` 还在跑。

---

## 启动器

<p align="center">
  <img src=".github/assets/launcher-overview.svg" alt="ReVIctory Tactical Slate 启动器 v0.5.0 布局" width="880" />
</p>

不带参数运行 `victory.exe` 会打开无边框的 **Tactical Slate** 启动器（`v0.5.0`），外观与游戏内 `F1`/`F3` 覆盖层一致，并与 `scripts\play.ps1` 严格同步（有单元测试保证）。用 `Q`/`E` 切标签页、`Enter` 启动、`Esc` 回开始页或关闭。

- **顶部命令栏：** 显示 `v0.5.0`、三个主标签（**开始游戏**、**设置**、**存档方案**），以及可点击的 **显卡选择胶囊**：自动识别 AMD / NVIDIA，在 AMD 上隐藏 NVIDIA 专用的 DLSS 选项，**显存 ≤ 8 GB 自动默认 Series S**，多显卡时切换 `VICTORY_D3D12_ADAPTER`。
- **开始游戏（主页面）：** 整屏舞台 + 四列遥测条（**当前存档方案**与快捷管理、**显示与超分**概览、**系统健康**（页面文件与缓存状态），以及带取消按钮的内嵌进度条），下面是 **先预热 / 启动游戏** 操作条。
- **设置（左侧四页导航 + 行内上下文帮助 + 共享底部启动栏）：**
  - **显示与输出：** 输出分辨率预设（`720p` → `5K2K`、`16:10`、`21:9`、`32:9`、`原生`）、Hor+ 超宽屏开关、帧率上限（`30`/`40`/`60`/不限制）、无边框全屏、Series X / Series S 配置，以及实时四列 **当前输出概览**（`输出`、`HOR+ 补丁`、`渲染目标`、`着色器缓存`）。
  - **超分与画质：** 超分档位（`关闭`、`原生 AA`、`画质`、`均衡`、`性能`、`超级性能`）、引擎（`FSR 4`、`FSR 3.1`，NVIDIA 上还有 `NVIDIA DLSS`）、帧生成（`FSR 4`、`FSR 3.1`，NVIDIA 上 `DLSS FG 2x/3x/4x`）、光线追踪与 PC 高画质预设——与游戏内 `F1` 抽屉实时同步。
  - **引擎与内存：** 快速 / 安全 / 恢复默认预设、工作线程缩放、可展开的高级开关（快速渲染器、流送上限、软件页表、额外 GPU 优化、就地内存 `ID3D12Device13`、日志），实时的 **Windows 页面文件** 健康卡片 + UAC 辅助的 32 GB+ 配置器，以及以分号分隔的 `VICTORY_*` **启动覆盖项**。
  - **游戏与缓存：** 带 `程序已验证` 徽章的可执行文件选择器、跳过片头与自动预热开关、实时的 **已翻译着色器** 与 **已用管线** 卡片、**翻译着色器**、**预热已用管线**、**预热全部管线**、**清理缓存**、**检查更新**，以及 **打开日志文件夹**。
- **存档方案：** 创建、切换、重命名与删除相互隔离的本地存档方案（游戏内也可用账号选择器切换）。
- **独立、免配置的助手：** 内嵌 zlib 压缩的 AMD FidelityFX 2.4.0 与 NVIDIA Streamline 2.14.1（解压时 BLAKE3 校验），并在启动/开跑时自动探测 **Windows 10 D3D12 Agility SDK 1.621.0**、一键安装。

共享设置保存在 `%LOCALAPPDATA%\revictory\overlay.txt`，启动器偏好保存在 `%LOCALAPPDATA%\revictory\launcher.txt`；启动前会清除继承来的 `VICTORY_*` 变量，与 `play.ps1` 一致。

---

## 脚本选项

`scripts\play.ps1` 会套用推荐的默认值（`-Fast`、`-Stream`、`-SoftPages`、`-GpuOpt`、`-PcQuality`，NVIDIA 显卡上自动 `-Nvidia`，以及 30 fps 上限——除非在 `F1` 菜单里改过）。

| 选项 | 作用 |
|---|---|
| `-Exe <path>` | 游戏可执行文件的路径 |
| `-Build diag\|release` | 选择 `target\diag\victory.exe`（默认）或 `target\release\victory.exe` |
| `-Log` | 把详细日志写到 `%LOCALAPPDATA%\revictory\logs\play-*.log` |
| `-Safe` | 关闭较新的快速路径优化（排错时第一个该试的） |
| `-Fsr4K <preset>` | PC FSR 超分（`native`、`quality`、`balanced`、`performance`、`ultra-performance`）；默认等于 `-FsrVersion 4`（不支持时自动回退 FSR 3.1） |
| `-Fsr3 <preset>` | 显式强制 AMD FSR 3.1（同样这些档位；Series X 与 Series S 都可用） |
| `-FrameGen` | 在 `-Fsr4K` / `-Fsr3` 之上启用 AMD FSR 帧生成 |
| `-Dlss <preset>` | NVIDIA DLSS 超分辨率 / DLAA（`native`、`quality`、`balanced`、`performance`、`ultra-performance`） |
| `-DlssFrameGen`（`-DlssFgMult 2\|3\|4`） | NVIDIA DLSS 帧生成 + Reflex（RTX 40+ 2 倍，RTX 50+ 3/4 倍多帧生成） |
| `-DualSense` / `-DualShock` | 开启 PS5 DualSense 的自适应扳机、灯条与 USB 触觉（`-DualSense`），或 DualShock 4 的灯条（`-DualShock`） |
| `-Console series-x\|series-s` | 报告给游戏的机型（Series S 输出上限 1920×1080，并支持 PC FSR/帧生成） |
| `-Borderless` | 无边框全屏窗口 |
| `-SkipIntro` | 只跳过 4K 启动片头（保留游戏内过场、电视与菜单） |
| `-RayTracing` | 开启游戏自带的光追光照、反射与全局光照 |
| `-NoSoftPages` | 回退到旧的、不使用软件页表的流送路径 |
| `-NoFast`、`-NoStream`、`-NoGpuOpt`、`-NoPcQuality` | 分别关闭对应的优化或画质预设 |
| `-Nvidia`、`-NoNvidia` | 强制开启/关闭 NVIDIA Wave32 兼容覆盖 |
| `-Shaders`、`-Warm`、`-WarmAll` | 预翻译着色器或预热管线，而不是启动游戏 |
| `-Victory <path>` | 用同样设置运行指定的 `victory.exe`（A/B 对比） |
| `-StreamLog` | 记录每个流送请求 |
| `-More @{ NAME = 'value' }` | 干净地传入额外的 `VICTORY_*` 覆盖（继承的环境变量会被清除） |

常用的 `-More` 覆盖：

| 设置 | 作用 |
|---|---|
| `VICTORY_FRAME_INTERVAL_MS = '0'` | 不限帧率（`'16.667'` = 60 fps，`'25.000'` = 40 fps，`'33.333'` = 30 fps） |
| `VICTORY_OUTPUT = '2560x1440'` | 自定义输出分辨率（或 `'native'`；Series S 上限 `1920x1080`） |
| `VICTORY_ULTRAWIDE = '1'` | 强制 Hor+ 超宽屏宽高比补丁（非 16:9 输出会自动启用） |
| `VICTORY_THIN_SPLIT = '1'` | 选择启用大命令列表的并行拆分翻译（thin 翻译快约 40–50%） |
| `VICTORY_BCPACK_FAST_BC7 = '1'` | 选择启用 BMI2/SSE2 打包 BC7 纹理解码器（Zen 3+ / Intel Haswell+ 上很快） |
| `VICTORY_APU_ASYNC = '0'` / `VICTORY_DSP_ASYNC = '0'` | 关闭多线程 Opus 解码（`VICTORY_APU_THREADS`，默认 4）或混响卷积（`VICTORY_DSP_THREADS`，默认 2） |
| `VICTORY_LOW_WINDOW_MB = '0'` | 关闭 32 位图形堆的 `< 4 GiB` 预留占位拉伸 |
| `VICTORY_TILE_HEAP_MB = '3977'` | Series X 流送堆大小（MiB，1024–6236；游戏要 6236，Series S 要 3977）——16 GB 内存机器上少占一些常驻内存 |
| `VICTORY_HID_PADS = '0'` / `VICTORY_HID_GENERIC = '1'` | 关闭原始 HID 手柄轮询 / 选择启用非 Sony 的通用 HID 手柄 |
| `VICTORY_OCCLUSION_FAR = '0'` / `VICTORY_SNAPSHOT_UAV_TABLES = '0'` | CPU 远深度遮挡替代与录制期 UAV 表快照的 A/B 开关 |
| `VICTORY_COMING_WAITS = '0'` | 关闭「延迟处理那些页面正被 DirectStorage 写入的纹理上传」 |
| `VICTORY_AMBIENT = '0'` / `VICTORY_REFLECT_STANDIN = '0'` | 关闭无光追的间接光或反射替代 |
| `VICTORY_KBM_GTA = '1'` | 在替代手柄上使用 PC 键鼠（`F2`/`` 切换鼠标视角；`VICTORY_MOUSE_SENS`、`VICTORY_MOUSE_INVERT_Y`） |
| `VICTORY_D3D12_ADAPTER = 'NVIDIA'` | 多显卡时按索引或名称片段选择显卡 |

---

## PlayStation 手柄

**DualSense**、**DualSense Edge** 或 **DualShock 4**（USB 或蓝牙）无需 Steam Input 或 DS4Windows 即可原生使用：Sony HID 手柄会填充 XInput 留下的空位，并支持震动（`VICTORY_HID_PADS = '0'` 可关闭 HID 手柄轮询）。非 Sony 的 HID 手柄可用 `VICTORY_HID_GENERIC = '1'` 开启（`VICTORY_PAD_BUTTONS` 可重映射 A、B、X、Y、LB、RB、LT、RT、View、Menu、LS、RS 这十二个 HID 按键编号）。

`-DualSense`（`VICTORY_DUALSENSE = '1'`）会加上 PS5 手柄的特性：

- **自适应扳机：** 枪械阻力、反馈、振动，以及车辆里 R2 的油门段落感（USB 与蓝牙）。
- **灯条：** 动态灯条颜色（USB 与蓝牙）。
- **触觉：** 把 `PadHaptics` 子混音送到 DualSense 的 USB 音频端点（*扬声器 (DualSense 无线控制器)*；需要 USB）。
- **震动曲线：** 把单档强度的震动拆分到 DualSense 的两个马达上。

`-DualShock`（`VICTORY_DUALSHOCK = '1'`）会在 DualShock 4 上启用动态灯条颜色。

| 设置 | 作用 |
|---|---|
| `VICTORY_HAPTICS_GAIN_DB = '8'` | 触觉增益（dB，默认 `8`） |
| `VICTORY_RUMBLE_GAIN = '2'` | Sony HID 手柄的马达强度倍数（`0.5`–`8`，默认 `2`） |
| `VICTORY_DUALSENSE_RUMBLE = '0'` | 关闭 Sony HID 手柄的震动输出 |
| `VICTORY_PAD_EFFECTS_LOG = '1'` / `VICTORY_HAPTICS_LOG = '1'` | 记录手柄效果事件或触觉音频流 |

钩子在打补丁前会做字节校验，构建对不上就保持关闭。

---

## 游戏内覆盖层

- **`F3`** 开关实时遥测 HUD：FPS、帧时间（平均 / p90 / 最大）、GPU 忙碌度、提交线程准备耗时、**游戏进程内存（工作集）**、显存占用对比 Windows 预算、迟到的命令列表，以及正在编译的管线。
- **`F1`** 开关 **Tactical Slate** 菜单（`Q`/`E` 切标签，`Esc` 关闭）。打开时游戏输入暂停，右侧检查器说明当前聚焦项。

| 标签页 | 里面有什么 |
|---|---|
| **性能** | 实时 FPS 历史、逐阶段帧分解、命令翻译器、CPU、GPU 显存与进程内存、纹理队列、管线与缓存 |
| **游戏设置** | 超分（**原生 AA** → **超级性能**）与帧生成、**暗角** 与 **景深** 开关，以及游戏自身的画质档位（应用 / 强制应用 / 还原 / 全部还原） |
| **光照** | 无光追的间接光替代、折痕阴影与室内反射（`F6`/`F7` 调光照，`F8` 开关折痕阴影，`F9` 复位） |
| **运行时** | 实时帧率上限（30 / 40 / 60 / 不限制）、纹理、管线与覆盖层开关，以及当前的 `VICTORY_*` 变量 |
| **工具** | 游戏内 **存档账号选择器**、把计数器 / 显存明细写进日志、保存管线库，以及 `VICTORY_RECORD` 抓帧触发 |
| **作弊** | 选择启用的剧情模式工具（在 *运行时 → 覆盖层与界面* 或 `VICTORY_CHEATS=1` 开启），调用前做字节校验 |

设置保存在 `%LOCALAPPDATA%\revictory\overlay.txt`。

---

## 超分与帧生成（AMD FSR 与 NVIDIA DLSS）

<p align="center">
  <img src=".github/assets/upscaling.svg" alt="超分与帧生成矩阵" width="880" />
</p>

**AMD FidelityFX SDK 2.4.0**（FSR 4 / FSR 3.1）与 **NVIDIA Streamline SDK 2.14.1**（DLSS 超分辨率 / DLAA + DLSS 帧生成 + Reflex）都内置在 `victory.exe` 里，首次使用时解压到 `%LOCALAPPDATA%\revictory\`（可用 `VICTORY_FIDELITYFX_DIR` / `VICTORY_STREAMLINE_DIR` 或 `victory.toml` 覆盖）。

```powershell
# AMD FSR 4（默认，不支持时回退到 FSR 3.1）+ 帧生成
.\scripts\play.ps1 -Exe <exe> -Log -Fsr4K quality -FrameGen

# 显式强制 AMD FSR 3.1（在 -Console series-s 的 1080p 下也可用）
.\scripts\play.ps1 -Exe <exe> -Log -Fsr3 quality -FrameGen

# NVIDIA DLSS / DLAA + DLSS 帧生成（2 倍 / 3 倍 / 4 倍）
.\scripts\play.ps1 -Exe <exe> -Log -Dlss quality -DlssFrameGen -DlssFgMult 2
```

- **无 HUD 帧生成（`VICTORY_FRAMEGEN_HUDLESS`，默认开）：** 让文字与小地图不参与插帧。在 **Series S** 模式下，UI 位于单独的覆盖平面，所以 FidelityFX 与 DLSS 帧生成都直接用基础显示平面作为无 HUD 的源。
- **实时更改（`F1`）：** 帧生成开关、FSR 3.1 ↔ 4、帧率上限立即生效；改超分档位（`native`…`ultra-performance` 或 `off`）在下次启动生效。
- **帧节奏建议：** 想要平滑的帧生成节奏，把基础帧率限制在显示器刷新率的一半（例如 120 Hz 上用 `VICTORY_FRAME_INTERVAL_MS = '16.667'`）。

---

## 流送与显存

<p align="center">
  <img src=".github/assets/memory-tiers.svg" alt="显存驻留层级与内存架构" width="880" />
</p>

- **软件页表（默认）：** 在用户空间跟踪游戏对 64 KiB 页的重映射，只在页被访问时才真正映射，不再为每次 Windows 虚拟内存调用付出最多 2 ms。DirectStorage 请求按最旧的批次优先处理；`VICTORY_COMING_WAITS`（默认开）会跟踪正在进行与刚完成的 DirectStorage 写区间，确保纹理上传不会读到写了一半的页。（`-NoSoftPages` 保留旧的回退路径。）
- **32 位图形堆保护：** 启动早期在 4 GiB 以下预留一段零提交的占位空间（`VICTORY_LOW_WINDOW_MB`，默认 256 MiB），这样即使驱动或覆盖层把低端虚拟内存碎片化，游戏的 32 位图形堆也总能放下。
- **显存层级与驻留策略：** 按显卡的显存档位（8–12 GB、12–16 GB、>16 GB；显存 ≤ 8 GB 自动默认 Series S）调整驻留目标；让 ReBAR 映射窗口停在驻留清扫线以下 5%，避免正在使用的 bindless 纹理被回收；重新打包半空块；在表面加载完成前使用中性替代（绝不用过期纹理或全零的遮挡图）。
- **近期的内存裁剪：** 通过更紧凑的后备池、写监听的块分配与可选的只读页回收，让进程工作集降低约 10 GiB、私有提交降低约 7.5 GiB。

---

## 光线追踪

- **`-RayTracing`** 通过 D3D12 里重建与遍历主机的加速结构，开启游戏自带的光追光照、反射与全局光照（目前在 RX 9070 XT 上约 15 fps；仍在优化）。
- **无光追替代（默认，`VICTORY_AMBIENT` / `VICTORY_REFLECT_STANDIN`）：** 用基于模板的室内遮罩（`place_ext` / `gather_ext` / `bound_alpha_ext`）、感知 GBuffer 法线的着色、修好的 `ProbeRayMiss` 查询与夜间灯光弹出修复做了全面重做：室外光照保持原样，昏暗室内与玻璃反射在没有光追的情况下也能干净地亮起来。

---

## 日志、存档方案、抓帧与排错

| 内容 | 位置 |
|---|---|
| 运行日志（`-Log`） | `%LOCALAPPDATA%\revictory\logs\play-*.log` |
| 崩溃记录与 minidump（`VICTORY_HANG_DUMP`、`VICTORY_DUMP=0\|full`） | `%LOCALAPPDATA%\revictory\data\<标题 id>\` |
| 覆盖层与启动器设置 | `%LOCALAPPDATA%\revictory\overlay.txt` / `launcher.txt` |
| 着色器与管线缓存 | `victory.toml` 里的 `cache_dir`（默认 `%LOCALAPPDATA%\revictory\cache`） |

**排错清单：**

1. 试试 `-Safe`（或启动器里的 **安全模式**）。
2. 试试 `-NoSoftPages`。
3. 删掉 `%LOCALAPPDATA%\revictory\overlay.txt`，清除已保存的菜单覆盖。
4. **不需要**清着色器缓存——缓存会按翻译器与设置哈希自动分版本。

**诊断（`diag` 构建）：**
- **画面标记：** `-Log -More @{ VICTORY_PANEL_LOG = '1'; VICTORY_LOG = 'warn,victory_gpu::perf=info' }`，按 `F4` 写一个 `PLAYER_MARK`（`SLOW_PRESENT` 会记录 ≥ 150 ms 的间隙）。
- **帧捕获：** 用 `-More @{ VICTORY_RECORD = 'D:\victory-captures'; VICTORY_RECORD_FRAMES = '1' }` 启动，通过 `F1 → 工具` 触发（或 `New-Item D:\victory-captures\go`），然后用 `victory replay <folder> --pixel x,y` 离线追踪任意像素。
- **单帧记录：** 按 `F11` 开始/结束（`%LOCALAPPDATA%\revictory\captures`）。
- **线程栈剖析：** `-More @{ VICTORY_PROFILE = '<从 s>,<到 s>,<ms>,<文件>' }`（保留配套的 `victory.pdb`）。

---

## 工作原理

<p align="center">
  <img src=".github/assets/architecture.svg" alt="ReVIctory 架构管线" width="880" />
</p>

ReVIctory 把游戏的可执行文件直接加载进一个 Windows x64 进程，应答它的主机 OS/运行时调用，并把图形与着色器翻译成原生 PC 的 Direct3D 12：

- **`crates/victory-gpu`** —— 主机 D3D12.X → PC D3D12 后端：多线程的 thin 命令列表翻译（可选 `VICTORY_THIN_SPLIT`）、屏障合并、小缓冲 `card_pool`、显存层级驻留管理、FidelityFX/Streamline 桥接，以及 Tactical Slate 的 `F1`/`F3` 覆盖层。
- **`crates/victory-shader` + `crates/victory-dxil`** —— 提前编译的 RDNA 2 → DXIL 编译器，支持原生 Wave64（AMD）与 Wave32 降低（NVIDIA）、原生 FP16 链、纯 CBV CSE、打包着色器缓存与两级 PSO 库。
- **`crates/victory-recomp`** —— 对 30 多个热点游戏函数做外科式 x86-64 重编译（描述符表绑定、顶点流绑定、常量环分配，以及 AVX2/AVX-512 空间剔除）。
- **`crates/victory-loader`** —— 字节校验的加载期补丁：自定义/超宽屏分辨率、UI 缩放、环大小、帧率限制、设置菜单钩子，以及 DualSense/DualShock 4 的自适应扳机、灯条与 USB 触觉。
- **`crates/victory-hle`** —— 运行时服务：软件页表与 `< 4 GiB` 堆保护、DirectStorage、多线程 Opus 与混响 DSP 卸载、XInput + 原生 Sony HID 手柄、离线 Xbox Live，以及相互隔离的存档方案。
- **`crates/victory-replay`** —— 离线帧捕获回放器、差异分析器与通道编辑诊断。
- **`apps/victory`** —— 独立 CLI 与无边框 Win32 启动器，内嵌 FidelityFX/Streamline DLL、Windows 10 Agility SDK 安装器与页面文件助手。

---

## 重新打包与第三方分发

ReVIctory **不**创建、背书、链接或支持任何分发受版权保护的游戏文件、专有资源、加密密钥或破解的 repack 与第三方合集。由重新打包或修改过的分发引起的问题不在处理范围内。

如果你再分发一个构建，请**只**分发用本仓库源码编译出来的二进制（并附上它的 GPL-3.0 许可证），并要求每个用户自己提供合法获得的游戏文件。任何发布压缩包里都不要包含游戏文件或专有资源。

---

## 鸣谢

建立在 **[VIctory](https://github.com/Marvisak/VIctory)**（Marvisak 与贡献者）和 **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** 之上，并采用了来自更广社区的修复与改进（完整的提交署名保留在 git 历史里）：

- **上游与社区分支：** [DexNom/VIctory](https://github.com/DexNom/VIctory)、[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)、[myokex/victory-amd](https://github.com/myokex/victory-amd)、[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)、[TrustNo1/Darner](https://codefloe.com/TrustNo1/Darner)（Wave32/NVIDIA 修复）、[VIctory-xmem](https://github.com/lobomfz/VIctory-xmem)（DualSense/DS4 效果）、[monte-alt/vesper](https://github.com/monte-alt/vesper)（AMD 硬件 BVH4 光追、显存/内存泄漏修复、GPU 时间戳剖析，以及着色器/CPU 优化），以及 VIda / VIctory-AMD-UM。
- **其他贡献者与参考：** RX 7900 XTX 分支、romainhedouin、Spexivus、joroyt、tightfall、Joshua Odom、Geckomacabre、cxy0072019-sketch，以及所有 ReVIctory 的 PR 贡献者。（[XCL](https://github.com/ivall/xcl) 仅作参考，未包含其中任何代码。）

## 许可证

GPL-3.0-or-later，与 VIctory 相同。见 [LICENSE](LICENSE)。内置的第三方可再分发组件（`bin/fidelityfx-2.4.0/` 与 `bin/streamline/`）与格式表（`crates/victory-formats/src/bcpack-tables.bin`）仍遵循各自的条款。
