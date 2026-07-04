use trpl::{Either, Html};

async fn page_title(url: &str) -> (&str, Option<String>) {
    let response = trpl::get(url).await;
    let response_text = response.text().await;
    let title = Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html());
    (url, title)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    trpl::block_on(async {
        let url1 = &args[1];
        let url2 = &args[2];

        let title_1 = page_title(url1);
        let title_2 = page_title(url2);

        let (url, maybe_title) = match trpl::select(title_1, title_2).await {
            Either::Left(left) => left,
            Either::Right(right) => right,
        };

        println!("url: {url}");
        match maybe_title {
            Some(t) => println!("title: {t}"),
            None => println!("no title"),
        }
    });
}
