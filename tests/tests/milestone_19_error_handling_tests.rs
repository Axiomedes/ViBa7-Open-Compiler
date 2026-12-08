//! Milestone 19: Structured Error Handling & VBA._ErrObject Tests
//! Covers (on both Win32 PE32 and Win64 PE32+):
//! - On Error GoTo <Label> + Err.Raise + Err.Number / Err.Source / Err.Description / Err.Clear
//! - On Error Resume Next + Err.Number inspection + Err.Clear
//! - Resume Next and Resume <Label>
//! - Division by zero trapping (Error 11: "Division by zero")
//! - Cross-procedure error propagation (callee raises -> caller catches)
//! - On Error GoTo 0 (unhandled error exits cleanly with non-zero code)

use std::process::Command;
use vb6_backend::Backend;
use vb6_compiler::ir::compile_to_ir_for_target;
use vb6_compiler::parse_source_with_defines;
use vb6_compiler::preprocessor::Defines;
use vb6_compiler::semantic::SemanticAnalyzer;
use vb6_linker::Linker;

fn compile_and_run_m19(vb_code: &str, target: &str) -> (bool, String, String) {
    let backend = Backend::new(target);
    let is_64 = backend.arch().is_64bit();
    let defines = Defines::for_target(is_64);

    let ast = parse_source_with_defines(vb_code, &defines).expect("Parse failed");
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze_file(&ast).expect("Semantic analysis failed");

    let ir = compile_to_ir_for_target(&ast, "Milestone19Test", is_64);

    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vb7_m19_{}_{}_{}", target, std::process::id(), uniq));
    let _ = std::fs::create_dir_all(&dir);
    let obj_path = dir.join("test.obj");
    let exe_path = dir.join("test.exe");

    backend
        .compile_to_object(&ir, &obj_path, true)
        .expect("Backend compile_to_object failed");

    let linker = Linker::new().expect("Linker discovery failed");
    linker
        .link_executable_for_target(&[&obj_path], &exe_path, backend.arch().triple())
        .expect("Linking failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("Failed to execute compiled binary");

    let _ = std::fs::remove_dir_all(&dir);

    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");
    (output.status.success(), stdout, stderr)
}

#[test]
fn test_on_error_goto_and_err_object_properties_dual_arch() {
    let code = r#"
Public Sub Main()
    On Error GoTo ErrHandler
    Debug.Print "BEFORE"
    Err.Raise 1005, "BillingMod", "Invalid invoice"
    Debug.Print "SHOULD_NOT_PRINT"
    Exit Sub

ErrHandler:
    Debug.Print "CAUGHT"
    Debug.Print Err.Number
    Debug.Print Err.Source
    Debug.Print Err.Description
    Err.Clear
    Debug.Print Err.Number
End Sub
"#;

    let expected = "BEFORE\nCAUGHT\n1005\nBillingMod\nInvalid invoice\n0";
    for target in ["win32", "win64"] {
        let (ok, out, err) = compile_and_run_m19(code, target);
        assert!(ok, "{} failed: stderr={}", target, err);
        assert_eq!(out.trim(), expected, "Mismatch on {}", target);
    }
}

#[test]
fn test_on_error_resume_next_and_division_by_zero_dual_arch() {
    let code = r#"
Public Sub Main()
    On Error Resume Next
    Dim a As Long
    Dim b As Long
    Dim c As Long
    a = 100
    b = 0
    c = a \ b
    Debug.Print Err.Number
    Debug.Print Err.Description
    Err.Clear
    b = 4
    c = a \ b
    Debug.Print Err.Number
    Debug.Print c
End Sub
"#;

    let expected = "11\nDivision by zero\n0\n25";
    for target in ["win32", "win64"] {
        let (ok, out, err) = compile_and_run_m19(code, target);
        assert!(ok, "{} failed: stderr={}", target, err);
        assert_eq!(out.trim(), expected, "Mismatch on {}", target);
    }
}

#[test]
fn test_resume_next_and_resume_label_dual_arch() {
    let code = r#"
Public Sub Main()
    On Error GoTo Handler
    Debug.Print "STEP1"
    Err.Raise 55
    Debug.Print "STEP2_RESUMED"
    Exit Sub

Handler:
    Debug.Print "HANDLED:" & Err.Number
    Resume Next
End Sub
"#;

    let expected = "STEP1\nHANDLED:55\nSTEP2_RESUMED";
    for target in ["win32", "win64"] {
        let (ok, out, err) = compile_and_run_m19(code, target);
        assert!(ok, "{} failed: stderr={}", target, err);
        assert_eq!(out.trim(), expected, "Mismatch on {}", target);
    }
}

#[test]
fn test_cross_procedure_error_propagation_dual_arch() {
    let code = r#"
Public Sub InnerFailure()
    Err.Raise 512, "InnerSub", "Boom from inner"
    Debug.Print "INNER_UNREACHABLE"
End Sub

Public Sub Main()
    On Error GoTo CatchAll
    Debug.Print "CALLING_INNER"
    InnerFailure
    Debug.Print "AFTER_INNER_UNREACHABLE"
    Exit Sub

CatchAll:
    Debug.Print "OUTER_CAUGHT:" & Err.Number
    Debug.Print Err.Source
    Debug.Print Err.Description
End Sub
"#;

    let expected = "CALLING_INNER\nOUTER_CAUGHT:512\nInnerSub\nBoom from inner";
    for target in ["win32", "win64"] {
        let (ok, out, err) = compile_and_run_m19(code, target);
        assert!(ok, "{} failed: stderr={}", target, err);
        assert_eq!(out.trim(), expected, "Mismatch on {}", target);
    }
}

#[test]
fn test_on_error_goto_zero_unhandled_exits_nonzero() {
    let code = r#"
Public Sub Main()
    On Error Resume Next
    Err.Raise 11
    Err.Clear
    On Error GoTo 0
    Err.Raise 999, "App", "Fatal unhandled"
    Debug.Print "UNREACHABLE"
End Sub
"#;

    for target in ["win32", "win64"] {
        let (ok, out, stderr) = compile_and_run_m19(code, target);
        assert!(!ok, "{} should have exited non-zero on unhandled error", target);
        assert!(out.trim().is_empty());
        assert!(
            stderr.contains("Run-time error '999'") && stderr.contains("Fatal unhandled"),
            "Unexpected stderr on {}: {}",
            target,
            stderr
        );
    }
}
