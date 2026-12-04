use iced::Size;
use iced::widget::image::Handle;
use std::io::Cursor;
use std::path::{Path, PathBuf};

pub const MIN_ZOOM: f32 = 0.5;
pub const MAX_ZOOM: f32 = 4.0;
pub const ZOOM_STEP: f32 = 1.25;

/// Maximum decoded pixel count (width × height) accepted by the image
/// viewer. Decoding happens off the UI thread, but the decoded RGBA buffer is
/// handed to the GPU on the UI thread, so a corrupt "decompression bomb"
/// header (e.g. 65535×65535) must be rejected before allocation.
pub const MAX_IMAGE_PIXELS: u64 = 32_000_000;

pub struct BmpViewerState {
    pub path: PathBuf,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub handle: Option<Handle>,
    pub error: Option<String>,
    pub zoom: f32,
    pub fit_mode: bool,
    /// True while the image bytes are being read/decoded off the UI thread.
    pub loading: bool,
}

/// Scale that fits an image inside the available viewport while preserving its
/// aspect ratio. Returns at least a small positive value so a viewport that has
/// not been laid out yet cannot collapse the image to zero.
pub fn fit_scale(viewport: Size, image: (u32, u32)) -> f32 {
    let (w, h) = image;
    if w == 0 || h == 0 || viewport.width <= 0.0 || viewport.height <= 0.0 {
        return 1.0;
    }
    (viewport.width / w as f32)
        .min(viewport.height / h as f32)
        .max(0.01)
}

/// Exact rendered size of the image for the given viewport and zoom settings.
/// Returning a concrete size (instead of `Fill`) lets the surrounding scrollable
/// grow beyond the viewport so zoomed images can be panned.
pub fn rendered_size(viewport: Size, image: (u32, u32), fit_mode: bool, zoom: f32) -> Size {
    let fit = if fit_mode {
        fit_scale(viewport, image)
    } else {
        1.0
    };
    let scale = fit * zoom;
    Size::new(
        (image.0 as f32 * scale).max(1.0),
        (image.1 as f32 * scale).max(1.0),
    )
}

/// Decode image bytes (format sniffed from the content, so BMP/PNG/JPEG all
/// work regardless of extension) into an RGBA buffer, rejecting headers
/// whose pixel count exceeds [`MAX_IMAGE_PIXELS`] before any big allocation.
pub fn decode_image_bytes(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Unrecognized image format: {e}"))?;
    let (width, height) = reader
        .into_dimensions()
        .map_err(|e| format!("Invalid image header: {e}"))?;
    ensure_dimensions(width, height)?;
    let img = image::load_from_memory(bytes).map_err(|e| format!("Invalid image data: {e}"))?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    Ok((rgba.into_raw(), width, height))
}

/// Reject headers whose decoded pixel count would allocate an unreasonable
/// RGBA buffer.
pub fn ensure_dimensions(width: u32, height: u32) -> Result<(), String> {
    let pixels = width as u64 * height as u64;
    if pixels > MAX_IMAGE_PIXELS {
        return Err(format!(
            "Image is {width}x{height} ({pixels} pixels), above the {MAX_IMAGE_PIXELS}-pixel limit"
        ));
    }
    Ok(())
}

/// Async file read + decode, meant to run inside `Task::perform` so the UI
/// thread never blocks on image I/O or decompression.
pub async fn load_image_file(path: PathBuf) -> Result<(Vec<u8>, u32, u32), String> {
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    decode_image_bytes(&bytes)
}

impl BmpViewerState {
    /// Cheap constructor used when a tab opens: only records the path; the
    /// pixels are loaded asynchronously via [`load_image_file`].
    pub fn new(path: &Path) -> Self {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string();
        BmpViewerState {
            path: path.to_path_buf(),
            name,
            width: 0,
            height: 0,
            handle: None,
            error: None,
            zoom: 1.0,
            fit_mode: true,
            loading: true,
        }
    }

    /// Apply the result of an async image load.
    pub fn apply_loaded(&mut self, result: Result<(Vec<u8>, u32, u32), String>) {
        self.loading = false;
        match result {
            Ok((rgba, width, height)) => {
                self.handle = Some(Handle::from_rgba(width, height, rgba));
                self.width = width;
                self.height = height;
                self.error = None;
            }
            Err(e) => {
                self.error = Some(e);
                self.handle = None;
            }
        }
    }

    /// Synchronous load (used by tests): read + decode + apply in one call.
    pub fn load_from_path(path: &Path) -> Self {
        let mut state = Self::new(path);
        let result = std::fs::read(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))
            .and_then(|bytes| decode_image_bytes(&bytes));
        state.apply_loaded(result);
        state
    }
}
