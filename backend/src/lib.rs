//! Backend code generator for ViBa7 Compiler (`vb7c`) supporting Win32 (PE32) and Win64 (PE32+).

pub mod emitter;
pub mod toolchain;

pub use emitter::LlvmEmitter;
pub use toolchain::{Toolchain, ToolchainError};

use std::path::Path;
use thiserror::Error;
use vb6_compiler::ir::IrModule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetArch {
    Win32,
    Win64,
}

impl TargetArch {
    pub fn parse(s: &str) -> Result<Self, BackendError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "win32" | "x86" | "x32" | "i386" | "i686" => Ok(Self::Win32),
            "win64" | "x64" | "amd64" | "x86_64" | "x86-64" => Ok(Self::Win64),
            other => Err(BackendError::CodeGen(format!(
                "Unsupported target architecture '{}'. Expected 'win32'/'x86' or 'win64'/'x64'.",
                other
            ))),
        }
    }

    pub fn triple(&self) -> &'static str {
        match self {
            Self::Win32 => "i686-pc-windows-msvc",
            Self::Win64 => "x86_64-pc-windows-msvc",
        }
    }

    pub fn is_64bit(&self) -> bool {
        matches!(self, Self::Win64)
    }

    pub fn spec_name(&self) -> &'static str {
        match self {
            Self::Win32 => "win32",
            Self::Win64 => "win64",
        }
    }
}

#[derive(Debug, Error)]
pub enum BackendError {
    #[error("Toolchain error: {0}")]
    Toolchain(#[from] ToolchainError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Code generation error: {0}")]
    CodeGen(String),
}

pub struct Backend {
    target: String,
    arch: TargetArch,
    emitter: LlvmEmitter,
    toolchain: Option<Toolchain>,
}

impl Backend {
    pub fn new(target: &str) -> Self {
        let arch = TargetArch::parse(target).unwrap_or(TargetArch::Win64);
        let emitter = LlvmEmitter::new(arch.triple());
        let toolchain = Toolchain::discover().ok();
        Self {
            target: target.to_string(),
            arch,
            emitter,
            toolchain,
        }
    }

    pub fn target(&self) -> &str {
        &self.target
    }

    pub fn arch(&self) -> TargetArch {
        self.arch
    }

    /// Emit textual LLVM IR for an IrModule.
    pub fn emit_llvm_ir(&self, module: &IrModule, emit_main_wrapper: bool) -> String {
        self.emitter.emit_module(module, emit_main_wrapper)
    }

    /// Compile IrModule directly to a native Windows COFF object file (.obj).
    pub fn compile_to_object(
        &self,
        module: &IrModule,
        output_obj: &Path,
        emit_main_wrapper: bool,
    ) -> Result<(), BackendError> {
        let toolchain = self
            .toolchain
            .as_ref()
            .ok_or(ToolchainError::CompilerNotFound)?;

        let llvm_ir = self.emit_llvm_ir(module, emit_main_wrapper);
        toolchain.compile_llvm_ir_to_obj_for_target(&llvm_ir, self.arch.triple(), output_obj)?;
        Ok(())
    }

    /// Compile IrModule to object bytes in memory.
    pub fn compile_module(&self, module: &IrModule) -> Result<Vec<u8>, BackendError> {
        let count = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let temp_dir = std::env::temp_dir();
        let temp_obj = temp_dir.join(format!("vb6_tmp_{}_{}.obj", std::process::id(), count));
        self.compile_to_object(module, &temp_obj, false)?;
        let bytes = std::fs::read(&temp_obj)?;
        let _ = std::fs::remove_file(&temp_obj);
        Ok(bytes)
    }
}
