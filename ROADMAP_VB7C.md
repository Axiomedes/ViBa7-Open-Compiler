# Hoja de Ruta Oficial: `vb7c` (ViBa7 Dual-Target Compiler x32 / x64)

> **Proyecto:** `vb7c` (evolución de `vb6c`)  
> **Ecosistema:** [ViBa7-x86 IDE](https://github.com/Axiomedes/ViBa7-x86-NEW-IDE)  
> **Base de Conocimiento:** `LIBRARY VB6` y `VB6-Research` (`vb6_research.sqlite`, TypeLibs `VB`/`VBA`/`VBInternal`/`VBRUN`)  
> **Fecha:** Diciembre 2026  

---

## 1. Visión Estratégica y Principio Dual-Track

Tras el estudio de la documentación de ingeniería inversa en `VB6-Research` (`VB6.EXE`, `MSVBVM60.DLL`, `VB6.OLB`, 4 TypeLibs oficiales y 12,508 funciones descompiladas en `vb6_research.sqlite`), junto con el contrato formal `TOOLCHAIN_SPEC.md` y `ADR-002` del IDE **ViBa7-x86**, el compilador `vb6c` pasa a denominarse **`vb7c`** con una misión clara:

1. **Track A (Prioridad Inmediata — Proyectos Nuevos ViBa7-x86 → x32 y x64):**
   Permitir que cualquier proyecto nuevo creado desde cero en **ViBa7-x86 IDE** compile de forma nativa, limpia y autónoma tanto a **Win32 (`PE32`, i386)** como a **Win64 (`PE32+`, AMD64)** utilizando el mismo frontend en Rust, el mismo IR y un runtime C limpio dual-arch (`vb7_runtime`), cumpliendo el protocolo CLI + JSON del IDE (`build`, `check`, `version`, `--format json`).
2. **Track B (Paralelo — Retrocompatibilidad VB6 SP6):**
   Se irá implementando progresivamente en paralelo al avance del IDE ViBa7-x86, apoyándose en la evidencia binaria confirmada en `vb6_research.sqlite` (`VBHeader` / `ThunRTMain`, `BASIC_CLASS_*`, `EVENT_SINK_*`, `PropertyBag`, `VB6.OLB`, `VBRUN`, `VBInternal` e interoperabilidad COM/OCX).

---

## 2. Base Consolidada (Hitos 0 al 16 Completados)

El motor heredado de `vb6c` aporta una base sólida con **100% de pruebas pasando** (`cargo test --workspace`):
- **Hitos 0–4:** Project Loader (`.vbp`, `.bas`, `.cls`, `.frm`, `.frx`, `.ctl`, `.pag`), Lexer/Parser AST, Analizador Semántico y `VB6 IR` (Three-Address Code / SSA-friendly).
- **Hitos 5–8:** Sistema de tipos multi-arquitectura (`is_64bit`), Backend LLVM IR (`clang` + `lld-link`), Linker PE32+ y validación PE.
- **Hitos 9–16:** Variables, estructuras de control (`If`, `Select Case`, `For`, `Do`, `While`), arreglos multidimensionales (`ReDim`, `ReDim Preserve`), cadenas `BSTR`-like y funciones intrínsecas, `Variant` con coerción dinámica, `UDT`s (`Type`), `Enum`s, `With...End With`, Clases (`.cls` con `Property Get/Let/Set`, `New`, `Class_Initialize/Terminate`, ref-counting) y Formularios Win32 nativos (`.frm` + controles intrínsecos básicos + `DoEvents`).

---

## 3. Track A: Nuevo Roadmap de Desarrollo `vb7c` (Proyectos Nuevos x32 / x64)

### Hito 17 — Renombrado a `vb7c`, Contrato `TOOLCHAIN_SPEC` y Soporte Dual-Target (`win32` + `win64`) `[COMPLETADO]`
*Objetivo: Integración directa con ViBa7-x86 IDE y compilación nativa dual x86/x64 desde una sola CLI.*
- **17.1 Renombrado y CLI unificada (`vb7c.exe`):**
  - Renombrar el binario `vb6c` → `vb7c`.
  - Soportar subcomandos formales de `TOOLCHAIN_SPEC.md`: `build`, `check`, `version`, `help` (manteniendo compatibilidad con invocación directa `vb7c archivo.vbp`).
  - Soportar `--target win32|x86` y `--target win64|x64`, `--mode gui|console|dll|ocx`, `--format json|text`, `--define KEY=VALUE`, `--debug`, `--optimize`.
  - Emisión de diagnósticos JSON (`ViBaCompilerOutput` v1.0) y códigos de salida estándar (`0`, `1`, `2`, `3`, `10`).
- **17.2 Backend & Linker Dual-Arch (`i686-pc-windows-msvc` y `x86_64-pc-windows-msvc`):**
  - Parametrizar `LlvmEmitter` y `Backend` según `TargetArch` (`Win32` vs `Win64`): `target triple` y `target datalayout` específicos por arquitectura.
  - Parametrizar `Linker` para descubrir y enlazar bibliotecas MSVC y Windows SDK de `x86` (`lib\x86`, `ucrt\x86`, `um\x86`) y `x64` (`lib\x64`, `ucrt\x64`, `um\x64`).
  - Generalizar `PeInfo::inspect` para validar tanto **PE32 (`0x014C` / `0x010B`)** como **PE32+ (`0x8664` / `0x020B`)**.
  - Garantizar que `vb6_runtime.c` compile sin advertencias ni errores en 32 y 64 bits.
  - Batería de pruebas automatizadas compilando y ejecutando binarios nativos **x32 y x64**.

### Hito 18 — Extensiones ViBa7 / VBA7 y Win32/Win64 API (`PtrSafe`, `LongPtr`, `AddressOf`) `[COMPLETADO]`
*Objetivo: Permitir código moderno portable x32/x64 en proyectos nuevos de ViBa7.*
- Soporte completo en Lexer/Parser/Semántica/IR/LLVM para `LongPtr` (32 bits en `win32`, 64 bits en `win64`) y `LongLong` (`^`, 64 bits en ambas arquitecturas).
- Preprocesador condicional real: `#If Win64 Then`, `#If Win32 Then`, `#If VBA7 Then`, `#If ViBa Then`, `#Const`, `#ElseIf`, `#Else`, `#End If` y flags `--define`.
- Declaraciones externas Win32/Win64 API: `Declare [PtrSafe] Sub/Function ... Lib "..." [Alias "..."] (...) [As ...]`, con conversión automática `BSTR` ↔ `LPSTR`/`LPWSTR` y alineación correcta de UDTs (`4` vs `8` bytes).
- Operador `AddressOf` y soporte de callbacks nativos (`stdcall` en `win32` / `fastcall` en `win64`) para subclasing seguro (`SetWindowLongPtr` / `SetWindowSubclass`).

### Hito 19 — Manejo de Errores Estructurado y `VBA._ErrObject` `[COMPLETADO]`
*Objetivo: Paridad observable de manejo de excepciones y objeto `Err`.*
- Sentencias `On Error GoTo <label>`, `On Error GoTo 0`, `On Error Resume Next`, `Resume`, `Resume Next`, `Resume <label>`.
- Implementación en runtime del objeto global `Err` alineado con `VBA._ErrObject` (verificado en `VBA_default.md`): `Number`, `Source`, `Description`, `HelpFile`, `HelpContext`, `LastDllError`, `Raise`, `Clear`.
- Tabla de saltos / contexto de error por marco de procedimiento en `VB6 IR` y LLVM IR.

### Hito 20 — `Collection`, `For Each`, `UserControls` (`.ctl`) y Eventos (`RaiseEvent` / `WithEvents`) `[COMPLETADO]`
*Objetivo: Completar el modelo orientado a objetos y componentes visuales propios de ViBa7.*
- Implementación de `VBA.Collection` (`Add`, `Item`, `Count`, `Remove`, `_NewEnum` / `IEnumVARIANT`) y bucle `For Each ... In ...` sobre colecciones y arreglos.
- Soporte completo de eventos en clases y formularios: `Event`, `RaiseEvent`, variables `WithEvents` y despacho por sink interno.
- Compilación de `UserControl` (`.ctl`) en proyectos nuevos: composición de controles hijos, propiedades `Property Get/Let/Set`, ciclo de vida (`Initialize`, `InitProperties`, `ReadProperties`, `WriteProperties`, `Resize`, `Terminate`), `PropertyBag`, `Ambient` y `Extender`.

### Hito 21 — I/O de Archivos Clásico y Biblioteca Estándar ViBa7 `[COMPLETADO]`
*Objetivo: Completar las operaciones de consola, archivos y utilidades estándar.*
- I/O de archivos: `Open ... For Input/Output/Append/Binary/Random As #n`, `Close`, `FreeFile`, `Print #`, `Write #`, `Line Input #`, `Input #`, `Get #`, `Put #`, `EOF`, `LOF`, `Loc`, `Seek`.
- Ampliación de controles intrínsecos en `vb7_runtime` y `controls.rs`: `ListBox`, `ComboBox`, `PictureBox`, `HScrollBar`, `VScrollBar`, `Shape`, `Line`, `Menu` (desde `.frm` `Begin VB.Menu`), `Control Arrays` (`Index`).
- Funciones estándar faltantes de `VBA`: `Format$`, `Date`/`Time`/`Now`/`DateAdd`/`DateDiff`, `MsgBox` como función con retorno, `InputBox`, `Shell`, `App` object (`App.Path`, `App.EXEName`, `App.Title`), `Screen` object.

### Hito 22 — Emisión de Bibliotecas (`--mode dll` / `--mode ocx`), Consola y PDB `[COMPLETADO]`
*Objetivo: Permitir que ViBa7-x86 compile DLLs, OCXs y aplicaciones de consola en x32/x64.*
- `--mode console` (`IMAGE_SUBSYSTEM_WINDOWS_CUI`) vs `--mode gui` (`IMAGE_SUBSYSTEM_WINDOWS_GUI`).
- `--mode dll` (`PE32` / `PE32+` DLL con `DllMain` y exportaciones).
- `--debug` generación de símbolos CodeView / `.pdb` vía `lld-link /DEBUG`.

---

## 4. Track B: Hoja de Ruta Paralela de Retrocompatibilidad VB6 SP6

Se ejecutará de forma incremental conforme el IDE **ViBa7-x86** habilite cada área de compatibilidad clásica, usando la evidencia binaria de `VB6-Research`:

| Hito | Área | Base Documental / Evidencia en `LIBRARY VB6` | Alcance Técnico |
| :---: | :--- | :--- | :--- |
| **B1** | **ABI `msvbvm60.dll` (x32 opcional)** | `MSVBVM60_DLL.md`, `VBInternal_3.md`, `Runtime_Core.md` | Emisión de `VBHeader` (`VB5!`), `ProjectInfo`, `ObjectTable` y enlace opcional con `ThunRTMain` cuando se compile en modo legado x32. |
| **B2** | **COM / ActiveX & TypeLibs** | `COM_ActiveX.md`, `Don Box - Essential COM.pdf`, `Curland Cap. 3-8` | Implementación de `IUnknown` / `IDispatch` binarios, `CreateObject`, `GetObject`, consumo temprano de `.tlb`/`.olb` e `IConnectionPoint`. |
| **B3** | **Paridad `VB6.OLB` & OCX** | `VB_default.md` (98 tipos), `VBRUN_3.md` (96 tipos), `UserControls.md` | Paridad completa de propiedades/métodos/eventos de controles clásicos e integración con contenedores OCX / manifiestos SxS. |
| **B4** | **Golden Suite Empresarial** | `VB6 Business & Distributed Objects` (418 archivos, 197 clases) | Compilación y validación automática de proyectos empresariales complejos de Rockford Lhotka y aplicaciones reales de VB6. |
