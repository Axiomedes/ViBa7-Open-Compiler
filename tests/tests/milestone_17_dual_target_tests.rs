//! Milestone 17: Dual-Target Compilation (Win32 PE32 + Win64 PE32+) and TOOLCHAIN_SPEC CLI/JSON Tests.

use std::path::PathBuf;
use std::process::Command;
use vb6_backend::Backend;
use vb6_compiler::ir::compile_to_ir;
use vb6_compiler::parse_source;
use vb6_compiler::semantic::SemanticAnalyzer;
use vb6_linker::Linker;

fn compile_and_run_for_target(vb_code: &str, target: &str) -> (vb6_linker::PeInfo, String) {
    let ast = parse_source(vb_code).expect("Parse failed");
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze_file(&ast).expect("Semantic analysis failed");

    let ir = compile_to_ir(&ast, "DualTargetTest");
    let backend = Backend::new(target);

    let dir = std::env::temp_dir().join(format!("vb7_m17_{}_{}", target, std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let obj_path = dir.join("test.obj");
    let exe_path = dir.join("test.exe");

    backend
        .compile_to_object(&ir, &obj_path, true)
        .expect("Backend compile_to_object failed");

    let linker = Linker::new().expect("Linker discovery failed");
    let pe_info = linker
        .link_executable_for_target(&[&obj_path], &exe_path, backend.arch().triple())
        .expect("Linking failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("Failed to execute compiled binary");

    assert!(
        output.status.success(),
        "Compiled {} binary exited with failure: {:?}",
        target,
        output.status
    );

    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let _ = std::fs::remove_dir_all(&dir);
    (pe_info, stdout)
}

#[test]
fn test_dual_target_win32_and_win64_native_execution() {
    let code = r#"
Type Point2D
    X As Long
    Y As Long
End Type

Class Counter
    Private m_val As Long
    Public Sub Class_Initialize()
        m_val = 10
    End Sub
    Public Sub Add(ByVal delta As Long)
        m_val = m_val + delta
    End Sub
    Public Property Get Value() As Long
        Value = m_val
    End Property
End Class

Public Sub Main()
    Dim p As Point2D
    p.X = 3
    p.Y = 4

    Dim c As New Counter
    c.Add p.X * p.Y

    Dim s As String
    s = "ViBa7-" & "OK"
    Debug.Print s
    Debug.Print c.Value
End Sub
"#;

    // 1. Compile and run as Win32 (PE32 / i386)
    let (pe32, out32) = compile_and_run_for_target(code, "win32");
    assert_eq!(pe32.machine, 0x014C, "Expected IMAGE_FILE_MACHINE_I386 (0x014C)");
    assert_eq!(pe32.magic, 0x010B, "Expected PE32 Optional Header magic (0x010B)");
    assert_eq!(out32.trim(), "ViBa7-OK\n22");

    // 2. Compile and run as Win64 (PE32+ / AMD64)
    let (pe64, out64) = compile_and_run_for_target(code, "win64");
    assert_eq!(pe64.machine, 0x8664, "Expected IMAGE_FILE_MACHINE_AMD64 (0x8664)");
    assert_eq!(pe64.magic, 0x020B, "Expected PE32+ Optional Header magic (0x020B)");
    assert_eq!(out64.trim(), "ViBa7-OK\n22");
}

#[test]
fn test_vb7c_toolchain_spec_cli_and_json_protocol() {
    let cur_exe = std::env::current_exe().unwrap();
    let exe: PathBuf = cur_exe
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("vb7c.exe"))
        .expect("Could not locate target/debug/vb7c.exe");
    assert!(exe.exists(), "vb7c.exe not found at {}", exe.display());

    // 1. version --format json
    let ver_out = Command::new(&exe)
        .args(["version", "--format", "json"])
        .output()
        .expect("Failed to run vb7c version");
    assert!(ver_out.status.success());
    let ver_json: serde_json::Value =
        serde_json::from_slice(&ver_out.stdout).expect("Invalid JSON from vb7c version");
    assert_eq!(ver_json["name"], "vb7c");
    assert_eq!(ver_json["protocolVersion"], "1.0");
    assert_eq!(ver_json["supportedTargets"][0], "win32");
    assert_eq!(ver_json["supportedTargets"][1], "win64");

    // 2. check -p <file> --format json (valid + semantic error)
    let dir = std::env::temp_dir().join(format!("vb7_m17_cli_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let ok_bas = dir.join("ok.bas");
    std::fs::write(&ok_bas, "Public Sub Main()\n    Dim x As Long\n    x = 42\nEnd Sub\n").unwrap();

    let check_ok = Command::new(&exe)
        .args(["check", "-p", ok_bas.to_str().unwrap(), "-t", "win32", "-f", "json"])
        .output()
        .expect("Failed to run vb7c check");
    assert_eq!(check_ok.status.code(), Some(0));
    let check_ok_json: serde_json::Value =
        serde_json::from_slice(&check_ok.stdout).expect("Invalid JSON from vb7c check");
    assert_eq!(check_ok_json["status"], "success");
    assert_eq!(check_ok_json["target"], "win32");
    assert_eq!(check_ok_json["exitCode"], 0);

    let err_bas = dir.join("err.bas");
    std::fs::write(&err_bas, "Public Sub Main()\n    Dim x As Long\n    x = \"not_a_number\"\nEnd Sub\n").unwrap();

    let check_err = Command::new(&exe)
        .args(["check", "-p", err_bas.to_str().unwrap(), "-t", "win64", "-f", "json"])
        .output()
        .expect("Failed to run vb7c check error");
    assert_eq!(check_err.status.code(), Some(1));
    let check_err_json: serde_json::Value =
        serde_json::from_slice(&check_err.stdout).expect("Invalid JSON from vb7c check error");
    assert_eq!(check_err_json["status"], "error");
    assert_eq!(check_err_json["exitCode"], 1);
    assert!(!check_err_json["diagnostics"].as_array().unwrap().is_empty());

    // 3. build -p <file> -t win32 -o <out.exe> -f json
    let out_exe = dir.join("app32.exe");
    let build_out = Command::new(&exe)
        .args([
            "build",
            "-p",
            ok_bas.to_str().unwrap(),
            "-t",
            "win32",
            "-o",
            out_exe.to_str().unwrap(),
            "-f",
            "json",
        ])
        .output()
        .expect("Failed to run vb7c build");
    assert_eq!(build_out.status.code(), Some(0));
    let build_json: serde_json::Value =
        serde_json::from_slice(&build_out.stdout).expect("Invalid JSON from vb7c build");
    assert_eq!(build_json["status"], "success");
    assert_eq!(build_json["target"], "win32");
    assert!(out_exe.exists());
    let _ = std::fs::remove_dir_all(&dir);
}
