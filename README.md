# Oxide: Um Editor de Texto de Terminal Avançado em Rust

**Oxide** é um editor de texto minimalista, porém poderoso, para o terminal, inspirado na filosofia e na eficiência de editores como Vim e Nano. Construído do zero em Rust, este projeto é um *deep dive* em desenvolvimento de sistemas, manipulação de baixo nível de terminais e arquitetura de software robusta. Não é apenas uma ferramenta, mas um estudo de caso sobre como construir aplicações de interface de texto (TUI) performáticas e modernas.

## Features Atuais

-   **Manipulação Direta do Terminal**: Controle total sobre a tela em *raw mode*.
-   **Visualização e Navegação**: Abra arquivos de texto e navegue com as setas do teclado.
-   **Viewport com Scroll**: Renderiza apenas a porção visível do arquivo, permitindo a abertura de arquivos maiores que a tela.
-   **Barra de Status Informativa**: Exibe o nome do arquivo, número de linhas e a posição exata do cursor (linha:coluna).
-   **Arquitetura Modular**: O código é organizado em módulos com responsabilidades claras (`editor`, `document`, `terminal`), seguindo o padrão MVC.
-   **Saída Segura**: Garante que o estado do terminal seja sempre restaurado ao sair, mesmo em caso de pânico.

## Arquitetura Sênior e Decisões de Design

O Oxide foi projetado para ser mais do que um simples script. As seguintes decisões arquitetônicas o qualificam como um projeto de nível sênior:

1.  **O Padrão Model-View-Controller (MVC) em um TUI**:
    -   **Model**: `document.rs` e `row.rs` contêm a representação pura dos dados do texto, sem qualquer lógica de exibição.
    -   **View**: As funções `draw_rows` e `draw_status_bar` dentro de `editor.rs`, em conjunto com a abstração `terminal.rs`, são a camada de visualização. Elas são responsáveis apenas por renderizar o estado atual na tela.
    -   **Controller**: A struct `Editor` e seu loop `run()` atuam como o controlador. Ele captura eventos de entrada (`process_keypress`), atualiza o modelo e comanda a *view* para se redesenhar.

2.  **Abstração e Controle do Terminal**:
    A crate `crossterm` é poderosa, mas seu uso direto espalharia código de I/O por toda a aplicação. O módulo `terminal.rs` abstrai essa complexidade, fornecendo uma API limpa (`read_key`, `draw`) para o resto do editor. A implementação do `Drop` para a struct `Terminal` garante que o *raw mode* seja desativado e a tela seja limpa, um padrão de design essencial para segurança de recursos (RAII).

3.  **Gerenciamento de Viewport e Estado**:
    O editor não imprime o arquivo inteiro. Ele mantém um `offset` que representa o canto superior esquerdo da área visível (o viewport). A lógica de `scroll()` e as funções de desenho usam esse `offset` para calcular exatamente quais linhas e quais partes de linhas devem ser renderizadas, uma otimização crucial para performance.

## Como Executar

### Pré-requisitos

-   [Rust e Cargo](https://www.rust-lang.org/tools/install) instalados.

### Passos

1.  **Clone o repositório:**
    ```sh
    git clone <URL_DO_SEU_REPOSITÓRIO>
    cd oxide-editor
    ```
2.  **Crie um arquivo para testar:**
    ```sh
    echo "Olá, mundo!\nEste é o editor Oxide." > hello.txt
    ```
3.  **Compile e execute:**
    Para obter a melhor performance, sempre execute em modo de *release*.
    ```sh
    cargo run --release
    ```
    *(Por padrão, ele tentará abrir `hello.txt` no diretório atual)*

## Próximos Passos e Evolução

Este projeto é uma base sólida. As próximas funcionalidades para consolidá-lo ainda mais são:
-   [ ] **Busca Incremental**: Implementar uma busca com `Ctrl+F`.
-   [ ] **Syntax Highlighting**: Integrar a crate `syntect` para coloração de código.

## Autor

Este projeto foi desenvolvido por **Ricardo Fiorini Cuato**.

-   **GitHub**: [github.com/RicardoFiorini](https://github.com/RicardoFiorini)
-   **LinkedIn**: [linkedin.com/in/ricardofiorini](https://www.linkedin.com/in/ricardofiorini/)