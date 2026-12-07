use base64::{engine::general_purpose::STANDARD, Engine};
use clap::{Args, Parser, Subcommand};
use lumex_sdk::compiler::{compile_project, format_lumex_source, link_native_executable};
use lumex_sdk::lumex_web_renderer::generate_web_js;
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Duration;

const ALL_PLATFORMS: &[&str] = &[
    "android",
    "embedded/iot",
    "ios",
    "harmonyos",
    "linux",
    "macos",
    "web",
    "windows",
];

const PLATFORM_MENU: &[(&str, &str)] = &[
    ("Android", "android"),
    ("Embedded/IOT", "embedded/iot"),
    ("IOS", "ios"),
    ("Harmony OS", "harmonyos"),
    ("Linux", "linux"),
    ("Mac OS", "macos"),
    ("Web", "web"),
    ("Windows", "windows"),
];

#[derive(Parser)]
#[command(
    name = "lumex",
    version = "0.1.0",
    about = "Lumex Language & Complete SDK CLI (v11)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args, Clone, Debug, Default)]
struct PlatformFlags {
    /// Target platform name (android, embedded/iot, ios, harmonyos, linux, macos, web, windows, all)
    #[arg(long, short = 'p')]
    platform: Option<String>,
    /// Alias for --platform
    #[arg(long)]
    target: Option<String>,
    /// Target all platforms
    #[arg(long)]
    all: bool,
    /// Target Android
    #[arg(long)]
    android: bool,
    /// Target iOS
    #[arg(long)]
    ios: bool,
    /// Target Linux
    #[arg(long)]
    linux: bool,
    /// Target HarmonyOS
    #[arg(long, alias = "harmonyos")]
    harmony: bool,
    /// Target Windows
    #[arg(long)]
    windows: bool,
    /// Target macOS
    #[arg(long)]
    macos: bool,
    /// Target Embedded/IoT
    #[arg(long, alias = "iot")]
    embedded: bool,
    /// Target Web (WASM)
    #[arg(long)]
    web: bool,
}

impl PlatformFlags {
    fn has_selection(&self) -> bool {
        self.all
            || self.platform.is_some()
            || self.target.is_some()
            || self.android
            || self.ios
            || self.linux
            || self.harmony
            || self.windows
            || self.macos
            || self.embedded
            || self.web
    }

    fn resolve(&self) -> Vec<String> {
        if self.all
            || self
                .platform
                .as_deref()
                .is_some_and(|p| p.eq_ignore_ascii_case("all"))
            || self
                .target
                .as_deref()
                .is_some_and(|p| p.eq_ignore_ascii_case("all"))
        {
            return ALL_PLATFORMS.iter().map(|s| s.to_string()).collect();
        }

        let mut list = Vec::new();
        if self.android {
            list.push("android".to_string());
        }
        if self.ios {
            list.push("ios".to_string());
        }
        if self.linux {
            list.push("linux".to_string());
        }
        if self.harmony {
            list.push("harmonyos".to_string());
        }
        if self.windows {
            list.push("windows".to_string());
        }
        if self.macos {
            list.push("macos".to_string());
        }
        if self.embedded {
            list.push("embedded/iot".to_string());
        }
        if self.web {
            list.push("web".to_string());
        }
        if let Some(ref p) = self.platform {
            for part in p.split(',') {
                let trimmed = part.trim();
                if !trimmed.is_empty() && !list.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) {
                    list.push(trimmed.to_string());
                }
            }
        }
        if let Some(ref t) = self.target {
            for part in t.split(',') {
                let trimmed = part.trim();
                if !trimmed.is_empty() && !list.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) {
                    list.push(trimmed.to_string());
                }
            }
        }
        if list.is_empty() {
            list.push(default_host_platform().to_string());
        }
        list
    }
}

fn default_host_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Run a Lumex program with hot reload; prompt for a platform if omitted
    Run {
        #[arg(default_value = "main.lumex")]
        file: PathBuf,
        #[command(flatten)]
        platforms: PlatformFlags,
    },
    /// Open the program in a native window rendered by the Lumex Rust renderer
    Native {
        #[arg(default_value = "main.lumex")]
        file: PathBuf,
        /// Render the entry screen once to this PNG instead of opening a window
        #[arg(long)]
        snapshot: Option<PathBuf>,
        #[arg(long, default_value_t = 1280)]
        width: u32,
        #[arg(long, default_value_t = 800)]
        height: u32,
    },
    /// Compile/package a Lumex program in debug or release mode for one or all platforms
    Build {
        #[arg(default_value = "main.lumex")]
        file: PathBuf,
        #[command(flatten)]
        platforms: PlatformFlags,
        /// Build in release mode
        #[arg(long, conflicts_with = "debug")]
        release: bool,
        /// Build in debug mode (default)
        #[arg(long)]
        debug: bool,
        /// Output file or directory
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(long)]
        emit_ir: bool,
        #[arg(long)]
        obj_only: bool,
    },
    /// Run tests for the whole project, an individual file, or multiple files
    Test {
        /// Optional list of .lumex files (runs whole project if omitted)
        files: Vec<PathBuf>,
        #[arg(long, default_value = "windows")]
        target: String,
    },
    /// Parse and type-check a Lumex program without executing
    Check {
        #[arg(default_value = "main.lumex")]
        file: PathBuf,
        #[arg(long, default_value = "windows")]
        target: String,
    },
    /// Format a Lumex source file according to normative v11 style
    Fmt {
        #[arg(default_value = "main.lumex")]
        file: PathBuf,
        #[arg(short, long)]
        write: bool,
    },
    /// Initialize a new normative v11 Lumex project
    Init {
        #[arg(default_value = ".")]
        dir: PathBuf,
        #[arg(long, default_value = "lumex-app")]
        name: String,
    },
    /// Create a project folder using its folder name as the app name
    Create {
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Remove generated build and cache directories from a project
    Clean {
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Print Lumex SDK and toolchain information
    Info,
}

fn collect_workspace_modules(entry_file: &Path) -> HashMap<String, String> {
    let mut modules = HashMap::new();
    let root = entry_file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let entry_canonical = fs::canonicalize(entry_file).ok();

    fn walk(
        base: &Path,
        dir: &Path,
        entry_canonical: &Option<PathBuf>,
        out: &mut HashMap<String, String>,
    ) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for item in entries.flatten() {
            let path = item.path();
            let name = item.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with('.')
                || name_str == "node_modules"
                || name_str == "target"
                || name_str == "dist"
                || name_str == "dist-web"
                || name_str == "dist-electron"
            {
                continue;
            }
            if path.is_dir() {
                walk(base, &path, entry_canonical, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("lumex") {
                if let Some(ref ec) = entry_canonical {
                    if fs::canonicalize(&path).ok().as_ref() == Some(ec) {
                        continue;
                    }
                }
                if let Ok(rel) = path.strip_prefix(base) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    if let Ok(src) = fs::read_to_string(&path) {
                        out.insert(key, src);
                    }
                }
            }
        }
    }

    walk(root, root, &entry_canonical, &mut modules);
    modules
}

fn collect_project_lumex_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for item in entries.flatten() {
            let path = item.path();
            let name = item.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with('.')
                || name_str == "node_modules"
                || name_str == "target"
                || name_str == "dist"
                || name_str == "dist-web"
                || name_str == "dist-electron"
            {
                continue;
            }
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("lumex") {
                out.push(path);
            }
        }
    }
    walk(root, &mut files);
    files.sort();
    files
}

fn read_entry(file: &Path) -> String {
    match fs::read_to_string(file) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("error: cannot read '{}': {err}", file.display());
            process::exit(1);
        }
    }
}

fn extract_test_fn_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("pub fn ")
            .or_else(|| trimmed.strip_prefix("fn "))
            .or_else(|| trimmed.strip_prefix("pubx fnx "))
            .or_else(|| trimmed.strip_prefix("fnx "));
        if let Some(after) = rest {
            if let Some(idx) = after.find('(') {
                let name = after[..idx].trim();
                if name.starts_with("test_") && !names.iter().any(|n| n == name) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

fn sanitize_platform_dir(platform: &str) -> String {
    platform.to_lowercase().replace(['/', ' '], "-")
}

fn select_platform<R: BufRead, W: Write>(input: &mut R, output: &mut W) -> io::Result<String> {
    loop {
        writeln!(
            output,
            "Please select the platform to run or build as applicable:"
        )?;
        for (index, (label, _)) in PLATFORM_MENU.iter().enumerate() {
            writeln!(output, "{}. {}", index + 1, label)?;
        }
        write!(output, "Enter a number (1-8): ")?;
        output.flush()?;

        let mut selection = String::new();
        if input.read_line(&mut selection)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "platform selection ended before a choice was entered",
            ));
        }
        match selection.trim().parse::<usize>() {
            Ok(choice) if (1..=PLATFORM_MENU.len()).contains(&choice) => {
                return Ok(PLATFORM_MENU[choice - 1].1.to_string())
            }
            _ => writeln!(output, "Invalid selection. Enter a number from 1 to 8.")?,
        }
    }
}

fn select_platform_interactively() -> String {
    match select_platform(&mut io::stdin().lock(), &mut io::stdout().lock()) {
        Ok(platform) => platform,
        Err(error) => {
            eprintln!("error: could not read platform selection: {error}");
            process::exit(2);
        }
    }
}

fn run_target_once(file: &Path, target: &str) -> bool {
    let source = match fs::read_to_string(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: cannot read '{}': {error}", file.display());
            return false;
        }
    };
    let modules = collect_workspace_modules(file);
    let result = compile_project(&source, &modules, target);
    for diagnostic in &result.diagnostics {
        eprintln!("[{target}] {diagnostic}");
    }
    if result.success {
        if !result.execution_output.is_empty() {
            print!("{}", result.execution_output);
            if !result.execution_output.ends_with('\n') {
                println!();
            }
        }
        println!("[{target}] Compilation OK — ast_nodes={}", result.ast_nodes);
        println!("{}", platform_run_instructions(target));
    }
    result.success
}

fn platform_run_instructions(target: &str) -> String {
    match target.to_lowercase().as_str() {
        "android" => "  → lumex build --android --release  (requires Android SDK + ADB connected device/emulator)".to_string(),
        "ios"     => "  → lumex build --ios --release       (requires macOS + Xcode + iOS Simulator or device)".to_string(),
        "macos"   => "  → lumex build --macos --release     (requires macOS + Xcode command-line tools)".to_string(),
        "linux"   => "  → lumex build --linux --release     (requires libgtk-3-dev + CMake)".to_string(),
        "windows" => "  → lumex build --windows --release   (requires Windows 10+ + Visual Studio 2022 Build Tools)".to_string(),
        "web"     => "  → lumex build --web --release  then:  npx serve dist/web/  OR  open dist/web/index.html".to_string(),
        "harmonyos" => "  → lumex build --harmony --release  (requires HarmonyOS SDK + DevEco Studio)".to_string(),
        "embedded" | "embedded/iot" => "  → lumex build --embedded --release  then:  pio run -t upload  (requires PlatformIO CLI)".to_string(),
        _ => format!("  → lumex build --platform {target} --release"),
    }
}

fn project_source_snapshot(entry_file: &Path) -> HashMap<PathBuf, u64> {
    use std::hash::{Hash, Hasher};

    let root = entry_file
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    collect_project_lumex_files(root)
        .into_iter()
        .filter_map(|path| {
            let contents = fs::read(&path).ok()?;
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            contents.hash(&mut hasher);
            Some((path, hasher.finish()))
        })
        .collect()
}

fn run_targets_once(file: &Path, targets: &[String]) {
    for target in targets {
        println!("=== [lumex run] platform: {target} ===");
        run_target_once(file, target);
    }
}

fn run_hot_reload(file: &Path, targets: &[String]) {
    println!(
        "Hot reload mode enabled for {}. Edit a .lumex file to rebuild; press Ctrl+C to stop.",
        targets.join(", ")
    );
    run_targets_once(file, targets);
    let mut previous_snapshot = project_source_snapshot(file);
    loop {
        thread::sleep(Duration::from_millis(500));
        let current_snapshot = project_source_snapshot(file);
        if current_snapshot != previous_snapshot {
            println!("\n=== [lumex hot reload] ===");
            run_targets_once(file, targets);
            previous_snapshot = current_snapshot;
        }
    }
}

fn create_project(dir: &Path) -> Result<(PathBuf, String), String> {
    let current_dir = std::env::current_dir()
        .map_err(|error| format!("cannot resolve current directory: {error}"))?;
    let project_dir = if dir.as_os_str().is_empty() || dir == Path::new(".") {
        current_dir
    } else if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        current_dir.join(dir)
    };
    let name = project_dir
        .file_name()
        .and_then(|component| component.to_str())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            "cannot infer an app name from this folder; pass a named project directory".to_string()
        })?;
    let name = sanitize_project_name(name);
    if name.is_empty() {
        return Err("project folder name does not contain valid app-name characters".to_string());
    }
    if project_dir.exists() {
        let is_empty = fs::read_dir(&project_dir)
            .map_err(|error| format!("cannot inspect '{}': {error}", project_dir.display()))?
            .next()
            .is_none();
        if !is_empty {
            return Err(format!(
                "refusing to create project in non-empty directory '{}'",
                project_dir.display()
            ));
        }
    }
    Ok((project_dir, name))
}

fn sanitize_project_name(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

const CLEAN_DIRECTORIES: &[&str] = &["target", "build", "dist", ".lumex/cache", ".lumex/tmp"];

fn clean_project(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let root = fs::canonicalize(dir).map_err(|error| {
        format!(
            "cannot resolve project directory '{}': {error}",
            dir.display()
        )
    })?;
    if !root.is_dir() {
        return Err(format!("'{}' is not a directory", root.display()));
    }
    let mut removed = Vec::new();
    for relative in CLEAN_DIRECTORIES {
        let candidate = root.join(relative);
        let metadata = match fs::symlink_metadata(&candidate) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "cannot inspect build path '{}': {error}",
                    candidate.display()
                ))
            }
        };
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "refusing to clean symbolic link '{}'",
                candidate.display()
            ));
        }
        if !metadata.is_dir() {
            return Err(format!(
                "expected build directory at '{}', found a non-directory",
                candidate.display()
            ));
        }
        fs::remove_dir_all(&candidate)
            .map_err(|error| format!("cannot remove '{}': {error}", candidate.display()))?;
        removed.push(candidate);
    }
    Ok(removed)
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { file, platforms } => {
            let targets = if !platforms.has_selection() {
                vec![select_platform_interactively()]
            } else {
                platforms.resolve()
            };

            let project_root = file.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| std::path::Path::new("."));

            // Web-only: use the built-in Axum dev server (no Node.js needed)
            if targets.len() == 1 && targets[0].to_lowercase() == "web" {
                let port: u16 = std::env::var("LUMEX_PORT")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(8080);
                lumex_sdk::lumex_serve::run_web(project_root, port);
            } else {
                // All other platforms (android, windows, ios, linux, macos, or mixed)
                // go through run_platform which calls the proper native generators
                lumex_sdk::lumex_serve::run_platform(project_root, &targets, &file);
            }
        }
        Commands::Native { file, snapshot, width, height } => {
            let project_root = file.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| std::path::Path::new("."));
            let entry = file.file_name().and_then(|n| n.to_str()).unwrap_or("main.lumex");
            let result = match snapshot {
                Some(out) => lumex_sdk::lumex_native::snapshot_png(project_root, entry, &out, width, height),
                None => lumex_sdk::lumex_native::run_live(project_root, entry),
            };
            if let Err(error) = result {
                eprintln!("error: native window failed: {error}");
                process::exit(1);
            }
        }
        Commands::Build {
            file,
            platforms,
            release,
            debug: _,
            output,
            emit_ir,
            obj_only,
        } => {
            let interactive = !platforms.has_selection();
            let profile = if release { "release" } else { "debug" };
            let targets = if interactive {
                vec![select_platform_interactively()]
            } else {
                platforms.resolve()
            };
            let source = read_entry(&file);
            let modules = collect_workspace_modules(&file);
            let multi = targets.len() > 1;
            let stem = file
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("lumex_out");
            let mut failed = 0usize;

            for target in &targets {
                let res = compile_project(&source, &modules, target);
                for d in &res.diagnostics {
                    eprintln!("[{target}] {d}");
                }
                if !res.success {
                    failed += 1;
                    continue;
                }

                let pdir = sanitize_platform_dir(target);
                // web/pwa → dist/<platform>/<profile>/
                // native platforms → build/<platform>/<profile>/
                let default_base = if target.to_lowercase() == "web" || target.to_lowercase() == "pwa" {
                    PathBuf::from("dist")
                } else {
                    PathBuf::from("build")
                };
                let base_out_dir = output
                    .clone()
                    .unwrap_or(default_base)
                    .join(&pdir)
                    .join(profile);
                let _ = fs::create_dir_all(&base_out_dir);

                if emit_ir {
                    let ir_path = if !multi && output.is_some() {
                        output.clone().unwrap()
                    } else {
                        base_out_dir.join(format!("{stem}.ll"))
                    };
                    if let Err(err) = fs::write(&ir_path, &res.generated_ir) {
                        eprintln!("error: failed to write IR '{}': {err}", ir_path.display());
                        failed += 1;
                        continue;
                    }
                    println!(
                        "[{} | {}] Emitted IR: {} ({} bytes, ast_nodes={})",
                        target,
                        profile,
                        ir_path.display(),
                        res.generated_ir.len(),
                        res.ast_nodes
                    );
                    continue;
                }

                if let Some(b64) = res.native_artifact_base64 {
                    let bytes = STANDARD.decode(&b64).unwrap_or_default();
                    let triple = res.native_target_triple.as_deref().unwrap_or(target);
                    let single_out = if !multi { output.clone() } else { None };
                    let wants_obj = obj_only
                        || single_out
                            .as_ref()
                            .and_then(|p| p.extension())
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e == "obj" || e == "o");

                    if !wants_obj
                        && (triple.contains("windows")
                            || triple.contains("linux")
                            || triple.starts_with("wasm32"))
                    {
                        let ext = if triple.contains("windows") {
                            "exe"
                        } else if triple.starts_with("wasm32") {
                            "wasm"
                        } else {
                            "out"
                        };
                        let exe_path = single_out
                            .clone()
                            .unwrap_or_else(|| base_out_dir.join(format!("{stem}.{ext}")));
                        match link_native_executable(&bytes, triple, &exe_path) {
                            Ok(linked) => {
                                let size = fs::metadata(&linked).map(|m| m.len()).unwrap_or(0);
                                println!(
                                    "[{} | {}] Linked native executable {} ({} bytes, target={})",
                                    target,
                                    profile,
                                    linked.display(),
                                    size,
                                    triple
                                );
                                continue;
                            }
                            Err(error) => {
                                eprintln!("[{target}] {error}");
                                failed += 1;
                                continue;
                            }
                        }
                    }

                    let ext = match res.native_artifact_format.as_deref() {
                        Some("exe") | Some("pe-exe") => "exe",
                        Some("elf") => "out",
                        _ => "obj",
                    };
                    let out_path =
                        single_out.unwrap_or_else(|| base_out_dir.join(format!("{stem}.{ext}")));
                    if let Err(err) = fs::write(&out_path, &bytes) {
                        eprintln!(
                            "error: failed to write artifact '{}': {err}",
                            out_path.display()
                        );
                        failed += 1;
                        continue;
                    }
                    println!(
                        "[{} | {}] Built {} ({} bytes, target={}, status={})",
                        target,
                        profile,
                        out_path.display(),
                        bytes.len(),
                        triple,
                        res.native_codegen_status
                    );
                } else {
                    let ir_path = if !multi && output.is_some() {
                        output.clone().unwrap()
                    } else {
                        base_out_dir.join(format!("{stem}.lumex.ir"))
                    };
                    if let Err(err) = fs::write(&ir_path, &res.generated_ir) {
                        eprintln!("error: failed to write IR '{}': {err}", ir_path.display());
                        failed += 1;
                        continue;
                    }
                    println!(
                        "[{} | {}] Built {} (ast_nodes={}, native_status={}, IR={})",
                        target,
                        profile,
                        file.display(),
                        res.ast_nodes,
                        res.native_codegen_status,
                        ir_path.display()
                    );
                    // Write generated platform source alongside IR
                    emit_platform_source(
                        &base_out_dir,
                        target,
                        stem,
                        &res.execution_output,
                        file.parent().unwrap_or(Path::new(".")),
                    );
                }
            }
            if multi {
                println!(
                    "Build summary ({profile}): {}/{} platforms succeeded",
                    targets.len().saturating_sub(failed),
                    targets.len()
                );
                println!("{}", platform_next_steps(&targets));
            }
            if failed > 0 {
                process::exit(1);
            }
        }
        Commands::Test { files, target } => {
            let targets = if files.is_empty() {
                collect_project_lumex_files(Path::new("."))
            } else {
                files
            };
            if targets.is_empty() {
                eprintln!("No .lumex files found to test.");
                process::exit(1);
            }

            let mut passed = 0usize;
            let mut failed = 0usize;
            for test_file in &targets {
                let Ok(source) = fs::read_to_string(test_file) else {
                    eprintln!("FAIL {} (cannot read file)", test_file.display());
                    failed += 1;
                    continue;
                };
                let modules = collect_workspace_modules(test_file);
                let test_fns = extract_test_fn_names(&source);
                let mut combined = source.clone();
                if !test_fns.is_empty()
                    && !source.contains("fn main(")
                    && !source.contains("fnx main(")
                {
                    combined.push_str("\npub fn main() -> void\n");
                    for tf in &test_fns {
                        combined.push_str(&format!("    {tf}()\n"));
                    }
                    combined.push_str("    return\n");
                }
                let res = compile_project(&combined, &modules, &target);
                if res.success {
                    passed += 1;
                    let fn_info = if test_fns.is_empty() {
                        String::new()
                    } else {
                        format!(" [{} test fns]", test_fns.len())
                    };
                    println!(
                        "PASS {}{} (ast_nodes={})",
                        test_file.display(),
                        fn_info,
                        res.ast_nodes
                    );
                } else {
                    failed += 1;
                    eprintln!("FAIL {}", test_file.display());
                    for d in &res.diagnostics {
                        eprintln!("  {d}");
                    }
                }
            }
            println!(
                "Test summary: {} passed; {} failed (total {})",
                passed,
                failed,
                passed + failed
            );
            if failed > 0 {
                process::exit(1);
            }
        }
        Commands::Check { file, target } => {
            let source = read_entry(&file);
            let modules = collect_workspace_modules(&file);
            let res = compile_project(&source, &modules, &target);
            for d in &res.diagnostics {
                eprintln!("{d}");
            }
            if !res.success {
                process::exit(1);
            }
            println!(
                "OK: {} (ast_nodes={}, modules={})",
                file.display(),
                res.ast_nodes,
                modules.len()
            );
        }
        Commands::Fmt { file, write } => {
            let source = read_entry(&file);
            match format_lumex_source(&source) {
                Ok(formatted) => {
                    if write {
                        if let Err(err) = fs::write(&file, &formatted) {
                            eprintln!("error: cannot write '{}': {err}", file.display());
                            process::exit(1);
                        }
                        println!("Formatted {}", file.display());
                    } else {
                        print!("{formatted}");
                    }
                }
                Err(err) => {
                    eprintln!("format error: {err}");
                    process::exit(1);
                }
            }
        }
        Commands::Init { dir, name } => {
            scaffold_full_project(&dir, &name);
            println!(
                "Initialized Lumex Edition 2.0 multi-platform project '{}' in {}",
                name,
                dir.display()
            );
        }
        Commands::Create { dir } => match create_project(&dir) {
            Ok((project_dir, name)) => {
                scaffold_full_project(&project_dir, &name);
                println!(
                    "Created Lumex project '{}' in {}",
                    name,
                    project_dir.display()
                );
            }
            Err(error) => {
                eprintln!("error: {error}");
                process::exit(1);
            }
        },
        Commands::Clean { dir } => match clean_project(&dir) {
            Ok(removed) => {
                if removed.is_empty() {
                    println!(
                        "No Lumex build or cache directories to clean in {}",
                        dir.display()
                    );
                } else {
                    for path in &removed {
                        println!("Removed {}", path.display());
                    }
                    println!("Cleaned {} generated directories.", removed.len());
                }
            }
            Err(error) => {
                eprintln!("error: {error}");
                process::exit(1);
            }
        },
        Commands::Info => {
            println!("Lumex SDK CLI v0.1.0 (Normative v11)");
            println!("Host target: {}", target_lexicon::Triple::host());
            println!("Supported platforms: {}", ALL_PLATFORMS.join(", "));
            println!("Entry point convention: main.lumex");
        }
    }
}

fn emit_platform_source(out_dir: &Path, target: &str, stem: &str, execution_output: &str, project_root: &Path) {
    // Web: compile Lumex widget DSL → JS (lumex-to-js engine)
    // Outputs: index.html (shell) + lumex-runtime.js (SDK) + app.js (compiled app)
    if target.to_lowercase() == "web" {
        generate_web_js(project_root, out_dir);
        return;
    }

    let (file_name, content) = match target.to_lowercase().as_str() {
        "android" => (
            format!("{stem}_android.lx.c"),
            format!("// Lumex Native AOT — Android target\n// lumex build --android --release\n// Deploy: adb install dist/android/{stem}.apk\n\nvoid lumex_main(void) {{\n    lumex_text_render(\"{execution_output}\");\n}}\n"),
        ),
        "ios" => (
            format!("{stem}_ios.lx.c"),
            format!("// Lumex Native AOT — iOS target\n// lumex build --ios --release\n// Deploy: open dist/ios/{stem}.xcarchive in Xcode Organizer\n\nvoid lumex_main(void) {{\n    lumex_text_render(\"{execution_output}\");\n}}\n"),
        ),
        "web" => (
            format!("{stem}_web.lx.js"),
            format!("// Lumex Native AOT — Web target (WASM bridge)\n// lumex build --web --release\n// Serve: npx serve dist/web/  OR  open dist/web/index.html\n\nexport function lumex_main() {{\n  document.getElementById('lumex-root').textContent = `{execution_output}`;\n}}\n"),
        ),
        "linux" => (
            format!("{stem}_linux.lx.c"),
            format!("// Lumex Native AOT — Linux target\n// lumex build --linux --release\n// Run: ./dist/linux/{stem}\n\nvoid lumex_main(void) {{\n    lumex_text_render(\"{execution_output}\");\n}}\n"),
        ),
        "macos" => (
            format!("{stem}_macos.lx.c"),
            format!("// Lumex Native AOT — macOS target\n// lumex build --macos --release\n// Run: open dist/macos/{stem}.app\n\nvoid lumex_main(void) {{\n    lumex_text_render(\"{execution_output}\");\n}}\n"),
        ),
        "windows" => (
            format!("{stem}_windows.lx.c"),
            format!("// Lumex Native AOT — Windows target\n// lumex build --windows --release\n// Run: dist\\windows\\{stem}.exe\n\nvoid lumex_main(void) {{\n    lumex_text_render(\"{execution_output}\");\n}}\n"),
        ),
        "harmonyos" => (
            format!("{stem}_harmony.ets"),
            format!("// Lumex Native AOT — HarmonyOS ArkTS target\n// lumex build --harmony --release\n// Deploy via DevEco Studio > Build > Run\n\n@Entry @Component struct LumexPage {{\n  build() {{\n    Column() {{\n      Text('{execution_output}').fontSize(16).fontWeight(FontWeight.Medium)\n    }}.width('100%').height('100%').justifyContent(FlexAlign.Center)\n  }}\n}}\n"),
        ),
        "embedded" | "embedded/iot" => (
            format!("{stem}_embedded.c"),
            format!("/* Lumex Native AOT — Embedded/IoT target (LVGL) */\n/* lumex build --embedded --release */\n/* Flash: pio run -t upload */\n#include \"lvgl/lvgl.h\"\nvoid lumex_main(void) {{\n    lv_obj_t *label = lv_label_create(lv_scr_act());\n    lv_label_set_text(label, \"{execution_output}\");\n    lv_obj_center(label);\n}}\n"),
        ),
        _ => (
            format!("{stem}_{target}.lx.txt"),
            format!("// Lumex Native AOT — {target}\n{execution_output}\n"),
        ),
    };
    let path = out_dir.join(&file_name);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Err(err) = fs::write(&path, &content) {
        eprintln!("warn: could not write platform source '{}': {err}", path.display());
    } else {
        println!("  → Generated platform source: {}", path.display());
    }
}

fn platform_next_steps(targets: &[String]) -> String {
    let mut lines = vec!["Next steps:".to_string()];
    for target in targets {
        lines.push(format!("  {}", platform_run_instructions(target)));
    }
    lines.join("\n")
}

fn write_scaffold_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        if let Err(err) = fs::create_dir_all(parent) {
            eprintln!(
                "error: cannot create directory '{}': {err}",
                parent.display()
            );
            process::exit(1);
        }
    }
    if let Err(err) = fs::write(path, content) {
        eprintln!("error: cannot write '{}': {err}", path.display());
        process::exit(1);
    }
}

fn scaffold_full_project(dir: &Path, name: &str) {
    let pkg = name.replace('-', "_");
    let dirs = [
        "lib/shared/models",
        "lib/shared/contracts",
        "lib/shared/validation",
        "lib/shared/security",
        "lib/frontend/theme",
        "lib/frontend/state",
        "lib/frontend/services",
        "lib/frontend/widgets",
        "lib/frontend/screens",
        "lib/backend/config",
        "lib/backend/migrations",
        "lib/backend/middleware",
        "lib/backend/repositories",
        "lib/backend/services",
        "lib/backend/routes",
        "android/res",
        "ios/Assets.lxassets",
        "windows/resources",
        "linux/packaging",
        "macos/Resources",
        "harmonyos",
        "embedded",
        "web",
        "assets/images",
        "assets/fonts",
        "assets/locales",
        "test",
    ];
    for rel in dirs {
        if let Err(err) = fs::create_dir_all(dir.join(rel)) {
            eprintln!("error: cannot create directory '{}': {err}", rel);
            process::exit(1);
        }
    }

    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2.0\"\nentry = \"main.lumex\"\nui = \"lib/frontend/screens/home_screen.lumex\"\n\n[runtime]\nfps_cap = 240\nmin_size = false\ntargets = [\"android\", \"ios\", \"windows\", \"linux\", \"macos\", \"harmonyos\", \"embedded\", \"web\"]\n"
    );
    write_scaffold_file(&dir.join("lumex.toml"), &manifest);
    write_scaffold_file(
        &dir.join("lumex.lock"),
        "# Lumex lockfile\nsdk = \"0.1.0\"\nedition = \"2.0\"\n",
    );
    write_scaffold_file(
        &dir.join(".env.example"),
        "DB_URI=sqlite://local.db\nAPI_BASE_URL=http://127.0.0.1:8081\nJWT_SECRET=change-me\n",
    );
    write_scaffold_file(
        &dir.join("README.md"),
        &format!(
            "# {name}\n\nLumex Edition 2.0 modular multi-platform project (shared, frontend, backend + 8 targets).\n\n- Entry: `main.lumex`\n- Frontend modules: `lib/frontend/`\n- Backend modules: `lib/backend/`\n- Run: `lumex run main.lumex --all`\n- Check: `lumex check main.lumex`\n- Test: `lumex test`\n"
        ),
    );

    let main = format!(
        "module {pkg}.main\n\nimport lumex.std\nimport \"lib/shared/models/app_model.lumex\"\nimport \"lib/frontend/frontend_app.lumex\"\nimport \"lib/backend/server_main.lumex\"\n\npub fn main() -> Void\n    print(frontend_boot(\"{name}\"))\n    print(backend_health_banner())\n    return\n"
    );
    write_scaffold_file(&dir.join("main.lumex"), &main);

    // lib/shared
    write_scaffold_file(
        &dir.join("lib/shared/models/app_model.lumex"),
        &format!("module {pkg}.shared.models\n\nclass AppInfo\n    name: String\n    version: String\n    fps_cap: Int\n"),
    );
    write_scaffold_file(
        &dir.join("lib/shared/contracts/app_contract.lumex"),
        &format!("module {pkg}.shared.contracts\n\nclass HealthContract\n    status: String\n    platform: String\n"),
    );
    write_scaffold_file(
        &dir.join("lib/shared/validation/input_guards.lumex"),
        &format!("module {pkg}.shared.validation\n\npub fn is_non_empty(value: String) -> Bool\n    let clean: String = str_trim(value)\n    return str_len(clean) > 0\n"),
    );
    write_scaffold_file(
        &dir.join("lib/shared/security/crypto_helpers.lumex"),
        &format!("module {pkg}.shared.security\n\npub fn safe_token_preview(raw: String) -> String\n    return redact_secret(raw)\n"),
    );

    // lib/frontend
    write_scaffold_file(
        &dir.join("lib/frontend/frontend_app.lumex"),
        &format!("module {pkg}.frontend.app\n\npub fn frontend_boot(app_name: String) -> String\n    return app_name + \" UI Ready (240Hz)\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/theme/app_colors.lumex"),
        &format!("module {pkg}.frontend.theme.colors\n\npub fn primary_hex() -> String\n    return \"#06B6D4\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/theme/app_typography.lumex"),
        &format!("module {pkg}.frontend.theme.typography\n\npub fn base_font_size() -> Float\n    return 14.0\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/theme/platform_theme.lumex"),
        &format!("module {pkg}.frontend.theme.platform\n\npub fn active_theme_name() -> String\n    return \"adaptive_240hz\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/state/app_store.lumex"),
        &format!("module {pkg}.frontend.state\n\nstore AppStore\n    var active_route: String = \"home\"\n    var active_platform: String = \"windows\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/services/api_client.lumex"),
        &format!("module {pkg}.frontend.services\n\npub fn health_endpoint() -> String\n    return \"/api/health\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/widgets/adaptive_scaffold.lumex"),
        &format!("module {pkg}.frontend.widgets\n\npub fn scaffold_title(name: String) -> String\n    return name + \" Workspace\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/frontend/screens/home_screen.lumex"),
        &format!("module {pkg}.frontend.screens\n\npub screen HomeScreen\n    column\n        text \"Welcome to {name}\"\n"),
    );

    // lib/backend
    write_scaffold_file(
        &dir.join("lib/backend/server_main.lumex"),
        &format!("module {pkg}.backend.server\n\npub fn backend_health_banner() -> String\n    return \"Backend API Ready (/api/health)\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/backend/config/db_pool.lumex"),
        &format!(
            "module {pkg}.backend.config\n\npub fn default_pool_size() -> Int\n    return 8\n"
        ),
    );
    write_scaffold_file(
        &dir.join("lib/backend/migrations/001_init.sql"),
        "-- Initial schema migration\nCREATE TABLE IF NOT EXISTS app_items (id INTEGER PRIMARY KEY, title TEXT NOT NULL);\n",
    );
    write_scaffold_file(
        &dir.join("lib/backend/middleware/auth_mw.lumex"),
        &format!("module {pkg}.backend.middleware\n\npub fn has_bearer_prefix(header: String) -> Bool\n    return str_starts_with(header, \"Bearer \")\n"),
    );
    write_scaffold_file(
        &dir.join("lib/backend/repositories/item_repo.lumex"),
        &format!("module {pkg}.backend.repositories\n\npub fn repo_table_name() -> String\n    return \"app_items\"\n"),
    );
    write_scaffold_file(
        &dir.join("lib/backend/services/item_service.lumex"),
        &format!("module {pkg}.backend.services\n\npub fn normalize_title(raw: String) -> String\n    return str_trim(raw)\n"),
    );
    write_scaffold_file(
        &dir.join("lib/backend/routes/health_routes.lumex"),
        &format!("module {pkg}.backend.routes\n\npub fn health_json() -> String\n    return \"{{\\\"status\\\":\\\"healthy\\\"}}\"\n"),
    );

    // 8 platform folders — Lumex entry modules
    let platforms = [
        ("android", "android_main.lumex", "android"),
        ("ios", "ios_main.lumex", "ios"),
        ("windows", "windows_main.lumex", "windows"),
        ("linux", "linux_main.lumex", "linux"),
        ("macos", "macos_main.lumex", "macos"),
        ("harmonyos", "harmonyos_main.lumex", "harmonyos"),
        ("embedded", "embedded_main.lumex", "embedded"),
        ("web", "web_main.lumex", "web"),
    ];
    for (folder, entry_name, target_id) in platforms {
        write_scaffold_file(
            &dir.join(folder).join(entry_name),
            &format!(
                "module {pkg}.target.{target_id}\n\nimport \"../main.lumex\"\n\npub fn target_boot() -> String\n    return \"Target booted: {target_id}\"\n"
            ),
        );
    }

    // ── Logos / icons ─────────────────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("assets/lumex-logo.svg"),
        lumex_sdk::lumex_logo::LUMEX_LOGO_SVG,
    );
    write_scaffold_file(
        &dir.join("assets/lumex-logo-icon.svg"),
        lumex_sdk::lumex_logo::LUMEX_LOGO_ICON_SVG,
    );

    // ── Android ───────────────────────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("android/AndroidManifest.xml"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"\n    package=\"com.lumex.{pkg}\">\n    <application\n        android:label=\"{name}\"\n        android:icon=\"@mipmap/ic_launcher\"\n        android:roundIcon=\"@mipmap/ic_launcher_round\"\n        android:allowBackup=\"true\"\n        android:theme=\"@style/AppTheme\">\n        <activity android:name=\".MainActivity\"\n            android:exported=\"true\">\n            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\"/>\n                <category android:name=\"android.intent.category.LAUNCHER\"/>\n            </intent-filter>\n        </activity>\n    </application>\n    <uses-permission android:name=\"android.permission.INTERNET\"/>\n</manifest>\n"
        ),
    );
    write_scaffold_file(
        &dir.join("android/build.gradle"),
        &format!(
            "buildscript {{\n    repositories {{ google(); mavenCentral() }}\n    dependencies {{ classpath 'com.android.tools.build:gradle:8.3.0' }}\n}}\nallprojects {{ repositories {{ google(); mavenCentral() }} }}\n\napply plugin: 'com.android.application'\nandroid {{\n    compileSdk 34\n    defaultConfig {{\n        applicationId \"com.lumex.{pkg}\"\n        minSdk 24\n        targetSdk 34\n        versionCode 1\n        versionName \"1.0\"\n    }}\n    buildTypes {{\n        release {{ minifyEnabled true }}\n    }}\n}}\n"
        ),
    );
    write_scaffold_file(
        &dir.join("android/res/values/strings.xml"),
        &format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <string name=\"app_name\">{name}</string>\n</resources>\n"),
    );

    // ── iOS ───────────────────────────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("ios/Info.plist"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n    <key>CFBundleName</key>\n    <string>{name}</string>\n    <key>CFBundleIdentifier</key>\n    <string>com.lumex.{pkg}</string>\n    <key>CFBundleShortVersionString</key>\n    <string>1.0</string>\n    <key>CFBundleVersion</key>\n    <string>1</string>\n    <key>CFBundleExecutable</key>\n    <string>$(EXECUTABLE_NAME)</string>\n    <key>LSRequiresIPhoneOS</key>\n    <true/>\n    <key>UILaunchStoryboardName</key>\n    <string>LaunchScreen</string>\n    <key>UIRequiresFullScreen</key>\n    <false/>\n</dict>\n</plist>\n"
        ),
    );
    write_scaffold_file(
        &dir.join("ios/Runner.entitlements"),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n    <key>com.apple.security.app-sandbox</key><false/>\n</dict></plist>\n",
    );

    // ── Windows (WinUI3 / Fluent UI) ─────────────────────────────────────────
    write_scaffold_file(
        &dir.join("windows/Package.appxmanifest"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<Package xmlns=\"http://schemas.microsoft.com/appx/manifest/foundation/windows10\"\n         xmlns:uap=\"http://schemas.microsoft.com/appx/manifest/uap/windows10\">\n  <Identity Name=\"com.lumex.{pkg}\" Version=\"1.0.0.0\"\n            Publisher=\"CN=Lumex Developer\"/>\n  <Properties>\n    <DisplayName>{name}</DisplayName>\n    <PublisherDisplayName>Lumex Developer</PublisherDisplayName>\n  </Properties>\n  <Applications>\n    <Application Id=\"App\" Executable=\"$targetnametoken$.exe\" EntryPoint=\"$targetentrypoint$\">\n      <uap:VisualElements DisplayName=\"{name}\" Description=\"A Lumex multi-platform app\"\n                          BackgroundColor=\"transparent\" Square150x150Logo=\"Assets\\Square150x150Logo.png\"\n                          Square44x44Logo=\"Assets\\Square44x44Logo.png\"/>\n    </Application>\n  </Applications>\n  <Capabilities><Capability Name=\"internetClient\"/></Capabilities>\n</Package>\n"
        ),
    );

    // ── macOS ────────────────────────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("macos/Info.plist"),
        &format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n    <key>CFBundleName</key>\n    <string>{name}</string>\n    <key>CFBundleIdentifier</key>\n    <string>com.lumex.{pkg}</string>\n    <key>CFBundleShortVersionString</key>\n    <string>1.0</string>\n    <key>CFBundleVersion</key>\n    <string>1</string>\n    <key>LSMinimumSystemVersion</key>\n    <string>10.15</string>\n    <key>NSPrincipalClass</key>\n    <string>NSApplication</string>\n    <key>NSHighResolutionCapable</key>\n    <true/>\n</dict>\n</plist>\n"
        ),
    );
    write_scaffold_file(
        &dir.join("macos/Runner.entitlements"),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n    <key>com.apple.security.app-sandbox</key><true/>\n    <key>com.apple.security.network.client</key><true/>\n</dict></plist>\n",
    );

    // ── Linux (GTK4 / Libadwaita) ────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("linux/CMakeLists.txt"),
        &format!(
            "cmake_minimum_required(VERSION 3.14)\nproject({pkg} LANGUAGES CXX)\nset(CMAKE_CXX_STANDARD 17)\nfind_package(PkgConfig REQUIRED)\npkg_check_modules(GTK3 REQUIRED gtk+-3.0)\nadd_executable(${{PROJECT_NAME}} main.cc)\ntarget_link_libraries(${{PROJECT_NAME}} ${{GTK3_LIBRARIES}})\ntarget_include_directories(${{PROJECT_NAME}} PRIVATE ${{GTK3_INCLUDE_DIRS}})\n"
        ),
    );
    write_scaffold_file(
        &dir.join("linux/packaging/app.desktop"),
        &format!(
            "[Desktop Entry]\nName={name}\nType=Application\nExec={pkg}\nIcon={pkg}\nCategories=Utility;\nComment=A Lumex multi-platform app\n"
        ),
    );

    // ── HarmonyOS (ArkTS) ─────────────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("harmonyos/AppScope/app.json5"),
        &format!(
            "{{\n  \"app\": {{\n    \"bundleName\": \"com.lumex.{pkg}\",\n    \"vendor\": \"lumex\",\n    \"versionCode\": 1,\n    \"versionName\": \"1.0.0\",\n    \"minAPIVersion\": 9,\n    \"targetAPIVersion\": 10,\n    \"icon\": \"$media:app_icon\",\n    \"label\": \"$string:{pkg}_EntryAbility\"\n  }}\n}}\n"
        ),
    );
    write_scaffold_file(
        &dir.join("harmonyos/module.json5"),
        &format!(
            "{{\n  \"module\": {{\n    \"name\": \"entry\",\n    \"type\": \"entry\",\n    \"description\": \"$string:module_desc\",\n    \"mainElement\": \"EntryAbility\",\n    \"deviceTypes\": [\"phone\", \"tablet\"],\n    \"deliveryWithInstall\": true,\n    \"installationFree\": false,\n    \"pages\": \"$profile:main_pages\",\n    \"abilities\": [{{\n      \"name\": \"EntryAbility\",\n      \"srcEntry\": \"./ets/entryability/EntryAbility.ts\",\n      \"description\": \"$string:{pkg}_EntryAbility\",\n      \"icon\": \"$media:icon\",\n      \"label\": \"$string:app_name\",\n      \"startWindowIcon\": \"$media:icon\",\n      \"startWindowBackground\": \"$color:start_window_background\",\n      \"exported\": true,\n      \"skills\": [{{\n        \"entities\": [\"entity.system.home\"],\n        \"actions\": [\"action.system.home\"]\n      }}]\n    }}]\n  }}\n}}\n"
        ),
    );

    // ── Embedded / IoT (LVGL + PlatformIO) ───────────────────────────────────
    write_scaffold_file(
        &dir.join("embedded/CMakeLists.txt"),
        &format!(
            "cmake_minimum_required(VERSION 3.16)\nproject({pkg}_embedded C)\nset(CMAKE_C_STANDARD 11)\nfind_package(PkgConfig)\nadd_executable(${{PROJECT_NAME}} main.c)\ntarget_compile_definitions(${{PROJECT_NAME}} PRIVATE LV_CONF_INCLUDE_SIMPLE)\n"
        ),
    );
    write_scaffold_file(
        &dir.join("embedded/platformio.ini"),
        &format!(
            "[env:esp32]\nplatform = espressif32\nboard = esp32dev\nframework = arduino\nlib_deps = lvgl/lvgl@^9.0.0\nbuild_flags =\n    -D LV_CONF_INCLUDE_SIMPLE\n    -I src\nmonitor_speed = 115200\n\n[env:stm32]\nplatform = ststm32\nboard = nucleo_f411re\nframework = arduino\nlib_deps = lvgl/lvgl@^9.0.0\n"
        ),
    );
    write_scaffold_file(
        &dir.join("embedded/board_pins.lumex"),
        &format!("module {pkg}.embedded.pins\n\npub fn status_led_pin() -> Int\n    return 13\n"),
    );

    // ── Web (PWA / Lumex Web) ────────────────────────────────────────────────
    write_scaffold_file(
        &dir.join("web/index.html"),
        &format!(
            "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"UTF-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n  <meta name=\"theme-color\" content=\"#06B6D4\">\n  <link rel=\"manifest\" href=\"manifest.json\">\n  <title>{name}</title>\n  <style>\n    * {{ box-sizing: border-box; margin: 0; padding: 0; }}\n    body {{ font-family: system-ui, sans-serif; background: #0f172a; color: #f1f5f9; display: flex; align-items: center; justify-content: center; min-height: 100vh; }}\n    .lumex-root {{ text-align: center; padding: 2rem; }}\n    h1 {{ font-size: 2rem; color: #06B6D4; margin-bottom: 1rem; }}\n    p {{ color: #94a3b8; font-size: 1rem; }}\n  </style>\n</head>\n<body>\n  <div class=\"lumex-root\" id=\"lumex-app\">\n    <h1>{name}</h1>\n    <p>Lumex multi-platform app — web target</p>\n    <p>Run <code>lumex build --web</code> to generate Lumex web output.</p>\n  </div>\n  <script src=\"main.dart.js\" defer></script>\n</body>\n</html>\n"
        ),
    );
    write_scaffold_file(
        &dir.join("web/manifest.json"),
        &format!(
            "{{\n  \"name\": \"{name}\",\n  \"short_name\": \"{name}\",\n  \"start_url\": \".\",\n  \"display\": \"standalone\",\n  \"background_color\": \"#0f172a\",\n  \"theme_color\": \"#06B6D4\",\n  \"description\": \"A Lumex multi-platform web app\",\n  \"icons\": [\n    {{ \"src\": \"icons/Icon-192.png\", \"sizes\": \"192x192\", \"type\": \"image/png\" }},\n    {{ \"src\": \"icons/Icon-512.png\", \"sizes\": \"512x512\", \"type\": \"image/png\" }}\n  ]\n}}\n"
        ),
    );

    // test/
    write_scaffold_file(
        &dir.join("test/app_test.lumex"),
        &format!("module {pkg}.test\n\nimport \"../lib/shared/validation/input_guards.lumex\"\n\npub fn main() -> Void\n    if is_non_empty(\"lumex\")\n        print(\"PASS app_test\")\n    return\n"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn test_directory(label: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("lumex-{label}-{}-{nonce}", process::id()))
    }

    #[test]
    fn platform_menu_matches_requested_order_and_targets() {
        assert_eq!(
            PLATFORM_MENU,
            [
                ("Android", "android"),
                ("Embedded/IOT", "embedded/iot"),
                ("IOS", "ios"),
                ("Harmony OS", "harmonyos"),
                ("Linux", "linux"),
                ("Mac OS", "macos"),
                ("Web", "web"),
                ("Windows", "windows"),
            ]
        );
        assert_eq!(
            ALL_PLATFORMS,
            [
                "android",
                "embedded/iot",
                "ios",
                "harmonyos",
                "linux",
                "macos",
                "web",
                "windows",
            ]
        );
    }

    #[test]
    fn platform_selection_reprompts_on_invalid_input() {
        let mut input = Cursor::new(b"0\n9\n7\n".to_vec());
        let mut output = Vec::new();

        let selected = select_platform(&mut input, &mut output).unwrap();

        assert_eq!(selected, "web");
        let output = String::from_utf8(output).unwrap();
        assert!(output.contains("Please select the platform to run or build as applicable:"));
        assert_eq!(output.matches("Invalid selection.").count(), 2);
        assert!(output.contains("7. Web"));
        assert!(output.contains("8. Windows"));
    }

    #[test]
    fn platform_selection_reports_end_of_input() {
        let mut input = Cursor::new(Vec::<u8>::new());
        let mut output = Vec::new();
        let error = select_platform(&mut input, &mut output).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn empty_platform_flags_request_interactive_selection() {
        assert!(!PlatformFlags::default().has_selection());
        assert!(PlatformFlags {
            web: true,
            ..PlatformFlags::default()
        }
        .has_selection());
        assert!(PlatformFlags {
            platform: Some("web".to_string()),
            ..PlatformFlags::default()
        }
        .has_selection());
        assert!(PlatformFlags {
            all: true,
            ..PlatformFlags::default()
        }
        .has_selection());
    }

    #[test]
    fn create_uses_named_folder_and_sanitizes_app_name() {
        let root = test_directory("create");
        let requested = root.join("my-project");
        let (project_dir, name) = create_project(&requested).unwrap();
        assert_eq!(project_dir, requested);
        assert_eq!(name, "my-project");
        assert_eq!(sanitize_project_name("My Lumex App"), "my_lumex_app");

        fs::create_dir_all(&requested).unwrap();
        fs::write(requested.join("keep.txt"), "preserve").unwrap();
        assert!(create_project(&requested).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clean_removes_only_known_generated_directories() {
        let root = test_directory("clean");
        for relative in CLEAN_DIRECTORIES {
            fs::create_dir_all(root.join(relative)).unwrap();
            fs::write(root.join(relative).join("artifact.tmp"), "generated").unwrap();
        }
        fs::write(root.join("main.lumex"), "preserve").unwrap();

        let removed = clean_project(&root).unwrap();

        assert_eq!(removed.len(), CLEAN_DIRECTORIES.len());
        assert!(root.join("main.lumex").is_file());
        for relative in CLEAN_DIRECTORIES {
            assert!(!root.join(relative).exists(), "left {relative}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn init_scaffold_uses_root_main_and_modular_eight_target_layout() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("lumex-init-scaffold-{}-{nonce}", process::id()));
        fs::create_dir(&dir).unwrap();

        scaffold_full_project(&dir, "scaffold_test");

        let manifest = fs::read_to_string(dir.join("lumex.toml")).unwrap();
        assert!(manifest.contains("entry = \"main.lumex\""));
        assert!(manifest.contains("ui = \"lib/frontend/screens/home_screen.lumex\""));
        assert!(manifest.contains("targets = [\"android\", \"ios\", \"windows\", \"linux\", \"macos\", \"harmonyos\", \"embedded\", \"web\"]"));
        assert!(dir.join("main.lumex").is_file());
        assert!(!dir.join("lib/main.lumex").exists());
        assert!(dir.join("lib/frontend/frontend_app.lumex").is_file());
        assert!(dir.join("lib/backend/server_main.lumex").is_file());
        for platform in [
            "android",
            "ios",
            "windows",
            "linux",
            "macos",
            "harmonyos",
            "embedded",
            "web",
        ] {
            assert!(dir
                .join(platform)
                .join(format!("{platform}_main.lumex"))
                .is_file());
            let target_source =
                fs::read_to_string(dir.join(platform).join(format!("{platform}_main.lumex")))
                    .unwrap();
            assert!(target_source.contains("import \"../main.lumex\""));
            assert!(!dir
                .join(platform)
                .join(format!("{platform}_target.toml"))
                .exists());
        }
        assert!(dir.join("web/index.html").is_file(), "web/index.html must exist");
        assert!(dir.join("web/manifest.json").is_file(), "web/manifest.json must exist");
        assert!(dir.join("harmonyos/module.json5").is_file(), "harmonyos/module.json5 must exist");
        assert!(dir.join("android/AndroidManifest.xml").is_file());
        assert!(dir.join("android/build.gradle").is_file());
        assert!(dir.join("ios/Info.plist").is_file());
        assert!(dir.join("windows/Package.appxmanifest").is_file());
        assert!(dir.join("macos/Info.plist").is_file());
        assert!(dir.join("linux/CMakeLists.txt").is_file());
        assert!(dir.join("harmonyos/AppScope/app.json5").is_file());
        assert!(dir.join("embedded/CMakeLists.txt").is_file());
        assert!(dir.join("embedded/platformio.ini").is_file());

        fs::remove_dir_all(dir).unwrap();
    }
}
