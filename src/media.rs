use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use image::codecs::{jpeg::JpegEncoder, png::PngDecoder, webp::WebPDecoder};
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader};
use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde::Serialize;

const WIDTHS: [u32; 6] = [480, 640, 800, 1120, 1600, 2240];
const QUALITY: u8 = 81;
const ATTACHMENTS: &[&str] = &[
    "pdf", "zip", "txt", "csv", "json", "rs", "py", "js", "ts", "mp3", "wav", "flac", "ogg", "m4a",
    "mid", "midi", "mp4", "webm", "jpg", "jpeg", "png", "webp", "avif", "gif", "svg",
];
const FILE_NAME: &percent_encoding::AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

#[derive(Debug, Serialize)]
pub struct Photo {
    pub src: String,
    pub srcset: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub alt: String,
    pub title: String,
    pub social: String,
}

pub struct Media<'a> {
    pub article: &'a Path,
    pub output: &'a Path,
    pub previous: &'a Path,
}

impl Media<'_> {
    fn local_file(&self, path: &str) -> Result<PathBuf> {
        let file = self
            .article
            .join(path)
            .canonicalize()
            .with_context(|| format!("Nie znaleziono pliku {path}"))?;
        ensure!(
            file.starts_with(self.article.canonicalize()?),
            "Plik poza katalogiem wpisu: {path}"
        );
        ensure!(file.is_file(), "To nie jest plik: {path}");
        Ok(file)
    }

    // Copy explicit file links only. Both language versions can share the same download.
    pub fn attachment(&self, url: &str) -> Result<Option<String>> {
        if url.starts_with('/') || url.contains(':') {
            return Ok(None);
        }
        let (path, suffix) = url.split_at(url.find(['?', '#']).unwrap_or(url.len()));
        let decoded = percent_decode_str(path).decode_utf8()?;
        let path = Path::new(decoded.as_ref());
        let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
            return Ok(None);
        };
        if !ATTACHMENTS.contains(&ext.to_ascii_lowercase().as_str()) {
            return Ok(None);
        }
        let file = self.local_file(&decoded)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .context("Nieprawidłowa nazwa pliku")?;
        // Audio and video attachments should not need to fit in memory.
        let mut source = fs::File::open(&file)?;
        let mut hash = DefaultHasher::new();
        let mut buffer = [0; 65536];
        loop {
            let len = source.read(&mut buffer)?;
            if len == 0 {
                break;
            }
            hash.write(&buffer[..len]);
        }
        let dir = format!("{:016x}", hash.finish());
        let output = self.output.join(&dir);
        fs::create_dir_all(&output)?;
        if !output.join(name).is_file() {
            fs::copy(file, output.join(name))?;
        }
        let name = utf8_percent_encode(name, FILE_NAME);
        Ok(Some(format!("/media/{dir}/{name}{suffix}")))
    }

    pub fn photo(&self, url: &str, alt: String, title: &str, cover: bool) -> Result<Photo> {
        let mut photo = Photo {
            src: url.into(),
            srcset: String::new(),
            width: None,
            height: None,
            alt,
            title: title.into(),
            social: url.into(),
        };
        if url.starts_with("https://") || url.starts_with("http://") || url.starts_with('/') {
            return Ok(photo);
        }

        let file = self.local_file(&percent_decode_str(url).decode_utf8()?)?;
        let bytes = fs::read(&file)?;
        let mut hasher = DefaultHasher::new();
        // Version the transformation as well as the source for immutable media URLs.
        ("v1", QUALITY, &bytes).hash(&mut hasher);
        let id = format!("{:016x}", hasher.finish());
        fs::create_dir_all(self.output)?;
        let ext = file
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_lowercase();
        let preserve = match ext.as_str() {
            "jpg" | "jpeg" => false,
            "webp" => WebPDecoder::new(Cursor::new(&bytes))?.has_animation(),
            "png" => PngDecoder::new(Cursor::new(&bytes))?.is_apng()?,
            "gif" | "avif" => true,
            "svg" => bail!("SVG jest tylko dla logo. Użyj JPG lub PNG: {url}"),
            _ => bail!("Nieobsługiwany format obrazu: {url}"),
        };
        if preserve {
            let name = format!("{id}.{ext}");
            fs::write(self.output.join(&name), bytes)?;
            photo.src = format!("/media/{name}");
            photo.social = photo.src.clone();
        } else {
            self.resize(&mut photo, &id, &bytes, cover)
                .with_context(|| file.display().to_string())?;
        }
        Ok(photo)
    }

    // Only carry forward files still referenced in this build. No separate cache to clean.
    fn reuse(&self, name: &str) -> Result<bool> {
        let path = self.output.join(name);
        if path.is_file() {
            return Ok(true);
        }
        let cached = self.previous.join(name);
        if !cached.is_file() {
            return Ok(false);
        }
        fs::copy(cached, path)?;
        Ok(true)
    }

    fn resize(&self, photo: &mut Photo, id: &str, bytes: &[u8], cover: bool) -> Result<()> {
        let mut decoder = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()?
            .into_decoder()?;
        let orientation = decoder.orientation()?;
        let (mut width, mut height) = decoder.dimensions();
        // EXIF orientations 5–8 exchange the horizontal and vertical axes.
        if orientation.to_exif() >= 5 {
            std::mem::swap(&mut width, &mut height);
        }
        photo.width = Some(width);
        photo.height = Some(height);

        let mut sources = Vec::new();
        let mut pending = Vec::new();
        for size in WIDTHS {
            let target = size.min(width);
            let name = format!("{id}-{target}.webp");
            if !self.reuse(&name)? {
                pending.push((target, self.output.join(&name)));
            }
            photo.src = format!("/media/{name}");
            sources.push(format!("{} {target}w", photo.src));
            if target == width {
                break;
            }
        }
        photo.srcset = sources.join(", ");
        let preview = format!("{id}-social.jpg");
        let make_preview = cover && !self.reuse(&preview)?;
        if cover {
            photo.social = format!("/media/{preview}");
        }
        if pending.is_empty() && !make_preview {
            return Ok(());
        }
        let mut original = DynamicImage::from_decoder(decoder)?;
        original.apply_orientation(orientation);
        for (size, path) in pending {
            let image = original
                .resize(size, u32::MAX, FilterType::Lanczos3)
                .to_rgba8();
            let encoder = webp::Encoder::from_rgba(&image, image.width(), image.height());
            let data = encoder
                .encode_simple(false, QUALITY.into())
                .map_err(|error| anyhow::anyhow!("WebP: {error:?}"))?;
            fs::write(path, &*data)?;
        }
        if make_preview {
            let thumb = original
                .resize_to_fill(1200, 630, FilterType::Lanczos3)
                .to_rgb8();
            JpegEncoder::new_with_quality(fs::File::create(self.output.join(preview))?, 86)
                .encode_image(&thumb)?;
        }
        Ok(())
    }
}
