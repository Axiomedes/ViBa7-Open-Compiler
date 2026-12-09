//! Desugarer for VB6 Form files (.frm).
//! Transforms visual Form hierarchy, Menus, Control Arrays, and properties into a strongly-typed VB6 Class definition.

use crate::models::{ControlNode, ControlPropertyValue, FormModule};
use std::collections::HashMap;

pub struct FRMDesugarer;

impl FRMDesugarer {
    /// Desugar a FormModule into VB6 source code defining the Form class and its global instance.
    pub fn desugar(form: &FormModule) -> String {
        let form_name = &form.name;

        // Collect all controls recursively
        let mut controls = Vec::new();
        let mut top_menus = Vec::new();
        if let Some(ref root) = form.root_control {
            Self::collect_controls(root, &mut controls);
            for child in &root.children {
                if Self::normalize_control_type(&child.control_type).eq_ignore_ascii_case("Menu") {
                    top_menus.push(child.clone());
                }
            }
        }

        // Detect control arrays: group by uppercase name -> (canonical_name, ctrl_type, is_array, max_index)
        let mut group_order: Vec<String> = Vec::new();
        let mut groups: HashMap<String, (String, String, bool, i32)> = HashMap::new();
        for c in &controls {
            let key = c.name.to_ascii_uppercase();
            let ctrl_type = Self::normalize_control_type(&c.control_type);
            let entry = groups.entry(key.clone()).or_insert_with(|| {
                group_order.push(key.clone());
                (c.name.clone(), ctrl_type.clone(), c.index.is_some(), c.index.unwrap_or(0))
            });
            if c.index.is_some() {
                entry.2 = true;
                let idx = c.index.unwrap_or(0);
                if idx > entry.3 {
                    entry.3 = idx;
                }
            } else if groups.contains_key(&key) {
                // Multiple controls with same name -> control array
            }
        }
        // Check duplicate names without explicit Index
        let mut name_counts: HashMap<String, usize> = HashMap::new();
        for c in &controls {
            *name_counts.entry(c.name.to_ascii_uppercase()).or_insert(0) += 1;
        }
        for (k, cnt) in &name_counts {
            if *cnt > 1 {
                if let Some(g) = groups.get_mut(k) {
                    g.2 = true;
                    if (*cnt as i32 - 1) > g.3 {
                        g.3 = *cnt as i32 - 1;
                    }
                }
            }
        }

        let ctrl_ref = |c: &ControlNode| -> String {
            let key = c.name.to_ascii_uppercase();
            if let Some((_, _, is_arr, _)) = groups.get(&key) {
                if *is_arr {
                    return format!("{}({})", c.name, c.index.unwrap_or(0));
                }
            }
            c.name.clone()
        };

        // Extract form properties
        let form_caption = Self::get_form_prop(form, "Caption").unwrap_or_else(|| form_name.clone());
        let form_left = Self::get_form_prop(form, "ClientLeft")
            .or_else(|| Self::get_form_prop(form, "Left"))
            .unwrap_or_else(|| "1200".to_string());
        let form_top = Self::get_form_prop(form, "ClientTop")
            .or_else(|| Self::get_form_prop(form, "Top"))
            .unwrap_or_else(|| "800".to_string());
        let form_width = Self::get_form_prop(form, "ClientWidth")
            .or_else(|| Self::get_form_prop(form, "Width"))
            .unwrap_or_else(|| "4800".to_string());
        let form_height = Self::get_form_prop(form, "ClientHeight")
            .or_else(|| Self::get_form_prop(form, "Height"))
            .unwrap_or_else(|| "3600".to_string());

        let mut out = String::new();

        out.push_str(&format!("Class {}\n", form_name));
        out.push_str("    ' Standard Form visual properties\n");
        out.push_str("    Public Caption As String\n");
        out.push_str("    Public Left As Long\n");
        out.push_str("    Public Top As Long\n");
        out.push_str("    Public Width As Long\n");
        out.push_str("    Public Height As Long\n");
        out.push_str("    Public Visible As Boolean\n");
        out.push_str("    Public Enabled As Boolean\n");
        out.push_str("    Public hWnd As LongLong\n");
        out.push_str("    Public m_hMenuBar As LongLong\n");
        out.push_str("    Public Tag As String\n");
        out.push_str("    Public Name As String\n\n");

        out.push_str("    ' Control member declarations\n");
        for key in &group_order {
            if let Some((cname, ctrl_type, is_arr, _)) = groups.get(key) {
                if *is_arr {
                    out.push_str(&format!("    Public {}() As {}\n", cname, ctrl_type));
                } else {
                    out.push_str(&format!("    Public {} As {}\n", cname, ctrl_type));
                }
            }
        }
        out.push('\n');

        out.push_str("    ' Standard Form methods\n");
        out.push_str("    Public Sub Show(Optional ByVal Modal As Variant, Optional ByVal OwnerForm As Variant)\n");
        out.push_str("        If hWnd = 0 Then\n");
        out.push_str("            hWnd = vb6_form_create(Caption, Left, Top, Width, Height)\n");
        out.push_str("            BindControls\n");
        out.push_str("        End If\n");
        out.push_str("        Visible = True\n");
        out.push_str("        vb6_form_show hWnd, 0\n");
        out.push_str("        Form_Load\n");
        out.push_str("    End Sub\n\n");

        out.push_str("    Public Sub Hide()\n");
        out.push_str("        Dim Cancel As Integer\n");
        out.push_str("        Cancel = 0\n");
        out.push_str("        Form_Unload Cancel\n");
        out.push_str("        Visible = False\n");
        out.push_str("        If hWnd <> 0 Then\n");
        out.push_str("            vb6_form_hide hWnd\n");
        out.push_str("        End If\n");
        out.push_str("    End Sub\n\n");

        out.push_str("    Public Sub Refresh()\n");
        out.push_str("        vb6_do_events\n");
        out.push_str("    End Sub\n\n");

        out.push_str("    Public Sub Move(ByVal nLeft As Long, Optional ByVal nTop As Variant, Optional ByVal nWidth As Variant, Optional ByVal nHeight As Variant)\n");
        out.push_str("        Left = nLeft\n");
        out.push_str("        If hWnd <> 0 Then\n");
        out.push_str("            vb6_control_set_bounds hWnd, Left, Top, Width, Height\n");
        out.push_str("        End If\n");
        out.push_str("    End Sub\n\n");

        out.push_str("    Public Sub Cls()\n");
        out.push_str("    End Sub\n\n");

        // BindControls: Win32 native control handles and Menus
        out.push_str("    Private Sub BindControls()\n");
        out.push_str("        If hWnd <> 0 Then\n");
        for c in &controls {
            let ctrl_type = Self::normalize_control_type(&c.control_type);
            let r = ctrl_ref(c);
            match ctrl_type.as_str() {
                "CommandButton" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_button(hWnd, {r}.Caption, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "TextBox" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_textbox(hWnd, {r}.Text, {r}.Left, {r}.Top, {r}.Width, {r}.Height, 0)\n"
                    ));
                }
                "Label" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_label(hWnd, {r}.Caption, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "CheckBox" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_checkbox(hWnd, {r}.Caption, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "OptionButton" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_option(hWnd, {r}.Caption, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "Frame" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_frame(hWnd, {r}.Caption, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "Timer" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_timer(hWnd, {r}.Interval, 1)\n"
                    ));
                }
                "ListBox" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_listbox(hWnd, {r}, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "ComboBox" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_combobox(hWnd, {r}, {r}.Text, {r}.Left, {r}.Top, {r}.Width, {r}.Height, {r}.Style)\n"
                    ));
                }
                "PictureBox" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_picturebox(hWnd, {r}.Left, {r}.Top, {r}.Width, {r}.Height)\n"
                    ));
                }
                "HScrollBar" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_scrollbar(hWnd, {r}.Left, {r}.Top, {r}.Width, {r}.Height, 0, {r}.Min, {r}.Max, {r}.Value)\n"
                    ));
                }
                "VScrollBar" => {
                    out.push_str(&format!(
                        "            {r}.hWnd = vb6_control_create_scrollbar(hWnd, {r}.Left, {r}.Top, {r}.Width, {r}.Height, 1, {r}.Min, {r}.Max, {r}.Value)\n"
                    ));
                }
                _ => {}
            }
        }

        if !top_menus.is_empty() {
            out.push_str("            m_hMenuBar = vb6_menu_create_bar()\n");
            for m in &top_menus {
                Self::emit_menu_binding(m, "m_hMenuBar", &ctrl_ref, &mut out);
            }
            out.push_str("            vb6_form_set_menu hWnd, m_hMenuBar\n");
        }

        out.push_str("        End If\n");
        out.push_str("    End Sub\n\n");

        // Class_Initialize: allocate control arrays, instantiate controls, and assign initial properties from .frm
        out.push_str("    Private Sub Class_Initialize()\n");
        out.push_str(&format!("        Name = \"{}\"\n", form_name));
        out.push_str(&format!("        Caption = \"{}\"\n", Self::escape_str(&form_caption)));
        out.push_str(&format!("        Left = {}\n", form_left));
        out.push_str(&format!("        Top = {}\n", form_top));
        out.push_str(&format!("        Width = {}\n", form_width));
        out.push_str(&format!("        Height = {}\n", form_height));
        out.push_str("        Visible = False\n");
        out.push_str("        Enabled = True\n\n");

        for key in &group_order {
            if let Some((cname, _, is_arr, max_idx)) = groups.get(key) {
                if *is_arr {
                    out.push_str(&format!("        ReDim {}(0 To {})\n", cname, max_idx));
                }
            }
        }

        for c in &controls {
            let ctrl_type = Self::normalize_control_type(&c.control_type);
            let r = ctrl_ref(c);
            out.push_str(&format!("        Set {} = New {}\n", r, ctrl_type));
            out.push_str(&format!("        {}.Name = \"{}\"\n", r, c.name));
            if let Some(idx) = c.index {
                out.push_str(&format!("        {}.Index = {}\n", r, idx));
            }

            if let Some(val) = Self::get_ctrl_prop(c, "Caption") {
                out.push_str(&format!("        {}.Caption = \"{}\"\n", r, Self::escape_str(&val)));
            }
            if let Some(val) = Self::get_ctrl_prop(c, "Text") {
                out.push_str(&format!("        {}.Text = \"{}\"\n", r, Self::escape_str(&val)));
            }
            if !matches!(ctrl_type.as_str(), "Timer" | "Line" | "Menu") {
                if let Some(val) = Self::get_ctrl_prop(c, "Left") {
                    out.push_str(&format!("        {}.Left = {}\n", r, val));
                }
                if let Some(val) = Self::get_ctrl_prop(c, "Top") {
                    out.push_str(&format!("        {}.Top = {}\n", r, val));
                }
                if let Some(val) = Self::get_ctrl_prop(c, "Width") {
                    out.push_str(&format!("        {}.Width = {}\n", r, val));
                }
                if let Some(val) = Self::get_ctrl_prop(c, "Height") {
                    out.push_str(&format!("        {}.Height = {}\n", r, val));
                }
            }
            if ctrl_type == "Line" {
                for coord in ["X1", "Y1", "X2", "Y2"] {
                    if let Some(val) = Self::get_ctrl_prop(c, coord) {
                        out.push_str(&format!("        {}.{} = {}\n", r, coord, val));
                    }
                }
            }
            if ctrl_type == "Shape" {
                for p in ["Shape", "BackColor", "BackStyle", "BorderColor", "BorderStyle", "BorderWidth", "FillColor", "FillStyle"] {
                    if let Some(val) = Self::get_ctrl_prop(c, p) {
                        out.push_str(&format!("        {}.{} = {}\n", r, p, val));
                    }
                }
            }
            if matches!(ctrl_type.as_str(), "HScrollBar" | "VScrollBar") {
                out.push_str(&format!("        {}.Max = 32767\n", r));
                out.push_str(&format!("        {}.SmallChange = 1\n", r));
                out.push_str(&format!("        {}.LargeChange = 1\n", r));
                for p in ["Min", "Max", "SmallChange", "LargeChange"] {
                    if let Some(val) = Self::get_ctrl_prop(c, p) {
                        out.push_str(&format!("        {}.{} = {}\n", r, p, val));
                    }
                }
            }
            if ctrl_type == "ComboBox" {
                if let Some(val) = Self::get_ctrl_prop(c, "Style") {
                    out.push_str(&format!("        {}.Style = {}\n", r, val));
                }
            }
            if ctrl_type == "PictureBox" {
                if let Some(val) = Self::get_ctrl_prop(c, "AutoRedraw") {
                    let b = if val == "0" || val.eq_ignore_ascii_case("False") { "False" } else { "True" };
                    out.push_str(&format!("        {}.AutoRedraw = {}\n", r, b));
                }
                for p in ["ScaleWidth", "ScaleHeight", "BackColor", "ForeColor"] {
                    if let Some(val) = Self::get_ctrl_prop(c, p) {
                        out.push_str(&format!("        {}.{} = {}\n", r, p, val));
                    }
                }
            }
            if ctrl_type == "Menu" {
                if let Some(val) = Self::get_ctrl_prop(c, "Checked") {
                    let b = if val == "0" || val.eq_ignore_ascii_case("False") { "False" } else { "True" };
                    out.push_str(&format!("        {}.Checked = {}\n", r, b));
                }
            }
            if let Some(val) = Self::get_ctrl_prop(c, "Value") {
                if ctrl_type == "OptionButton" || ctrl_type == "CommandButton" {
                    let bool_val = if val == "1" || val == "-1" || val.eq_ignore_ascii_case("True") { "True" } else { "False" };
                    out.push_str(&format!("        {}.Value = {}\n", r, bool_val));
                } else {
                    out.push_str(&format!("        {}.Value = {}\n", r, val));
                }
            }
            if let Some(val) = Self::get_ctrl_prop(c, "Interval") {
                out.push_str(&format!("        {}.Interval = {}\n", r, val));
            }
            if !matches!(ctrl_type.as_str(), "Shape" | "Line") {
                if let Some(val) = Self::get_ctrl_prop(c, "Enabled") {
                    let bool_val = if val == "0" || val.eq_ignore_ascii_case("False") { "False" } else { "True" };
                    out.push_str(&format!("        {}.Enabled = {}\n", r, bool_val));
                } else {
                    out.push_str(&format!("        {}.Enabled = True\n", r));
                }
            }
            if ctrl_type != "Timer" {
                if let Some(val) = Self::get_ctrl_prop(c, "Visible") {
                    let bool_val = if val == "0" || val.eq_ignore_ascii_case("False") { "False" } else { "True" };
                    out.push_str(&format!("        {}.Visible = {}\n", r, bool_val));
                } else {
                    out.push_str(&format!("        {}.Visible = True\n", r));
                }
            }
            out.push('\n');
        }
        out.push_str("    End Sub\n\n");

        // Code behind form: transform Private Sub to Public Sub for event subs so they can be called
        let cleaned_code = Self::process_code_behind(&form.code);
        out.push_str("    ' Code behind form\n");
        out.push_str(&cleaned_code);
        out.push('\n');

        // Provide default empty Form_Load if not defined in code
        if !Self::has_proc(&form.code, "Form_Load") {
            out.push_str("    Public Sub Form_Load()\n    End Sub\n\n");
        }

        // Provide default empty Form_Unload if not defined in code
        if !Self::has_proc(&form.code, "Form_Unload") {
            out.push_str("    Public Sub Form_Unload(Cancel As Integer)\n    End Sub\n\n");
        }

        out.push_str("End Class\n\n");

        // Module-level global instance
        out.push_str(&format!("Public {} As {}\n", form_name, form_name));

        out
    }

    fn emit_menu_binding<F: Fn(&ControlNode) -> String>(
        menu_node: &ControlNode,
        parent_hmenu_expr: &str,
        ctrl_ref: &F,
        out: &mut String,
    ) {
        let r = ctrl_ref(menu_node);
        let child_menus: Vec<&ControlNode> = menu_node
            .children
            .iter()
            .filter(|ch| Self::normalize_control_type(&ch.control_type).eq_ignore_ascii_case("Menu"))
            .collect();
        if !child_menus.is_empty() {
            out.push_str(&format!("            {r}.hMenu = vb6_menu_create_popup()\n"));
            out.push_str(&format!(
                "            vb6_menu_append_popup {parent_hmenu_expr}, {r}.hMenu, {r}.Caption\n"
            ));
            let next_parent = format!("{}.hMenu", r);
            for ch in child_menus {
                Self::emit_menu_binding(ch, &next_parent, ctrl_ref, out);
            }
        } else {
            out.push_str(&format!(
                "            {r}.MenuId = vb6_menu_append_item({parent_hmenu_expr}, {r}.Caption, 0, 1)\n"
            ));
        }
    }

    fn collect_controls(node: &ControlNode, list: &mut Vec<ControlNode>) {
        for child in &node.children {
            list.push(child.clone());
            if !child.children.is_empty() {
                Self::collect_controls(child, list);
            }
        }
    }

    fn normalize_control_type(raw: &str) -> String {
        let trimmed = raw.trim();
        if let Some(stripped) = trimmed.strip_prefix("VB.") {
            stripped.to_string()
        } else {
            trimmed.to_string()
        }
    }

    fn get_form_prop(form: &FormModule, key: &str) -> Option<String> {
        let root = form.root_control.as_ref()?;
        for (k, v) in &root.properties {
            if k.eq_ignore_ascii_case(key) {
                if let ControlPropertyValue::Literal(s) = v {
                    return Some(s.clone());
                }
            }
        }
        None
    }

    fn get_ctrl_prop(node: &ControlNode, key: &str) -> Option<String> {
        for (k, v) in &node.properties {
            if k.eq_ignore_ascii_case(key) {
                if let ControlPropertyValue::Literal(s) = v {
                    return Some(s.clone());
                }
            }
        }
        None
    }

    fn escape_str(s: &str) -> String {
        s.replace('"', "\"\"")
    }

    fn has_proc(code: &str, proc_name: &str) -> bool {
        let needle = format!("Sub {}", proc_name);
        for line in code.lines() {
            let trimmed = line.trim();
            if trimmed.to_ascii_lowercase().contains(&needle.to_ascii_lowercase()) {
                return true;
            }
        }
        false
    }

    fn process_code_behind(code: &str) -> String {
        let mut out = Vec::new();
        for line in code.lines() {
            let trimmed = line.trim_start();
            if trimmed.to_ascii_lowercase().starts_with("private sub ") {
                let rest = &trimmed["private sub ".len()..];
                out.push(format!("    Public Sub {}", rest));
            } else if trimmed.to_ascii_lowercase().starts_with("sub ") {
                let rest = &trimmed["sub ".len()..];
                out.push(format!("    Public Sub {}", rest));
            } else {
                out.push(format!("    {}", trimmed));
            }
        }
        out.join("\r\n")
    }
}
