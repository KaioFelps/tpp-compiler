import re
import subprocess


def _listar_estrategias(config):
    codegen_opt = config.getoption("codegen")
    if codegen_opt == "all":
        return ["llvm", "rust"]
    return [codegen_opt]


def pytest_generate_tests(metafunc):
    if "codegen_type" in metafunc.fixturenames:
        metafunc.parametrize("codegen_type", _listar_estrategias(metafunc.config))


def test_principal_vazia_valida_e_executa(codegen_type, tmp_path, rust_binary):
    exe_file = tmp_path / "teste_001.exe"

    if codegen_type == "rust":
        tpp_file = tmp_path / "teste_001.tpp"
        tpp_file.write_text(
            "inteiro principal()\n"
            "    retorna(0)\n"
            "fim\n",
            encoding="utf-8",
        )
        compile_res = subprocess.run(
            [str(rust_binary), "-k", "-o", str(tpp_file)],
            capture_output=True,
            text=True,
        )
        assert compile_res.returncode == 0, compile_res.stderr
        ll_file = tmp_path / "teste_001.tpp.ll"
        assert ll_file.exists(), f"Arquivo LLVM-IR não gerado: {ll_file}"
    else:
        raise "Versão não implementada"

    ir_text = ll_file.read_text(encoding="utf-8")
    assert re.search(r'define i32 @"?main"?\(\)', ir_text), ir_text
    assert "ret i32 0" in ir_text

    subprocess.run(["clang", str(ll_file), "-o", str(exe_file)], check=True)
    res = subprocess.run([str(exe_file)])
    assert res.returncode == 0


def test_funcao_com_parametros_e_escopo(codegen_type, tmp_path, rust_binary):
    if codegen_type == "rust":
        tpp_file = tmp_path / "soma.tpp"
        tpp_file.write_text(
            "inteiro: g\n\n"
            "inteiro soma(inteiro: a, inteiro: b)\n"
            "    inteiro: r\n"
            "    r := a + b\n"
            "    retorna(r)\n"
            "fim\n\n"
            "inteiro principal()\n"
            "    retorna(soma(2, 3))\n"
            "fim\n",
            encoding="utf-8",
        )
        compile_res = subprocess.run(
            [str(rust_binary), "-k", "-o", str(tpp_file)],
            capture_output=True,
            text=True,
        )
        assert compile_res.returncode == 0, compile_res.stderr
        ll_file = tmp_path / "soma.tpp.ll"
        assert ll_file.exists(), f"Arquivo LLVM-IR não gerado: {ll_file}"
    else:
        raise "Versão não implementada"

    # lli interpreta o .ll diretamente (sem nem precisar gerar executável)
    run = subprocess.run(["lli", str(ll_file)])
    assert run.returncode == 5