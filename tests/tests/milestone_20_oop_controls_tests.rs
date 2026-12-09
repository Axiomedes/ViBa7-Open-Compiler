//! Milestone 20: Advanced OOP, Collections, Events & UserControls Tests
//! Covers (on both Win32 PE32 and Win64 PE32+):
//! - VBA.Collection (Add, Item, Count, Remove, Key lookup, default member indexing)
//! - For Each ... In ... over static/dynamic arrays and Collections (including Exit For)
//! - Event, RaiseEvent, WithEvents (module-level and class-level event sinks)
//! - UserControl (.ctl) desugaring with PropertyBag, InitProperties, ReadProperties, WriteProperties, Resize, Terminate

use std::path::Path;
use std::process::Command;
use vb6_backend::Backend;
use vb6_compiler::ir::compile_to_ir_for_target;
use vb6_compiler::parse_source_with_defines;
use vb6_compiler::preprocessor::Defines;
use vb6_compiler::semantic::SemanticAnalyzer;
use vb6_linker::Linker;
use vb6_project::{CTLDesugarer, CTLLoader};

fn compile_and_run_m20(vb_code: &str, target: &str) -> (bool, String, String) {
    let backend = Backend::new(target);
    let is_64 = backend.arch().is_64bit();
    let defines = Defines::for_target(is_64);

    let ast = parse_source_with_defines(vb_code, &defines).expect("Parse failed");
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze_file(&ast).expect("Semantic analysis failed");

    let ir = compile_to_ir_for_target(&ast, "Milestone20Test", is_64);

    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vb7_m20_{}_{}_{}", target, std::process::id(), uniq));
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
fn test_collection_add_item_count_remove_dual_arch() {
    let code = r#"
Public Sub Main()
    Dim col As New Collection
    col.Add "Alpha", "a"
    col.Add "Beta", "b"
    col.Add 42, "num"
    Debug.Print "COUNT1=" & col.Count
    Debug.Print "I1=" & col.Item(1)
    Debug.Print "KEYB=" & col("b")
    Debug.Print "NUM=" & CLng(col("num"))
    col.Remove "a"
    Debug.Print "COUNT2=" & col.Count
    Debug.Print "AFTER1=" & col(1)
End Sub
"#;

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m20(code, target);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("COUNT1=3"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("I1=Alpha"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("KEYB=Beta"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("NUM=42"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("COUNT2=2"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("AFTER1=Beta"), "[{}] stdout={}", target, stdout);
    }
}

#[test]
fn test_for_each_arrays_and_collection_dual_arch() {
    let code = r#"
Public Sub Main()
    Dim nums(2) As Long
    nums(0) = 10
    nums(1) = 20
    nums(2) = 30

    Dim sum As Long
    Dim n As Variant
    For Each n In nums
        sum = sum + CLng(n)
    Next n
    Debug.Print "ARRSUM=" & sum

    Dim col As New Collection
    col.Add "First"
    col.Add "Second"
    col.Add "Third"
    Dim item As Variant
    For Each item In col
        Debug.Print "C=" & item
        If item = "Second" Then Exit For
    Next item
End Sub
"#;

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m20(code, target);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("ARRSUM=60"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("C=First"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("C=Second"), "[{}] stdout={}", target, stdout);
        assert!(!stdout.contains("C=Third"), "[{}] should Exit For early, stdout={}", target, stdout);
    }
}

#[test]
fn test_events_raiseevent_withevents_dual_arch() {
    let code = r#"
Class Counter
    Public Event Changed(ByVal NewValue As Long, ByVal Label As String)
    Private m_val As Long

    Public Sub Increment(ByVal StepVal As Long)
        m_val = m_val + StepVal
        RaiseEvent Changed(m_val, "step")
    End Sub
End Class

Class Observer
    Private WithEvents m_counter As Counter
    Public TotalSeen As Long

    Public Sub Attach(ByVal c As Counter)
        Set m_counter = c
    End Sub

    Private Sub m_counter_Changed(ByVal NewValue As Long, ByVal Label As String)
        TotalSeen = TotalSeen + NewValue
        Debug.Print "CLS_EV=" & NewValue & ":" & Label
    End Sub
End Class

Private WithEvents g_counter As Counter

Private Sub g_counter_Changed(ByVal NewValue As Long, ByVal Label As String)
    Debug.Print "MOD_EV=" & NewValue & ":" & Label
End Sub

Public Sub Main()
    Set g_counter = New Counter
    g_counter.Increment 5
    g_counter.Increment 7

    Dim c2 As New Counter
    Dim obs As New Observer
    obs.Attach c2
    c2.Increment 10
    c2.Increment 20
    Debug.Print "OBS_TOTAL=" & obs.TotalSeen
End Sub
"#;

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m20(code, target);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("MOD_EV=5:step"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("MOD_EV=12:step"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("CLS_EV=10:step"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("CLS_EV=30:step"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("OBS_TOTAL=40"), "[{}] stdout={}", target, stdout);
    }
}

#[test]
fn test_usercontrol_ctl_desugar_and_propertybag_dual_arch() {
    let ctl_source = r#"VERSION 5.00
Begin VB.UserControl MyMeter
   ClientHeight    =   1200
   ClientLeft      =   0
   ClientTop       =   0
   ClientWidth     =   2400
   Begin VB.Label lblStatus
      Caption         =   "Ready"
   End
End
Attribute VB_Name = "MyMeter"
Option Explicit

Private m_Value As Long
Public Event ValueChanged(ByVal NewVal As Long)

Private Sub UserControl_Initialize()
    Debug.Print "UC_INIT"
End Sub

Private Sub UserControl_InitProperties()
    m_Value = 100
    Debug.Print "UC_INIT_PROPS"
End Sub

Private Sub UserControl_Resize()
    Debug.Print "UC_RESIZE"
End Sub

Private Sub UserControl_ReadProperties(PropBag As PropertyBag)
    m_Value = CLng(PropBag.ReadProperty("Value", 0))
    Debug.Print "UC_READ=" & m_Value
End Sub

Private Sub UserControl_WriteProperties(PropBag As PropertyBag)
    PropBag.WriteProperty "Value", m_Value, 0
    Debug.Print "UC_WRITE=" & m_Value
End Sub

Public Property Get Value() As Long
    Value = m_Value
End Property

Public Property Let Value(ByVal v As Long)
    m_Value = v
    PropertyChanged "Value"
    RaiseEvent ValueChanged(v)
End Property
"#;

    let uc_mod = CTLLoader::parse(ctl_source, Path::new("MyMeter.ctl"));
    let desugared = CTLDesugarer::desugar(&uc_mod);

    let full_code = format!(
        "{}\n\
Public Sub Main()\n\
    Dim m As New MyMeter\n\
    m.Show\n\
    Debug.Print \"INIT_VAL=\" & m.Value\n\
    m.Value = 250\n\
    Dim pb As New PropertyBag\n\
    m.SaveProperties pb\n\
    Dim m2 As New MyMeter\n\
    m2.LoadProperties pb\n\
    Debug.Print \"LOADED_VAL=\" & m2.Value\n\
End Sub\n",
        desugared
    );

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m20(&full_code, target);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("UC_INIT"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("UC_INIT_PROPS"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("UC_RESIZE"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("INIT_VAL=100"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("UC_WRITE=250"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("UC_READ=250"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("LOADED_VAL=250"), "[{}] stdout={}", target, stdout);
    }
}
