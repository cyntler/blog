use std::fs;
use std::process::{Command, Output};

use roxmltree::Document;
use scraper::{Html, Selector};
use tempfile::{TempDir, tempdir};

struct Blog(TempDir);

impl Blog {
    fn new() -> Self {
        let root = tempdir().unwrap();
        fs::create_dir(root.path().join("content")).unwrap();
        fs::create_dir(root.path().join("static")).unwrap();
        fs::write(root.path().join("blog.toml"), include_str!("../blog.toml")).unwrap();
        Self(root)
    }

    fn article(&self, key: &str, lang: &str, meta: &str, body: &str) {
        let dir = self.0.path().join("content").join(key);
        fs::create_dir_all(&dir).unwrap();
        let data = format!(
            "+++\ntitle = 'Test {key}'\ndescription = 'Opis & test'\ndate = '2026-03-04'\n{meta}\n+++\n{body}\n"
        );
        fs::write(dir.join(format!("index.{lang}.md")), data).unwrap();
    }

    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cyntler-blog"))
            .current_dir(self.0.path())
            .env("SITE_URL", "https://example.org/")
            .output()
            .unwrap()
    }

    fn build(&self) {
        let output = self.run();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.path().join("dist").join(path)).unwrap()
    }

    fn html(&self, page: &str) -> Html {
        Html::parse_document(&self.read(&format!("{page}index.html")))
    }
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap()
}

fn attr<'a>(page: &'a Html, css: &str, name: &str) -> &'a str {
    page.select(&selector(css))
        .next()
        .unwrap()
        .attr(name)
        .unwrap()
}

fn schema(page: &Html) -> serde_json::Value {
    let script = page
        .select(&selector("script[type='application/ld+json']"))
        .next()
        .unwrap();
    serde_json::from_str(&script.inner_html()).unwrap()
}

fn feed_links(blog: &Blog, home: &str) -> Vec<String> {
    let feed = blog.read(&format!("{home}rss.xml"));
    let rss = Document::parse(&feed).unwrap();
    rss.descendants()
        .filter(|node| node.has_tag_name("guid"))
        .map(|node| node.text().unwrap().to_string())
        .collect()
}

#[test]
fn bilingual_routes_have_matching_metadata_and_feeds() {
    let blog = Blog::new();
    blog.article(
        "intro",
        "pl",
        "slug = 'pierwszy'\nupdated = '2026-03-05'",
        "Dzień dobry.",
    );
    blog.article("intro", "en", "slug = 'first'", "Hello.");
    blog.build();

    for (lang, home, path, other, translation) in [
        ("pl", "", "pierwszy/", "en", "en/first/"),
        ("en", "en/", "en/first/", "pl", "pierwszy/"),
    ] {
        let page = blog.html(path);
        let url = format!("https://example.org/{path}");
        assert_eq!(attr(&page, "html", "lang"), lang);
        assert_eq!(attr(&page, "link[rel=canonical]", "href"), url);
        assert_eq!(
            attr(&page, &format!("link[hreflang={other}]"), "href"),
            format!("https://example.org/{translation}")
        );
        assert_eq!(
            attr(&page, "link[hreflang=x-default]", "href"),
            "https://example.org/pierwszy/"
        );
        assert_eq!(
            attr(&page, ".languages a", "href"),
            format!("/{translation}")
        );
        assert_eq!(page.select(&selector("main [lang]")).count(), 0);
        assert_eq!(attr(&page, "head script", "src"), "/theme.js");
        assert_eq!(
            page.select(&selector("script:not([src]):not([type])"))
                .count(),
            0
        );
        assert_eq!(
            attr(&page, "meta[name=description]", "content"),
            "Opis & test"
        );
        let data = schema(&page);
        assert_eq!(data["@type"], "BlogPosting");
        assert_eq!(data["inLanguage"], lang);
        assert_eq!(data["url"], url);
        assert_eq!(blog.html(home).select(&selector(".story")).count(), 1);
        assert_eq!(feed_links(&blog, home), [url]);
    }

    let xml = blog.read("sitemap.xml");
    assert_eq!(xml.matches("<loc>").count(), 4);
    assert!(xml.contains("2026-03-05"));
    assert!(
        blog.read("robots.txt")
            .contains("https://example.org/sitemap.xml")
    );
    assert!(blog.read("en/404.html").contains("noindex"));
}

#[test]
fn untranslated_articles_appear_in_both_interfaces() {
    let blog = Blog::new();
    blog.article("polski", "pl", "", "Dzień dobry.");
    blog.article("english", "en", "", "Hello.");
    blog.build();

    for (lang, home, foreign, date, read, back) in [
        (
            "pl",
            "",
            "english",
            "4 marca 2026",
            "Czytaj dalej",
            "Wszystkie wpisy",
        ),
        (
            "en",
            "en/",
            "polski",
            "4 March 2026",
            "Read more",
            "All posts",
        ),
    ] {
        let list = blog.html(home);
        let markup = blog.read(&format!("{home}index.html"));
        assert_eq!(attr(&list, "html", "lang"), lang);
        assert_eq!(list.select(&selector(".story")).count(), 2);
        assert_eq!(list.select(&selector("h2[lang]")).count(), 1);
        assert_eq!(markup.matches(date).count(), 2);
        assert_eq!(markup.matches(read).count(), 2);
        assert_eq!(feed_links(&blog, home).len(), 2);

        let other = if lang == "pl" { "en" } else { "pl" };
        let original = format!("{}{foreign}/", if other == "en" { "en/" } else { "" });
        let path = format!("{home}{foreign}/");
        let page = blog.html(&path);
        let markup = blog.read(&format!("{path}index.html"));
        assert_eq!(attr(&page, "html", "lang"), lang);
        assert_eq!(attr(&page, "h1", "lang"), other);
        assert_eq!(attr(&page, ".prose", "lang"), other);
        assert!(markup.contains(date) && markup.contains(back));
        assert_eq!(attr(&page, ".languages a", "href"), format!("/{original}"));
        assert_eq!(page.select(&selector("link[hreflang]")).count(), 0);
        let url = format!("https://example.org/{original}");
        assert_eq!(attr(&page, "link[rel=canonical]", "href"), url);
        assert_eq!(schema(&page)["inLanguage"], other);
        assert_eq!(schema(&page)["url"], url);
    }
    let xml = blog.read("sitemap.xml");
    assert_eq!(xml.matches("<loc>").count(), 4);
    assert!(!xml.contains("/en/polski/") && !xml.contains("org/english/"));
}

#[test]
fn a_draft_never_leaks_into_navigation_feeds_or_sitemaps() {
    let blog = Blog::new();
    blog.article("not-public", "pl", "draft = true", "Tajny wpis.");
    blog.build();
    assert!(blog.read("index.html").contains("Nie ma jeszcze wpisów"));
    assert!(blog.read("en/index.html").contains("No posts"));
    assert!(!blog.read("en/rss.xml").contains("<item>"));
    blog.article("local", "pl", "", "Tekst");
    blog.article(
        "local",
        "en",
        "draft = true\nslug = 'unfinished'",
        "![draft](missing.png)",
    );
    blog.build();
    for path in [
        "index.html",
        "en/index.html",
        "rss.xml",
        "en/rss.xml",
        "sitemap.xml",
    ] {
        let text = blog.read(path);
        assert!(text.contains("local"));
        assert!(!text.contains("not-public") && !text.contains("unfinished"));
    }
    assert_eq!(attr(&blog.html("en/local/"), ".prose", "lang"), "pl");
    assert!(!blog.0.path().join("dist/not-public").exists());
    assert!(!blog.0.path().join("dist/en/unfinished").exists());
}

#[test]
fn invalid_articles_preserve_the_last_working_site() {
    let blog = Blog::new();
    blog.article("first", "pl", "", "Treść");
    blog.build();
    let before = blog.read("index.html");
    for (meta, body, error) in [
        ("slug = 'first'", "Text", "Powtórzony adres"),
        ("slug = '../other'", "Text", "Slug"),
        ("updated = '2025-01-01'", "Text", "Aktualizacja"),
        ("cover = 'test.jpg'", "Text", "cover_alt"),
        (
            "cover = 'test.png'\ncover_alt = 'A'",
            "Text",
            "Okładka musi być plikiem JPG",
        ),
        ("", "![a](bad.jpg)", "bad.jpg"),
        ("", "![a](../../blog.toml)", "poza katalogiem"),
    ] {
        blog.article("broken", "pl", meta, body);
        let output = blog.run();
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(error), "{stderr}");
        assert_eq!(blog.read("index.html"), before);
    }
}

#[test]
fn only_adjacent_photos_join_a_gallery() {
    let blog = Blog::new();
    blog.article(
        "photos",
        "en",
        "",
        r#"![A](/a.jpg "One") ![B](/b.jpg)
![C](/c.jpg)

![D][pic]

Separate paragraph.

![E](/e.jpg)

An inline ![icon](/icon.svg) and [![linked](/f.jpg)](https://example.org/).

```md
![code](not-a-photo.png)
```

[pic]: /d.jpg"#,
    );
    blog.build();
    let page = blog.html("photos/");
    assert_eq!(page.select(&selector(".gallery")).count(), 1);
    assert_eq!(page.select(&selector(".gallery figure")).count(), 4);
    assert_eq!(
        page.select(&selector(".photos:not(.gallery) figure"))
            .count(),
        1
    );
    assert_eq!(page.select(&selector(".prose p img")).count(), 2);
    assert_eq!(
        page.select(&selector(".prose img[loading=lazy]")).count(),
        7
    );
    assert_eq!(page.select(&selector("dialog.viewer")).count(), 1);
    assert_eq!(attr(&page, ".gallery img", "alt"), "A");
    assert_eq!(attr(&page, ".gallery img", "title"), "One");
    assert_eq!(attr(&page, "p a", "href"), "https://example.org/");
}

#[test]
fn markdown_is_rendered_at_build_time() {
    let blog = Blog::new();
    blog.article(
        "test",
        "pl",
        "",
        r#"## Sekcja

**Grubo**, *kursywą*, ~~skreślenie~~, https://example.org, `a i b`.[^1]

> Cytat

> [!TIP]
> Porada.

- [x] Gotowe
- [ ] Do zrobienia

1. Lista
   - Podpunkt

| A | B |
| :- | -: |
| x | y |

```rust
let a = "<tag>";
```

Wzór $x^2$. H~2~O i 2^3^.

$$
\frac{1}{2}
$$

<script>no()</script>

[^1]: Przypis.
"#,
    );
    blog.build();
    let page = blog.html("test/");
    for css in [
        "h2#sekcja",
        "strong",
        "em",
        "del",
        "blockquote",
        "ul input[checked]",
        "ol ul li",
        "table thead",
        "td.align-right",
        ".footnotes",
        "code.language-rust span",
        "math",
        ".formula math[display=block]",
        "sub",
        "sup",
        "a[href='https://example.org']",
    ] {
        assert!(
            page.select(&selector(&format!(".prose {css}")))
                .next()
                .is_some(),
            "{css}"
        );
    }
    assert!(
        page.select(&selector(".prose script, .viewer"))
            .next()
            .is_none()
    );
    assert!(blog.read("test/index.html").contains("<code>a i b</code>"));
    assert!(blog.read("test/index.html").contains("Odnośnik do sekcji"));
    assert_eq!(attr(&page, "input[checked]", "aria-label"), "Gotowe");
    assert!(blog.read("test/index.html").contains("Wskazówka"));
}

#[test]
fn local_photos_are_resized_with_dimensions_and_a_social_preview() {
    let blog = Blog::new();
    blog.article(
        "picture",
        "en",
        "cover = 'test.jpg'\ncover_alt = 'A & B'",
        "![Small](test.jpg)",
    );
    let dir = blog.0.path().join("content/picture");
    image::RgbImage::new(600, 300)
        .save(dir.join("test.jpg"))
        .unwrap();
    blog.build();
    let page = blog.html("picture/");
    let cover = ".cover img";
    assert_eq!(attr(&page, cover, "width"), "600");
    assert_eq!(attr(&page, cover, "height"), "300");
    assert_eq!(attr(&page, cover, "alt"), "A & B");
    assert_eq!(attr(&page, cover, "fetchpriority"), "high");
    assert_eq!(attr(&page, ".photos img", "loading"), "lazy");
    assert_eq!(attr(&page, ".enlarge", "href"), attr(&page, cover, "src"));
    let sizes = attr(&page, cover, "srcset");
    let dist = blog.0.path().join("dist");
    for (source, expected) in sizes.split(", ").zip([(480, 240), (600, 300)]) {
        let path = source.split_whitespace().next().unwrap();
        assert_eq!(
            image::image_dimensions(dist.join(&path[1..])).unwrap(),
            expected
        );
    }
    assert_eq!(sizes.split(", ").count(), 2);
    let og = attr(&page, "meta[property='og:image']", "content");
    let path = og.strip_prefix("https://example.org/").unwrap();
    assert_eq!(
        image::image_dimensions(dist.join(path)).unwrap(),
        (1200, 630)
    );
    assert!(!blog.read("index.html").contains("test.jpg"));
}

#[test]
fn newest_post_comes_first_in_one_layout_and_deleted_posts_disappear() {
    let blog = Blog::new();
    blog.article("late", "pl", "", "Nowszy");
    blog.article("early", "pl", "", "Starszy");
    let first = blog.0.path().join("content/early/index.pl.md");
    let old = fs::read_to_string(&first).unwrap().replace("2026", "2024");
    fs::write(&first, old.replace('\n', "\r\n")).unwrap();
    blog.build();
    let page = blog.html("");
    let links = page
        .select(&selector("main > .entry > .story"))
        .map(|a| a.attr("href").unwrap())
        .collect::<Vec<_>>();
    assert_eq!(links, ["/late/", "/early/"]);
    fs::remove_file(first).unwrap();
    blog.build();
    assert!(!blog.0.path().join("dist/early/").exists());
    assert!(!blog.read("rss.xml").contains("early"));
}

#[test]
fn gallery_without_blank_lines_preserves_neighbouring_text() {
    let blog = Blog::new();
    blog.article(
        "album",
        "pl",
        "",
        "Tekst przed\n![](/a.jpg)  \n![](/b.jpg)\nTekst po\n\n> ![C](/c.jpg)\n> ![D](/d.jpg)",
    );
    blog.build();
    let page = blog.html("album/");
    assert_eq!(page.select(&selector(".gallery")).count(), 2);
    assert_eq!(page.select(&selector(".prose > p")).count(), 2);
    assert_eq!(page.select(&selector("blockquote .gallery img")).count(), 2);
    assert_eq!(attr(&page, ".enlarge", "aria-label"), "Powiększ zdjęcie 1");
    assert_eq!(
        page.select(&selector(".prose > p"))
            .map(|p| p.inner_html())
            .collect::<Vec<_>>(),
        ["Tekst przed", "Tekst po"]
    );
}

#[test]
fn attachments_are_shared_by_language_versions_and_removed_with_the_last_link() {
    let blog = Blog::new();
    let body = "[PDF](materialy/próba%20zespolu.pdf#page=2)\n\n[WWW](https://example.com/doc.pdf)\n\n[Home](/)\n\n[Section](#section)";
    blog.article("files", "pl", "", body);
    blog.article("files", "en", "", body);
    let source = blog.0.path().join("content/files/materialy");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("próba zespolu.pdf"), "test").unwrap();
    fs::write(source.join("private.txt"), "not included").unwrap();
    blog.build();
    let mut previous = String::new();
    for path in ["files/", "en/files/"] {
        let page = blog.html(path);
        let links = page
            .select(&selector(".prose a"))
            .map(|a| a.attr("href").unwrap())
            .collect::<Vec<_>>();
        let link = links[0];
        assert!(link.starts_with("/media/"));
        assert!(link.ends_with("/pr%C3%B3ba%20zespolu.pdf#page=2"), "{link}");
        assert_eq!(
            &links[1..],
            ["https://example.com/doc.pdf", "/", "#section"]
        );
        if !previous.is_empty() {
            assert_eq!(link, previous);
        }
        previous = link.into();
    }
    let folder = previous.trim_start_matches('/').rsplit_once('/').unwrap().0;
    assert_eq!(blog.read(&format!("{folder}/próba zespolu.pdf")), "test");
    assert_eq!(
        fs::read_dir(blog.0.path().join("dist").join(folder))
            .unwrap()
            .count(),
        1
    );
    blog.article("files", "en", "draft = true", body);
    blog.article("files", "pl", "", "Tekst bez pobierania");
    blog.build();
    assert!(!blog.0.path().join("dist").join(folder).exists());
}

#[test]
fn local_assets_cannot_escape_their_article_directory() {
    let blog = Blog::new();
    fs::write(blog.0.path().join("content/private.txt"), "secret").unwrap();
    for body in [
        "[Pobierz](../private.txt)",
        "[Pobierz](%2e%2e%2fprivate.txt)",
        "![Test](%2e%2e%2fprivate.txt)",
    ] {
        blog.article("test", "pl", "", body);
        let output = blog.run();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("poza katalogiem"));
    }
}

#[test]
fn an_unrelated_output_directory_is_never_replaced() {
    let blog = Blog::new();
    let output = blog.0.path().join("dist");
    fs::create_dir(&output).unwrap();
    fs::write(output.join(".nojekyll"), "").unwrap();
    fs::write(output.join("index.html"), "existing project").unwrap();
    let result = blog.run();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("spoza generatora"));
    assert_eq!(blog.read("index.html"), "existing project");
}

#[test]
fn responsive_sizes_distinguish_list_covers_and_an_odd_gallery_tail() {
    let blog = Blog::new();
    let preview = "cover = 'test.jpg'\ncover_alt = 'Cover'";
    let body = "![A](test.jpg)\n![B](test.jpg)\n![C](test.jpg)\n\nText.\n\n![D](test.jpg)";
    for key in ["a", "b"] {
        blog.article(key, "en", preview, body);
        image::RgbImage::new(100, 80)
            .save(blog.0.path().join(format!("content/{key}/test.jpg")))
            .unwrap();
    }
    blog.build();
    let home = blog.html("");
    let covers = home.select(&selector(".entry img")).collect::<Vec<_>>();
    assert_eq!(covers.len(), 2);
    for cover in &covers {
        assert!(cover.attr("sizes").unwrap().ends_with("278px"));
    }
    assert_eq!(covers[0].attr("fetchpriority"), Some("high"));
    assert_eq!(covers[1].attr("loading"), Some("lazy"));
    let page = blog.html("a/");
    assert!(attr(&page, ".gallery img", "sizes").ends_with("454px"));
    assert!(attr(&page, ".gallery figure:last-child img", "sizes").ends_with("928px"));
    assert!(attr(&page, ".photos:not(.gallery) img", "sizes").ends_with("928px"));
}

#[test]
fn polish_heading_anchors_keep_separators_between_words() {
    let blog = Blog::new();
    blog.article("stereo", "pl", "", "## Osiedle w stereo\n\nEcho w parku.");
    blog.build();
    let page = blog.html("stereo/");
    assert_eq!(attr(&page, ".prose h2", "id"), "osiedle-w-stereo");
    assert_eq!(attr(&page, ".anchor", "href"), "#osiedle-w-stereo");
    let html = blog.read("stereo/index.html");
    assert!(html.contains("Osiedle w\u{a0}stereo"));
    assert!(html.contains("Echo w\u{a0}parku."));
}

#[test]
fn local_svg_images_are_rejected() {
    let blog = Blog::new();
    blog.article("vector", "en", "", "![A](a.svg)");
    fs::write(blog.0.path().join("content/vector/a.svg"), "<svg/>").unwrap();
    let output = blog.run();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("SVG jest tylko dla logo"));
}
