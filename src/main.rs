// Importando as bibliotecas necessárias.
use reqwest::Error;
use scraper::{Html, Selector};

// Definindo uma struct para organizar os dados que vamos coletar.
// O atributo `Debug` nos permite imprimir a struct de forma legível com `{:?}`.
#[derive(Debug)]
struct Book {
    title: String,
    price: String,
    availability: String,
}

// A função `main` agora é assíncrona, pois `reqwest` opera de forma não-bloqueante.
// `#[tokio::main]` é uma macro que cria o runtime assíncrono para nós.
#[tokio::main]
async fn main() -> Result<(), Error> {
    let url = "http://books.toscrape.com/";

    println!("Iniciando o scraper para a URL: {}", url);

    // 1. Fazendo a Requisição HTTP
    // Usamos `reqwest::get` para buscar o conteúdo da URL.
    // O `?` no final propaga qualquer erro que possa ocorrer durante a requisição.
    let response = reqwest::get(url).await?;
    
    // Verificamos se a requisição foi bem-sucedida (código de status 200 OK).
    if !response.status().is_success() {
        eprintln!("Erro: A requisição falhou com o status {}", response.status());
        return Ok(()); // Encerra o programa de forma controlada.
    }

    // Lemos o corpo da resposta como uma string (o HTML da página).
    let body = response.text().await?;
    println!("HTML recebido com sucesso!");

    // 2. Parsing do HTML
    // Criamos um documento `Html` a partir do corpo da resposta.
    let document = Html::parse_document(&body);

    // 3. Definindo os Seletores CSS
    // Para encontrar esses seletores, você pode usar as ferramentas de desenvolvedor do seu navegador.
    // Clique com o botão direito no elemento que deseja inspecionar e vá em "Inspecionar".
    let book_selector = Selector::parse("article.product_pod").unwrap();
    let title_selector = Selector::parse("h3 > a").unwrap();
    let price_selector = Selector::parse(".price_color").unwrap();
    let availability_selector = Selector::parse(".instock.availability").unwrap();

    let mut books: Vec<Book> = Vec::new();

    println!("Iniciando a extração dos dados dos livros...");

    // 4. Extraindo os Dados
    // Iteramos sobre todos os elementos que correspondem ao `book_selector`.
    for element in document.select(&book_selector) {
        // Para cada "card" de livro, buscamos os dados específicos.
        let title = element
            .select(&title_selector)
            .next() // Pegamos o primeiro elemento que corresponde
            .and_then(|a| a.value().attr("title")) // Pegamos o valor do atributo 'title'
            .unwrap_or("N/A") // Se não encontrar, usa "N/A"
            .to_string();

        let price = element
            .select(&price_selector)
            .next()
            .map(|p| p.inner_html()) // Pegamos o conteúdo HTML interno do elemento
            .unwrap_or("N/A".to_string());

        // `.trim()` remove espaços em branco no início e no fim do texto.
        let availability = element
            .select(&availability_selector)
            .next()
            .map(|a| a.text().collect::<String>().trim().to_string())
            .unwrap_or("N/A".to_string());
        
        // Criamos uma instância da nossa struct `Book` e a adicionamos ao vetor.
        books.push(Book {
            title,
            price,
            availability,
        });
    }

    // 5. Exibindo os Resultados
    if books.is_empty() {
        println!("Nenhum livro encontrado.");
    } else {
        println!("\n--- {} Livros Encontrados ---", books.len());
        for book in books {
            println!("{:#?}", book); // O `{:#?}` imprime a struct de forma "bonita" (pretty-print).
        }
    }

    Ok(())
}