mod dto;

use dioxus::prelude::*;
use reqwest::{Client, ClientBuilder, Url};

use crate::dto::{Crate, CratesPage, Sort};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        Search {}

    }
}

#[component]
pub fn Search() -> Element {
    let mut selected_sort = use_signal(|| Sort::Relevance);
    let mut search_string = use_signal(|| String::new());

    const SORTS: [Sort; 6] = [
        Sort::Alphabetic,
        Sort::Relevance,
        Sort::Downloads,
        Sort::RecentDownloads,
        Sort::RecentUpdates,
        Sort::NewlyAdded,
    ];

    let sort_data = *selected_sort.read();
    let search_data = search_string.read().clone();
    let search_query = search_data.clone();

    let mut crates = use_resource(move || top_ten_crates(Some(search_query.clone()), sort_data));

    let crates_list: Element = match &*crates.read() {
        Some(Ok(crates)) => {
            rsx! {
            }
        }
        Some(Err(e)) => {
            rsx! {
                p { "Error: {e}" }
            }
        }
        None => {
            rsx! {
                p { "Loading..." }
            }
        }
    };
    
    rsx! {
        h1 { "Top 10 crates"}

        div {
            label { "Search: "}
            input { type: "text" }
        }

        div {
            p { "Sort by:" }
            for sort in SORTS {
                div {
                    button { 
                        disabled: sort_data == sort,
                        onclick: move |_| {
                            selected_sort.set(sort);
                        },
                        { sort.to_string() }
                     }
                }
            }
        }

        button {
            
            onclick: move |_| {
                selected_sort.set(Sort::Relevance);
            },
            "Search"
        }
    }
}

async fn top_ten_crates(search: Option<String>, sort: Sort) -> anyhow::Result<Vec<Crate>> {
    let mut url = Url::parse_with_params(
        "https://crates.io/api/v1/crates",
        [
            ("per_page", "10"),
            ("page", "1"),
            ("sort", sort.to_api_str()),
        ],
    )?;

    if let Some(search) = search {
        url.query_pairs_mut().append_pair("q", &search);
    }

    let client = Client::builder().user_agent("Dioxus").build()?;

    let response = client.get(url).send().await?;
    let page: CratesPage = response.json().await?;

    Ok(page.crates)
}
