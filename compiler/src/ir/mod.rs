//! VB6 Intermediate Representation (IR).
//! Decoupled from LLVM, providing an explicit, typed three-address code representation.

pub mod lowering;
pub mod model;
pub mod printer;

pub use lowering::AstToIrLowering;
pub use model::*;
pub use printer::IrPrinter;

use crate::ast::SourceFile;

/// Compile a parsed SourceFile into a typed VB6/ViBa7 IrModule (defaulting to 64-bit layout).
pub fn compile_to_ir(source: &SourceFile, module_name: &str) -> IrModule {
    compile_to_ir_for_target(source, module_name, true)
}

/// Compile a parsed SourceFile into a typed VB6/ViBa7 IrModule for a specific target bitness.
pub fn compile_to_ir_for_target(
    source: &SourceFile,
    module_name: &str,
    is_64bit: bool,
) -> IrModule {
    let mut lowering = AstToIrLowering::new_for_target(is_64bit);
    lowering.lower_source_file(source, module_name)
}
