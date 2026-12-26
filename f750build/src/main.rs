use std::fs;
use std::fs::File;
use std::path::PathBuf;
use anyhow::anyhow;
use clap::Parser;
use log::{debug, error, info};
use walkdir::WalkDir;
use f750c::bytecode;
use f750c_neo::{lexer, CompilerContext};
use f750c_neo::source::{PathIdentifier, SourceFile, SourceMap};
use crate::cli::{Cli, Command};
use crate::config::BuildManifest;
use crate::diagnostic_render::DiagnosticRenderer;

mod logging;
mod cli;
mod config;
mod constants;
mod diagnostic_render;

fn main() -> anyhow::Result<()> {
    println!("f750build, the build system for Fight750 State Script");
    println!("Copyright (c) 2026, KuromeSama6");
    println!("Bytecode Version {:X}", bytecode::F750_VERSION);

    logging::init();
    let cli = Cli::parse();

    match &cli.command {
        Command::Build => build_project()?,
    }

    Ok(())
}

fn build_project() -> anyhow::Result<()> {
    let manifest = read_manifest()?;
    let diag_renderer = DiagnosticRenderer::new();

    info!("Building [{}]", manifest.get_full_name());

    let source_dir = PathBuf::from(constants::SOURCE_DIR_NAME);
    let files = WalkDir::new(&source_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .collect::<Vec<_>>();
    let mut sourcemap = SourceMap::new();

    for file in files {
        let path = file.path();

        // strip str
        let relative_path = path
            .strip_prefix(&source_dir)?
            .with_extension("");
        let id = PathIdentifier::from_path(&relative_path)?;

        // read content
        let content = fs::read_to_string(path)?;
        let source_file = SourceFile::new(id, content);
        sourcemap.add_source_file(source_file);
    }

    let mut ctx = CompilerContext::new();

    for (id, file) in &sourcemap.map {
        let res = lexer::lex_source(&file.content, *id, 0, &mut ctx)
            .map_err(|c| anyhow!(c))?;
    }

    if ctx.diagnostics.has_error() {
        error!("Compilation failed at lexing stage:");
    }

    diag_renderer.render_all(&sourcemap, &ctx.diagnostics)?;

    if ctx.diagnostics.has_error() {
        return Ok(());
    }

    Ok(())
}

fn read_manifest() -> anyhow::Result<BuildManifest> {
    let file = File::open(constants::BUILD_MANIFEST_FILE_NAME)?;
    let ret = serde_json::from_reader(file)?;
    Ok(ret)
}