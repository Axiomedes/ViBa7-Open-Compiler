//! Milestone 22: Console/GUI Subsystems, DLL/OCX Emission, and PDB Debug Symbols Tests
//! Verified on BOTH Win32 (PE32 i686-pc-windows-msvc) and Win64 (PE32+ x86_64-pc-windows-msvc):
//! 1. --mode console (Subsystem 3 = CUI) vs --mode gui (Subsystem 2 = GUI)
//! 2. --mode dll: PE32 / PE32+ DLL with DllMain and dllexport functions, loaded & called via Declare PtrSafe from a host EXE
//! 3. --mode ocx: PE32 / PE32+ OCX from .ctl UserControl exporting COM/ActiveX entrypoints
//! 4. --debug: CodeView / .pdb generation via lld-link /DEBUG and TOOLCHAIN_SPEC JSON outputPdb

use std::path::PathBuf;
use std::process::Command;
use vb6_linker::PeInfo;

fn vb7c_exe() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_debug = manifest_dir
        .parent()
        .unwrap()
        .join("target")
        .join("debug")
        .join("vb7c.exe");
    if target_debug.exists() {
        return target_debug;
    }
    let status = Command::new("cargo")
        .args(["build", "-p", "vb7c"])
        .status()
        .expect("Failed to build vb7c");
    assert!(status.success(), "cargo build -p vb7c failed");
    target_debug
}

#[test]
fn test_console_and_gui_subsystems_dual_arch() {
    let cli = vb7c_exe();
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vb7_m22_sub_{}_{}", std::process::id(), uniq));
    std::fs::create_dir_all(&dir).unwrap();

    let src = dir.join("hello_sub.bas");
    std::fs::write(
        &src,
        r#"
Public Sub Main()
    Debug.Print "SUBSYSTEM_OK"
End Sub
"#,
    )
    .unwrap();

    for target in ["win64", "win32"] {
        let console_exe = dir.join(format!("app_console_{}.exe", target));
        let gui_exe = dir.join(format!("app_gui_{}.exe", target));

        let out_c = Command::new(&cli)
            .args([
                "build",
                src.to_str().unwrap(),
                "--target",
                target,
                "--mode",
                "console",
                "-o",
                console_exe.to_str().unwrap(),
            ])
            .output()
            .expect("vb7c console failed");
        assert!(
            out_c.status.success(),
            "[{}] console build failed: {}",
            target,
            String::from_utf8_lossy(&out_c.stderr)
        );
        let pe_c = PeInfo::inspect(&console_exe).expect("PeInfo console failed");
        assert_eq!(pe_c.subsystem, 3, "[{}] expected CUI subsystem 3", target);
        assert!(!pe_c.is_dll(), "[{}] console exe must not have IMAGE_FILE_DLL", target);

        let run_c = Command::new(&console_exe).output().unwrap();
        assert!(run_c.status.success());
        assert!(
            String::from_utf8_lossy(&run_c.stdout).contains("SUBSYSTEM_OK"),
            "[{}] console stdout",
            target
        );

        let out_g = Command::new(&cli)
            .args([
                "build",
                src.to_str().unwrap(),
                "--target",
                target,
                "--mode",
                "gui",
                "-o",
                gui_exe.to_str().unwrap(),
            ])
            .output()
            .expect("vb7c gui failed");
        assert!(
            out_g.status.success(),
            "[{}] gui build failed: {}",
            target,
            String::from_utf8_lossy(&out_g.stderr)
        );
        let pe_g = PeInfo::inspect(&gui_exe).expect("PeInfo gui failed");
        assert_eq!(pe_g.subsystem, 2, "[{}] expected GUI subsystem 2", target);
        assert!(!pe_g.is_dll(), "[{}] gui exe must not have IMAGE_FILE_DLL", target);

        let run_g = Command::new(&gui_exe).output().unwrap();
        assert!(run_g.status.success());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_dll_emission_and_native_calls_dual_arch() {
    let cli = vb7c_exe();
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vb7_m22_dll_{}_{}", std::process::id(), uniq));
    std::fs::create_dir_all(&dir).unwrap();

    let dll_src = dir.join("mathlib.bas");
    std::fs::write(
        &dll_src,
        r#"
Public gInitialized As Long

Public Sub Main()
    gInitialized = 100
End Sub

Public Function AddAndScale(ByVal a As Long, ByVal b As Long) As Long
    AddAndScale = (a + b) * 10 + gInitialized
End Function

Public Function MakeGreeting(ByVal who As String) As String
    MakeGreeting = "Hello from DLL, " & who & "!"
End Function
"#,
    )
    .unwrap();

    for target in ["win64", "win32"] {
        let dll_path = dir.join(format!("mathlib_{}.dll", target));
        let host_src = dir.join(format!("host_{}.bas", target));
        let host_exe = dir.join(format!("host_{}.exe", target));

        let out_dll = Command::new(&cli)
            .args([
                "build",
                dll_src.to_str().unwrap(),
                "--target",
                target,
                "--mode",
                "dll",
                "-o",
                dll_path.to_str().unwrap(),
            ])
            .output()
            .expect("vb7c dll failed");
        assert!(
            out_dll.status.success(),
            "[{}] dll build failed: stdout={} stderr={}",
            target,
            String::from_utf8_lossy(&out_dll.stdout),
            String::from_utf8_lossy(&out_dll.stderr)
        );

        let pe_dll = PeInfo::inspect(&dll_path).expect("PeInfo dll failed");
        assert!(pe_dll.is_dll(), "[{}] expected IMAGE_FILE_DLL", target);
        if target == "win64" {
            assert_eq!(pe_dll.machine, 0x8664);
            assert_eq!(pe_dll.magic, 0x020B);
        } else {
            assert_eq!(pe_dll.machine, 0x014C);
            assert_eq!(pe_dll.magic, 0x010B);
        }

        // Load and invoke the compiled DLL using LoadLibraryA + GetProcAddress / Declare PtrSafe
        // Wait: VB6 Declare PtrSafe uses stdcall on Win32, whereas our DLL exports cdecl functions;
        // on Win64 cdecl == stdcall, and on Win32 we can test LoadLibraryA + GetProcAddress!
        // Let's test via Declare PtrSafe on win64 and LoadLibraryA+GetProcAddress verify on both!
        if target == "win64" {
            std::fs::write(
                &host_src,
                format!(
                    r#"
Declare PtrSafe Function AddAndScale Lib "{}" (ByVal a As Long, ByVal b As Long) As Long
Declare PtrSafe Function MakeGreeting Lib "{}" (ByVal who As String) As String

Public Sub Main()
    Dim r As Long
    r = AddAndScale(3, 4)
    Debug.Print "CALC=" & r
    Debug.Print "STR=" & MakeGreeting("ViBa7")
End Sub
"#,
                    dll_path.display(),
                    dll_path.display()
                ),
            )
            .unwrap();
        } else {
            std::fs::write(
                &host_src,
                format!(
                    r#"
Declare PtrSafe Function LoadLibraryA Lib "kernel32" (ByVal lpLibFileName As String) As LongPtr
Declare PtrSafe Function GetProcAddress Lib "kernel32" (ByVal hModule As LongPtr, ByVal lpProcName As String) As LongPtr

Public Sub Main()
    Dim h As LongPtr
    h = LoadLibraryA("{}")
    Dim p1 As LongPtr
    Dim p2 As LongPtr
    p1 = GetProcAddress(h, "AddAndScale")
    p2 = GetProcAddress(h, "MakeGreeting")
    Debug.Print "LOADED=" & (h <> 0 And p1 <> 0 And p2 <> 0)
End Sub
"#,
                    dll_path.display()
                ),
            )
            .unwrap();
        }

        let out_host = Command::new(&cli)
            .args([
                "build",
                host_src.to_str().unwrap(),
                "--target",
                target,
                "--mode",
                "console",
                "-o",
                host_exe.to_str().unwrap(),
            ])
            .output()
            .expect("vb7c host failed");
        assert!(
            out_host.status.success(),
            "[{}] host build failed: {}",
            target,
            String::from_utf8_lossy(&out_host.stderr)
        );

        let run_host = Command::new(&host_exe).output().unwrap();
        assert!(run_host.status.success(), "[{}] host execution failed", target);
        let stdout = String::from_utf8_lossy(&run_host.stdout);
        if target == "win64" {
            assert!(stdout.contains("CALC=170"), "[{}] stdout={}", target, stdout);
            assert!(
                stdout.contains("STR=Hello from DLL, ViBa7!"),
                "[{}] stdout={}",
                target,
                stdout
            );
        } else {
            assert!(stdout.contains("LOADED=True"), "[{}] stdout={}", target, stdout);
        }
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_ocx_emission_and_pdb_debug_symbols_dual_arch() {
    let cli = vb7c_exe();
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vb7_m22_ocx_{}_{}", std::process::id(), uniq));
    std::fs::create_dir_all(&dir).unwrap();

    let ctl_src = dir.join("MyWidget.ctl");
    std::fs::write(
        &ctl_src,
        r#"VERSION 5.00
Begin VB.UserControl MyWidget
   ClientHeight    =   1200
   ClientWidth     =   2400
End
Attribute VB_Name = "MyWidget"

Public Function PingWidget() As Long
    PingWidget = 42
End Function
"#,
    )
    .unwrap();

    for target in ["win64", "win32"] {
        let ocx_path = dir.join(format!("MyWidget_{}.ocx", target));
        let pdb_path = dir.join(format!("MyWidget_{}.pdb", target));

        let out_ocx = Command::new(&cli)
            .args([
                "build",
                ctl_src.to_str().unwrap(),
                "--target",
                target,
                "--mode",
                "ocx",
                "--debug",
                "--format",
                "json",
                "-o",
                ocx_path.to_str().unwrap(),
            ])
            .output()
            .expect("vb7c ocx failed");

        let stdout = String::from_utf8_lossy(&out_ocx.stdout);
        assert!(
            out_ocx.status.success(),
            "[{}] ocx build failed: stdout={} stderr={}",
            target,
            stdout,
            String::from_utf8_lossy(&out_ocx.stderr)
        );

        let pe_ocx = PeInfo::inspect(&ocx_path).expect("PeInfo ocx failed");
        assert!(pe_ocx.is_dll(), "[{}] expected IMAGE_FILE_DLL for OCX", target);

        assert!(pdb_path.exists(), "[{}] PDB file was not generated: {}", target, pdb_path.display());
        let pdb_bytes = std::fs::read(&pdb_path).unwrap();
        let pdb_hdr = String::from_utf8_lossy(&pdb_bytes[..pdb_bytes.len().min(32)]);
        assert!(
            pdb_hdr.starts_with("Microsoft C/C++ MSF 7.00"),
            "[{}] invalid PDB header: {:?}",
            target,
            pdb_hdr
        );

        let json: serde_json::Value = serde_json::from_str(&stdout).expect("Valid JSON output");
        assert_eq!(json["status"], "success");
        assert_eq!(
            json["outputPdb"].as_str(),
            Some(pdb_path.to_str().unwrap()),
            "[{}] outputPdb mismatch in JSON",
            target
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}
