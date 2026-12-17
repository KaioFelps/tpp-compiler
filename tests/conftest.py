import os
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

PROJECT_ROOT = Path(__file__).parent.parent

# Adiciona a raiz do projeto ao sys.path
sys.path.insert(0, str(PROJECT_ROOT))


def pytest_addoption(parser):
    parser.addoption(
        "--lexer",
        action="store",
        default="ply",
        choices=["all", "ply", "mandfa", "symtable", "symtableman", "automatalib", "automatalibman", "rust"],
        help="Especifica qual lexer testar: ply, mandfa, symtable, symtableman, automatalib, automatalibman, rust ou all (padrão: ply)",
    )
    parser.addoption(
        "--parser",
        action="store",
        default="yacc",
        choices=["all", "yacc", "topdown", "rust"],
        help="Especifica qual parser testar: yacc, topdown, rust ou all (padrão: yacc)",
    )
    parser.addoption(
        "--sema",
        action="store",
        default="rust",
        choices=["all", "rust"],
        help="Especifica qual analisador semântico testar: rust ou all (padrão: rust)",
    )
    parser.addoption(
        "--codegen",
        action="store",
        default="rust",
        choices=["all", "llvm", "rust"],
        help="Especifica qual gerador de código testar: llvm, rust ou all (padrão: rust)",
    )


def pytest_collection_modifyitems(config, items):
    lexer = config.getoption("--lexer")
    if not lexer or lexer == "all":
        return

    selected = []
    deselected = []

    for item in items:
        # Verifica se o teste possui o parâmetro 'lexer_type'
        lexer_type = getattr(item, "callspec", None) and item.callspec.params.get("lexer_type")
        if lexer_type is not None:
            if lexer_type == lexer:
                selected.append(item)
            else:
                deselected.append(item)
        else:
            selected.append(item)

    if deselected:
        config.hook.pytest_deselected(items=deselected)
        items[:] = selected


def _resolve_rust_binary_name() -> str:
    cargo_toml = PROJECT_ROOT / "Cargo.toml"
    if cargo_toml.exists():
        with cargo_toml.open("rb") as f:
            data = tomllib.load(f)
        bins = data.get("bin")
        if bins and isinstance(bins, list) and "name" in bins[0]:
            return bins[0]["name"]
        package_name = data.get("package", {}).get("name")
        if package_name:
            return package_name
    return "tppc"


@pytest.fixture(scope="session")
def rust_binary() -> Path:
    bin_name = _resolve_rust_binary_name()
    suffix = ".exe" if os.name == "nt" else ""
    return PROJECT_ROOT / "target" / "release" / f"{bin_name}{suffix}"


@pytest.fixture(scope="session", autouse=True)
def build_rust_binary(request):
    """Compila o projeto Rust em release uma única vez antes da sessão de testes."""
    opts = (
        request.config.getoption("lexer"),
        request.config.getoption("parser"),
        request.config.getoption("sema"),
        request.config.getoption("codegen"),
    )

    env = os.environ.copy()
    # Preserva RUSTFLAGS existentes (se houver) e adiciona -A unused
    existing_flags = env.get("RUSTFLAGS", "")
    env["RUSTFLAGS"] = f"{existing_flags} -A unused".strip()

    if any(opt in ("all", "rust") for opt in opts):
        print("\n[+] Compilando o binário Rust (release)...")

        subprocess.run(["cargo", "build", "--release", "-q"], env=env, check=True)