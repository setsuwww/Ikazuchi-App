use std::{
    env, fs,
    io::IsTerminal,
    path::{Component, Path, PathBuf},
    process::ExitCode,
    sync::atomic::AtomicBool,
};

use ikazuchi_core::{
    batch_optimizer::optimize_files_with_progress,
    batch_processor::{BatchConfig, BatchOptimizationResult},
    batch_simplifier::simplify_files_with_progress,
    component_scanner::scan_component_lines_with_scope,
    folder_scanner::scan_folder_with_scope,
    history::{HistoryState, clear_all_history_at, load_history_at, record_batch_from_paths_at},
};
use serde::Serialize;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_MAX_SIZE_MB: u64 = 50;
const DEFAULT_THRESHOLD: usize = 500;
const DEFAULT_IGNORE_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "dist",
    "dist-ikazuchi",
    "ikazuchi-output",
    "target",
    ".next",
    ".nuxt",
    ".svelte-kit",
];

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

const VIOLET: &str = "\x1b[38;2;139;92;246m";
const LIGHT_VIOLET: &str = "\x1b[38;2;196;181;253m";
const CYAN: &str = "\x1b[38;2;34;211;238m";
const GREEN: &str = "\x1b[38;2;74;222;128m";
const YELLOW: &str = "\x1b[38;2;250;204;21m";
const RED: &str = "\x1b[38;2;248;113;113m";
const WHITE: &str = "\x1b[38;2;241;245;249m";

fn supports_color() -> bool {
    std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none()
}

fn paint(text: &str, color: &str) -> String {
    if supports_color() {
        format!("{color}{text}{RESET}")
    } else {
        text.to_string()
    }
}

fn paint_bold(text: &str, color: &str) -> String {
    if supports_color() {
        format!("{BOLD}{color}{text}{RESET}")
    } else {
        text.to_string()
    }
}

fn paint_stderr(text: &str, color: &str) -> String {
    if std::io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none() {
        format!("{color}{text}{RESET}")
    } else {
        text.to_string()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchCommand {
    Optimize,
    Simplify,
}

impl BatchCommand {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Optimize => "optimize",
            Self::Simplify => "simplify",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TargetScope {
    Auto,
    All,
    FileOnly,
}

fn parse_target_spec(raw: &str) -> Result<(String, TargetScope), String> {
    if let Some((base, modifier)) = raw.rsplit_once("::") {
        let resolved_base = if base.trim().is_empty() { "." } else { base };
        match modifier.trim().to_ascii_lowercase().as_str() {
            "all" => Ok((resolved_base.to_string(), TargetScope::All)),
            "file" => Ok((resolved_base.to_string(), TargetScope::FileOnly)),
            other => Err(format!(
                "Unknown target selector `::{other}`. Use `<folder>::all` (recursive) or `<folder>::file` (top-level files only)."
            )),
        }
    } else {
        Ok((raw.to_string(), TargetScope::Auto))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CliBatchOutput<'a> {
    command: &'a str,
    target: String,
    output_dir: Option<String>,
    output_mode: String,
    total_saved_bytes: i64,
    #[serde(flatten)]
    batch: BatchOptimizationResult,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CliHistoryClearOutput<'a> {
    cleared: bool,
    data_dir: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CliErrorOutput<'a> {
    error: &'a str,
}

fn default_history_dir() -> Result<PathBuf, String> {
    if let Some(custom) = env::var_os("IKAZUCHI_DATA_DIR") {
        let path = PathBuf::from(custom);
        if !path.as_os_str().is_empty() {
            return Ok(path);
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(local) = env::var_os("LOCALAPPDATA").or_else(|| env::var_os("APPDATA")) {
            return Ok(PathBuf::from(local).join("Ikazuchi"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = env::var_os("HOME") {
            return Ok(PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Ikazuchi"));
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
            let path = PathBuf::from(xdg);
            if !path.as_os_str().is_empty() {
                return Ok(path.join("ikazuchi"));
            }
        }
        if let Some(home) = env::var_os("HOME") {
            return Ok(PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("ikazuchi"));
        }
    }

    Err(
        "Unable to determine a user-specific data directory. Set IKAZUCHI_DATA_DIR or pass --data-dir."
            .to_string(),
    )
}

fn take_next_arg(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("Missing value for option `{flag}`."))
}

fn parse_ignore_list(extra: &[String]) -> Vec<String> {
    let mut ignored: Vec<String> = DEFAULT_IGNORE_DIRS
        .iter()
        .map(|s| (*s).to_string())
        .collect();

    for entry in extra {
        for part in entry.split(',') {
            let trimmed = part.trim();
            if !trimmed.is_empty() && !ignored.iter().any(|item| item == trimmed) {
                ignored.push(trimmed.to_string());
            }
        }
    }

    ignored
}

fn path_contains_ignored_segment(path: &Path, root: &Path, ignored: &[String]) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative.components().any(|component| match component {
        Component::Normal(segment) => segment
            .to_str()
            .map(|name| ignored.iter().any(|blocked| blocked == name))
            .unwrap_or(false),
        _ => false,
    })
}

fn is_inside_output_dir(path: &Path, output_dir: Option<&Path>) -> bool {
    match output_dir {
        Some(dir) => path.starts_with(dir),
        None => false,
    }
}

fn resolve_optional_canonical(path: Option<&str>) -> Option<PathBuf> {
    path.and_then(|value| fs::canonicalize(value).ok())
}

fn print_help() {
    println!();

    println!(
        "  {} {}",
        paint_bold("IKAZUCHI CLI", VIOLET),
        paint(&format!("v{VERSION}"), DIM)
    );

    println!(
        "  {}",
        paint("Simplify Code. Preserve Behavior.", LIGHT_VIOLET)
    );

    println!();

    println!("  {}", paint_bold("USAGE", CYAN));
    println!("    {}", paint_bold("ikz", WHITE));
    println!("    {}", paint("<command> [options]", DIM));

    println!();
    println!("  {}", paint_bold("COMMANDS", CYAN));

    let commands = [
        (
            "optimize <target>",
            "Minify HTML, CSS, JS, Vue, Svelte, Astro, and JSON files",
        ),
        (
            "simplify <target>",
            "Simplify JavaScript/TypeScript AST patterns",
        ),
        (
            "components <target>",
            "Scan line counts across UI & script files",
        ),
        ("history", "View or clear saved optimization history"),
    ];

    for (command, description) in commands {
        println!(
            "    {:<25} {}",
            paint_bold(command, WHITE),
            paint(description, DIM)
        );
    }

    println!();
    println!("  {}", paint_bold("TARGET SELECTORS", CYAN));

    let selectors = [
        (
            "<folder>::all",
            "Scan folder recursively (all nested subfolders)",
        ),
        (
            "<folder>::file",
            "Scan top-level files only, or a single file",
        ),
    ];

    for (selector, description) in selectors {
        println!(
            "    {:<25} {}",
            paint_bold(selector, LIGHT_VIOLET),
            paint(description, DIM)
        );
    }

    println!();
    println!("  {}", paint_bold("COMMON OPTIONS", CYAN));

    let options = [
        (
            "-o, --output <path>",
            "Output directory or JSON report path",
        ),
        (
            "-m, --mode <mode>",
            "directory | preserve_structure | overwrite_source",
        ),
        ("--max-size <mb>", "Maximum readable file size"),
        ("--threshold <lines>", "Warning line limit for components"),
        ("--ignore <dirs>", "Comma-separated directory names to skip"),
        ("--data-dir <dir>", "Custom history storage directory"),
        ("--limit <n>", "Maximum history entries to display"),
        ("--clear", "Clear all saved history entries"),
        ("--json", "Emit machine-readable JSON output"),
        ("-h, --help", "Show help message"),
        ("-V, --version", "Show CLI version"),
    ];

    for (option, description) in options {
        println!(
            "    {:<25} {}",
            paint_bold(option, WHITE),
            paint(description, DIM)
        );
    }

    println!();
    println!(
        "  {} {}",
        paint("⚡", YELLOW),
        paint("Built with Rust. Made for cleaner code.", DIM)
    );
    println!();
}

fn print_error(message: &str, json_mode: bool) {
    if json_mode && let Ok(serialized) = serde_json::to_string(&CliErrorOutput { error: message }) {
        eprintln!("{serialized}");
        return;
    }

    eprintln!("{} {}", paint_stderr("✖ ERROR", RED), message);
}

fn run_batch(command: BatchCommand, args: &[String]) -> Result<(), (String, bool)> {
    let mut target: Option<String> = None;
    let mut output_dir: Option<String> = None;
    let mut output_mode: Option<String> = None;
    let mut max_size_mb: u64 = DEFAULT_MAX_SIZE_MB;
    let mut data_dir: Option<PathBuf> = None;
    let mut extra_ignores: Vec<String> = Vec::new();
    let mut json_mode = false;

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--json" => json_mode = true,
            "-o" | "--output" => {
                let value = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                output_dir = Some(value);
            }
            "-m" | "--mode" => {
                let value = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                output_mode = Some(value);
            }
            "--max-size" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                max_size_mb = raw
                    .parse::<u64>()
                    .map_err(|_| (format!("Invalid --max-size value: {raw}"), json_mode))?;
            }
            "--data-dir" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                data_dir = Some(PathBuf::from(raw));
            }
            "--ignore" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                extra_ignores.push(raw);
            }
            value if value.starts_with('-') => {
                return Err((format!("Unknown option: {value}"), json_mode));
            }
            positional => {
                if target.is_some() {
                    return Err((
                        format!("Unexpected positional argument: {positional}"),
                        json_mode,
                    ));
                }
                target = Some(positional.to_string());
            }
        }
        i += 1;
    }

    let raw_target = target.ok_or_else(|| {
        (
            format!(
                "Missing <target> folder or file for `{}`.",
                command.as_str()
            ),
            json_mode,
        )
    })?;

    let (target_path, scope) = parse_target_spec(&raw_target).map_err(|e| (e, json_mode))?;

    let canonical_target = fs::canonicalize(&target_path).map_err(|err| {
        (
            format!("Cannot access target `{target_path}`: {err}"),
            json_mode,
        )
    })?;

    let is_dir = canonical_target.is_dir();
    if scope == TargetScope::All && !is_dir {
        return Err((
            format!("Target `{target_path}` with `::all` must be a directory."),
            json_mode,
        ));
    }

    let mode = output_mode.unwrap_or_else(|| {
        if is_dir {
            "preserve_structure".to_string()
        } else {
            "directory".to_string()
        }
    });

    let resolved_output_dir = if mode == "overwrite_source" {
        None
    } else {
        Some(output_dir.unwrap_or_else(|| format!("dist-ikazuchi/{}", command.as_str())))
    };

    let canonical_out = resolve_optional_canonical(resolved_output_dir.as_deref());
    let ignored_dirs = parse_ignore_list(&extra_ignores);
    let recursive = scope != TargetScope::FileOnly;

    let (source_paths, source_root): (Vec<String>, Option<String>) = if is_dir {
        let root_str = canonical_target.to_string_lossy().into_owned();
        let scanned =
            scan_folder_with_scope(&root_str, recursive).map_err(|err| (err.message, json_mode))?;
        let filtered = scanned
            .into_iter()
            .filter(|file_path| {
                let path = Path::new(file_path);
                !path_contains_ignored_segment(path, &canonical_target, &ignored_dirs)
                    && !is_inside_output_dir(path, canonical_out.as_deref())
            })
            .collect();
        (filtered, Some(root_str))
    } else if canonical_target.is_file() {
        (
            vec![canonical_target.to_string_lossy().into_owned()],
            canonical_target
                .parent()
                .map(|p| p.to_string_lossy().into_owned()),
        )
    } else {
        return Err((
            format!("Target `{target_path}` must be a regular file or directory."),
            json_mode,
        ));
    };

    if source_paths.is_empty() {
        let empty = BatchOptimizationResult {
            total_files: 0,
            succeeded: 0,
            failed: 0,
            cancelled: 0,
            results: Vec::new(),
        };

        if json_mode {
            let payload = CliBatchOutput {
                command: command.as_str(),
                target: canonical_target.to_string_lossy().into_owned(),
                output_dir: resolved_output_dir,
                output_mode: mode,
                total_saved_bytes: 0,
                batch: empty,
            };
            let json = serde_json::to_string_pretty(&payload)
                .map_err(|err| (format!("Failed to serialize output: {err}"), json_mode))?;
            println!("{json}");
        } else {
            println!(
                "No supported files found in `{}`.",
                canonical_target.display()
            );
        }
        return Ok(());
    }

    let cancellation = AtomicBool::new(false);
    let mut on_progress =
        |completed: usize, total: usize, item: &ikazuchi_core::batch_processor::BatchFileResult| {
            if !json_mode {
                let file_name = Path::new(&item.source_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&item.source_path);

                match item.status.as_str() {
                    "success" => {
                        let saved = item.saved_percentage.unwrap_or(0.0);

                        println!(
                            "  {} {} {} {}",
                            paint_bold("✔", GREEN),
                            paint(&format!("[{completed}/{total}]"), DIM),
                            paint_bold(file_name, WHITE),
                            paint(&format!("(-{saved:.1}%)"), GREEN)
                        );
                    }
                    "failed" => {
                        let err = item.error.as_deref().unwrap_or("Unknown error");

                        eprintln!(
                            "  {} {} {} — {}",
                            paint_bold("✖", RED),
                            paint(&format!("[{completed}/{total}]"), DIM),
                            paint_bold(file_name, WHITE),
                            paint_stderr(err, RED)
                        );
                    }
                    _ => {
                        println!(
                            "  {} {} {}",
                            paint_bold("○", YELLOW),
                            paint(&format!("[{completed}/{total}]"), DIM),
                            paint(file_name, WHITE)
                        );
                    }
                }
            }
        };

    let batch_config = BatchConfig {
        paths: &source_paths,
        output_dir: resolved_output_dir.as_deref(),
        source_root: source_root.as_deref(),
        output_mode: &mode,
        max_size_mb,
    };

    let batch_res = match command {
        BatchCommand::Optimize => {
            optimize_files_with_progress(&batch_config, &cancellation, &mut on_progress)
        }
        BatchCommand::Simplify => {
            simplify_files_with_progress(&batch_config, &cancellation, &mut on_progress)
        }
    }
    .map_err(|err| (err.message, json_mode))?;

    let successful_pairs: Vec<(&str, &str)> = batch_res
        .results
        .iter()
        .filter(|item| item.status == "success")
        .filter_map(|item| {
            item.output_path
                .as_deref()
                .map(|out| (item.source_path.as_str(), out))
        })
        .collect();

    if !successful_pairs.is_empty() {
        let resolved_dir = match data_dir {
            Some(dir) => Ok(dir),
            None => default_history_dir(),
        };

        match resolved_dir {
            Ok(history_dir) => {
                let state = HistoryState::default();
                if let Err(err) = record_batch_from_paths_at(
                    &history_dir,
                    &state,
                    command.as_str(),
                    &successful_pairs,
                ) {
                    if !json_mode {
                        eprintln!("Warning: Failed to save local history: {err}");
                    }
                }
            }
            Err(err) if !json_mode => {
                eprintln!("Warning: Skipping local history ({err})");
            }
            Err(_) => {}
        }
    }

    let total_saved_bytes: i64 = batch_res
        .results
        .iter()
        .filter_map(|r| r.saved_bytes)
        .map(|b| b as i64)
        .sum();

    if json_mode {
        let payload = CliBatchOutput {
            command: command.as_str(),
            target: canonical_target.to_string_lossy().into_owned(),
            output_dir: resolved_output_dir,
            output_mode: mode,
            total_saved_bytes,
            batch: batch_res,
        };
        let json = serde_json::to_string_pretty(&payload)
            .map_err(|err| (format!("Failed to serialize output: {err}"), json_mode))?;
        println!("{json}");
    } else {
        println!();

        println!(
            "  {} {}",
            paint_bold("✔ COMPLETED", GREEN),
            paint(&format!("({})", command.as_str()), DIM)
        );

        println!();

        println!(
            "  {} {}",
            paint("Files", DIM),
            paint_bold(&batch_res.total_files.to_string(), WHITE)
        );

        println!(
            "  {} {}",
            paint("Succeeded", DIM),
            paint_bold(&batch_res.succeeded.to_string(), GREEN)
        );

        println!(
            "  {} {}",
            paint("Failed", DIM),
            paint_bold(&batch_res.failed.to_string(), RED)
        );

        println!(
            "  {} {} bytes",
            paint("Saved", DIM),
            paint_bold(&total_saved_bytes.to_string(), CYAN)
        );

        if let Some(out) = resolved_output_dir {
            println!();
            println!("  {} {}", paint("Output", DIM), paint(&out, LIGHT_VIOLET));
        }

        println!();
    }

    Ok(())
}

fn write_component_report(output_arg: &str, json_body: &str) -> Result<PathBuf, String> {
    let target_path = Path::new(output_arg);
    let report_path = if target_path.extension().and_then(|e| e.to_str()) == Some("json") {
        target_path.to_path_buf()
    } else {
        target_path.join("components-report.json")
    };

    if let Some(parent) = report_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create report directory: {err}"))?;
    }

    fs::write(&report_path, json_body)
        .map_err(|err| format!("Failed to write component report: {err}"))?;

    Ok(report_path)
}

fn run_components(args: &[String]) -> Result<(), (String, bool)> {
    let mut target: Option<String> = None;
    let mut threshold: usize = DEFAULT_THRESHOLD;
    let mut max_size_mb: u64 = DEFAULT_MAX_SIZE_MB;
    let mut output_path: Option<String> = None;
    let mut extra_ignores: Vec<String> = Vec::new();
    let mut json_mode = false;

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--json" => json_mode = true,
            "--threshold" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                threshold = raw
                    .parse::<usize>()
                    .map_err(|_| (format!("Invalid --threshold value: {raw}"), json_mode))?;
            }
            "--max-size" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                max_size_mb = raw
                    .parse::<u64>()
                    .map_err(|_| (format!("Invalid --max-size value: {raw}"), json_mode))?;
            }
            "-o" | "--output" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                output_path = Some(raw);
            }
            "--ignore" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                extra_ignores.push(raw);
            }
            value if value.starts_with('-') => {
                return Err((format!("Unknown option: {value}"), json_mode));
            }
            positional => {
                if target.is_some() {
                    return Err((
                        format!("Unexpected positional argument: {positional}"),
                        json_mode,
                    ));
                }
                target = Some(positional.to_string());
            }
        }
        i += 1;
    }

    let raw_target = target.ok_or_else(|| {
        (
            "Missing <target> folder or file for `components`.".to_string(),
            json_mode,
        )
    })?;

    let (target_path, scope) = parse_target_spec(&raw_target).map_err(|e| (e, json_mode))?;
    let canonical_target = fs::canonicalize(&target_path).map_err(|err| {
        (
            format!("Cannot access target `{target_path}`: {err}"),
            json_mode,
        )
    })?;

    if scope == TargetScope::All && !canonical_target.is_dir() {
        return Err((
            format!("Target `{target_path}` with `::all` must be a directory."),
            json_mode,
        ));
    }

    let recursive = scope != TargetScope::FileOnly;
    let mut summary =
        scan_component_lines_with_scope(&target_path, threshold, max_size_mb, recursive)
            .map_err(|err| (err.message, json_mode))?;

    if !extra_ignores.is_empty() {
        let root = Path::new(&summary.target).to_path_buf();
        let ignored_dirs = parse_ignore_list(&extra_ignores);
        summary.files.retain(|file| {
            !path_contains_ignored_segment(Path::new(&file.path), &root, &ignored_dirs)
        });
        summary.total_files = summary.files.len();
        summary.safe = summary.files.iter().filter(|f| f.status == "safe").count();
        summary.warnings = summary
            .files
            .iter()
            .filter(|f| f.status == "warning")
            .count();
        summary.failed = summary
            .files
            .iter()
            .filter(|f| f.status == "failed")
            .count();
        summary.total_lines = summary.files.iter().map(|f| f.line_count).sum();
    }

    let json_pretty = serde_json::to_string_pretty(&summary).map_err(|err| {
        (
            format!("Failed to serialize component report: {err}"),
            json_mode,
        )
    })?;

    let written_report = match output_path.as_deref() {
        Some(path) => Some(write_component_report(path, &json_pretty).map_err(|e| (e, json_mode))?),
        None => None,
    };

    if json_mode {
        println!("{json_pretty}");
    } else {
        println!();

        println!(
            "  {} {}",
            paint_bold("COMPONENT SCANNER", VIOLET),
            paint(&format!("threshold: {} lines", summary.threshold), DIM)
        );

        println!(
            "  {}",
            paint("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", VIOLET)
        );

        println!();

        println!(
            "  {} {}   {} {}   {} {}   {} {}",
            paint("FILES", DIM),
            paint_bold(&summary.total_files.to_string(), WHITE),
            paint("SAFE", DIM),
            paint_bold(&summary.safe.to_string(), GREEN),
            paint("WARN", DIM),
            paint_bold(&summary.warnings.to_string(), YELLOW),
            paint("FAILED", DIM),
            paint_bold(&summary.failed.to_string(), RED),
        );

        println!(
            "  {} {}",
            paint("TOTAL LINES", DIM),
            paint_bold(&summary.total_lines.to_string(), CYAN)
        );

        println!();

        for file in &summary.files {
            let (symbol, status, color) = match file.status.as_str() {
                "warning" => ("⚠", "WARN", YELLOW),
                "failed" => ("✖", "FAIL", RED),
                _ => ("✔", "SAFE", GREEN),
            };

            println!(
                "  {} {} {:>5} lines  {}",
                paint_bold(symbol, color),
                paint_bold(status, color),
                file.line_count,
                paint(&file.path, WHITE)
            );
        }

        if let Some(report_path) = written_report {
            println!();
            println!(
                "  {} {}",
                paint_bold("↳ REPORT", CYAN),
                paint(&report_path.display().to_string(), LIGHT_VIOLET)
            );
        }

        println!();
    }

    Ok(())
}

fn run_history(args: &[String]) -> Result<(), (String, bool)> {
    let mut limit: usize = 50;
    let mut clear = false;
    let mut data_dir: Option<PathBuf> = None;
    let mut json_mode = false;

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--json" => json_mode = true,
            "--clear" => clear = true,
            "--limit" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                limit = raw
                    .parse::<usize>()
                    .map_err(|_| (format!("Invalid --limit value: {raw}"), json_mode))?;
            }
            "--data-dir" => {
                let raw = take_next_arg(args, &mut i, arg).map_err(|e| (e, json_mode))?;
                data_dir = Some(PathBuf::from(raw));
            }
            value if value.starts_with('-') => {
                return Err((format!("Unknown option: {value}"), json_mode));
            }
            positional => {
                return Err((
                    format!("Unexpected argument for `history`: {positional}"),
                    json_mode,
                ));
            }
        }
        i += 1;
    }

    let resolved_dir = match data_dir {
        Some(dir) => dir,
        None => default_history_dir().map_err(|err| (err, json_mode))?,
    };
    let state = HistoryState::default();

    if clear {
        clear_all_history_at(&resolved_dir, &state).map_err(|err| (err, json_mode))?;
        if json_mode {
            let dir_str = resolved_dir.to_string_lossy();
            let json = serde_json::to_string_pretty(&CliHistoryClearOutput {
                cleared: true,
                data_dir: &dir_str,
            })
            .map_err(|err| (format!("Failed to serialize output: {err}"), json_mode))?;
            println!("{json}");
        } else {
            println!("Cleared history at {}", resolved_dir.display());
        }
        return Ok(());
    }

    let mut entries = load_history_at(&resolved_dir, &state).map_err(|err| (err, json_mode))?;
    entries.truncate(limit);

    if json_mode {
        let json = serde_json::to_string_pretty(&entries)
            .map_err(|err| (format!("Failed to serialize history: {err}"), json_mode))?;
        println!("{json}");
    } else if entries.is_empty() {
        println!("No history entries found ({}).", resolved_dir.display());
    } else {
        println!();

        println!(
            "  {} {}",
            paint_bold("OPTIMIZATION HISTORY", VIOLET),
            paint(&format!("({} entries)", entries.len()), DIM)
        );

        println!(
            "  {}",
            paint("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━", VIOLET)
        );

        println!();

        for item in &entries {
            println!(
                "  {} {}",
                paint(&format!("{} {}", item.waktu.tanggal, item.waktu.waktu), DIM),
                paint_bold(&item.operation, CYAN)
            );

            println!("    {}", paint(&item.before.nama_file, WHITE));

            println!(
                "    {} {} → {} bytes  {}",
                paint("SIZE", DIM),
                item.before.ukuran_file,
                item.after.ukuran,
                paint_bold(&format!("(-{:.1}%)", item.saved_percentage), GREEN)
            );

            println!();
        }
    }

    Ok(())
}

fn violet_gradient_color(position: f32) -> (u8, u8, u8) {
    const DARK: (u8, u8, u8) = (124, 58, 237); // Violet 600
    const LIGHT: (u8, u8, u8) = (167, 139, 250); // Violet 400

    let t = if position <= 0.5 {
        position * 2.0
    } else {
        (1.0 - position) * 2.0
    };

    let interpolate =
        |start: u8, end: u8| (start as f32 + (end as f32 - start as f32) * t).round() as u8;

    (
        interpolate(DARK.0, LIGHT.0),
        interpolate(DARK.1, LIGHT.1),
        interpolate(DARK.2, LIGHT.2),
    )
}

fn print_gradient_line(text: &str) {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len().saturating_sub(1).max(1);

    for (index, character) in chars.iter().enumerate() {
        let position = index as f32 / total as f32;
        let (r, g, b) = violet_gradient_color(position);

        print!("\x1b[38;2;{r};{g};{b}m{character}");
    }

    println!("\x1b[0m");
}

fn print_mascot_banner(command: &str) {
    if env::var_os("IKAZUCHI_NO_BANNER").is_some() {
        return;
    }

    let use_color = supports_color();

    const LOGO: [&str; 7] = [
        "██╗██╗  ██╗ █████╗ ███████╗██╗   ██╗ ██████╗██╗  ██╗██╗",
        "██║██║ ██╔╝██╔══██╗╚══███╔╝██║   ██║██╔════╝██║  ██║██║",
        "██║█████╔╝ ███████║  ███╔╝ ██║   ██║██║     ███████║██║",
        "██║██╔═██╗ ██╔══██║ ███╔╝  ██║   ██║██║     ██╔══██║██║",
        "██║██║  ██╗██║  ██║███████╗╚██████╔╝╚██████╗██║  ██║██║",
        "╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝ ╚═════╝  ╚═════╝╚═╝  ╚═╝╚═╝",
        "",
    ];

    if use_color {
        println!();

        for line in LOGO.iter().take(6) {
            print_gradient_line(line);
        }

        println!();

        println!(
            "  \x1b[1;38;2;167;139;250m IKAZUCHI\x1b[0m \
             \x1b[2;37mv{VERSION}\x1b[0m"
        );

        println!(
            "  \x1b[38;2;167;139;250m◆\x1b[0m \
             \x1b[37mCommand\x1b[0m  \x1b[2m::\x1b[0m \
             \x1b[1;38;2;196;181;253m{command}\x1b[0m"
        );

        println!(
            "  \x1b[38;2;167;139;250m◆\x1b[0m \
             \x1b[37mEngine\x1b[0m   \x1b[2m::\x1b[0m \
             \x1b[1;38;2;196;181;253mRust Core\x1b[0m"
        );

        println!(
            "  \x1b[2;38;2;167;139;250m\
             Simplify Code. Preserve Behavior.\x1b[0m"
        );

        println!();
    } else {
        println!();

        for line in LOGO.iter().take(6) {
            println!("{line}");
        }

        println!();
        println!("  ◆ IKAZUCHI v{VERSION}");
        println!("  ◆ Command  :: {command}");
        println!("  ◆ Engine   :: Rust Core");
        println!("  Simplify Code. Preserve Behavior.");
        println!();
    }
}

fn execute() -> Result<(), (String, bool)> {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let hide_banner = raw_args.iter().any(|a| a == "--no-banner");
    let args: Vec<String> = raw_args
        .into_iter()
        .filter(|a| a != "--no-banner")
        .collect();

    let json_mode = args.iter().any(|a| a == "--json");
    let Some(first) = args.first() else {
        if !hide_banner {
            print_mascot_banner("help");
        }
        print_help();
        return Ok(());
    };

    if !hide_banner && !json_mode && !matches!(first.as_str(), "-V" | "--version" | "version") {
        print_mascot_banner(first);
    }

    match first.as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "-V" | "--version" | "version" => {
            println!("ikazuchi {VERSION}");
            Ok(())
        }
        "optimize" => run_batch(BatchCommand::Optimize, &args[1..]),
        "simplify" => run_batch(BatchCommand::Simplify, &args[1..]),
        "components" => run_components(&args[1..]),
        "history" => run_history(&args[1..]),
        other => Err((
            format!("Unknown command `{other}`. Run `ikz --help` for usage."),
            json_mode,
        )),
    }
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err((message, json_mode)) => {
            print_error(&message, json_mode);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_folder_all_and_file_selectors() {
        assert_eq!(
            parse_target_spec("src::all").unwrap(),
            ("src".to_string(), TargetScope::All)
        );
        assert_eq!(
            parse_target_spec("src::file").unwrap(),
            ("src".to_string(), TargetScope::FileOnly)
        );
        assert_eq!(
            parse_target_spec("::all").unwrap(),
            (".".to_string(), TargetScope::All)
        );
        assert_eq!(
            parse_target_spec("::file").unwrap(),
            (".".to_string(), TargetScope::FileOnly)
        );
        assert_eq!(
            parse_target_spec("src/App.vue").unwrap(),
            ("src/App.vue".to_string(), TargetScope::Auto)
        );
        assert!(parse_target_spec("src::unknown").is_err());
    }
}
