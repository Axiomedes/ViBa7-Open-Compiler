# ViBa7 Dual-Target Compiler (`vb7c`)

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
[![Platform: Windows x32 | x64](https://img.shields.io/badge/Platform-Windows%20PE32%20%7C%20PE32%2B-green.svg)](COMPATIBILITY.md)
[![Protocol: ViBa7 TOOLCHAIN_SPEC 1.0](https://img.shields.io/badge/Protocol-ViBa7%20TOOLCHAIN__SPEC%201.0-orange.svg)](ROADMAP_VB7C.md)
[![Architecture: Clean Room](https://img.shields.io/badge/Architecture-Clean--Room-brightgreen.svg)](ARCHITECTURE.md)
[![Tests: 100% Passing](https://img.shields.io/badge/Tests-100%25%20Passing-success.svg)](tests/)

Compilador nativo dual-target (**Win32 PE32** y **Win64 PE32+**), independiente y de código abierto para **ViBa7** y **Visual Basic 6.0**, diseñado para integrarse como compilador satélite oficial del IDE [ViBa7-x86](https://github.com/Axiomedes/ViBa7-x86-NEW-IDE) mediante el contrato formal `TOOLCHAIN_SPEC` v1.0 (CLI + diagnósticos JSON), generando ejecutables nativos de 32 y 64 bits sin dependencias propietarias.

> Evolución directa de `vb6c` → **`vb7c` v0.2.0**. Consulta el plan maestro completo en [`ROADMAP_VB7C.md`](ROADMAP_VB7C.md).

---

## 🎯 Objetivos y Principios del Proyecto

1. **Compilación Nativa Dual-Target (`win32` PE32 y `win64` PE32+):**
   - Genera binarios nativos de Windows tanto en **32 bits (`i686-pc-windows-msvc` / `IMAGE_FILE_MACHINE_I386`)** como en **64 bits (`x86_64-pc-windows-msvc` / `IMAGE_FILE_MACHINE_AMD64`)** a partir de un único código fuente (`.vbp`, `.bas`, `.cls`, `.frm`).
2. **Integración Nativa con ViBa7-x86 IDE (`TOOLCHAIN_SPEC` v1.0):**
   - Subcomandos formales `build`, `check` y `version`, salida estructurada `--format json` (`ViBaCompilerOutput`), flags `--define KEY=VALUE` y códigos de salida estandarizados (`0`, `1`, `2`, `3`, `10`).
3. **Extensiones Modernas VBA7 / ViBa7 y FFI Win32/Win64:**
   - Soporte completo para `LongPtr` (32 bits en `win32`, 64 bits en `win64`), `LongLong` (`^`), `Declare PtrSafe` (`ByVal` / `ByRef` UDTs y cadenas), preprocesador condicional (`#If Win64`, `#If Win32`, `#If VBA7`, `#If ViBa`, `#Const`) y callbacks nativos vía `AddressOf` (thunks automáticos `x86_stdcallcc` en Win32 y convención Microsoft x64 en Win64).
4. **Cadena de Herramientas de Alto Rendimiento:**
   - Preprocesador, Lexer, Parser AST, Analizador Semántico e IR propios escritos en **Rust**.
   - Backend LLVM IR dual-arch (`clang` + `lld-link`) con runtime C limpio dual-arch.

---

## 🏗️ Arquitectura del Compilador

```text
      Proyecto ViBa7 / VB6 (.vbp, .bas, .cls, .frm)
                            │
                            ▼
         Project Loader & Preprocesador Condicional
          (#If Win64 / Win32 / VBA7 / ViBa / #Const)
                            │
                            ▼
              Lexer & Parser Recursivo (AST)
                            │
                            ▼
                 Análisis Semántico &
             Tabla de Símbolos Multi-Ámbito
                            │
                            ▼
             ViBa7 Intermediate Representation
            (Bloques Básicos, Layouts x32 / x64)
                            │
                            ▼
            Backend LLVM Dual-Arch (x86 / x64)
          (stdcall thunks en Win32, fastcall en Win64)
                            │
                            ▼
              Generación COFF Object (.obj)
                            │
                            ▼
         Linker PE32 / PE32+ (Kernel32, User32, GDI32)
                            │
                            ▼
           Ejecutable Nativo Win32 / Win64 (.exe)
```

---

## 🚀 Estado Actual del Desarrollo (Hitos 0 al 22 — Track A Completado)

El compilador ha completado con éxito todo el **Track A (Hitos 0 al 22)** con **100% de pruebas unitarias y de integración pasando sin regresiones**:

- :white_check_mark: **Frontend Completo y Preprocesador Condicional**: Sintaxis VB6/ViBa7, `#If`/`#ElseIf`/`#Else`/`#End If`/`#Const`, constantes `Win64`/`Win32`/`VBA7`/`ViBa` y `--define`.
- :white_check_mark: **Compilación Dual-Target (`win32` + `win64`) y Contrato `TOOLCHAIN_SPEC` v1.0**: Binario `vb7c.exe` con subcomandos `build`, `check`, `version`, salida `--format json` y emisión nativa **PE32** y **PE32+**.
- :white_check_mark: **Sistema de Tipos Dual-Arch**: `Byte`, `Integer`, `Long`, `LongPtr` (32/64 bits), `LongLong` (`^`), `Single`, `Double`, `Currency`, `Date`, `String`, `Variant`, `Any`, `UDT`s (`Type`) con alineación por arquitectura, `Enum`s y `With...End With`.
- :white_check_mark: **Estructuras de Control y Arreglos**: `If/ElseIf/Else`, `Select Case`, `For/Next`, `Do/Loop`, `While/Wend`, `Exit`, arreglos multidimensionales estáticos y dinámicos (`ReDim`, `ReDim Preserve`, `LBound`, `UBound`).
- :white_check_mark: **Cadenas, Variantes y Clases (`.cls`)**: Funciones intrínsecas de cadenas y conversión (`CLngPtr`, `CLngLng`, `CInt`, `CLng`, `CDbl`, `CStr`, etc.), coerción dinámica de `Variant`, clases con `Property Get/Let/Set`, `New`, `Me`, `Class_Initialize`/`Class_Terminate` y conteo de referencias.
- :white_check_mark: **Formularios y Controles Win32 (`.frm`)**: Desazucarado a clases, controles intrínsecos (`CommandButton`, `TextBox`, `Label`, `CheckBox`, `OptionButton`, `Frame`, `Timer`, `Form`), despacho de eventos Win32 y `DoEvents`.
- :white_check_mark: **Win32/Win64 API (`Declare PtrSafe`) y `AddressOf`**: Resolución dinámica de APIs (`kernel32`, `user32`, etc.) con `ByVal`/`ByRef` y callbacks nativos (`EnumWindows`, subclasing) con thunks `x86_stdcallcc` automáticos en Win32.
- :white_check_mark: **Manejo de Errores Estructurado y `VBA._ErrObject`**: `On Error GoTo`, `On Error Resume Next`, `On Error GoTo 0`, `Resume`, `Resume Next`, `Resume <label>`, objeto global `Err` (`Number`, `Source`, `Description`, `HelpFile`, `HelpContext`, `LastDllError`, `Raise`, `Clear`), captura de división por cero (Error 11) y propagación entre procedimientos.
- :white_check_mark: **`VBA.Collection`, `For Each`, Eventos y `UserControls` (`.ctl`)**: `Collection` (`Add`, `Item`, `Count`, `Remove`), `For Each ... In ...` sobre colecciones y arreglos, `Event` / `RaiseEvent` / `WithEvents` y compilación de `.ctl` con `PropertyBag`, `Ambient`, `Extender` y `PropertyChanged`.
- :white_check_mark: **I/O de Archivos Clásico y Biblioteca Estándar ViBa7**: `Open`/`Close`/`FreeFile`/`Print #`/`Write #`/`Line Input #`/`Input #`/`Get #`/`Put #`/`EOF`/`LOF`/`Loc`/`Seek`, controles `ListBox`, `ComboBox`, `PictureBox`, `HScrollBar`, `VScrollBar`, `Shape`, `Line`, `Menu` y `Control Arrays` (`Index`), más `Format$`, `Date`/`Time`/`Now`/`DateAdd`/`DateDiff`, `MsgBox`, `InputBox`, `Shell`, `App` y `Screen`.
- :white_check_mark: **Subsistema Consola/GUI, DLL/OCX y Símbolos PDB**: `--mode console` (`CUI`), `--mode gui` (`GUI`), `--mode dll` (`PE32`/`PE32+` DLL con `DllMain` y `dllexport`), `--mode ocx` (entrypoints ActiveX/COM) y `--debug` (símbolos CodeView `.pdb` vía `lld-link /DEBUG` reportados en `outputPdb`).

---

## 🗺️ Hoja de Ruta (Resumen — Ver detalle en [`ROADMAP_VB7C.md`](ROADMAP_VB7C.md))

### Track A — Proyectos Nuevos ViBa7-x86 (Win32 y Win64)

| Hito | Nombre | Estado |
| :---: | :--- | :---: |
| **0 – 16** | **Base del Compilador (Frontend, IR, Tipos, Control, Arrays, Strings, Variant, UDT/Enum, Clases, Forms Win32)** | **Completado** |
| **17** | **Renombrado a `vb7c`, Contrato `TOOLCHAIN_SPEC` v1.0 y Dual-Target (`win32` PE32 + `win64` PE32+)** | **Completado** |
| **18** | **Extensiones VBA7/ViBa7 (`LongPtr`, `LongLong`, `#If/#Const`, `Declare PtrSafe`, `AddressOf` + Callbacks)** | **Completado** |
| **19** | **Manejo de Errores Estructurado (`On Error`, `Resume`) y `VBA._ErrObject`** | **Completado** |
| **20** | **`VBA.Collection`, `For Each`, Eventos (`Event`/`RaiseEvent`/`WithEvents`) y `UserControls` (`.ctl`)** | **Completado** |
| **21** | **I/O de Archivos Clásico (`Open`, `Print #`, `Get #`, `Put #`) y Biblioteca Estándar ViBa7** | **Completado** |
| **22** | **Modos `--mode console`, `--mode dll` / `ocx` y Símbolos `--debug` (`.pdb`)** | **Completado** |

### Track B — Retrocompatibilidad VB6 SP6 (Paralelo al avance de ViBa7-x86)
- **B1:** Emisión opcional de `VBHeader` (`VB5!`) y enlace a `msvbvm60.dll!ThunRTMain` en x32.
- **B2:** Interoperabilidad COM/ActiveX (`IUnknown`/`IDispatch`, `CreateObject`, TypeLibs `.tlb`/`.olb`, `IConnectionPoint`).
- **B3:** Paridad completa con `VB6.OLB` (98 tipos) y soporte OCX.
- **B4:** Validación Golden Suite sobre proyectos empresariales reales (*Rockford Lhotka*).

---

## 💻 Uso de la Línea de Comandos (`vb7c`)

### Protocolo ViBa7 `TOOLCHAIN_SPEC` v1.0

```powershell
# Compilar proyecto a Win32 (PE32) con diagnósticos JSON
vb7c build -p Proyecto.vbp -t win32 -o bin/App32.exe -f json

# Compilar proyecto a Win64 (PE32+) con constantes condicionales
vb7c build -p Proyecto.vbp -t win64 -o bin/App64.exe -d DEBUG=1 -f json

# Validar sintaxis y semántica sin generar binario (IDE background check)
vb7c check -p Proyecto.vbp -t win64 -f json

# Consultar versión y arquitecturas soportadas
vb7c version --format json
```

### Invocación Directa

```powershell
# Compilar un archivo o proyecto directamente
vb7c Form1.frm --target win64 --out App64.exe
vb7c Module1.bas --target win32 --out App32.exe

# Inspeccionar IR y LLVM IR generados
vb7c Module1.bas --target win64 --emit-ir --emit-llvm
```

---

## 🧪 Ejecución de Pruebas

```powershell
# Ejecutar toda la suite del workspace (Hitos 0 al 22)
cargo test --workspace -- --test-threads=4

# Ejecutar suites de los últimos hitos dual-arch (Win32 + Win64)
cargo test --test milestone_17_dual_target_tests
cargo test --test milestone_18_vba7_api_tests
cargo test --test milestone_19_error_handling_tests
cargo test --test milestone_20_oop_controls_tests
cargo test --test milestone_21_file_io_stdlib_tests
cargo test --test milestone_22_dll_console_pdb_tests
```

---

## 📜 Licencia

Este proyecto está licenciado bajo la **Licencia Pública General de GNU Versión 3 (GPLv3)**. Consulte el archivo [LICENSE](LICENSE) para más detalles.
