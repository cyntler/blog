use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use chrono::{Locale, NaiveDate};
use minijinja::Environment;
use serde::{Deserialize, Serialize};

use crate::markdown;
use crate::media::{Media, Photo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Pl,
    En,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::Pl, Self::En];

    pub fn code(self) -> &'static str {
        match self {
            Self::Pl => "pl",
            Self::En => "en",
        }
    }

    pub fn home(self) -> &'static str {
        match self {
            Self::Pl => "/",
            Self::En => "/en/",
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Pl => Self::En,
            Self::En => Self::Pl,
        }
    }

    fn date(self, date: NaiveDate) -> String {
        match self {
            Self::Pl => date
                .format_localized("%-d %B %Y", Locale::pl_PL)
                .to_string(),
            Self::En => date.format("%-d %B %Y").to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    title: String,
    description: String,
    date: NaiveDate,
    updated: Option<NaiveDate>,
    slug: Option<String>,
    cover: Option<String>,
    cover_alt: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    allow_html: bool,
}

#[derive(Serialize)]
pub struct Article {
    pub key: String,
    pub lang: Language,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub date: NaiveDate,
    pub modified: NaiveDate,
    pub rss_date: String,
    pub cover: Option<Photo>,
    pub minutes: usize,
    pub html: String,
    pub has_photos: bool,
}

/// An article as shown in one interface language. Without a translation, it
/// presents the text written in the other language.
#[derive(Serialize)]
pub struct Entry<'a> {
    #[serde(flatten)]
    pub article: &'a Article,
    pub path: String,
    pub canonical: String,
    /// The same article in the other interface language.
    pub other: String,
    pub translated: bool,
    pub date_label: String,
}

pub fn entries(articles: &[Article], ui: Language) -> Result<Vec<Entry<'_>>> {
    let find = |key: &str, lang| articles.iter().find(|a| a.key == key && a.lang == lang);
    let mut paths = HashSet::new();
    let mut entries = Vec::new();
    for article in articles {
        let translation = find(&article.key, article.lang.other());
        if article.lang != ui && translation.is_some() {
            continue;
        }
        let path = format!("{}{}/", ui.home(), article.slug);
        ensure!(paths.insert(path.clone()), "Powtórzony adres: {path}");
        entries.push(Entry {
            canonical: format!("{}{}/", article.lang.home(), article.slug),
            other: format!(
                "{}{}/",
                ui.other().home(),
                translation.unwrap_or(article).slug
            ),
            translated: translation.is_some(),
            date_label: ui.date(article.date),
            article,
            path,
        });
    }
    Ok(entries)
}

fn front_matter(source: &str) -> Result<(FrontMatter, &str)> {
    let source = source.trim_start_matches('\u{feff}');
    let (meta, body) = source
        .strip_prefix("+++\n")
        .and_then(|s| s.split_once("\n+++\n"))
        .context("Brak nagłówka TOML pomiędzy liniami +++")?;
    let meta: FrontMatter = toml::from_str(meta)?;
    ensure!(
        !meta.title.trim().is_empty() && !meta.description.trim().is_empty(),
        "Brak tytułu lub opisu"
    );
    ensure!(
        meta.updated.is_none_or(|d| d >= meta.date),
        "Aktualizacja przed publikacją"
    );
    Ok((meta, body))
}

fn read_article(
    file: &Path,
    lang: Language,
    media: &Media,
    env: &Environment,
) -> Result<Option<Article>> {
    let source = fs::read_to_string(file)?.replace("\r\n", "\n");
    let (meta, body) = front_matter(&source)?;
    if meta.draft {
        return Ok(None);
    }
    let key = media
        .article
        .file_name()
        .and_then(|s| s.to_str())
        .context("Nieprawidłowa nazwa katalogu")?;
    let slug = meta.slug.as_deref().unwrap_or(key);
    ensure!(
        !slug.is_empty()
            && slug
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
        "Slug musi składać się z małych liter a-z, cyfr lub łączników: {slug}"
    );
    ensure!(
        !matches!(slug, "en" | "media" | "fonts" | "licenses"),
        "Zarezerwowany adres: {slug}"
    );
    ensure!(!body.trim().is_empty(), "Brak treści artykułu");
    let cover = if let Some(path) = meta.cover {
        let alt = meta
            .cover_alt
            .filter(|a| !a.trim().is_empty())
            .context("Dodaj cover_alt do okładki")?;
        let file = path.split(['?', '#']).next().unwrap_or_default();
        ensure!(
            Path::new(file).extension().is_some_and(
                |ext| ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg")
            ),
            "Okładka musi być plikiem JPG: {path}"
        );
        Some(media.photo(&path, alt, "", true)?)
    } else {
        None
    };
    let body = markdown::render(body, media, env, meta.allow_html, lang)?;
    Ok(Some(Article {
        key: key.to_string(),
        lang,
        slug: slug.to_string(),
        title: meta.title,
        description: meta.description,
        date: meta.date,
        modified: meta.updated.unwrap_or(meta.date),
        rss_date: meta.date.format("%a, %d %b %Y 00:00:00 GMT").to_string(),
        cover,
        minutes: body.minutes,
        html: body.html,
        has_photos: body.has_photos,
    }))
}

pub fn load(root: &Path, output: &Path, env: &Environment) -> Result<Vec<Article>> {
    let mut articles = Vec::new();
    let media_dir = output.join("media");
    let previous = root.join("dist/media");
    for entry in fs::read_dir(root.join("content"))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let dir = entry.path();
        let media = Media {
            article: &dir,
            output: &media_dir,
            previous: &previous,
        };
        for lang in Language::ALL {
            let file = dir.join(format!("index.{}.md", lang.code()));
            if !file.try_exists()? {
                continue;
            }
            if let Some(article) = read_article(&file, lang, &media, env)
                .with_context(|| file.display().to_string())?
            {
                articles.push(article);
            }
        }
    }
    articles.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    Ok(articles)
}
