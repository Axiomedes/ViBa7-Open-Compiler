//! Milestone 21: Classic File I/O, Expanded Intrinsic Controls/Menus/Control Arrays & VBA Standard Library Tests
//! Verified on BOTH Win32 (PE32 i686-pc-windows-msvc) and Win64 (PE32+ x86_64-pc-windows-msvc):
//! 1. Sequential File I/O: FreeFile, Open (Output/Append/Input), Print #, Write #, Line Input #, Input #, EOF, LOF, Close, Error 53
//! 2. Binary & Random File I/O: Open (Random Len=N / Binary), Put #, Get # (UDTs & Strings), Seek #, Seek(), Loc()
//! 3. Expanded Controls: ListBox, ComboBox, PictureBox, HScrollBar, VScrollBar, Shape, Line
//! 4. Menus & Control Arrays: Begin VB.Menu hierarchy + Control Arrays (Index = 0..N)
//! 5. Date/Time & Format$: Date literals (#...#), DateSerial, TimeSerial, Year/Month/Day/Hour/Minute/Second, DateAdd, DateDiff, Now/Date$/Time$/Timer, Format$
//! 6. MsgBox (function), InputBox, Shell, App (Path, EXEName, Title, hInstance), Screen (Width, Height, TwipsPerPixelX, MousePointer)

use std::path::Path;
use std::process::Command;
use vb6_backend::Backend;
use vb6_compiler::ir::compile_to_ir_for_target;
use vb6_compiler::parse_source_with_defines;
use vb6_compiler::preprocessor::Defines;
use vb6_compiler::semantic::SemanticAnalyzer;
use vb6_linker::Linker;
use vb6_project::{FRMDesugarer, FRMParser};

fn compile_and_run_m21(
    vb_code: &str,
    target: &str,
    envs: &[(&str, &str)],
) -> (bool, String, String) {
    let backend = Backend::new(target);
    let is_64 = backend.arch().is_64bit();
    let defines = Defines::for_target(is_64);

    let ast = parse_source_with_defines(vb_code, &defines).expect("Parse failed");
    let mut analyzer = SemanticAnalyzer::new();
    analyzer
        .analyze_file(&ast)
        .expect("Semantic analysis failed");

    let ir = compile_to_ir_for_target(&ast, "Milestone21Test", is_64);

    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "vb7_m21_{}_{}_{}",
        target,
        std::process::id(),
        uniq
    ));
    let _ = std::fs::create_dir_all(&dir);
    let obj_path = dir.join("test_app.obj");
    let exe_path = dir.join("ViBa7TestApp.exe");

    backend
        .compile_to_object(&ir, &obj_path, true)
        .expect("Backend compile_to_object failed");

    let linker = Linker::new().expect("Linker discovery failed");
    linker
        .link_executable_for_target(&[&obj_path], &exe_path, backend.arch().triple())
        .expect("Linking failed");

    let mut cmd = Command::new(&exe_path);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let output = cmd.output().expect("Failed to execute compiled binary");

    let _ = std::fs::remove_dir_all(&dir);

    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n");
    (output.status.success(), stdout, stderr)
}

#[test]
fn test_sequential_file_io_print_write_input_line_input_eof_lof_dual_arch() {
    for target in ["win64", "win32"] {
        let tmp_file = std::env::temp_dir().join(format!(
            "vb7_seq_io_{}_{}.txt",
            target,
            std::process::id()
        ));
        let _ = std::fs::remove_file(&tmp_file);
        let path_str = tmp_file.display().to_string();

        let code = format!(
            r#"
Public Sub Main()
    Dim fPath As String
    fPath = "{path_str}"

    ' Trap Error 53 when opening missing file for Input
    On Error GoTo MissingErr
    Open fPath & ".missing_999" For Input As #9
    Debug.Print "UNREACHABLE"
AfterMissing:
    On Error GoTo 0

    Dim fn As Long
    fn = FreeFile
    Debug.Print "FF=" & fn
    Open fPath For Output As #fn
    Print #fn, "Header Line"
    Print #fn, "PartA"; "-PartB"
    Close #fn

    fn = FreeFile()
    Open fPath For Append As #fn
    Write #fn, "Comma,Text", 1234, True
    Close

    fn = FreeFile
    Open fPath For Input As #fn
    Dim totalBytes As LongLong
    totalBytes = LOF(fn)
    If totalBytes > 20 Then
        Debug.Print "LOF_OK"
    End If

    Dim l1 As String
    Dim l2 As String
    Line Input #fn, l1
    Line Input #fn, l2
    Debug.Print "L1=" & l1
    Debug.Print "L2=" & l2

    Dim sVal As String
    Dim nVal As Long
    Dim bVal As Boolean
    Input #fn, sVal, nVal, bVal
    Debug.Print "W=" & sVal & "|" & nVal & "|" & bVal
    Debug.Print "EOF=" & EOF(fn)
    Close #fn
    Exit Sub

MissingErr:
    Debug.Print "ERR53=" & Err.Number
    Err.Clear
    Resume AfterMissing
End Sub
"#
        );

        let (ok, stdout, stderr) = compile_and_run_m21(&code, target, &[]);
        let _ = std::fs::remove_file(&tmp_file);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("ERR53=53"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("FF=1"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("LOF_OK"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("L1=Header Line"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("L2=PartA-PartB"), "[{}] stdout={}", target, stdout);
        assert!(
            stdout.contains("W=Comma,Text|1234|True"),
            "[{}] stdout={}",
            target,
            stdout
        );
        assert!(stdout.contains("EOF=True"), "[{}] stdout={}", target, stdout);
    }
}

#[test]
fn test_binary_and_random_file_io_get_put_udt_loc_seek_dual_arch() {
    for target in ["win64", "win32"] {
        let rnd_file = std::env::temp_dir().join(format!(
            "vb7_rnd_io_{}_{}.dat",
            target,
            std::process::id()
        ));
        let bin_file = std::env::temp_dir().join(format!(
            "vb7_bin_io_{}_{}.bin",
            target,
            std::process::id()
        ));
        let _ = std::fs::remove_file(&rnd_file);
        let _ = std::fs::remove_file(&bin_file);

        let code = format!(
            r#"
Type ItemRec
    Id As Long
    Code As String * 6
    Qty As Long
End Type

Public Sub Main()
    Dim r1 As ItemRec
    Dim r2 As ItemRec
    Dim rOut As ItemRec

    r1.Id = 101
    r1.Code = "BOLT01"
    r1.Qty = 50

    r2.Id = 202
    r2.Code = "GEAR99"
    r2.Qty = 75

    Open "{}" For Random As #1 Len = 32
    Put #1, 1, r1
    Put #1, 2, r2
    Debug.Print "NEXT_REC=" & Seek(1)
    Seek #1, 2
    Get #1, , rOut
    Debug.Print "R2=" & rOut.Id & ":" & Trim$(rOut.Code) & ":" & rOut.Qty
    Debug.Print "LOC_RND=" & Loc(1)
    Close #1

    Open "{}" For Binary As #2
    Dim magic As String
    magic = "ViBa7x64"
    Put #2, 1, magic
    Dim num As Long
    num = 987654
    Put #2, 9, num

    Seek #2, 1
    Dim readStr As String
    readStr = Space$(8)
    Get #2, , readStr
    Dim readNum As Long
    Get #2, 9, readNum
    Debug.Print "BIN=" & readStr & ":" & readNum & ":LOF=" & LOF(2)
    Close #2
End Sub
"#,
            rnd_file.display(),
            bin_file.display()
        );

        let (ok, stdout, stderr) = compile_and_run_m21(&code, target, &[]);
        let _ = std::fs::remove_file(&rnd_file);
        let _ = std::fs::remove_file(&bin_file);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("NEXT_REC=3"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("R2=202:GEAR99:75"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("LOC_RND=2"), "[{}] stdout={}", target, stdout);
        assert!(
            stdout.contains("BIN=ViBa7x64:987654:LOF=12"),
            "[{}] stdout={}",
            target,
            stdout
        );
    }
}

#[test]
fn test_expanded_intrinsic_controls_listbox_combobox_scroll_shape_line_pic_dual_arch() {
    let frm_content = r#"VERSION 5.00
Begin VB.Form FormControls
   Caption         =   "Expanded Controls"
   ClientHeight    =   3600
   ClientWidth     =   4800
   Begin VB.ListBox lstItems
      Height          =   1200
      Left            =   120
      Top             =   120
      Width           =   1800
   End
   Begin VB.ComboBox cboRole
      Height          =   315
      Left            =   2100
      Style           =   0
      Text            =   "DefaultRole"
      Top             =   120
      Width           =   1800
   End
   Begin VB.PictureBox picCanvas
      AutoRedraw      =   -1
      BackColor       =   16777215
      Height          =   1000
      Left            =   120
      Top             =   1500
      Width           =   1500
   End
   Begin VB.HScrollBar hsbVolume
      Height          =   255
      LargeChange     =   10
      Left            =   2100
      Max             =   100
      Min             =   0
      SmallChange     =   1
      Top             =   700
      Value           =   35
      Width           =   1800
   End
   Begin VB.VScrollBar vsbZoom
      Height          =   1200
      Left            =   4100
      Max             =   200
      Min             =   10
      Top             =   120
      Value           =   50
      Width           =   255
   End
   Begin VB.Shape shpBadge
      Shape           =   3
      BorderWidth     =   2
      Height          =   400
      Left            =   2100
      Top             =   1500
      Width           =   400
   End
   Begin VB.Line linDivider
      X1              =   100
      Y1              =   2800
      X2              =   4400
      Y2              =   2800
   End
End
Attribute VB_Name = "FormControls"
"#;

    let form_mod = FRMParser::parse(frm_content, Path::new("FormControls.frm"));
    let desugared = FRMDesugarer::desugar(&form_mod);

    let full_code = format!(
        r#"{desugared}
Public Sub Main()
    Dim f As New FormControls
    f.lstItems.AddItem "Rust"
    f.lstItems.AddItem "ViBa7"
    f.lstItems.AddItem "Win64"
    f.lstItems.ListIndex = 1
    Debug.Print "LB=" & f.lstItems.ListCount & ":" & f.lstItems.List(0) & ":" & f.lstItems.Text

    f.cboRole.AddItem "Admin"
    f.cboRole.AddItem "Developer"
    f.cboRole.ListIndex = 1
    Debug.Print "CB=" & f.cboRole.ListCount & ":" & f.cboRole.Text

    f.Show
    Debug.Print "HWND_OK=" & (f.lstItems.hWnd <> 0 And f.cboRole.hWnd <> 0 And f.picCanvas.hWnd <> 0 And f.hsbVolume.hWnd <> 0)
    f.hsbVolume.Value = 80
    Debug.Print "SCROLL=" & f.hsbVolume.Value & ":" & f.vsbZoom.Value
    Debug.Print "GFX=" & f.shpBadge.Shape & ":" & f.linDivider.X2 & ":" & f.picCanvas.AutoRedraw

    f.lstItems.RemoveItem 0
    Debug.Print "LB_AFTER=" & f.lstItems.ListCount & ":" & f.lstItems.List(0)
    f.Hide
End Sub
"#
    );

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m21(&full_code, target, &[]);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("LB=3:Rust:ViBa7"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("CB=2:Developer"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("HWND_OK=True"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("SCROLL=80:50"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("GFX=3:4400:True"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("LB_AFTER=2:ViBa7"), "[{}] stdout={}", target, stdout);
    }
}

#[test]
fn test_menus_and_control_arrays_index_dual_arch() {
    let frm_content = r#"VERSION 5.00
Begin VB.Form FormMenuArr
   Caption         =   "Menus and Control Arrays"
   Begin VB.CommandButton cmdKey
      Caption         =   "Zero"
      Index           =   0
      Left            =   120
      Top             =   120
      Width           =   900
      Height          =   360
   End
   Begin VB.CommandButton cmdKey
      Caption         =   "One"
      Index           =   1
      Left            =   1100
      Top             =   120
      Width           =   900
      Height          =   360
   End
   Begin VB.CommandButton cmdKey
      Caption         =   "Two"
      Index           =   2
      Left            =   2100
      Top             =   120
      Width           =   900
      Height          =   360
   End
   Begin VB.Menu mnuFile
      Caption         =   "&File"
      Begin VB.Menu mnuOpen
         Caption         =   "&Open"
      End
      Begin VB.Menu mnuSep
         Caption         =   "-"
      End
      Begin VB.Menu mnuExit
         Caption         =   "E&xit"
      End
   End
End
Attribute VB_Name = "FormMenuArr"

Public LogText As String

Private Sub cmdKey_Click(Index As Integer)
    LogText = LogText & "[" & Index & ":" & cmdKey(Index).Caption & "]"
End Sub

Private Sub mnuOpen_Click()
    LogText = LogText & "[OPEN]"
End Sub
"#;

    let form_mod = FRMParser::parse(frm_content, Path::new("FormMenuArr.frm"));
    let desugared = FRMDesugarer::desugar(&form_mod);

    let full_code = format!(
        r#"{desugared}
Public Sub Main()
    Dim f As New FormMenuArr
    f.Show
    Debug.Print "MENU_OK=" & (f.m_hMenuBar <> 0 And f.mnuFile.hMenu <> 0 And f.mnuOpen.MenuId > 0)
    Debug.Print "ARR_IDX=" & f.cmdKey(0).Index & "," & f.cmdKey(1).Index & "," & f.cmdKey(2).Index
    f.cmdKey(1).Caption = "Uno"
    f.cmdKey_Click 0
    f.cmdKey_Click 1
    f.cmdKey_Click 2
    f.mnuOpen_Click
    Debug.Print "LOG=" & f.LogText
    f.Hide
End Sub
"#
    );

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m21(&full_code, target, &[]);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("MENU_OK=True"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("ARR_IDX=0,1,2"), "[{}] stdout={}", target, stdout);
        assert!(
            stdout.contains("LOG=[0:Zero][1:Uno][2:Two][OPEN]"),
            "[{}] stdout={}",
            target,
            stdout
        );
    }
}

#[test]
fn test_vba_format_and_datetime_functions_dual_arch() {
    let code = r#"
Public Sub Main()
    Dim d1 As Date
    d1 = #2025-12-25#
    Debug.Print "YMD=" & Year(d1) & "-" & Month(d1) & "-" & Day(d1)

    Dim d2 As Date
    d2 = DateSerial(2026, 2, 28)
    Dim d3 As Date
    d3 = DateAdd("d", 5, d2)
    Debug.Print "ADD_D=" & Format$(d3, "yyyy-mm-dd")

    Dim d4 As Date
    d4 = DateAdd("m", 1, #2026-01-31#)
    Debug.Print "ADD_M=" & Format$(d4, "yyyy-mm-dd")

    Debug.Print "DIFF_D=" & DateDiff("d", #2026-01-01#, #2026-01-31#)
    Debug.Print "DIFF_M=" & DateDiff("m", #2025-03-01#, #2026-03-01#)

    Dim t1 As Date
    t1 = TimeSerial(14, 5, 9)
    Debug.Print "HMS=" & Hour(t1) & ":" & Minute(t1) & ":" & Second(t1)

    Debug.Print "F_PAD=" & Format$(42, "0000")
    Debug.Print "F_STD=" & Format$(1234567.8, "Standard")
    Debug.Print "F_HEX=" & Format$(255, "Hex")
    Debug.Print "F_YN=" & Format$(1, "Yes/No")
    Debug.Print "F_UP=" & Format$("viba7", ">")

    Debug.Print "NOW_OK=" & (Now > #2020-01-01# And Len(Date$) = 10 And Len(Time$) = 8 And Timer >= 0)
End Sub
"#;

    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m21(code, target, &[]);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("YMD=2025-12-25"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("ADD_D=2026-03-05"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("ADD_M=2026-02-28"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("DIFF_D=30"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("DIFF_M=12"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("HMS=14:5:9"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("F_PAD=0042"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("F_STD=1,234,567.80"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("F_HEX=FF"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("F_YN=Yes"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("F_UP=VIBA7"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("NOW_OK=True"), "[{}] stdout={}", target, stdout);
    }
}

#[test]
fn test_msgbox_inputbox_shell_app_and_screen_objects_dual_arch() {
    let code = r#"
Public Sub Main()
    Dim ans As Long
    ans = MsgBox("Continue?" & vbCrLf & "Line2", vbYesNo + vbQuestion, "Confirm")
    Debug.Print "MSG=" & (ans = vbYes)

    Dim user As String
    user = InputBox("Enter user:", "Login", "default_user")
    Debug.Print "INP=" & user

    Dim pid As Long
    pid = Shell("cmd.exe /c exit 0", vbHide)
    Debug.Print "SHELL_OK=" & (pid > 0)

    Debug.Print "EXE=" & App.EXEName
    Debug.Print "PATH_OK=" & (Len(App.Path) > 2 And App.hInstance <> 0)
    App.Title = "CustomViBaTitle"
    Debug.Print "TITLE=" & App.Title

    Screen.MousePointer = 11
    Debug.Print "SCR_OK=" & (Screen.Width > 0 And Screen.Height > 0 And Screen.TwipsPerPixelX > 0 And Screen.MousePointer = 11)
End Sub
"#;

    let envs = [("VB7_MSGBOX_MOCK", "6"), ("VB7_INPUTBOX_MOCK", "Axiomedes")];
    for target in ["win64", "win32"] {
        let (ok, stdout, stderr) = compile_and_run_m21(code, target, &envs);
        assert!(ok, "[{}] failed: stderr={}", target, stderr);
        assert!(stdout.contains("MSG=True"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("INP=Axiomedes"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("SHELL_OK=True"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("EXE=ViBa7TestApp"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("PATH_OK=True"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("TITLE=CustomViBaTitle"), "[{}] stdout={}", target, stdout);
        assert!(stdout.contains("SCR_OK=True"), "[{}] stdout={}", target, stdout);
    }
}
