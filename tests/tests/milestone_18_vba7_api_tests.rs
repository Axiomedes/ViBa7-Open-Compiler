//! Milestone 18: VBA7 / ViBa7 Extensions & Win32/Win64 API Tests
//! Covers:
//! - Conditional compilation preprocessor (#If Win64 / Win32 / VBA7 / ViBa, #ElseIf, #Else, #Const, --define)
//! - LongPtr (32-bit on win32, 64-bit on win64) & LongLong (^ suffix, 64-bit on both)
//! - Declare [PtrSafe] Sub/Function ... Lib ... [Alias ...] (ByVal & ByRef UDTs/strings/scalars)
//! - AddressOf & native Win32/Win64 callbacks (EnumWindows with x86_stdcallcc thunk on win32 & fastcall on win64)

use std::path::PathBuf;
use std::process::Command;
use vb6_backend::Backend;
use vb6_compiler::ir::compile_to_ir_for_target;
use vb6_compiler::parse_source_with_defines;
use vb6_compiler::preprocessor::Defines;
use vb6_compiler::semantic::SemanticAnalyzer;
use vb6_linker::Linker;

fn compile_and_run_m18(vb_code: &str, target: &str, extra_defines: &[&str]) -> String {
    let backend = Backend::new(target);
    let is_64 = backend.arch().is_64bit();

    let mut defines = Defines::for_target(is_64);
    for d in extra_defines {
        defines.apply_cli_define(d).expect("Invalid CLI define");
    }

    let ast = parse_source_with_defines(vb_code, &defines).expect("Preprocess/Parse failed");
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze_file(&ast).expect("Semantic analysis failed");

    let ir = compile_to_ir_for_target(&ast, "Milestone18Test", is_64);

    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vb7_m18_{}_{}_{}", target, std::process::id(), uniq));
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

    assert!(
        output.status.success(),
        "Compiled {} binary exited with failure: {:?}",
        target,
        output.status
    );

    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

#[test]
fn test_preprocessor_conditional_compilation_win32_and_win64() {
    let code = r#"
#Const FEATURE_LEVEL = 2

Public Sub Main()
    #If Win64 Then
        Debug.Print "ARCH=64"
    #Else
        Debug.Print "ARCH=32"
    #End If

    #If VBA7 And ViBa Then
        Debug.Print "VIBA_VBA7=YES"
    #End If

    #If FEATURE_LEVEL = 2 And CUSTOM_MODE = 1 Then
        Debug.Print "CUSTOM=ON"
    #Else
        Debug.Print "CUSTOM=OFF"
    #End If
End Sub
"#;

    let out32 = compile_and_run_m18(code, "win32", &["CUSTOM_MODE=1"]);
    assert_eq!(out32.trim(), "ARCH=32\nVIBA_VBA7=YES\nCUSTOM=ON");

    let out64 = compile_and_run_m18(code, "win64", &[]);
    assert_eq!(out64.trim(), "ARCH=64\nVIBA_VBA7=YES\nCUSTOM=OFF");
}

#[test]
fn test_longlong_and_longptr_dual_arch() {
    let code = r#"
Public Sub Main()
    Dim big1 As LongLong
    Dim big2 As LongLong
    big1 = 5000000000^
    big2 = 1234567890^
    Debug.Print big1 + big2

    Dim ptrVal As LongPtr
    ptrVal = CLngPtr(4096)
    Debug.Print ptrVal
End Sub
"#;

    let out32 = compile_and_run_m18(code, "win32", &[]);
    assert_eq!(out32.trim(), "6234567890\n4096");

    let out64 = compile_and_run_m18(code, "win64", &[]);
    assert_eq!(out64.trim(), "6234567890\n4096");
}

#[test]
fn test_declare_ptrsafe_win32_and_win64_api_calls() {
    let code = r#"
Type SYSTEMTIME
    wYear As Integer
    wMonth As Integer
    wDayOfWeek As Integer
    wDay As Integer
    wHour As Integer
    wMinute As Integer
    wSecond As Integer
    wMilliseconds As Integer
End Type

Declare PtrSafe Function GetCurrentProcessId Lib "kernel32" () As Long
Declare PtrSafe Function MulDiv Lib "kernel32" (ByVal nNumber As Long, ByVal nNumerator As Long, ByVal nDenominator As Long) As Long
Declare PtrSafe Function StrLenApi Lib "kernel32" Alias "lstrlenA" (ByVal lpString As String) As Long
Declare PtrSafe Function GetModuleHandleA Lib "kernel32" (ByVal lpModuleName As LongPtr) As LongPtr
Declare PtrSafe Sub GetSystemTime Lib "kernel32" (ByRef lpSystemTime As SYSTEMTIME)

Public Sub Main()
    Dim pid As Long
    pid = GetCurrentProcessId()
    If pid > 0 Then
        Debug.Print "PID_OK"
    End If

    Dim res As Long
    res = MulDiv(10, 20, 5)
    Debug.Print res

    Dim slen As Long
    slen = StrLenApi("ViBa7Compiler")
    Debug.Print slen

    Dim hMod As LongPtr
    hMod = GetModuleHandleA(0)
    If hMod <> 0 Then
        Debug.Print "HMOD_OK"
    End If

    Dim st As SYSTEMTIME
    GetSystemTime st
    If st.wYear >= 2020 Then
        Debug.Print "YEAR_OK"
    End If
End Sub
"#;

    let expected = "PID_OK\n40\n13\nHMOD_OK\nYEAR_OK";

    let out32 = compile_and_run_m18(code, "win32", &[]);
    assert_eq!(out32.trim(), expected);

    let out64 = compile_and_run_m18(code, "win64", &[]);
    assert_eq!(out64.trim(), expected);
}

#[test]
fn test_addressof_native_win32_and_win64_callback() {
    let code = r#"
Declare PtrSafe Function EnumWindows Lib "user32" (ByVal lpEnumFunc As LongPtr, ByVal lParam As LongPtr) As Long

Public gCallbackParam As LongPtr
Public gCallbackHits As Long

Public Function MyEnumProc(ByVal hwnd As LongPtr, ByVal lParam As LongPtr) As Long
    gCallbackHits = gCallbackHits + 1
    gCallbackParam = lParam
    MyEnumProc = 0
End Function

Public Sub Main()
    gCallbackHits = 0
    gCallbackParam = 0
    Dim fnPtr As LongPtr
    fnPtr = AddressOf MyEnumProc
    If fnPtr <> 0 Then
        Debug.Print "PTR_OK"
    End If
    Dim r As Long
    r = EnumWindows(fnPtr, 777)
    Debug.Print gCallbackHits
    Debug.Print gCallbackParam
End Sub
"#;

    let out32 = compile_and_run_m18(code, "win32", &[]);
    assert_eq!(out32.trim(), "PTR_OK\n1\n777");

    let out64 = compile_and_run_m18(code, "win64", &[]);
    assert_eq!(out64.trim(), "PTR_OK\n1\n777");
}

#[test]
fn test_cli_define_flag_end_to_end() {
    let cur_exe = std::env::current_exe().unwrap();
    let vb7c: PathBuf = cur_exe
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("vb7c.exe"))
        .expect("Could not locate target/debug/vb7c.exe");
    assert!(vb7c.exists(), "vb7c.exe not found at {}", vb7c.display());

    let dir = std::env::temp_dir().join(format!("vb7_m18_cli_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("def_test.bas");
    let exe = dir.join("def_test.exe");

    std::fs::write(
        &src,
        "#If MY_FLAG = 1 Then\nPublic Sub Main()\n    Debug.Print \"FLAG_OK\"\nEnd Sub\n#End If\n",
    )
    .unwrap();

    let build_out = Command::new(&vb7c)
        .args([
            "build",
            "-p",
            src.to_str().unwrap(),
            "-t",
            "win64",
            "-o",
            exe.to_str().unwrap(),
            "-d",
            "MY_FLAG=1",
            "-f",
            "json",
        ])
        .output()
        .expect("Failed to run vb7c build with --define");

    assert_eq!(build_out.status.code(), Some(0));
    let run_out = Command::new(&exe).output().expect("Failed to run compiled exe");
    assert!(run_out.status.success());
    assert_eq!(String::from_utf8_lossy(&run_out.stdout).trim(), "FLAG_OK");

    let _ = std::fs::remove_dir_all(&dir);
}
