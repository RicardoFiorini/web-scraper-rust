# Web Scraper em Rust

Um web scraper simples, porém robusto, desenvolvido em Rust para coletar dados de livros do site [Books to Scrape](http://books.toscrape.com/). Este projeto serve como um ótimo exemplo de como realizar requisições HTTP, fazer parsing de HTML e extrair informações estruturadas de páginas web usando bibliotecas populares do ecossistema Rust.

## Funcionalidades

-   Coleta o **título**, **preço** e **disponibilidade** de todos os livros na página principal.
-   Usa um fluxo assíncrono para requisições de rede, garantindo performance e eficiência.
-   Estrutura os dados extraídos em uma `struct` para fácil manipulação.
-   Demonstra o uso de seletores CSS para encontrar elementos específicos no HTML.

## Bibliotecas Utilizadas

-   [**reqwest**](https://crates.io/crates/reqwest): Uma biblioteca de cliente HTTP ergonômica e poderosa para fazer requisições web.
-   [**scraper**](https://crates.io/crates/scraper): Uma biblioteca para parsing de HTML e travessia do DOM usando seletores CSS.
-   [**tokio**](https://crates.io/crates/tokio): Um runtime assíncrono para escrever aplicações de rede performáticas e confiáveis.

## Como Usar

### Pré-requisitos

-   Ter o [Rust e o Cargo](https://www.rust-lang.org/tools/install) instalados em sua máquina.

### Passos para Execução

1.  **Clone o repositório:**
    ```sh
    git clone <URL_DO_SEU_REPOSITÓRIO>
    cd web-scraper-rust
    ```

2.  **Compile e execute o projeto:**
    O Cargo irá baixar e compilar todas as dependências automaticamente.
    ```sh
    cargo run
    ```

### Saída Esperada

Após a execução, você verá no terminal uma lista dos livros encontrados, com seus respectivos detalhes, formatados da seguinte maneira:

```
Iniciando o scraper para a URL: [http://books.toscrape.com/](http://books.toscrape.com/)
HTML recebido com sucesso!
Iniciando a extração dos dados dos livros...

--- 20 Livros Encontrados ---
Book {
    title: "A Light in the Attic",
    price: "£51.77",
    availability: "In stock",
}
Book {
    title: "Tipping the Velvet",
    price: "£53.74",
    availability: "In stock",
}
... e assim por diante
```

## Estrutura do Código

O fluxo principal do programa em `src/main.rs` segue os seguintes passos:
1.  **Requisição HTTP**: Envia uma requisição `GET` para a URL alvo.
2.  **Parsing do HTML**: Converte o corpo da resposta (string de HTML) em uma estrutura de dados que pode ser navegada.
3.  **Definição de Seletores**: Define os seletores CSS para encontrar os "cards" dos livros e os dados específicos dentro de cada um (título, preço, etc.).
4.  **Extração de Dados**: Itera sobre os elementos encontrados e extrai as informações, armazenando-as em um vetor de `structs`.
5.  **Exibição**: Imprime os dados coletados no console de forma organizada.

## Autor

Este projeto foi desenvolvido por **Ricardo Fiorini Cuato**.

-   **GitHub**: [github.com/RicardoFiorini](https://github.com/RicardoFiorini)
-   **LinkedIn**: [linkedin.com/in/ricardofiorini](https://www.linkedin.com/in/ricardofiorini/)

## Licença

Este projeto está sob a licença MIT. Veja o arquivo `LICENSE` para mais detalhes.