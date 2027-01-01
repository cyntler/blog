use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use chrono::Datelike;
use minijinja::{Environment, UndefinedBehavior, Value, context, value::Serde};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::content::{self, Entry, Language};
use crate::media::Photo;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Site {
    base_url: String,
    author: String,
    author_url: String,
    pl: Description,
    en: Description,
}

#[derive(Deserialize, Serialize)]
struct Description {
    title: String,
    description: String,
}

impl Site {
    fn load(path: &Path) -> Result<Self> {
        let mut site: Self = toml::from_str(&fs::read_to_string(path)?)?;
        if let Ok(url) = std::env::var("SITE_URL") {
            site.base_url = url;
        }
        site.base_url = site.base_url.trim_end_matches('/').to_string();
        let host = site
            .base_url
            .strip_prefix("https://")
            .or_else(|| site.base_url.strip_prefix("http://"));
        ensure!(
            host.is_some_and(|s| !s.is_empty() && !s.contains(['/', '?', '#', ' '])),
            "base_url musi wskazywać na domenę bez ścieżki"
        );
        Ok(site)
    }

    fn text(&self, lang: Language) -> &Description {
        match lang {
            Language::Pl => &self.pl,
            Language::En => &self.en,
        }
    }

    fn image_url(&self, cover: Option<&Photo>) -> String {
        let image = cover.map_or("/apple-touch-icon.png", |photo| &photo.social);
        if image.starts_with("//") {
            format!("https:{image}")
        } else if image.starts_with('/') {
            format!("{}{image}", self.base_url)
        } else {
            image.to_string()
        }
    }

    fn schema(&self, ui: Language, post: Option<&Entry>, image: &str) -> serde_json::Value {
        let lang = post.map_or(ui, |p| p.article.lang);
        let page = self.text(lang);
        let author = json!({"@type": "Person", "name": self.author, "url": self.author_url});
        let mut data = if let Some(post) = post {
            json!({
                "@type": "BlogPosting",
                "headline": post.article.title,
                "description": post.article.description,
                "url": format!("{}{}", self.base_url, post.canonical),
                "mainEntityOfPage": format!("{}{}", self.base_url, post.canonical),
                "datePublished": post.article.date,
                "dateModified": post.article.modified,
                "isPartOf": {"@type": "Blog", "url": format!("{}{}", self.base_url, lang.home()), "name": page.title}
            })
        } else {
            json!({
                "@type": "Blog",
                "name": page.title,
                "description": page.description,
                "url": format!("{}{}", self.base_url, lang.home())
            })
        };
        data["@context"] = json!("https://schema.org");
        data["author"] = author;
        data["inLanguage"] = json!(lang);
        data["image"] = json!(image);
        data
    }
}

fn templates() -> Result<Environment<'static>> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    let labels: BTreeMap<String, BTreeMap<String, String>> =
        toml::from_str(include_str!("../templates/labels.toml"))?;
    env.add_global("labels", Serde(labels));
    env.add_filter("typeset", crate::markdown::typeset);
    env.set_syntax(
        minijinja::syntax::SyntaxConfig::builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .build()?,
    );
    for (name, source) in [
        ("base.html", include_str!("../templates/base.html")),
        ("index.html", include_str!("../templates/index.html")),
        ("article.html", include_str!("../templates/article.html")),
        ("404.html", include_str!("../templates/404.html")),
        ("image.html", include_str!("../templates/image.html")),
        ("gallery.html", include_str!("../templates/gallery.html")),
        ("rss.xml", include_str!("../templates/rss.xml")),
        ("sitemap.xml", include_str!("../templates/sitemap.xml")),
    ] {
        env.add_template(name, source)?;
    }
    Ok(env)
}

fn render_file(env: &Environment, template: &str, path: PathBuf, context: Value) -> Result<()> {
    let markup = env.get_template(template)?.render(context)?;
    // Keep URLs readable in HTML and feeds. MiniJinja also escapes ordinary slashes.
    fs::write(&path, markup.replace("&#x2f;", "/")).with_context(|| path.display().to_string())
}

fn copy_static(source: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    for item in fs::read_dir(source)? {
        let item = item?;
        if item.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = dest.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_static(&item.path(), &path)?;
        } else if item.file_type()?.is_file() {
            fs::copy(item.path(), path)?;
        }
    }
    Ok(())
}

pub fn build(root: &Path, output: &Path) -> Result<usize> {
    let site = Site::load(&root.join("blog.toml")).context("blog.toml")?;
    let env = templates()?;
    copy_static(&root.join("static"), output)?;
    let articles = content::load(root, output, &env)?;
    let mut sitemap = Vec::new();
    let mut count = 0;
    for lang in Language::ALL {
        let posts = content::entries(&articles, lang)?;
        count = posts.len();
        let home = output.join(lang.home().trim_start_matches('/'));
        fs::create_dir_all(&home)?;
        let shared = context! {
            site => Serde(&site), text => Serde(site.text(lang)),
            lang => lang.code(), home => lang.home(), other_home => lang.other().home(),
            year => articles.iter().map(|p| p.modified.year()).max(),
        };
        render_file(
            &env,
            "rss.xml",
            home.join("rss.xml"),
            context! { posts => Serde(&posts), ..shared.clone() },
        )?;
        render_file(
            &env,
            "404.html",
            home.join("404.html"),
            context! { missing => true, post => (), ..shared.clone() },
        )?;

        for post in std::iter::once(None).chain(posts.iter().map(Some)) {
            let path = post.map_or(lang.home(), |p| &p.path);
            let dir = output.join(path.trim_start_matches('/'));
            fs::create_dir_all(&dir)?;
            let cover = post
                .or_else(|| posts.first())
                .and_then(|p| p.article.cover.as_ref());
            let image = site.image_url(cover);
            let schema = site.schema(lang, post, &image);
            let template = if post.is_some() {
                "article.html"
            } else {
                "index.html"
            };
            let canonical = post.map_or(path, |p| &p.canonical);
            let context = context! {
                canonical, missing => false, image,
                image_alt => cover.map_or(&site.author, |photo| &photo.alt),
                schema => Serde(schema), post => Serde(post),
                posts => Serde(if post.is_none() { &posts[..] } else { &[] }),
                ..shared.clone()
            };
            render_file(&env, template, dir.join("index.html"), context)?;
            // An untranslated copy points to its original and stays out of the sitemap.
            if canonical == path {
                let modified = post
                    .map(|p| p.article.modified)
                    .or_else(|| articles.iter().map(|p| p.modified).max());
                sitemap.push(json!({"path": path, "modified": modified}));
            }
        }
    }
    render_file(
        &env,
        "sitemap.xml",
        output.join("sitemap.xml"),
        context! {
            base => &site.base_url, pages => Serde(sitemap)
        },
    )?;
    fs::write(
        output.join("robots.txt"),
        format!(
            "User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n",
            site.base_url
        ),
    )?;
    fs::write(output.join(".nojekyll"), "")?;
    Ok(count)
}
