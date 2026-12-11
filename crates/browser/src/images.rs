//! Document-scoped image presentation; one background request, bounded bytes/pixels/cache.
use crate::{
    AppEvent,
    development::Policy,
    loader,
    source::{Source, resolve_navigation},
};
use image::{DynamicImage, ImageDecoder, ImageFormat, Limits};
use json_browser_engine::{Engine, Kind, NodeId};
use std::{
    collections::{HashMap, HashSet},
    io::{Cursor, Read},
    sync::{Arc, mpsc},
};
use vello_cpu::kurbo::Rect;
use vello_cpu::{PixelMetadata, Pixmap, peniko::ImageAlphaType};

pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_IMAGE_PIXELS: u64 = 4 * 1024 * 1024;
pub const MAX_CACHE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_CACHE_ENTRIES: usize = 128;
const MAX_DECODE_ALLOC: u64 = 64 * 1024 * 1024;

pub enum DecodedImage {
    Raster(Arc<Pixmap>),
    Vector(crate::svg::Svg),
}

impl DecodedImage {
    fn bytes(&self) -> usize {
        match self {
            Self::Raster(pixmap) => pixmap.data_as_u8_slice().len(),
            Self::Vector(svg) => svg.bytes,
        }
    }
}

enum Entry {
    Loading,
    Ready(DecodedImage),
    Failed,
}

#[derive(Default)]
pub struct ImageCache {
    entries: HashMap<String, Entry>,
    occurrences: Vec<NodeId>,
    source_count: usize,
    pub attempts: u64,
    pub decoded: u64,
}

impl ImageCache {
    pub fn retry_loading(&mut self) {
        self.entries
            .retain(|_, entry| !matches!(entry, Entry::Loading));
    }

    pub fn reconcile(&mut self, engine: &Engine, order: &[NodeId]) {
        self.occurrences.clear();
        let mut sources = HashSet::new();
        for &id in order {
            if let Some(node) = engine.node(id)
                && let Kind::Image(image) = &node.kind
            {
                self.occurrences.push(id);
                sources.insert(image.source.as_str());
            }
        }
        self.entries
            .retain(|source, _| sources.contains(source.as_str()));
        self.source_count = sources.len();
    }

    pub fn bytes(&self) -> usize {
        self.entries
            .values()
            .map(|entry| match entry {
                Entry::Ready(image) => image.bytes(),
                _ => 0,
            })
            .sum()
    }

    pub fn next(
        &mut self,
        engine: &Engine,
        rects: &HashMap<NodeId, Rect>,
        viewport: Rect,
    ) -> Option<String> {
        // Admit at dispatch time so queued offscreen references cannot reserve every slot.
        if self.entries.len() >= self.source_count.min(MAX_CACHE_ENTRIES) {
            return None;
        }
        let mut offscreen = None;
        let mut hidden = None;
        let mut visible = None;
        for id in &self.occurrences {
            let Some(node) = engine.node(*id) else {
                continue;
            };
            let Kind::Image(image) = &node.kind else {
                continue;
            };
            if self.entries.contains_key(&image.source) {
                continue;
            }
            if let Some(rect) = rects.get(id) {
                let overlap = rect.intersect(viewport);
                if overlap.width() > 0.0 && overlap.height() > 0.0 {
                    visible = Some(&image.source);
                    break;
                }
                offscreen.get_or_insert(&image.source);
            } else {
                hidden.get_or_insert(&image.source);
            }
        }
        let source = visible.or(offscreen).or(hidden)?.clone();
        self.entries.insert(source.clone(), Entry::Loading);
        self.attempts += 1;
        Some(source)
    }

    pub fn finish(&mut self, source: &str, result: Result<DecodedImage, String>) -> bool {
        if !matches!(self.entries.get(source), Some(Entry::Loading)) {
            return false;
        }
        let entry = match result {
            Ok(pixmap) if self.bytes() + pixmap.bytes() <= MAX_CACHE_BYTES => {
                self.decoded += 1;
                Entry::Ready(pixmap)
            }
            Ok(_) => {
                eprintln!("image {source}: document image cache is full");
                Entry::Failed
            }
            Err(error) => {
                eprintln!("image {source}: {error}");
                Entry::Failed
            }
        };
        self.entries.insert(source.to_owned(), entry);
        true
    }

    pub fn get(&self, source: &str) -> Option<&DecodedImage> {
        match self.entries.get(source) {
            Some(Entry::Ready(pixmap)) => Some(pixmap),
            _ => None,
        }
    }
}

pub fn resolve_image(source: Option<&Source>, destination: &str) -> Result<Source, String> {
    let resolved = resolve_navigation(source, destination).map_err(|e| e.to_string())?;
    match (source, &resolved) {
        (Some(Source::File(_)), Source::File(_)) => Ok(resolved),
        (Some(Source::Https(base)), Source::Https(url)) if base.origin() == url.origin() => {
            Ok(resolved)
        }
        (Some(Source::Loopback(base)), Source::Loopback(url)) if base.origin() == url.origin() => {
            Ok(resolved)
        }
        _ => Err(
            "images require a local document/local path or the network document's exact origin"
                .into(),
        ),
    }
}

pub struct ImageEvent {
    pub generation: u64,
    pub source: String,
    pub result: Result<DecodedImage, String>,
}
struct Request {
    generation: u64,
    source: String,
    resolved: Source,
    budget: usize,
    policy: Policy,
}
pub struct ImageLoader {
    sender: mpsc::SyncSender<Request>,
}
impl ImageLoader {
    pub fn new(proxy: impl Into<crate::tabs::Events>) -> Result<Self, Box<dyn std::error::Error>> {
        let proxy = proxy.into();
        Self::spawn(move |event| proxy.send(AppEvent::Image(event)))
    }

    pub(super) fn spawn(
        send: impl Fn(ImageEvent) -> bool + Send + 'static,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (sender, receiver) = mpsc::sync_channel::<Request>(1);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let client = loader::client_builder().build()?;
        let loopback_client = loader::loopback_client_builder().build()?;
        std::thread::Builder::new()
            .name("image-loader".into())
            .spawn(move || {
                while let Ok(request) = receiver.recv() {
                    let result = match request.resolved {
                        Source::File(path) => read_file(&path),
                        Source::Https(url) => runtime.block_on(loader::fetch_bytes(
                            &client,
                            &url,
                            loader::REQUEST_TIMEOUT,
                            MAX_IMAGE_BYTES,
                            loader::Media::Image,
                        )),
                        Source::Loopback(url) => runtime.block_on(loader::fetch_bytes_with_policy(
                            &loopback_client,
                            &url,
                            loader::REQUEST_TIMEOUT,
                            MAX_IMAGE_BYTES,
                            loader::Media::Image,
                            &request.policy,
                        )),
                    }
                    .and_then(|bytes| decode_image(&bytes, request.budget));
                    if !send(ImageEvent {
                        generation: request.generation,
                        source: request.source,
                        result,
                    }) {
                        break;
                    }
                }
                runtime.shutdown_timeout(std::time::Duration::ZERO);
            })?;
        Ok(Self { sender })
    }

    pub fn request(
        &self,
        generation: u64,
        source: String,
        resolved: Source,
        budget: usize,
        policy: Policy,
    ) -> Result<(), String> {
        self.sender
            .try_send(Request {
                generation,
                source,
                resolved,
                budget,
                policy,
            })
            .map_err(|_| "image loader is busy or unavailable".into())
    }
}

pub(super) fn read_file(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("expected a regular image file".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_IMAGE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("image exceeds the 8 MiB limit".into());
    }
    Ok(bytes)
}

pub(super) fn decode_image(bytes: &[u8], budget: usize) -> Result<DecodedImage, String> {
    let xml = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    if xml.trim_ascii_start().starts_with(b"<") {
        crate::svg::Svg::decode(xml, budget).map(DecodedImage::Vector)
    } else {
        decode_raster(bytes, budget).map(DecodedImage::Raster)
    }
}

pub(super) fn decode_raster(bytes: &[u8], budget: usize) -> Result<Arc<Pixmap>, String> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("image exceeds the 8 MiB limit".into());
    }
    let reader = Cursor::new(bytes);
    let result = (|| -> image::ImageResult<Arc<Pixmap>> {
        match image::guess_format(bytes)? {
            ImageFormat::Png => {
                let decoder = image::codecs::png::PngDecoder::with_limits(reader, decode_limits())?;
                if decoder.is_apng()? {
                    return Err(unsupported("animated PNG is unsupported"));
                }
                decode_pixels(decoder, budget)
            }
            ImageFormat::Jpeg => {
                decode_pixels(image::codecs::jpeg::JpegDecoder::new(reader)?, budget)
            }
            ImageFormat::WebP => {
                let decoder = image::codecs::webp::WebPDecoder::new(reader)?;
                if decoder.has_animation() {
                    return Err(unsupported("animated WebP is unsupported"));
                }
                decode_pixels(decoder, budget)
            }
            _ => Err(unsupported("unsupported raster image format")),
        }
    })();
    result.map_err(|e| e.to_string())
}
fn unsupported(message: &str) -> image::ImageError {
    image::ImageError::IoError(std::io::Error::other(message))
}
fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    limits
}
fn decode_pixels(mut decoder: impl ImageDecoder, budget: usize) -> image::ImageResult<Arc<Pixmap>> {
    let (width, height) = decoder.dimensions();
    let pixels = u64::from(width) * u64::from(height);
    if width == 0
        || height == 0
        || width > 8192
        || height > 8192
        || pixels > MAX_IMAGE_PIXELS
        || pixels * 4 > budget as u64
    {
        return Err(unsupported(
            "image exceeds pixel, dimension or remaining cache limit",
        ));
    }
    decoder.set_limits(decode_limits())?;
    let orientation = decoder.orientation()?;
    let mut decoded = DynamicImage::from_decoder(decoder)?;
    decoded.apply_orientation(orientation);
    let rgba = decoded.into_rgba8();
    let (width, height) = rgba.dimensions();
    Ok(Arc::new(Pixmap::from_parts(
        rgba.into_raw(),
        width as u16,
        height as u16,
        PixelMetadata::new(ImageAlphaType::Alpha, true),
    )))
}

#[cfg(test)]
#[path = "image_tests.rs"]
mod tests;
