#[derive(Debug, Clone)]
pub enum BmpViewerMessage {
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Fit,
    /// Async image decode finished for the given tab.
    ImageLoaded {
        tab_id: usize,
        result: Result<(Vec<u8>, u32, u32), String>,
    },
}
