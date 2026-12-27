use serde::Deserialize;
use std::{error::Error, fs, io, path::Path, process::Command};

#[derive(Deserialize)]
#[serde(transparent)]
struct Content(std::collections::BTreeMap<String, String>);

impl Content {
    fn render(
        &self,
        template: &str,
        production: &str,
        development: &str,
    ) -> Result<String, Box<dyn Error>> {
        let mut page = String::new();
        let mut remaining = template;
        while let Some((prefix, field)) = remaining.split_once("{{") {
            page.push_str(prefix);
            let (key, rest) = field.split_once("}}").ok_or("Unclosed template field")?;
            if key == "production_chart" {
                page.push_str(production);
            } else if key == "development_chart" {
                page.push_str(development);
            } else {
                let value = self
                    .0
                    .get(key)
                    .ok_or_else(|| format!("Missing config.toml field: {key}"))?;
                page.push_str(&escape_html(value));
            }
            remaining = rest;
        }
        page.push_str(remaining);
        Ok(page)
    }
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
    let mut content: Content = toml::from_str(&fs::read_to_string("config.toml")?)?;
    if !content.0.contains_key("copyright_year") {
        let date = Command::new("date").args(["-u", "+%Y"]).output()?;
        if !date.status.success() {
            return Err(io::Error::other("Could not determine the copyright year").into());
        }
        let year = String::from_utf8(date.stdout)?;
        content
            .0
            .insert("copyright_year".into(), year.trim().into());
    }
    let template = fs::read_to_string("templates/index.html")?;
    let font = Command::new("fc-match")
        .args(["-f", "%{file}", "sans-serif"])
        .output()?;
    if !font.status.success() || font.stdout.is_empty() {
        return Err(io::Error::other("Could not find an installed system font").into());
    }
    let font_path = String::from_utf8(font.stdout)?;
    let renderer = ferrigura::Renderer::builder(&ferrigura::Value::empty_object())
        .with(ferrigura::diagrams::flowchart())
        .font_file("sans-serif", font_path.trim())?
        .build();
    let options = ferrigura::RenderOptions {
        no_embed_fonts: true,
        ..Default::default()
    };
    let production =
        renderer.render_with(&fs::read_to_string("diagrams/production.mmd")?, &options)?;
    let development =
        renderer.render_with(&fs::read_to_string("diagrams/development.mmd")?, &options)?;
    let page = content.render(&template, &production, &development)?;
    let output = Path::new("../dist");
    fs::create_dir_all(output)?;
    fs::write(output.join("index.html"), page)?;
    fs::write(output.join("production.svg"), production)?;
    fs::write(output.join("development.svg"), development)?;
    fs::copy("static/style.css", output.join("style.css"))?;
    Ok(())
}
