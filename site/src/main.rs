use serde::Deserialize;
use std::{error::Error, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Content {
    title: String,
    message: String,
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn main() -> Result<(), Box<dyn Error>> {
    let content: Content = toml::from_str(&fs::read_to_string("config.toml")?)?;
    let template = fs::read_to_string("templates/index.html")?;
    let page = template
        .split("{{title}}")
        .map(|part| part.replace("{{message}}", &escape_html(&content.message)))
        .collect::<Vec<_>>()
        .join(&escape_html(&content.title));
    let output = Path::new("../dist");
    fs::create_dir_all(output)?;
    fs::write(output.join("index.html"), page)?;
    Ok(())
}
