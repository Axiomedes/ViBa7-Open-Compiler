//! VB6 Open Compiler - Core Compiler Library

pub mod ast;
pub mod codegen;
pub mod controls;
pub mod ir;
pub mod lexer;
pub mod optimizer;
pub mod parser;
pub mod preprocessor;
pub mod semantic;
pub mod symbols;
pub mod types;

use ast::SourceFile;
use lexer::Lexer;
use parser::Parser;
use preprocessor::{preprocess, Defines};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CompileError {
    #[error("Preprocessor error: {0}")]
    Preprocess(#[from] preprocessor::PreprocessError),
    #[error("Lexer error: {0}")]
    Lexer(#[from] lexer::LexerError),
    #[error("Parser error: {0}")]
    Parser(#[from] parser::ParserError),
}

/// Parse VB6/ViBa7 source code text into an Abstract Syntax Tree using default x64 defines.
pub fn parse_source(source: &str) -> Result<SourceFile, CompileError> {
    parse_source_with_defines(source, &Defines::for_target(true))
}

/// Preprocess and parse VB6/ViBa7 source code text with explicit conditional compilation defines.
pub fn parse_source_with_defines(
    source: &str,
    defines: &Defines,
) -> Result<SourceFile, CompileError> {
    let preprocessed = preprocess(source, defines)?;
    let mut lexer = Lexer::new(&preprocessed);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_file()?;
    Ok(ast)
}
