# Compilador T++ Rust

Para o relatório da primeira parte do trabalho, dirija-se ao arquivo [Relatório 1.pdf](./Relatório%201.pdf).
(O código LaTeX do relatório está no diretório `./reports/`.) Para as notas de implementação tomadas durante
o desenvolvimento, veja o arquivo [rust-impl.md](./rust-impl.md).

> [!WARNING]
> Parte do código-fonte Rust pode estar misturado com o código-fonte Python.
> No geral, os módulos Python são prefixados com `tpp` (por exemplo, `tppparser/` ou `tpplexer/`),
> enquanto os do Rust, não (`parser/` ou `lexer`/`).

## Compilando
Para compilar o compilador TPP (Rust), utilize o comando `cargo build --release` e acesse o executável
em `./target/release/tppc <ARGUMENTOS>`.

Opcionalmente, você pode rodar o binário pelo cargo utilizando `cargo run --release -- <ARGUMENTOS>`.

## Uso
> [!WARNING]
> É necessário ter o programa `dot` instalado na sua máquina:
> ```sh
> winget install Graphviz.Graphviz # windows
> brew install graphviz # macos
> sudo apt update && sudo apt install graphviz # linux
> ```

> [!WARNING]
> É necessário ter o `llvm` 23.1.* instalado na sua máquina e disponível no variável de
> ambiente LLVM_SYS_231_PREFIX, pois este é necessário para utilizar a *crate* inkwell.

Considere `tppc` o executável final (veja a seção [Compilando](#compilando)).

Utilize a _flag_ `--help` para ter detalhes de todas as opções do compilador. As principais estão listadas
adiante:
- `-s <lexer | parser | semantic>`: faz com que o compilador execute até o ponto de parada explicitado.
- `-k`: faz com que os erros sejam retornados em suas chaves ao invés de mensagens ricas.
- `-i`: faz com que os identificadores utilizem o subconjunto de identificadores válidos (isso remove
        a maioria dos caracteres utf-8, deixando os poucos que também são aceitos pelas implementações
        em Python).
- `--output-cst`: imprime a árvore sintática concreta resultante do *parser* (se `-s parser` também está
  habilitado).
- `--output-ast`: imprime a árvore sintática abstrata resultante do analisador sintático (se `-s semantic`
  também está habilitado).
- `--omit-warnings`: desabilita a impressão de avisos oriundos da análise semântica.

### Exemplo
```sh
alias tppc=./target/release/tppc
tppc -s lexer ./teste.tpp # executa todas as fases do compilador e emite o código final em LLVM-IR
tppc -s lexer -k ./teste.tpp # executa o compilador até a fase léxica e imprime as chaves dos erros ao invés das mensagens
tppc -s parser --output-cst ./teste.tpp # executa o compilador até a fase léxica e imprime a CST
tppc -s semantic --output-ast ./teste.tpp # executa o compilador até a análise semântica e imprime a AST
```

Sendo este o arquivo `./teste.tpp`:
```txt
{* teste.tpp *}
inteiro: vet[10]
inteiro: tam

tam := 10

{* preenche o vetor no pior caso *}
preencheVetor()
  inteiro: i
  inteiro: j
  i := 0
  j := tam
  repita
    vet[i] = j
    i := i + 1
    j := j - 1
  até i < tam
fim

{* implementação do bubble sort *}
bubble_sort()
  inteiro: i
  i := 0
  repita
    inteiro: j
    j := 0
    repita
      se vet[i] > vet[j] então
        inteiro: temp
        temp := vet[i]
        vet[i] := vet[j]
        vet[j] := temp
      fim
      j := j + 1
    até j < i
    i := i + 1
  até i < tam
fim

{* programa principal *}
inteiro principal()
  preencheVetor()
  bubble_sort()
  retorna(0)
fim
```

A seguinte árvore sintática concreta é gerada (com as *flags* `-s parser --output-cst`):
<br>
![Árvore sintática concreta gerada a partir do código teste.tpp](docs/figuras/teste.tpp.cst.png)

E a seguinte árvore sintática **abstrata** também é gerada (com as *flags* `-s semantic --output-ast`):
<br>
![Árvore sintática concreta gerada a partir do código teste.tpp](docs/figuras/teste.tpp.ast.png)

## Testes
Para rodar os testes, basta executar os comandos assim como já era feito no template: `pytest -v --lexer rust --parser rust`.
Os arquivos de _benchmark_ e demais testes também foram adaptados e podem ser usados normalmente,
com a opção `rust` onde aplicável.

## Implementações em Python
Para utilizar as implementações em Python,
- instale o [uv](https://docs.astral.sh/uv/);
- instale as bibliotecas necessárias (`uv sync`);
- execute o script principal (`uv run src/tpp_compiler.py`).

Para as documentações sobre as implementações em Python, refira-se ao [read-me antigo](./old_README.md).
