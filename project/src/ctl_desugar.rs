//! Desugars VB6 UserControl (.ctl) modules into strongly-typed VB6 Class source code.

use crate::models::{ControlNode, UserControlModule};

pub struct CTLDesugarer;

impl CTLDesugarer {
    /// Generates VB6 `Class <Name>` source code representing the UserControl,
    /// including child control fields, lifecycle hooks (`UserControl_Initialize`,
    /// `InitProperties`, `ReadProperties`, `WriteProperties`, `Resize`, `Terminate`),
    /// `PropertyChanged`, `Ambient`, and `Extender` helpers.
    pub fn desugar(uc: &UserControlModule) -> String {
        let mut out = String::new();
        let name = &uc.name;

        out.push_str(&format!("Class {}\n", name));
        out.push_str("    Private m_hwnd As LongLong\n");
        out.push_str("    Private m_last_changed_prop As String\n");

        // Declare child controls as Public fields
        if let Some(ref root) = uc.root_control {
            for ctrl in &root.children {
                Self::emit_control_fields(ctrl, &mut out);
            }
        }

        // Lifecycle & property bag helpers
        out.push_str("    Public Property Get hWnd() As LongLong\n");
        out.push_str("        hWnd = m_hwnd\n");
        out.push_str("    End Property\n");

        out.push_str("    Public Sub PropertyChanged(ByVal PropertyName As String)\n");
        out.push_str("        m_last_changed_prop = PropertyName\n");
        out.push_str("    End Sub\n");

        out.push_str("    Public Function Extender() As Object\n");
        out.push_str("        Set Extender = Me\n");
        out.push_str("    End Function\n");

        out.push_str("    Public Function Ambient() As Object\n");
        out.push_str("        Set Ambient = Me\n");
        out.push_str("    End Function\n");

        // Scan code for lifecycle event handlers
        let upper_code = uc.code.to_ascii_uppercase();
        let has_init = upper_code.contains("SUB USERCONTROL_INITIALIZE");
        let has_init_props = upper_code.contains("SUB USERCONTROL_INITPROPERTIES");
        let has_read_props = upper_code.contains("SUB USERCONTROL_READPROPERTIES");
        let has_write_props = upper_code.contains("SUB USERCONTROL_WRITEPROPERTIES");
        let has_resize = upper_code.contains("SUB USERCONTROL_RESIZE");
        let has_term = upper_code.contains("SUB USERCONTROL_TERMINATE");

        // Class_Initialize
        out.push_str("    Private Sub Class_Initialize()\n");
        if let Some(ref root) = uc.root_control {
            for ctrl in &root.children {
                Self::emit_control_instantiation(ctrl, &mut out);
            }
        }
        if has_init {
            out.push_str("        Call UserControl_Initialize\n");
        }
        if has_init_props {
            out.push_str("        Call UserControl_InitProperties\n");
        }
        out.push_str("    End Sub\n");

        // Class_Terminate
        out.push_str("    Private Sub Class_Terminate()\n");
        if has_term {
            out.push_str("        Call UserControl_Terminate\n");
        }
        out.push_str("    End Sub\n");

        // Show / Resize / PropertyBag persistence entrypoints
        out.push_str("    Public Sub Show(Optional ByVal Modal As Long = 0)\n");
        if has_resize {
            out.push_str("        Call UserControl_Resize\n");
        }
        out.push_str("    End Sub\n");

        out.push_str("    Public Sub LoadProperties(ByVal PropBag As PropertyBag)\n");
        if has_read_props {
            out.push_str("        Call UserControl_ReadProperties(PropBag)\n");
        }
        out.push_str("    End Sub\n");

        out.push_str("    Public Sub SaveProperties(ByVal PropBag As PropertyBag)\n");
        if has_write_props {
            out.push_str("        Call UserControl_WriteProperties(PropBag)\n");
        }
        out.push_str("    End Sub\n");

        // Emit user code inside the Class block (filtering Attribute / Option lines)
        for line in uc.code.lines() {
            let trimmed = line.trim();
            let upper = trimmed.to_ascii_uppercase();
            if upper.starts_with("ATTRIBUTE ")
                || upper.starts_with("OPTION EXPLICIT")
                || upper.starts_with("OPTION BASE")
                || upper.starts_with("OPTION COMPARE")
            {
                continue;
            }
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }

        out.push_str("End Class\n");
        out
    }

    fn emit_control_fields(ctrl: &ControlNode, out: &mut String) {
        let vb_type = match ctrl.control_type.as_str() {
            "VB.CommandButton" | "CommandButton" => "CommandButton",
            "VB.TextBox" | "TextBox" => "TextBox",
            "VB.Label" | "Label" => "Label",
            "VB.CheckBox" | "CheckBox" => "CheckBox",
            "VB.OptionButton" | "OptionButton" => "OptionButton",
            "VB.Frame" | "Frame" => "Frame",
            "VB.Timer" | "Timer" => "Timer",
            other => other.rsplit('.').next().unwrap_or("Object"),
        };
        out.push_str(&format!("    Public {} As {}\n", ctrl.name, vb_type));
        for child in &ctrl.children {
            Self::emit_control_fields(child, out);
        }
    }

    fn emit_control_instantiation(ctrl: &ControlNode, out: &mut String) {
        let vb_type = match ctrl.control_type.as_str() {
            "VB.CommandButton" | "CommandButton" => "CommandButton",
            "VB.TextBox" | "TextBox" => "TextBox",
            "VB.Label" | "Label" => "Label",
            "VB.CheckBox" | "CheckBox" => "CheckBox",
            "VB.OptionButton" | "OptionButton" => "OptionButton",
            "VB.Frame" | "Frame" => "Frame",
            "VB.Timer" | "Timer" => "Timer",
            other => other.rsplit('.').next().unwrap_or("Object"),
        };
        if matches!(
            vb_type,
            "CommandButton" | "TextBox" | "Label" | "CheckBox" | "OptionButton" | "Frame" | "Timer"
        ) {
            out.push_str(&format!("        Set {} = New {}\n", ctrl.name, vb_type));
        }
        for child in &ctrl.children {
            Self::emit_control_instantiation(child, out);
        }
    }
}
