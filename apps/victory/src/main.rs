//! `victory`: the command-line front end.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod census;
mod inspect;
#[cfg(windows)]
mod launcher;
#[cfg(all(windows, feature = "diagnostics"))]
mod replay;
mod rpf_scan;
#[cfg(windows)]
mod phone_yt;
#[cfg(windows)]
mod prompts;
mod run;
mod shader;
mod translate;
#[cfg(windows)]
mod warm;

use std::num::NonZeroUsize;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// D3D12 Agility SDK 选择加入。Windows 10 自带的 D3D12 运行时只到
/// 着色器模型 6.5，会拒绝每个主机管线都要用的直接索引描述符堆根签名标志（6.6）。
/// 当可执行文件导出这两个符号时，系统的 `d3d12.dll` 会从 `D3D12SDKPath`
/// （相对于本可执行文件）加载更新的 `D3D12Core.dll`，所以把该版本的
/// Agility SDK x64 `D3D12Core.dll`（以及 `d3d12SDKLayers.dll`）放进
/// `victory.exe` 旁边的 `D3D12` 文件夹。这些导出由 `build.rs` 完成。
/// 文件夹或匹配的运行时缺失时，D3D12 照旧回退到系统自带运行时。
#[cfg(windows)]
mod agility {
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    /// 必须等于所附带 `D3D12Core.dll` 的次版本号
    /// （Microsoft.Direct3D.D3D12 1.621.0 → 621）。
    pub(crate) const SDK_VERSION: u32 = 621;

    /// 导出给 `d3d12.dll`。初值为 `0`，让没有本地 `D3D12\D3D12Core.dll` 的主机
    /// 继续用系统自带运行时，而不是以 `D3D12_ERROR_INVALID_REDIST`（`0x887E0003`）失败；
    /// 存在本地 `D3D12\D3D12Core.dll` 时，[`init`] 会把它提到 [`SDK_VERSION`]。
    /// `build.rs` 用 `/DELAYLOAD:d3d12.dll` 链接 `d3d12.dll`，所以第一次 D3D12 调用之前
    /// 不会加载它——那时 [`init`] 已经写好 [`SDK_VERSION`]。
    #[unsafe(no_mangle)]
    #[used]
    pub static D3D12SDKVersion: AtomicU32 = AtomicU32::new(0);

    /// 运行时读取的 `const char*`：存放 `D3D12Core.dll` 的文件夹。
    #[repr(transparent)]
    pub struct SdkPath(*const u8);
    // SAFETY: points at an immutable, 'static, NUL-terminated byte string.
    unsafe impl Sync for SdkPath {}

    #[unsafe(no_mangle)]
    #[used]
    pub static D3D12SDKPath: SdkPath = SdkPath(c".\\D3D12\\".as_ptr().cast());

    /// [`init`] 在 `victory.exe` 旁的 `D3D12\` 里找到的东西。
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Local {
        /// 没有 `D3D12\D3D12Core.dll`：使用系统自带运行时。
        Missing,
        /// 版本为 [`SDK_VERSION`] 的 `D3D12Core.dll`：已选择加入。
        Enabled,
        /// 版本不同的 `D3D12Core.dll`（`None`：读不到版本资源；
        /// `Some((major, minor))`：该 DLL 的文件版本）。
        /// 选择加入会让每次创建设备都以 `D3D12_ERROR_INVALID_REDIST`（`0x887E0003`）失败，
        /// 所以改用系统自带运行时。
        Mismatch(Option<(u16, u16)>),
    }

    /// `<exe_dir>\D3D12\D3D12Core.dll`。
    pub fn local_dll() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("D3D12").join("D3D12Core.dll")))
    }

    /// 若有本地 `D3D12Core.dll`，按 `1.<SDK_VERSION>` 对它分类。
    pub fn local() -> Local {
        match local_dll() {
            Some(dll) if dll.is_file() => match dll_file_version(&dll) {
                Some((1, minor)) if u32::from(minor) == SDK_VERSION => Local::Enabled,
                other => Local::Mismatch(other),
            },
            _ => Local::Missing,
        }
    }

    /// `D3D12Core.dll` 文件版本里的 `(major, minor)` 部分
    /// （`1.621.0.0` → `(1, 621)`）。Agility SDK 可再分发组件用主版本 `1`，
    /// 次版本与导出的 [`D3D12SDKVersion`] 一致。
    pub fn dll_file_version(path: &Path) -> Option<(u16, u16)> {
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
        };
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: `wide` is NUL-terminated; the buffer is sized by the
        // first call and outlives `VerQueryValueW`'s pointer into it.
        unsafe {
            let size = GetFileVersionInfoSizeW(wide.as_ptr(), std::ptr::null_mut());
            if size == 0 {
                return None;
            }
            let mut data = vec![0u8; size as usize];
            if GetFileVersionInfoW(wide.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
                return None;
            }
            let root: Vec<u16> = "\\".encode_utf16().chain([0]).collect();
            let mut info: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            if VerQueryValueW(data.as_ptr().cast(), root.as_ptr(), &mut info, &mut len) == 0
                || info.is_null()
                || (len as usize) < size_of::<VS_FIXEDFILEINFO>()
            {
                return None;
            }
            let fixed = std::ptr::read_unaligned(info.cast::<VS_FIXEDFILEINFO>());
            (fixed.dwSignature == 0xFEEF_04BD)
                .then_some(((fixed.dwFileVersionMS >> 16) as u16, (fixed.dwFileVersionMS & 0xFFFF) as u16))
        }
    }

    /// 仅当 `victory.exe` 旁存在 `D3D12\D3D12Core.dll` 且版本为 [`SDK_VERSION`] 时，
    /// 才选择加入应用本地 Agility SDK。必须在第一次 D3D12 调用之前运行。
    pub fn init() -> Local {
        let local = local();
        if local == Local::Enabled {
            D3D12SDKVersion.store(SDK_VERSION, Ordering::Release);
        }
        local
    }
}

#[derive(Parser)]
#[command(
    name = "victory",
    version,
    about = "在 Windows 上原生运行 Xbox Series 游戏"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Command {
    /// 汇总单个 PE 映像：头部、节区、导入表、TLS、构建 ID。
    Inspect {
        file: PathBuf,
        /// 列出所有导入函数。
        #[arg(long)]
        imports: bool,
        /// 列出所有导出函数。
        #[arg(long)]
        exports: bool,
    },
    /// 汇总给定路径下所有 PE 映像的导入，并显示我们的运行时覆盖了哪些。
    /// 默认使用配置好的游戏目录与测试标题目录。
    Census {
        paths: Vec<PathBuf>,
        /// 不把主机直通（pass-through）算作已覆盖。
        #[arg(long)]
        strict: bool,
        /// 列出所有缺失的 `dll!function`，按使用次数从多到少。
        #[arg(long)]
        missing: bool,
    },
    /// 列出导入库描述的 `dll!export` 对。
    LibExports {
        lib: PathBuf,
        /// 列出每个导出，而不只是各 DLL 的数量。
        #[arg(long)]
        list: bool,
    },
    /// 在文件或目录中查找着色器容器（未压缩的引擎归档内部也会查找），
    /// 并报告它们的布局。
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// 每找到一个容器打印一行，并说明跳过了哪些路径及原因。
        #[arg(short, long)]
        verbose: bool,
        /// 同时列出解码后的原生指令（隐含 --verbose）。
        #[arg(long)]
        disasm: bool,
        /// 按签名统计每个指令的使用次数（编码形式、操作数类型、修饰符：
        /// `victory_shader::gfx10::signature`），写入该文件，制表符分隔：
        /// 次数、程序数、一个示例程序（哈希与阶段）、签名；用得最多的在前。
        #[arg(long)]
        ops: Option<PathBuf>,
    },
    /// 把找到的每个着色器（容器、SGD5 文件）都过一遍翻译器，
    /// 并报告它目前还不能处理的部分。
    ///
    /// VICTORY_HOST_WAVE 覆盖主机 wave 宽度，--warm 时同样生效。
    /// VICTORY_HOST_MAX_WAVE 是兼容别名。两个值都有效时 VICTORY_HOST_WAVE 优先。
    /// 0 表示宽度未知。普通翻译时 VICTORY_HOST_RDNA=1 选择 RDNA 浮点设置。
    Translate {
        paths: Vec<PathBuf>,
        /// 用 dxil.dll 的校验器检查生成的 DXIL（`VICTORY_DXIL`，否则用最新
        /// Windows SDK 里的）。
        #[arg(long)]
        validate: bool,
        /// 为每个生成的着色器也创建一条主机 D3D12 管线。
        #[arg(long)]
        pipelines: bool,
        /// 每个程序及结果打印一行。
        #[arg(long)]
        list: bool,
        /// 工作线程数（默认：所有逻辑核心）。
        #[arg(long, value_parser = parse_jobs)]
        jobs: Option<usize>,
        /// 预热本轮的着色器缓存：一个装着着色器哈希的文件（运行日志里给
        /// 着色器命名的那 16 位十六进制，出现在一行任意位置即可）；含这些哈希
        /// 的容器会被翻译进缓存，其余什么都不做。把 `VICTORY_HOST_WAVE` 与
        /// `VICTORY_VIEW_LIMIT` 设成运行日志里说的主机值。
        #[arg(long)]
        warm: Option<PathBuf>,
    },
    /// 把找到的每个着色器（查找方式同 `translate`）都翻译进着色器缓存，
    /// 这样运行时就不必再翻译：几分钟，每个翻译器版本一次。同版本较早构建
    /// 缓存过的翻译会重新做一遍，结果不同的会被计数。
    /// 在诊断构建中，VICTORY_LOG=debug 会显示被跳过的路径。
    Shaders {
        paths: Vec<PathBuf>,
        /// 工作线程数（默认：所有逻辑核心）。
        #[arg(long, value_parser = parse_jobs)]
        jobs: Option<usize>,
        /// 把每个无法翻译的着色器写入该文件，每行一个：哈希、在哪里找到、原因。
        #[arg(long)]
        list: Option<PathBuf>,
        /// 为启动器界面输出机器可读的 `PROGRESS` 行。
        #[arg(long, hide = true)]
        progress: bool,
    },
    /// 为游戏创建过的每条管线预先生成主机管线（带 `VICTORY_PIPELINE_BOOK=1`
    /// 的运行会记录它们），这样在运行时需要之前，驱动磁盘缓存里就已经有了：
    /// 每次翻译器或驱动变化后做一次。中断后会接着做。
    ///
    /// 让编译器崩溃或卡住的管线会连同当前指纹记录到 `warm-bad.txt`，在驱动
    /// 或翻译器变化后自动重试。把 `VICTORY_WARM_BAD=0` 设为 0 可在本次调用中
    /// 忽略 `warm-bad.txt`。
    #[cfg(windows)]
    Warm {
        /// 同时生成的管线数（默认：逻辑核心数的三分之二），每个线程最多
        /// 8 个进程：AMD 驱动只保留同一可执行文件同时编译的 10 个进程的结果，
        /// 供运行读取（`VICTORY_WARM_PROCESSES` 设置进程数）。
        #[arg(long, value_parser = parse_jobs)]
        jobs: Option<usize>,
        /// 最多处理这么多管线。
        #[arg(long)]
        limit: Option<usize>,
        /// 已生成或已列在 `warm-bad.txt` 里的管线也重试。
        #[arg(long)]
        again: bool,
        /// 只处理以往运行实际用过的管线。
        #[arg(long)]
        used: bool,
        /// （传给所启动进程的内容。）
        #[arg(long, hide = true)]
        these: Option<String>,
        /// （常驻批处理工作进程，从标准输入读取管线索引。）
        #[arg(long, hide = true)]
        worker: bool,
        /// （工作进程退出时把预热好的 PSO 写入主机管线库。）
        #[arg(long, hide = true)]
        save_library: bool,
        /// （该进程生成管线所用的线程数。）
        #[arg(long, hide = true, default_value_t = 1)]
        threads: usize,
        /// 报告着色器与管线缓存的新鲜度后退出。
        #[arg(long, hide = true)]
        check: bool,
        /// 为启动器界面输出机器可读的 `PROGRESS` 行。
        #[arg(long, hide = true)]
        progress: bool,
    },
    /// 准备、映射并绑定游戏可执行文件；加 --execute 则直接运行。
    Run {
        exe: PathBuf,
        /// 未实现的导入被调用时的行为。
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// 关闭主机直通（一切都必须由我们实现）。
        #[arg(long)]
        strict: bool,
        /// 真正启动游戏。不加则只做绑定就停。
        #[arg(long)]
        execute: bool,
        /// 游戏看到的机型（设备类型、内存）。
        #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
        /// 传给游戏的参数，放在 `--` 之后（游戏会读取整条命令行；自我重启的
        /// 游戏会传一些参数）。
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// 重新执行某一帧捕获到的 GPU 工作（诊断构建；见 docs/replay.md）。
    #[cfg(all(windows, feature = "diagnostics"))]
    Replay(replay::Replay),
    /// 把游戏某个 RPF9 归档中的每个条目流解包到你的文件夹（名字未知：
    /// 流按偏移列出）。
    RpfScan {
        archive: PathBuf,
        /// 存放 index.txt、labels.tsv 与解出的流的文件夹。
        #[arg(long)]
        out: PathBuf,
        /// 写出含该文本的流，或含该 `0x` 前缀小端 u32（标签或名称哈希）的流；
        /// 可重复指定。
        #[arg(long)]
        find: Vec<String>,
        /// 写出所有流。
        #[arg(long)]
        all: bool,
        /// 列出找到的每个文本数据库的标签（哈希、字符串）。
        #[arg(long)]
        labels: bool,
    },
    /// 显示解析后的配置并检查。
    Config,
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

fn parse_jobs(value: &str) -> Result<usize, &'static str> {
    value
        .parse::<NonZeroUsize>()
        .map(NonZeroUsize::get)
        .map_err(|_| "工作线程数必须为 1 或更大")
}

fn main() -> Result<()> {
    #[cfg(windows)]
    let agility_local = agility::init();
    victory_core::logging::init("info");
    #[cfg(windows)]
    match agility_local {
        agility::Local::Enabled => tracing::info!(
            version = agility::SDK_VERSION,
            "D3D12 Agility SDK 已启用（发现本地 D3D12\\D3D12Core.dll）"
        ),
        agility::Local::Mismatch(found) => tracing::warn!(
            expected = format!("1.{}", agility::SDK_VERSION),
            found = found.map_or_else(|| "未知".to_owned(), |(maj, min)| format!("{maj}.{min}")),
            "D3D12 Agility SDK 未启用：本地 D3D12\\D3D12Core.dll 版本不对；回退到 Windows 自带的 D3D12 运行时。请换成 Agility SDK 1.{}.x（启动器会提供这个操作）",
            agility::SDK_VERSION
        ),
        agility::Local::Missing => {}
    }
    // The audio recorder `run` starts for `VICTORY_AUDIO_CAPTURE`.
    #[cfg(all(windows, feature = "diagnostics"))]
    if victory_hle::modules::audio::capture::child() {
        return Ok(());
    }
    // Started without arguments, as from Explorer: the launcher.
    #[cfg(windows)]
    if std::env::args_os().len() <= 1 {
        return launcher::run();
    }
    let cli = Cli::parse();
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
            ops,
        } => shader::run(paths, verbose || disasm, disasm, ops),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
            warm,
        } => {
            // `VICTORY_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            if let Some(n) = std::env::var("VICTORY_VIEW_LIMIT").ok().and_then(|v| v.parse().ok()) {
                victory_shader::emit::set_view_heap_limit(n);
            }
            let wave = translate::host_wave::select(
                std::env::var_os("VICTORY_HOST_WAVE").as_deref(),
                std::env::var_os("VICTORY_HOST_MAX_WAVE").as_deref(),
                |message| eprintln!("{message}"),
            );
            if let Some(file) = warm {
                return translate::warm(paths, &file, jobs, wave);
            }
            translate::run(paths, validate, pipelines, list, jobs, wave)
        }
        Command::Shaders { paths, jobs, list, progress } => translate::precompile(paths, jobs, list, progress),
        #[cfg(windows)]
        Command::Warm { jobs, limit, again, used, these, worker, save_library, threads, check, progress } => {
            if check {
                warm::check_status()
            } else {
                warm::run(jobs, limit, again, used, these, worker, save_library, threads, progress)
            }
        }
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            title_args,
        } => {
            victory_hle::runtime::set_title_args(title_args);
            run::run(&exe, unimplemented, strict, execute, console)
        }
        #[cfg(all(windows, feature = "diagnostics"))]
        Command::Replay(options) => replay::run(options),
        Command::RpfScan { archive, out, find, all, labels } => rpf_scan::run(&archive, &out, &find, all, labels),
        Command::Config => show_config(),
    }
}

fn show_config() -> Result<()> {
    let cfg = victory_core::Config::load()?;
    let status = |p: &Option<PathBuf>| match p {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  （不存在）", p.display()),
        None => "（未设置）".to_owned(),
    };
    println!(
        "配置文件 : {}",
        cfg.source
            .as_ref()
            .map_or("（无）".into(), |p| p.display().to_string())
    );
    println!("游戏目录 : {}", status(&cfg.game_dir));
    println!("缓存目录 : {}", cfg.cache_dir.display());
    println!("数据目录 : {}", cfg.data_dir.display());
    for t in &cfg.test_titles {
        println!("测试标题 : {}", status(&Some(t.clone())));
    }
    check_policy(
        cfg.game_dir
            .iter()
            .chain(&cfg.test_titles)
            .chain([&cfg.cache_dir, &cfg.data_dir]),
    )
}

/// Each path that breaks the repository rule, on stderr; an error (so a
/// non-zero exit) when there is one, as the commands that use them stop.
fn check_policy<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> Result<()> {
    let mut violations = 0;
    for p in paths {
        if let Err(e) = victory_core::ensure_outside_repo(p) {
            eprintln!("违反仓库规则：{e}");
            violations += 1;
        }
    }
    anyhow::ensure!(violations == 0, "{violations} 处违反仓库规则");
    Ok(())
}

/// Paths given on the command line, or the configured game + test titles.
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let cfg = victory_core::Config::load()?;
    let all: Vec<PathBuf> = cfg.game_dir.into_iter().chain(cfg.test_titles).collect();
    anyhow::ensure!(
        !all.is_empty(),
        "没有给出路径，也没有配置路径（见 victory.example.toml）"
    );
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_check_fails_on_a_path_inside_the_repo() {
        let outside = tempfile::tempdir().unwrap();
        let outside = outside.path().to_path_buf();
        let inside = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("cache");
        assert!(check_policy([&outside]).is_ok());
        let err = check_policy([&outside, &inside, &inside]).unwrap_err();
        assert_eq!(err.to_string(), "2 处违反仓库规则");
    }
}
