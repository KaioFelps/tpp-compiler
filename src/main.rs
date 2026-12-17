mod cli;
mod codegen;
mod errors;
mod graphviz;
mod lexer;
mod parser;
mod semantic;
mod span;
mod token;

use crate::{
    cli::{Args, CompilerStepStop},
    codegen::{CodeGenOutput, Generator},
    errors::{TppCompilerError, TppResult},
    graphviz::{export_ast_graphviz, export_cst_graphviz},
    lexer::{Lexer, ManualDFALexer},
    parser::{CstNode, Parser, ParserOutput},
    semantic::{AnalysisOutput, SemanticAnalyser, ast::Program, symbols::SymbolTable},
    token::Token,
};
use anyhow::anyhow;
use clap::Parser as _;
use inkwell::context::Context;
use log::{debug, error, info, warn};
use std::{
    collections::HashMap,
    fs::{self, OpenOptions, exists, read_to_string},
    path::Path,
    process::exit,
};
use tracing_subscriber::EnvFilter;

fn init_logging() -> anyhow::Result<()> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open("tpp_compiler.log")?;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(file)
        .with_ansi(false)
        .with_file(true)
        .with_line_number(true)
        .compact()
        .init();

    Ok(())
}

fn validate_source_files(args: &Args) -> Result<(), TppCompilerError> {
    if args.source_files.is_empty() {
        return Err(TppCompilerError::new_global("ERR-GLOB-USE", args.use_errors_key, None));
    }

    if !args.source_files.iter().all(|path| path.ends_with(".tpp")) {
        return Err(TppCompilerError::new_global(
            "ERR-GLOB-NOT-TPP",
            args.use_errors_key,
            None,
        ));
    }

    if args.source_files.iter().any(|path| !exists(path).is_ok_and(|v| v)) {
        return Err(TppCompilerError::new_global(
            "ERR-GLOB-FILE-NOT-EXISTS",
            args.use_errors_key,
            None,
        ));
    }

    Ok(())
}

fn acquire_source_codes(args: &Args) -> anyhow::Result<HashMap<&str, String>> {
    let mut source_codes = HashMap::<&str, String>::new();

    for file in &args.source_files {
        info!("[acquire_source_codes::{file}] Lendo o conteúdo do arquivo de código-fonte");
        let data = read_to_string(file)?;
        debug!("[acquire_source_codes::{file}] Lido o conteúdo do arquivo");
        source_codes.insert(file.as_str(), data);
        debug!("[acquire_source_codes::{file}] Finalizada tokenização do arquivo");
    }

    Ok(source_codes)
}

fn lex_and_print_source_code(args: &Args, file: &str, source_code: &str) {
    info!("[lex_and_print_source_code::{file}] Iniciando a análise léxica do arquivo");
    let mut lexer = ManualDFALexer::new(
        source_code,
        args.use_errors_key,
        args.use_identifiers_subset,
        args.omit_eos,
    );

    debug!("[lex_and_print_source_code::{file}] Instanciado o lexer para iniciar a análise");
    for token in lexer.get_tokens() {
        match token {
            Ok(token) => println!("{}", token.kind()),
            Err(mut err) => {
                err.set_file(file.to_string());
                eprintln!("{err}");
            }
        }
    }
    debug!("[lex_and_print_source_code::{file}] Finalizada a tokenização do arquivo");
}

fn lex_source_code<'a>(args: &Args, file: &str, data: &'a str) -> anyhow::Result<Vec<Token<'a>>> {
    info!("[lex_source_files::{file}] Iniciando a análise léxica do arquivo");
    let mut lexer = ManualDFALexer::new(data, args.use_errors_key, args.use_identifiers_subset, args.omit_eos);

    debug!("[lex_source_files::{file}] Instanciado o lexer para iniciar a análise");
    let tokens = lexer.tokenize().map_err(|err| err.with_file(file.to_string()))?;
    debug!("[lex_source_files::{file}] Finalizada a tokenização do arquivo");

    Ok(tokens)
}

fn parse_source_code<'a>(args: &Args, file: &'a str, tokens: Vec<Token<'a>>) -> anyhow::Result<ParserOutput<'a>> {
    info!("[parse_source_code::{file}] Instanciado o parser para iniciar a análise");
    let parser = Parser::new(file, tokens, args.use_errors_key);

    debug!("[parse_source_code::{file}] Iniciando a análise sitática do arquivo");
    let result = parser.into_cst();
    debug!("[parse_source_code::{file}] Finalizado o parsing do arquivo");

    Ok(result)
}

fn semantically_analyse_source_code(
    args: &Args,
    code: &str,
    file: &str,
    cst_root: CstNode<'_>,
) -> anyhow::Result<AnalysisOutput> {
    info!("[semantically_analyse_source_code::{file}] Instanciado o analisador semântico para iniciar a análise");
    let analyser = SemanticAnalyser::new(args.use_errors_key, code, file);

    debug!("[semantically_analyse_source_code::{file}] Iniciando a análise semântica do arquivo");
    let result = analyser.analyse(cst_root);
    debug!("[semantically_analyse_source_code::{file}] Finalizado a análise semântica e geração de AST do arquivo");

    Ok(result)
}

/// Generates the LLVM-IR code frmo the AST and master vector, validates it and stores it.
pub fn generate_llvm_ir(
    program: &Program,
    symbol_tables: &[SymbolTable],
    source: &str,
    source_filename: &str,
    force_error_key: bool,
) -> TppResult<CodeGenOutput> {
    let context = Context::create();
    let module_name = Path::new(source_filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("tpp_module");

    let mut generator = Generator::new(
        &context,
        module_name,
        symbol_tables,
        source,
        source_filename,
        force_error_key,
    );
    generator.generate_program(program)?;

    if let Err(err) = generator.module.verify() {
        return Err(generator.unexpected_error(
            None,
            format_args!("falha na verificação do módulo LLVM: {}", err.to_string()),
        ));
    }

    let llvm_ir = generator.module.print_to_string().to_string();
    let output_path = format!("{source_filename}.ll");

    if let Err(err) = fs::write(&output_path, &llvm_ir) {
        return Err(generator.unexpected_error(
            None,
            format_args!("não foi possível gravar o arquivo `{output_path}`: {err}"),
        ));
    }

    debug!("[codegen::{source_filename}] LLVM-IR gerado e validado em {output_path}");

    Ok(CodeGenOutput { llvm_ir, output_path })
}

fn run() -> anyhow::Result<()> {
    init_logging()?;
    let args = Args::parse();
    debug!("Leitura de argumentos finalizada.");

    validate_source_files(&args)?;

    let source_codes = acquire_source_codes(&args)?;

    for (file, source_code) in &source_codes {
        if args.stop_at_step.is_some_and(|step| step == CompilerStepStop::Lexer) {
            lex_and_print_source_code(&args, file, source_code);
            continue;
        }

        let tokens = lex_source_code(&args, file, source_code)?;
        let output = parse_source_code(&args, file, tokens)?;
        let shall_stop_at_parser = args
            .stop_at_step
            .is_some_and(|stop_at| matches!(stop_at, CompilerStepStop::Parser));

        let cst;
        match output {
            ParserOutput::Failure(errors_bag) => return Err(anyhow!(errors_bag)),
            ParserOutput::PartialFailure(_, mut errors_bag) => {
                if !errors_bag.is_empty() && args.output_cst {
                    let syntax_tree_gen_warning = TppCompilerError::new_parser(
                        "WAR-SYN-NOT-GEN-SYNTAX-TREE",
                        args.use_errors_key,
                        file.to_string(),
                        None,
                        None,
                    );
                    errors_bag.append_error(syntax_tree_gen_warning);
                }

                return Err(anyhow!(errors_bag));
            }
            ParserOutput::Success(cst_root) if shall_stop_at_parser => {
                cst = cst_root;
                if args.output_cst {
                    export_cst_graphviz(&args, file, &cst)?;

                    let gen_tree_warn = TppCompilerError::new_parser(
                        "WAR-SYN-GEN-SYNTAX-TREE",
                        args.use_errors_key,
                        file.to_string(),
                        None,
                        None,
                    );

                    let output_file_warn = TppCompilerError::new_parser(
                        "WAR-SYN-OUTPUT-FILE",
                        args.use_errors_key,
                        format!("{file}.cst.png"),
                        None,
                        None,
                    );

                    println!("{gen_tree_warn}");
                    println!("{output_file_warn}");
                }

                let success_warn = TppCompilerError::new_parser(
                    "WAR-SYN-ANA-SUCCESS",
                    args.use_errors_key,
                    file.to_string(),
                    None,
                    None,
                );
                println!("{success_warn}");
            }
            ParserOutput::Success(cst_root) => cst = cst_root,
        };

        if shall_stop_at_parser {
            continue;
        }

        let shall_stop_at_semantic = args
            .stop_at_step
            .is_some_and(|stop_at| matches!(stop_at, CompilerStepStop::Semantic));

        let output = semantically_analyse_source_code(&args, source_code, file, cst)?;

        let ast;
        let master_vec;

        match output {
            AnalysisOutput::Success(program, symbol_tables) => {
                ast = program;
                master_vec = symbol_tables;
            }
            AnalysisOutput::SuccessWithWarnings(program, symbol_tables, warnings_bag) => {
                ast = program;
                master_vec = symbol_tables;

                if !args.omit_warnings {
                    println!("{warnings_bag}");
                } else {
                    warn!("[run::{file}] Warnings omitidos pela flag --omit-warnings:\n{warnings_bag}");
                }
            }
            AnalysisOutput::PartialFailure(_, _, mut errors_bag) | AnalysisOutput::Failure(mut errors_bag) => {
                if args.output_ast && shall_stop_at_semantic {
                    let syntax_tree_gen_warning = TppCompilerError::new_semantic(
                        "WAR-SEM-NOT-GEN-SYNTAX-TREE",
                        args.use_errors_key,
                        file.to_string(),
                        None,
                        None,
                    );
                    errors_bag.append_error(syntax_tree_gen_warning);
                }

                return Err(anyhow!(errors_bag));
            }
        }

        if shall_stop_at_semantic && args.output_ast {
            if let Err(err) = export_ast_graphviz(&args, file, &ast, &master_vec, source_code) {
                error!("[run] Deu erro ao tentar exportar a AST com graphviz: {err:?}");
                let syntax_tree_gen_warning = TppCompilerError::new_semantic(
                    "WAR-SEM-NOT-GEN-SYNTAX-TREE",
                    args.use_errors_key,
                    file.to_string(),
                    None,
                    None,
                );
                println!("{syntax_tree_gen_warning}");
            } else {
                let gen_tree_warn = TppCompilerError::new_semantic(
                    "WAR-SEM-GEN-SYNTAX-TREE",
                    args.use_errors_key,
                    format!("{file}.ast.png"),
                    None,
                    None,
                );
                println!("{gen_tree_warn}");
            }
        }

        if !shall_stop_at_semantic {
            info!("[run::{file}] Iniciando geração de LLVM-IR");
            let generated = generate_llvm_ir(&ast, &master_vec, source_code, file, args.use_errors_key)?;
            info!("[run::{file}] LLVM-IR gravado em {}", generated.output_path);

            let output_file_warn = TppCompilerError::new_codegen(
                "WAR-CODEGEN-OUTPUT-FILE",
                args.use_errors_key,
                generated.output_path,
                None,
            );

            let success_warn =
                TppCompilerError::new_codegen("WAR-CODEGEN-SUCCESS", args.use_errors_key, file.to_string(), None);

            println!("{output_file_warn}");
            println!("{success_warn}");
        }
    }

    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        exit(1);
    }
}
