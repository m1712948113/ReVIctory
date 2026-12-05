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
mod run;
mod shader;
mod translate;
#[cfg(windows)]
mod warm;

use std::num::NonZeroUsize;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// D3D12 Agility SDK opt-in. Windows 10's in-box D3D12 runtime stops at
/// shader model 6.5 and refuses the directly indexed descriptor heap root
/// signature flags (6.6) every host pipeline uses. When the executable
/// exports these two symbols, the system `d3d12.dll` loads the newer
/// `D3D12Core.dll` from `D3D12SDKPath` (relative to this executable), so
/// put the Agility SDK's x64 `D3D12Core.dll` (and `d3d12SDKLayers.dll`) of
/// this version in a `D3D12` folder next to `victory.exe`. The exports are
/// made by `build.rs`. Where the folder or a matching runtime is missing,
/// D3D12 falls back to the in-box runtime, as before.
#[cfg(windows)]
mod agility {
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Must equal the minor version of the `D3D12Core.dll` shipped
    /// (Microsoft.Direct3D.D3D12 1.621.0 → 621).
    pub(crate) const SDK_VERSION: u32 = 621;

    /// Exported to `d3d12.dll`. Starts at `0` so hosts without a local
    /// `D3D12\D3D12Core.dll` keep using the OS in-box runtime instead of
    /// failing with `D3D12_ERROR_INVALID_REDIST` (`0x887E0003`); [`init`]
    /// raises it to [`SDK_VERSION`] when a local `D3D12\D3D12Core.dll` exists.
    /// `build.rs` links `d3d12.dll` with `/DELAYLOAD:d3d12.dll` so `d3d12.dll`
    /// is not loaded until the first D3D12 call — after [`init`] has already
    /// written [`SDK_VERSION`].
    #[unsafe(no_mangle)]
    #[used]
    pub static D3D12SDKVersion: AtomicU32 = AtomicU32::new(0);

    /// A `const char*` the runtime reads: the folder holding `D3D12Core.dll`.
    #[repr(transparent)]
    pub struct SdkPath(*const u8);
    // SAFETY: points at an immutable, 'static, NUL-terminated byte string.
    unsafe impl Sync for SdkPath {}

    #[unsafe(no_mangle)]
    #[used]
    pub static D3D12SDKPath: SdkPath = SdkPath(c".\\D3D12\\".as_ptr().cast());

    /// Opts into the app-local Agility SDK only when `D3D12\D3D12Core.dll` is
    /// present next to `victory.exe`. Must run before the first D3D12 call.
    /// Returns `true` when the local Agility SDK DLL was found and enabled.
    pub fn init() -> bool {
        let has_local = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("D3D12").join("D3D12Core.dll")))
            .is_some_and(|dll| dll.is_file());
        if has_local {
            D3D12SDKVersion.store(SDK_VERSION, Ordering::Release);
        }
        has_local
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
    if agility_local {
        tracing::info!(
            version = agility::SDK_VERSION,
            "D3D12 Agility SDK enabled (local D3D12\\D3D12Core.dll found)"
        );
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
        assert_eq!(err.to_string(), "2 policy violation(s)");
    }
}
