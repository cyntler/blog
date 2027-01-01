mod gallery;

use std::fmt::Write;
use std::sync::LazyLock;

use anyhow::Result;
use comrak::nodes::{AlertType, Node, NodeValue};
use comrak::options::Plugins;
use comrak::plugins::syntect::{SyntectAdapter, SyntectAdapterBuilder};
use comrak::{Arena, Options, create_formatter, parse_document};
use math_core::{LatexToMathML, MathDisplay};
use minijinja::Environment;

use crate::content::Language;
use crate::media::Media;

static SYNTAX: LazyLock<SyntectAdapter> = LazyLock::new(|| {
    SyntectAdapterBuilder::new()
        .css_with_class_prefix("tok-")
        .build()
});

pub struct Body {
    pub html: String,
    pub minutes: usize,
    pub has_photos: bool,
}

// Name read-only checkboxes using the text of their own task, excluding subtasks.
// The user value is the article language.
create_formatter!(BlogHtml<&'static str>, {
    // Typeset while writing, so heading anchors still see ordinary spaces.
    NodeValue::Text(ref text) => |context, entering| {
        if entering {
            let text = typeset(text, context.user);
            context.escape(&text)?;
        }
    },
    NodeValue::TaskItem(ref task) => |context, node, entering| {
        if entering {
            let label = node.first_child().map(|n| n.collect_text()).unwrap_or_default();
            context.write_str(r#"<li class="task-list-item"><input type="checkbox" disabled"#)?;
            if task.symbol.is_some() {
                context.write_str(" checked")?;
            }
            if label.is_empty() {
                context.write_str(r#" aria-hidden="true""#)?;
            } else {
                context.write_str(" aria-label=\"")?;
                context.escape(&label)?;
                context.write_str("\"")?;
            }
            context.write_str("> ")?;
        } else {
            context.write_str("</li>\n")?;
        }
    },
    NodeValue::LineBreak => |context, entering| {
        if entering { context.write_str("<br>\n")?; }
    },
    NodeValue::ThematicBreak(_) => |context, entering| {
        if entering { context.write_str("<hr>\n")?; }
    },
});

fn options(allow_html: bool) -> Options<'static> {
    let mut options = Options::default();
    let ext = &mut options.extension;
    ext.table = true;
    ext.strikethrough = true;
    ext.autolink = true;
    ext.tasklist = true;
    ext.footnotes = true;
    ext.inline_footnotes = true;
    ext.header_id_prefix = Some(String::new());
    ext.description_lists = true;
    ext.alerts = true;
    ext.superscript = true;
    ext.subscript = true;
    ext.highlight = true;
    ext.shortcodes = true;
    ext.math_dollars = true;
    ext.math_dollars_block = true;
    ext.math_code = true;
    options.render.r#unsafe = allow_html;
    options.render.tasklist_classes = true;
    options
}

// Bind Polish one-letter words to the next word. Leave source code and URLs alone.
pub fn typeset(text: &str, lang: &str) -> String {
    if lang != "pl" {
        return text.to_owned();
    }
    let mut result = String::with_capacity(text.len());
    for token in text.split_inclusive(' ') {
        if token.len() == 2 && token.ends_with(' ') && "aAiIoOuUwWzZ".contains(&token[..1]) {
            result.push_str(&token[..1]);
            result.push('\u{a0}');
        } else {
            result.push_str(token);
        }
    }
    result
}

pub fn render(
    source: &str,
    media: &Media,
    env: &Environment,
    allow_html: bool,
    lang: Language,
) -> Result<Body> {
    let arena = Arena::new();
    let options = options(allow_html);
    let root = parse_document(&arena, source, &options);
    let words: usize = root
        .descendants()
        .map(|n| match &n.data().value {
            NodeValue::Text(s) => s.split_whitespace().count(),
            NodeValue::CodeBlock(code) => code.literal.split_whitespace().count(),
            _ => 0,
        })
        .sum();

    let has_photos = gallery::render(&arena, root, media, env, lang)?;
    render_math(root)?;
    for node in root.descendants() {
        match &mut node.data_mut().value {
            NodeValue::Link(link) => {
                if let Some(href) = media.attachment(&link.url)? {
                    link.url = href;
                }
            }
            NodeValue::Alert(alert) if lang == Language::Pl && alert.title.is_none() => {
                alert.title = Some(
                    match alert.alert_type {
                        AlertType::Note => "Uwaga",
                        AlertType::Tip => "Wskazówka",
                        AlertType::Important => "Ważne",
                        AlertType::Warning => "Ostrzeżenie",
                        AlertType::Caution => "Zachowaj ostrożność",
                        _ => alert.alert_type.default_title(),
                    }
                    .to_owned(),
                );
            }
            _ => {}
        }
    }

    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&*SYNTAX);
    let mut html = String::new();
    BlogHtml::format_document_with_plugins(root, &options, &mut html, &plugins, lang.code())?;
    // Comrak emits the obsolete HTML align attribute for GFM tables.
    let html = html
        .replace("<td align=\"", "<td class=\"align-")
        .replace("<th align=\"", "<th class=\"align-");
    let html = if lang == Language::Pl {
        html.replace(
            "aria-label=\"Link to heading '",
            "aria-label=\"Odnośnik do sekcji '",
        )
        .replace(
            "aria-label=\"Back to reference ",
            "aria-label=\"Wróć do odwołania ",
        )
    } else {
        html
    };
    Ok(Body {
        html,
        minutes: words.div_ceil(200).max(1),
        has_photos,
    })
}

fn replace(node: Node, html: String) {
    while let Some(child) = node.first_child() {
        child.detach();
    }
    node.data_mut().value = NodeValue::Raw(html);
}

fn render_math(root: Node) -> Result<()> {
    let math = LatexToMathML::new(Default::default(), vec![]).map_err(|(err, _, _)| err)?;
    for node in root.descendants() {
        let data = node.data();
        let (source, block) = match &data.value {
            NodeValue::Math(m) => (&m.literal, m.display_math),
            NodeValue::MathBlock(m) => (&m.literal, true),
            _ => continue,
        };
        let display = if block {
            MathDisplay::Block
        } else {
            MathDisplay::Inline
        };
        let output = math.convert_with_local_state(source, display)?.mathml;
        drop(data);
        // Make long equations scrollable without changing MathML's native layout.
        let html = if block {
            format!(r#"<span class="formula">{output}</span>"#)
        } else {
            output
        };
        replace(node, html);
    }
    Ok(())
}
