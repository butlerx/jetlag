#![warn(clippy::pedantic)]
mod app;
mod components;
mod constants;
mod edition;
mod pages;
mod settings;
mod storage;
mod units;

use app::{App, Route};

fn main() {
    wasm_logger::init(wasm_logger::Config::default());
    yew::Renderer::<App>::new().render();
}
