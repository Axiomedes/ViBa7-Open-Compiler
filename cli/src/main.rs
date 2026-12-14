//! Command Line Interface (CLI) for ViBa7 Dual-Target Compiler (`vb7c`).
//! Implements ViBa7 TOOLCHAIN_SPEC v1.0 (build, check, version, --format json)
//! alongside direct project/source invocation for standalone usage.

use clap::{Parser, Subcommand};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;
use vb6_backend::{Backend, EmitOptions, TargetArch};
use vb6_compiler::ir::compile_to_ir_for_target;
use vb6_compiler::parse_source_with_defines;
use vb6_compiler::preprocessor::Defines;
use vb6_compiler::semantic::SemanticAnalyzer;
use vb6_linker::{LinkMode, LinkOptions, Linker};
use vb6_project::VbProject;

const COMPILER_NAME: &str = "vb7c";
const COMPILER_VERSION: &str = "0.2.0";

#[derive(Parser, Debug)]
#[command(name = "vb7c")]
#[command(author = "ViBa7 / VB6 Open Compiler Contributors")]
#[command(version = COMPILER_VERSION)]
#[command(about = "ViBa7 Dual-Target Compiler (Win32 PE32 / Win64 PE32+) v0.2.0 [2026-12-14]\nTarget: ViBa7-x86 IDE & VB6 | License: GPL-3.0-or-later (https://github.com/Axiomedes/ViBa7-Open-Compiler)", long_about = None)]
struct Cli {
    #[command(subcommand)]
    subcommand: Option<Commands>,

    /// Direct input path when invoked without a subcommand (.vbp, .bas, .frm, .cls)
    #[arg(value_name = "INPUT")]
    input: Option<PathBuf>,

    /// Target architecture (win32, x86, win64, x64)
    #[arg(short = 't', long, default_value = "win64")]
    target: String,

    /// Output binary path
    #[arg(short = 'o', long = "out", alias = "output")]
    output: Option<PathBuf>,

    /// Output format (text, json)
    #[arg(short = 'f', long, default_value = "text")]
    format: String,

    /// PE mode (gui, console, dll, ocx)
    #[arg(short = 'm', long, default_value = "gui")]
    mode: String,

    /// Emit textual VB6 IR to console
    #[arg(long, default_value_t = false)]
    emit_ir: bool,

    /// Emit textual LLVM IR to console
    #[arg(long, default_value_t = false)]
    emit_llvm: bool,

    /// Optimization level (none, speed, size)
    #[arg(short = 'O', long, default_value = "none")]
    optimize: String,

    /// Build with release optimizations (legacy flag)
    #[arg(long, default_value_t = false)]
    release: bool,

    /// Build with debug symbols
    #[arg(short = 'g', long, default_value_t = false)]
    debug: bool,

    /// Conditional compilation defines (KEY=VALUE)
    #[arg(short = 'd', long = "define")]
    defines: Vec<String>,

    /// Enable verbose diagnostic output
    #[arg(short = 'v', long, default_value_t = false)]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Compile and link a project (.vbp) or source file into a native binary
    Build(BuildCheckArgs),
    /// Perform lexical, syntactic and semantic checks without emitting binaries
    Check(BuildCheckArgs),
    /// Print compiler version, supported targets, and toolchain status
    Version {
        #[arg(short = 'f', long, default_value = "text")]
        format: String,
    },
}

#[derive(Parser, Debug, Clone)]
struct BuildCheckArgs {
    /// Path to the VB6/ViBa7 project (.vbp) or source file (.bas, .frm, .cls)
    #[arg(short = 'p', long = "project", value_name = "PATH")]
    project: Option<PathBuf>,

    /// Positional input path if --project is not provided
    #[arg(value_name = "INPUT")]
    input: Option<PathBuf>,

    /// Target architecture (win32, x86, win64, x64)
    #[arg(short = 't', long, default_value = "win64")]
    target: String,

    /// Output binary path
    #[arg(short = 'o', long = "out", alias = "output")]
    output: Option<PathBuf>,

    /// Output format (text, json)
    #[arg(short = 'f', long, default_value = "text")]
    format: String,

    /// PE mode (gui, console, dll, ocx)
    #[arg(short = 'm', long, default_value = "gui")]
    mode: String,

    /// Emit textual VB6 IR to console
    #[arg(long, default_value_t = false)]
    emit_ir: bool,

    /// Emit textual LLVM IR to console
    #[arg(long, default_value_t = false)]
    emit_llvm: bool,

    /// Optimization level (none, speed, size)
    #[arg(short = 'O', long, default_value = "none")]
    optimize: String,

    /// Build with release optimizations
    #[arg(long, default_value_t = false)]
    release: bool,

    /// Build with debug symbols
    #[arg(short = 'g', long, default_value_t = false)]
    debug: bool,

    /// Conditional compilation defines (KEY=VALUE)
    #[arg(short = 'd', long = "define")]
    defines: Vec<String>,

    /// Enable verbose diagnostic output
    #[arg(short = 'v', long, default_value_t = false)]
    verbose: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CompilerInfoJson {
    name: &'static str,
    version: &'static str,
    architecture: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticJson {
    id: String,
    severity: &'static str,
    file: String,
    line: usize,
    column: usize,
    message: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatisticsJson {
    files_compiled: usize,
    total_lines: usize,
    code_size_bytes: usize,
    data_size_bytes: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ViBaCompilerOutput {
    protocol_version: &'static str,
    compiler: CompilerInfoJson,
    command: &'static str,
    target: &'static str,
    status: &'static str,
    exit_code: i32,
    duration_ms: u128,
    output_binary: Option<String>,
    output_pdb: Option<String>,
    diagnostics: Vec<DiagnosticJson>,
    statistics: StatisticsJson,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VersionJson {
    name: &'static str,
    version: &'static str,
    protocol_version: &'static str,
    supported_targets: Vec<&'static str>,
}

fn main() {
    let cli = Cli::parse();

    match cli.subcommand {
        Some(Commands::Version { format }) => {
            if format.eq_ignore_ascii_case("json") {
                let v = VersionJson {
                    name: COMPILER_NAME,
                    version: COMPILER_VERSION,
                    protocol_version: "1.0",
                    supported_targets: vec!["win32", "win64"],
                };
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                println!("{} v{} (ViBa7 Dual-Target Compiler: win32 / win64)", COMPILER_NAME, COMPILER_VERSION);
                println!("Protocol: TOOLCHAIN_SPEC 1.0");
                println!("Targets:  win32 (PE32 i386), win64 (PE32+ AMD64)");
            }
        }
        Some(Commands::Build(args)) => {
            let code = execute_command("build", &args);
            std::process::exit(code);
        }
        Some(Commands::Check(args)) => {
            let code = execute_command("check", &args);
            std::process::exit(code);
        }
        None => {
            if cli.input.is_none() {
                use clap::CommandFactory;
                let _ = Cli::command().print_help();
                println!();
                std::process::exit(3);
            }
            let args = BuildCheckArgs {
                project: None,
                input: cli.input,
                target: cli.target,
                output: cli.output,
                format: cli.format,
                mode: cli.mode,
                emit_ir: cli.emit_ir,
                emit_llvm: cli.emit_llvm,
                optimize: cli.optimize,
                release: cli.release,
                debug: cli.debug,
                defines: cli.defines,
                verbose: cli.verbose,
            };
            let code = execute_command("build", &args);
            std::process::exit(code);
        }
    }
}

fn execute_command(command_name: &'static str, args: &BuildCheckArgs) -> i32 {
    let start = Instant::now();
    let is_json = args.format.eq_ignore_ascii_case("json");

    let arch = match TargetArch::parse(&args.target) {
        Ok(a) => a,
        Err(err) => {
            return emit_failure(
                command_name,
                TargetArch::Win64,
                is_json,
                3,
                start.elapsed().as_millis(),
                vec![DiagnosticJson {
                    id: "VB7C_CLI_001".to_string(),
                    severity: "error",
                    file: String::new(),
                    line: 0,
                    column: 0,
                    message: err.to_string(),
                }],
                0,
                0,
            );
        }
    };

    let Some(input_path) = args.project.as_ref().or(args.input.as_ref()) else {
        return emit_failure(
            command_name,
            arch,
            is_json,
            3,
            start.elapsed().as_millis(),
            vec![DiagnosticJson {
                id: "VB7C_CLI_002".to_string(),
                severity: "error",
                file: String::new(),
                line: 0,
                column: 0,
                message: "Missing input project (.vbp) or source file.".to_string(),
            }],
            0,
            0,
        );
    };

    if !input_path.exists() {
        return emit_failure(
            command_name,
            arch,
            is_json,
            2,
            start.elapsed().as_millis(),
            vec![DiagnosticJson {
                id: "VB7C_IO_001".to_string(),
                severity: "error",
                file: input_path.display().to_string(),
                line: 0,
                column: 0,
                message: format!("Input file not found: {}", input_path.display()),
            }],
            0,
            0,
        );
    }

    let link_mode = match LinkMode::parse(&args.mode) {
        Ok(m) => m,
        Err(err) => {
            return emit_failure(
                command_name,
                arch,
                is_json,
                3,
                start.elapsed().as_millis(),
                vec![DiagnosticJson {
                    id: "VB7C_CLI_005".to_string(),
                    severity: "error",
                    file: String::new(),
                    line: 0,
                    column: 0,
                    message: err.to_string(),
                }],
                0,
                0,
            );
        }
    };

    let ext = input_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let output_exe = args.output.clone().unwrap_or_else(|| {
        let mut p = input_path.clone();
        p.set_extension(link_mode.default_extension());
        p
    });

    if !is_json {
        println!("{} v{} ({})", COMPILER_NAME, COMPILER_VERSION, arch.spec_name());
        println!("Source: {}", input_path.display());
        println!("Target: Windows {} ({})", arch.spec_name(), arch.triple());
    }

    let result = match ext.as_str() {
        "bas" | "frm" | "cls" | "ctl" => {
            compile_single_source_file(command_name, input_path, &output_exe, arch, link_mode, args, is_json)
        }
        "vbp" => compile_vbp_project(command_name, input_path, &output_exe, arch, link_mode, args, is_json),
        _ => Err((
            3,
            vec![DiagnosticJson {
                id: "VB7C_CLI_003".to_string(),
                severity: "error",
                file: input_path.display().to_string(),
                line: 0,
                column: 0,
                message: format!("Unrecognized file format: .{}", ext),
            }],
            0,
            0,
        )),
    };

    match result {
        Ok((files_compiled, total_lines, out_bin)) => {
            let duration_ms = start.elapsed().as_millis();
            let out_pdb = if args.debug {
                out_bin.as_ref().map(|p| {
                    let mut pdb = p.clone();
                    pdb.set_extension("pdb");
                    pdb.display().to_string()
                })
            } else {
                None
            };
            if is_json {
                let payload = ViBaCompilerOutput {
                    protocol_version: "1.0",
                    compiler: CompilerInfoJson {
                        name: COMPILER_NAME,
                        version: COMPILER_VERSION,
                        architecture: if arch.is_64bit() { "x64" } else { "x86" },
                    },
                    command: command_name,
                    target: arch.spec_name(),
                    status: "success",
                    exit_code: 0,
                    duration_ms,
                    output_binary: out_bin.map(|p| p.display().to_string()),
                    output_pdb: out_pdb,
                    diagnostics: Vec::new(),
                    statistics: StatisticsJson {
                        files_compiled,
                        total_lines,
                        code_size_bytes: 0,
                        data_size_bytes: 0,
                    },
                };
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
            }
            0
        }
        Err((exit_code, diagnostics, files_compiled, total_lines)) => emit_failure(
            command_name,
            arch,
            is_json,
            exit_code,
            start.elapsed().as_millis(),
            diagnostics,
            files_compiled,
            total_lines,
        ),
    }
}

fn emit_failure(
    command_name: &'static str,
    arch: TargetArch,
    is_json: bool,
    exit_code: i32,
    duration_ms: u128,
    diagnostics: Vec<DiagnosticJson>,
    files_compiled: usize,
    total_lines: usize,
) -> i32 {
    if is_json {
        let payload = ViBaCompilerOutput {
            protocol_version: "1.0",
            compiler: CompilerInfoJson {
                name: COMPILER_NAME,
                version: COMPILER_VERSION,
                architecture: if arch.is_64bit() { "x64" } else { "x86" },
            },
            command: command_name,
            target: arch.spec_name(),
            status: "error",
            exit_code,
            duration_ms,
            output_binary: None,
            output_pdb: None,
            diagnostics,
            statistics: StatisticsJson {
                files_compiled,
                total_lines,
                code_size_bytes: 0,
                data_size_bytes: 0,
            },
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    } else {
        for d in &diagnostics {
            if d.file.is_empty() {
                eprintln!("[{}] {}", d.id, d.message);
            } else {
                eprintln!("[{}] {}:{}:{}: {}", d.id, d.file, d.line, d.column, d.message);
            }
        }
    }
    exit_code
}

type CompileSuccess = (usize, usize, Option<PathBuf>);
type CompileErr = (i32, Vec<DiagnosticJson>, usize, usize);

fn compile_single_source_file(
    command_name: &str,
    source_path: &Path,
    output_exe: &Path,
    arch: TargetArch,
    link_mode: LinkMode,
    args: &BuildCheckArgs,
    is_json: bool,
) -> Result<CompileSuccess, CompileErr> {
    let module_name = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Module1");

    let content = std::fs::read_to_string(source_path).map_err(|e| {
        (
            2,
            vec![DiagnosticJson {
                id: "VB7C_IO_002".to_string(),
                severity: "error",
                file: source_path.display().to_string(),
                line: 0,
                column: 0,
                message: format!("Failed to read source file: {}", e),
            }],
            0,
            0,
        )
    })?;

    let total_lines = content.lines().count();
    let ext = source_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let (content, effective_module_name) = if ext == "cls" {
        let cls_mod = vb6_project::CLSLoader::parse(&content, source_path, Some(module_name.to_string()));
        let class_name = cls_mod.name.clone();
        (format!("Class {}\n{}\nEnd Class\n", class_name, cls_mod.code), class_name)
    } else if ext == "frm" {
        let form_mod = vb6_project::FRMParser::parse(&content, source_path);
        let desugared = vb6_project::FRMDesugarer::desugar(&form_mod);
        let form_name = form_mod.name.clone();
        let full_code = if !form_mod.code.to_ascii_lowercase().contains("sub main") {
            format!(
                "{}\nPublic Sub Main()\n    Set {} = New {}\n    {}.Show\n    vb6_do_events\nEnd Sub\n",
                desugared, form_name, form_name, form_name
            )
        } else {
            desugared
        };
        (full_code, form_name)
    } else if ext == "ctl" {
        let uc_mod = vb6_project::CTLLoader::parse(&content, source_path);
        let desugared = vb6_project::CTLDesugarer::desugar(&uc_mod);
        let uc_name = uc_mod.name.clone();
        let full_code = if !uc_mod.code.to_ascii_lowercase().contains("sub main") {
            format!(
                "{}\nPublic Sub Main()\n    Dim uc As New {}\n    uc.Show\nEnd Sub\n",
                desugared, uc_name
            )
        } else {
            desugared
        };
        (full_code, uc_name)
    } else {
        (content, module_name.to_string())
    };

    let mut defines = Defines::for_target(arch.is_64bit());
    for d in &args.defines {
        defines.apply_cli_define(d).map_err(|e| {
            (
                3,
                vec![DiagnosticJson {
                    id: "VB7C_CLI_004".to_string(),
                    severity: "error",
                    file: source_path.display().to_string(),
                    line: 0,
                    column: 0,
                    message: format!("Invalid --define '{}': {}", d, e),
                }],
                0,
                0,
            )
        })?;
    }

    let ast = parse_source_with_defines(&content, &defines).map_err(|e| {
        (
            1,
            vec![DiagnosticJson {
                id: "VB7C_SYN_001".to_string(),
                severity: "error",
                file: source_path.display().to_string(),
                line: 1,
                column: 1,
                message: format!("Parser error: {}", e),
            }],
            1,
            total_lines,
        )
    })?;

    let mut analyzer = SemanticAnalyzer::new();
    if let Err(errors) = analyzer.analyze_file(&ast) {
        let diags = errors
            .into_iter()
            .map(|err| DiagnosticJson {
                id: "VB7C_SEM_001".to_string(),
                severity: "error",
                file: source_path.display().to_string(),
                line: 1,
                column: 1,
                message: err.to_string(),
            })
            .collect();
        return Err((1, diags, 1, total_lines));
    }

    if command_name == "check" {
        return Ok((1, total_lines, None));
    }

    let ir = compile_to_ir_for_target(&ast, &effective_module_name, arch.is_64bit());
    if args.emit_ir && !is_json {
        let ir_text = vb6_compiler::ir::IrPrinter::print_module(&ir);
        println!("\n=== VB7 IR ===\n{}\n==============\n", ir_text);
    }

    let emit_opts = EmitOptions {
        emit_main_wrapper: !link_mode.is_library(),
        emit_dll_exports: link_mode.is_library(),
        emit_ocx_exports: link_mode == LinkMode::Ocx,
        debug: args.debug,
    };

    let backend = Backend::new(arch.spec_name());
    if args.emit_llvm && !is_json {
        let llvm_ir = backend.emit_llvm_ir_with_options(&ir, &emit_opts);
        println!("\n=== LLVM IR ===\n{}\n===============\n", llvm_ir);
    }

    let temp_dir = std::env::temp_dir();
    let temp_obj = temp_dir.join(format!("vb7_build_{}.obj", std::process::id()));

    backend
        .compile_to_object_with_options(&ir, &temp_obj, &emit_opts)
        .map_err(|e| {
            (
                10,
                vec![DiagnosticJson {
                    id: "VB7C_BE_001".to_string(),
                    severity: "error",
                    file: source_path.display().to_string(),
                    line: 0,
                    column: 0,
                    message: format!("Backend code generation failed: {}", e),
                }],
                1,
                total_lines,
            )
        })?;

    let linker = Linker::new().map_err(|e| {
        (
            10,
            vec![DiagnosticJson {
                id: "VB7C_LNK_001".to_string(),
                severity: "error",
                file: source_path.display().to_string(),
                line: 0,
                column: 0,
                message: format!("Linker discovery failed: {}", e),
            }],
            1,
            total_lines,
        )
    })?;

    let pdb_path = if args.debug {
        let mut p = output_exe.to_path_buf();
        p.set_extension("pdb");
        Some(p)
    } else {
        None
    };

    let link_opts = LinkOptions {
        mode: Some(link_mode),
        debug: args.debug,
        pdb_path: pdb_path.clone(),
    };

    let pe_info = linker
        .link_with_options(&[&temp_obj], output_exe, arch.triple(), &link_opts)
        .map_err(|e| {
            (
                10,
                vec![DiagnosticJson {
                    id: "VB7C_LNK_002".to_string(),
                    severity: "error",
                    file: source_path.display().to_string(),
                    line: 0,
                    column: 0,
                    message: format!("Linking failed: {}", e),
                }],
                1,
                total_lines,
            )
        })?;

    let _ = std::fs::remove_file(&temp_obj);

    if !is_json {
        println!("\n[SUCCESS] Built native Windows {} binary: {}", arch.spec_name(), output_exe.display());
        println!("  Machine:       0x{:04X}", pe_info.machine);
        println!("  Format:        0x{:04X} ({})", pe_info.magic, if pe_info.is_dll() { "DLL/OCX" } else { "EXE" });
        println!("  Subsystem:     {}", pe_info.subsystem);
        println!("  Sections:      {}", pe_info.section_count);
        println!("  Entry Point:   0x{:08X}", pe_info.entry_point);
        if let Some(ref pdb) = pdb_path {
            println!("  PDB Symbols:   {}", pdb.display());
        }
    }

    Ok((1, total_lines, Some(output_exe.to_path_buf())))
}

fn compile_vbp_project(
    command_name: &str,
    project_path: &Path,
    output_exe: &Path,
    arch: TargetArch,
    link_mode: LinkMode,
    args: &BuildCheckArgs,
    is_json: bool,
) -> Result<CompileSuccess, CompileErr> {
    let project = VbProject::load_from_file(project_path).map_err(|e| {
        (
            2,
            vec![DiagnosticJson {
                id: "VB7C_IO_003".to_string(),
                severity: "error",
                file: project_path.display().to_string(),
                line: 0,
                column: 0,
                message: format!("Failed to load project: {}", e),
            }],
            0,
            0,
        )
    })?;

    let mut defines = Defines::for_target(arch.is_64bit());
    for d in &args.defines {
        defines.apply_cli_define(d).map_err(|e| {
            (
                3,
                vec![DiagnosticJson {
                    id: "VB7C_CLI_004".to_string(),
                    severity: "error",
                    file: project_path.display().to_string(),
                    line: 0,
                    column: 0,
                    message: format!("Invalid --define '{}': {}", d, e),
                }],
                0,
                0,
            )
        })?;
    }

    let mut combined_declarations = Vec::new();
    let mut files_compiled = 0usize;
    let mut total_lines = 0usize;

    for m in &project.modules {
        files_compiled += 1;
        total_lines += m.code.lines().count();
        let mut ast = parse_source_with_defines(&m.code, &defines).map_err(|e| {
            (
                1,
                vec![DiagnosticJson {
                    id: "VB7C_SYN_002".to_string(),
                    severity: "error",
                    file: m.path.display().to_string(),
                    line: 1,
                    column: 1,
                    message: format!("Failed parsing {}: {}", m.name, e),
                }],
                files_compiled,
                total_lines,
            )
        })?;
        combined_declarations.append(&mut ast.declarations);
    }

    for c in &project.classes {
        files_compiled += 1;
        total_lines += c.code.lines().count();
        let wrapped_code = format!("Class {}\n{}\nEnd Class\n", c.name, c.code);
        let mut ast = parse_source_with_defines(&wrapped_code, &defines).map_err(|e| {
            (
                1,
                vec![DiagnosticJson {
                    id: "VB7C_SYN_003".to_string(),
                    severity: "error",
                    file: c.path.display().to_string(),
                    line: 1,
                    column: 1,
                    message: format!("Failed parsing class {}: {}", c.name, e),
                }],
                files_compiled,
                total_lines,
            )
        })?;
        combined_declarations.append(&mut ast.declarations);
    }

    for f in &project.forms {
        files_compiled += 1;
        total_lines += f.code.lines().count();
        let desugared = vb6_project::FRMDesugarer::desugar(f);
        let mut ast = parse_source_with_defines(&desugared, &defines).map_err(|e| {
            (
                1,
                vec![DiagnosticJson {
                    id: "VB7C_SYN_004".to_string(),
                    severity: "error",
                    file: f.path.display().to_string(),
                    line: 1,
                    column: 1,
                    message: format!("Failed parsing form {}: {}", f.name, e),
                }],
                files_compiled,
                total_lines,
            )
        })?;
        combined_declarations.append(&mut ast.declarations);
    }

    for uc in &project.user_controls {
        files_compiled += 1;
        total_lines += uc.code.lines().count();
        let desugared = vb6_project::CTLDesugarer::desugar(uc);
        let mut ast = parse_source_with_defines(&desugared, &defines).map_err(|e| {
            (
                1,
                vec![DiagnosticJson {
                    id: "VB7C_SYN_005".to_string(),
                    severity: "error",
                    file: uc.path.display().to_string(),
                    line: 1,
                    column: 1,
                    message: format!("Failed parsing user control {}: {}", uc.name, e),
                }],
                files_compiled,
                total_lines,
            )
        })?;
        combined_declarations.append(&mut ast.declarations);
    }

    let has_main = combined_declarations.iter().any(|d| match d {
        vb6_compiler::ast::Declaration::Function(f) => f.name.eq_ignore_ascii_case("Main"),
        _ => false,
    });

    if !has_main {
        let startup_form = if !project.settings.startup.is_empty()
            && !project.settings.startup.eq_ignore_ascii_case("Sub Main")
        {
            project.settings.startup.clone()
        } else if let Some(first_form) = project.forms.first() {
            first_form.name.clone()
        } else {
            String::new()
        };

        if !startup_form.is_empty() {
            let startup_code = format!(
                "Public Sub Main()\n    Set {} = New {}\n    {}.Show\n    vb6_do_events\nEnd Sub\n",
                startup_form, startup_form, startup_form
            );
            let mut ast = parse_source_with_defines(&startup_code, &defines).map_err(|e| {
                (
                    10,
                    vec![DiagnosticJson {
                        id: "VB7C_ICE_001".to_string(),
                        severity: "error",
                        file: project_path.display().to_string(),
                        line: 0,
                        column: 0,
                        message: format!("Failed generating startup wrapper: {}", e),
                    }],
                    files_compiled,
                    total_lines,
                )
            })?;
            combined_declarations.append(&mut ast.declarations);
        }
    }

    if combined_declarations.is_empty() {
        return Err((
            2,
            vec![DiagnosticJson {
                id: "VB7C_IO_004".to_string(),
                severity: "error",
                file: project_path.display().to_string(),
                line: 0,
                column: 0,
                message: "No modules, classes, or forms found in project.".to_string(),
            }],
            0,
            0,
        ));
    }

    let combined_ast = vb6_compiler::ast::SourceFile {
        declarations: combined_declarations,
    };

    let mut analyzer = SemanticAnalyzer::new();
    if let Err(errors) = analyzer.analyze_file(&combined_ast) {
        let diags = errors
            .into_iter()
            .map(|err| DiagnosticJson {
                id: "VB7C_SEM_002".to_string(),
                severity: "error",
                file: project_path.display().to_string(),
                line: 1,
                column: 1,
                message: err.to_string(),
            })
            .collect();
        return Err((1, diags, files_compiled, total_lines));
    }

    if command_name == "check" {
        return Ok((files_compiled, total_lines, None));
    }

    let ir = compile_to_ir_for_target(&combined_ast, &project.settings.name, arch.is_64bit());
    if args.emit_ir && !is_json {
        let ir_text = vb6_compiler::ir::IrPrinter::print_module(&ir);
        println!("\n=== VB7 IR ===\n{}\n==============\n", ir_text);
    }

    let emit_opts = EmitOptions {
        emit_main_wrapper: !link_mode.is_library(),
        emit_dll_exports: link_mode.is_library(),
        emit_ocx_exports: link_mode == LinkMode::Ocx,
        debug: args.debug,
    };

    let backend = Backend::new(arch.spec_name());
    if args.emit_llvm && !is_json {
        let llvm_ir = backend.emit_llvm_ir_with_options(&ir, &emit_opts);
        println!("\n=== LLVM IR ===\n{}\n===============\n", llvm_ir);
    }

    let temp_dir = std::env::temp_dir();
    let temp_obj = temp_dir.join(format!("vb7_proj_{}.obj", std::process::id()));

    backend
        .compile_to_object_with_options(&ir, &temp_obj, &emit_opts)
        .map_err(|e| {
            (
                10,
                vec![DiagnosticJson {
                    id: "VB7C_BE_002".to_string(),
                    severity: "error",
                    file: project_path.display().to_string(),
                    line: 0,
                    column: 0,
                    message: format!("Backend failed: {}", e),
                }],
                files_compiled,
                total_lines,
            )
        })?;

    let linker = Linker::new().map_err(|e| {
        (
            10,
            vec![DiagnosticJson {
                id: "VB7C_LNK_003".to_string(),
                severity: "error",
                file: project_path.display().to_string(),
                line: 0,
                column: 0,
                message: format!("Linker error: {}", e),
            }],
            files_compiled,
            total_lines,
        )
    })?;

    let pdb_path = if args.debug {
        let mut p = output_exe.to_path_buf();
        p.set_extension("pdb");
        Some(p)
    } else {
        None
    };

    let link_opts = LinkOptions {
        mode: Some(link_mode),
        debug: args.debug,
        pdb_path: pdb_path.clone(),
    };

    let pe_info = linker
        .link_with_options(&[&temp_obj], output_exe, arch.triple(), &link_opts)
        .map_err(|e| {
            (
                10,
                vec![DiagnosticJson {
                    id: "VB7C_LNK_004".to_string(),
                    severity: "error",
                    file: project_path.display().to_string(),
                    line: 0,
                    column: 0,
                    message: format!("Linker failed: {}", e),
                }],
                files_compiled,
                total_lines,
            )
        })?;

    let _ = std::fs::remove_file(&temp_obj);

    if !is_json {
        println!("\n[SUCCESS] Project successfully compiled ({}): {}", arch.spec_name(), output_exe.display());
        println!("  Machine:       0x{:04X}", pe_info.machine);
        println!("  Format:        0x{:04X} ({})", pe_info.magic, if pe_info.is_dll() { "DLL/OCX" } else { "EXE" });
        println!("  Subsystem:     {}", pe_info.subsystem);
        println!("  Sections:      {}", pe_info.section_count);
        if let Some(ref pdb) = pdb_path {
            println!("  PDB Symbols:   {}", pdb.display());
        }
    }

    Ok((files_compiled, total_lines, Some(output_exe.to_path_buf())))
}
