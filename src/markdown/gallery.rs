use anyhow::Result;
use comrak::Arena;
use comrak::nodes::{Node, NodeValue};
use minijinja::{Environment, context, value::Serde};

use super::replace;
use crate::content::Language;
use crate::media::{Media, Photo};

pub(super) fn render<'a>(
    arena: &'a Arena<'a>,
    root: Node<'a>,
    media: &Media,
    env: &Environment,
    lang: Language,
) -> Result<bool> {
    isolate_photo_lines(arena, root);
    render_images(root, media, env, lang)
}

fn photo_or_space(node: Node) -> bool {
    match &node.data().value {
        NodeValue::SoftBreak | NodeValue::LineBreak | NodeValue::Image(_) => true,
        NodeValue::Text(s) => s.trim().is_empty(),
        _ => false,
    }
}

fn images_only(node: Node) -> bool {
    matches!(node.data().value, NodeValue::Paragraph) && node.children().all(photo_or_space)
}

// Markdown merges lines without a blank line into a single paragraph. Split that
// paragraph at photo boundaries so galleries never end up nested inside a <p>.
fn isolate_photo_lines<'a>(arena: &'a Arena<'a>, root: Node<'a>) {
    let is_break = |n: &Node| matches!(n.data().value, NodeValue::LineBreak | NodeValue::SoftBreak);
    let is_photo_line = |line: &&[Node]| line.iter().copied().all(photo_or_space);
    let paragraphs: Vec<_> = root
        .descendants()
        .filter(|n| {
            matches!(n.data().value, NodeValue::Paragraph)
                && n.children()
                    .any(|c| matches!(c.data().value, NodeValue::Image(_)))
        })
        .collect();
    for p in paragraphs {
        let nodes: Vec<_> = p.children().collect();
        let lines: Vec<_> = nodes.split_inclusive(is_break).collect();
        if lines.iter().all(is_photo_line) || !lines.iter().any(is_photo_line) {
            continue;
        }
        for group in lines.chunk_by(|a, b| is_photo_line(a) == is_photo_line(b)) {
            let part = arena.alloc(NodeValue::Paragraph.into());
            part.extend(group.iter().copied().flatten().copied());
            if let Some(last) = part.last_child().filter(is_break) {
                last.detach();
            }
            p.insert_before(part);
        }
        p.detach();
    }
}

fn load_image(node: Node, media: &Media) -> Result<Photo> {
    let data = node.data();
    let NodeValue::Image(link) = &data.value else {
        unreachable!()
    };
    media.photo(&link.url, node.collect_text(), &link.title, false)
}

fn render_images(root: Node, media: &Media, env: &Environment, lang: Language) -> Result<bool> {
    let is_image = |n: &Node| matches!(n.data().value, NodeValue::Image(_));
    let blocks: Vec<_> = root.descendants().filter(|n| images_only(n)).collect();
    let mut has_photos = false;

    // Consecutive paragraphs count as one group, including blank lines between photos.
    for block in blocks {
        if block.parent().is_none() {
            continue;
        }
        let mut photos = Vec::new();
        let mut current = block;
        loop {
            for image in current.children().filter(is_image) {
                photos.push(load_image(image, media)?);
            }
            if !current.same_node(block) {
                current.detach();
            }
            let Some(next) = block.next_sibling().filter(|n| images_only(n)) else {
                break;
            };
            current = next;
        }
        if !photos.is_empty() {
            has_photos = true;
            replace(
                block,
                env.get_template("gallery.html")?
                    .render(context! { photos => Serde(photos), lang => lang.code() })?,
            );
        }
    }

    // Inside running text or an existing link, generate just the responsive <img>.
    let inline: Vec<_> = root.descendants().filter(is_image).collect();
    for image in inline {
        let photo = load_image(image, media)?;
        replace(
            image,
            env.get_template("image.html")?
                .render(context! { photo => Serde(photo), priority => false })?,
        );
    }
    Ok(has_photos)
}
