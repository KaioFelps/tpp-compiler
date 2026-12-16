import pytest
import subprocess
import shlex
import sys
import os
import fnmatch


def pytest_generate_tests(metafunc):
    """Gera dinamicamente os casos de teste com base na opção --sema."""
    sema_opt = metafunc.config.getoption("sema")

    if sema_opt == "all":
        semas = ["rust"]
    else:
        semas = [sema_opt]

    # Testes para se passar um arquivo em branco, um arquivo com outra extensão e um arquivo .tpp que não existe.
    cases = []
    for sema in semas:
        cases.append((sema, "-k", ""))
        cases.append((sema, "-k", "teste.c"))
        cases.append((sema, "-k", "notexist.tpp"))

    # Arquivos de teste .tpp
    files = sorted(fnmatch.filter(os.listdir('tests/sem-tests/'), '*.tpp'))
    for file in files:
        for sema in semas:
            cases.append((sema, "-k", file))

    metafunc.parametrize("sema_type, key_option, input_file", cases)


def test_execute(sema_type, key_option, input_file):
    if input_file != "":
        path_file = "tests/sem-tests/" + input_file
    else:
        path_file = ""

    if sema_type == "rust":
        bin_path = "./target/release/tppc"
        if sys.platform == "win32":
            bin_path += ".exe"

        # Ajuste "-s", "sema" caso o estágio na sua CLI tenha outro nome (ex: "semantic")
        cmd = [bin_path, "-i", "-s", "sema", key_option]
        if path_file:
            cmd.append(path_file)

        # Redireciona stderr para stdout para capturar erros/avisos semânticos impressos no stderr
        process = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    else:
        cmd = f"python src/tpp_compiler.py --sema {sema_type} {key_option} {path_file}"
        process = subprocess.Popen(shlex.split(cmd), stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    stdout, stderr = process.communicate()

    output_path = "tests/sem-tests/" + input_file + ".sem.out"
    with open(output_path, "r", encoding="utf-8") as output_file:
        expected_output = output_file.read()

    generated_output = stdout.decode("utf-8").strip()

    print("Generated output:")
    print(generated_output)
    print("Expected output:")
    print(expected_output)

    assert generated_output == expected_output.strip()


if __name__ == "__main__":
    sys.exit(pytest.main(sys.argv[1:] + [__file__]))
