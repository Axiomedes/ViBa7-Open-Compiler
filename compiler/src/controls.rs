//! Built-in intrinsic VB6 controls and Form class definitions.
//! Clean-room implementation matching Microsoft VB6 TypeLib IDL specifications.

use crate::ast::decl::Declaration;
use std::sync::OnceLock;

pub const BUILTIN_CONTROLS_SOURCE: &str = r#"
Class CommandButton
    Public Caption As String
    Public Value As Boolean
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub SetFocus()
    End Sub
    Public Sub Refresh()
    End Sub
End Class

Class TextBox
    Public Text As String
    Public Locked As Boolean
    Public MultiLine As Boolean
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub SetFocus()
    End Sub
    Public Sub Refresh()
    End Sub
End Class

Class Label
    Public Caption As String
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class CheckBox
    Public Caption As String
    Public Value As Long
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class OptionButton
    Public Caption As String
    Public Value As Boolean
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class Frame
    Public Caption As String
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class Timer
    Public Interval As Long
    Public Enabled As Boolean
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public hWnd As LongLong
End Class

Class Form
    Public Caption As String
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public hWnd As LongLong
    Public Tag As String
    Public Name As String
    Public Sub Show(Optional ByVal Modal As Variant, Optional ByVal OwnerForm As Variant)
    End Sub
    Public Sub Hide()
    End Sub
    Public Sub Refresh()
    End Sub
    Public Sub Cls()
    End Sub
End Class

Class Collection
    Public Sub Add(ByVal Item As Variant, Optional ByVal Key As String, Optional ByVal Before As Variant, Optional ByVal After As Variant)
    End Sub
    Public Function Item(ByVal Index As Variant) As Variant
    End Function
    Public Property Get Count() As Long
    End Property
    Public Sub Remove(ByVal Index As Variant)
    End Sub
End Class

Class PropertyBag
    Public Function ReadProperty(ByVal Name As String, Optional ByVal DefaultValue As Variant) As Variant
    End Function
    Public Sub WriteProperty(ByVal Name As String, ByVal Value As Variant, Optional ByVal DefaultValue As Variant)
    End Sub
End Class

Class ListBox
    Public hWnd As LongLong
    Public NewIndex As Long
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub AddItem(ByVal Item As String, Optional ByVal ItemIndex As Long = -1)
    End Sub
    Public Sub RemoveItem(ByVal ItemIndex As Long)
    End Sub
    Public Sub Clear()
    End Sub
    Public Property Get ListCount() As Long
    End Property
    Public Function List(ByVal ItemIndex As Long) As String
    End Function
    Public Property Get ListIndex() As Long
    End Property
    Public Property Let ListIndex(ByVal v As Long)
    End Property
    Public Property Get Text() As String
    End Property
    Public Property Let Text(ByVal s As String)
    End Property
    Public Sub SetFocus()
    End Sub
    Public Sub Refresh()
    End Sub
End Class

Class ComboBox
    Public hWnd As LongLong
    Public Style As Long
    Public NewIndex As Long
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub AddItem(ByVal Item As String, Optional ByVal ItemIndex As Long = -1)
    End Sub
    Public Sub RemoveItem(ByVal ItemIndex As Long)
    End Sub
    Public Sub Clear()
    End Sub
    Public Property Get ListCount() As Long
    End Property
    Public Function List(ByVal ItemIndex As Long) As String
    End Function
    Public Property Get ListIndex() As Long
    End Property
    Public Property Let ListIndex(ByVal v As Long)
    End Property
    Public Property Get Text() As String
    End Property
    Public Property Let Text(ByVal s As String)
    End Property
    Public Sub SetFocus()
    End Sub
    Public Sub Refresh()
    End Sub
End Class

Class PictureBox
    Public hWnd As LongLong
    Public AutoRedraw As Boolean
    Public ScaleWidth As Long
    Public ScaleHeight As Long
    Public BackColor As Long
    Public ForeColor As Long
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Cls()
    End Sub
    Public Sub Refresh()
    End Sub
    Public Sub SetFocus()
    End Sub
End Class

Class HScrollBar
    Public hWnd As LongLong
    Public Min As Long
    Public Max As Long
    Public Value As Long
    Public SmallChange As Long
    Public LargeChange As Long
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class VScrollBar
    Public hWnd As LongLong
    Public Min As Long
    Public Max As Long
    Public Value As Long
    Public SmallChange As Long
    Public LargeChange As Long
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class Shape
    Public Shape As Long
    Public BackColor As Long
    Public BackStyle As Long
    Public BorderColor As Long
    Public BorderStyle As Long
    Public BorderWidth As Long
    Public FillColor As Long
    Public FillStyle As Long
    Public Visible As Boolean
    Public Left As Long
    Public Top As Long
    Public Width As Long
    Public Height As Long
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class Line
    Public X1 As Long
    Public Y1 As Long
    Public X2 As Long
    Public Y2 As Long
    Public BorderColor As Long
    Public BorderStyle As Long
    Public BorderWidth As Long
    Public Visible As Boolean
    Public Tag As String
    Public Name As String
    Public Index As Long
    Public Sub Refresh()
    End Sub
End Class

Class Menu
    Public hMenu As LongLong
    Public MenuId As LongLong
    Public Caption As String
    Public Checked As Boolean
    Public Enabled As Boolean
    Public Visible As Boolean
    Public Tag As String
    Public Name As String
    Public Index As Long
End Class
"#;

static BUILTIN_DECLARATIONS: OnceLock<Vec<Declaration>> = OnceLock::new();

/// Returns pre-parsed AST declarations for all standard intrinsic controls.
pub fn get_builtin_control_declarations() -> Vec<Declaration> {
    BUILTIN_DECLARATIONS
        .get_or_init(|| {
            let ast = crate::parse_source(BUILTIN_CONTROLS_SOURCE)
                .expect("Failed to parse builtin control classes");
            ast.declarations
        })
        .clone()
}
