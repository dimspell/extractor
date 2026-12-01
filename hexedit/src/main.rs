use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill, Font, Task, Theme};

use hexedit::ui::theme::ThemeVariant;
use hexedit::{
    AppMessage, EncodingEntry, HexEditorApp, HexEditorConfig, HexEditorMessage, SaveOutcome,
    SaveRequest, WriteMode, app_update, app_view, document_with_settings, standalone_config,
};

/// Settings persisted to `~/.config/hexedit/settings.json`.
#[derive(serde::Serialize, serde::Deserialize)]
struct PersistedSettings {
    write_mode: WriteMode,
    custom_encodings: Vec<EncodingEntry>,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            write_mode: WriteMode::Hex,
            custom_encodings: Vec::new(),
        }
    }
}

fn settings_path() -> PathBuf {
    let mut p = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("hexedit");
    if let Err(e) = std::fs::create_dir_all(&p) {
        eprintln!("[hexedit] failed to create settings directory: {e}");
    }
    p.push("settings.json");
    p
}

/// True when the named encoding has an encoder that emits its own bytes.
/// `encoding_rs` reports UTF-16 as UTF-8 on encode, so those labels must not
/// stay in the persisted custom list.
fn has_real_encoder(entry: &EncodingEntry) -> bool {
    match encoding_rs::Encoding::for_label(entry.encoding_name.as_bytes()) {
        Some(enc) => enc.output_encoding().name() == enc.name(),
        None => false,
    }
}

fn sanitize_settings(mut settings: PersistedSettings) -> PersistedSettings {
    let mut kept = Vec::with_capacity(settings.custom_encodings.len());
    let mut removed = Vec::new();
    for (idx, entry) in settings.custom_encodings.iter().enumerate() {
        if has_real_encoder(entry) {
            kept.push(entry.clone());
        } else {
            removed.push(idx);
        }
    }
    // Remap from the end: each removal is applied to indices as they stood
    // before that removal, so a surviving entry keeps its correct new index.
    for idx in removed.into_iter().rev() {
        hexedit::write_mode::remap_write_mode(&mut settings.write_mode, idx);
    }
    settings.custom_encodings = kept;
    // Settings from older versions may name a custom slot past the end.
    if let WriteMode::Custom(idx) = settings.write_mode
        && idx >= settings.custom_encodings.len()
    {
        settings.write_mode = WriteMode::Hex;
    }
    settings
}

fn load_settings() -> PersistedSettings {
    load_settings_from(&settings_path())
}

fn load_settings_from(path: &Path) -> PersistedSettings {
    match std::fs::read_to_string(path) {
        Ok(json) => match serde_json::from_str(&json) {
            Ok(settings) => sanitize_settings(settings),
            Err(e) => {
                eprintln!("[hexedit] invalid settings file, using defaults: {e}");
                PersistedSettings::default()
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => PersistedSettings::default(),
        Err(e) => {
            eprintln!("[hexedit] failed to read settings, using defaults: {e}");
            PersistedSettings::default()
        }
    }
}

/// Iced palette seed for the given hex-editor theme variant.
fn seed_for_variant(variant: ThemeVariant) -> iced::theme::palette::Seed {
    let palette = variant.theme();
    iced::theme::palette::Seed {
        background: palette.iced_bg,
        text: palette.iced_text,
        primary: palette.iced_primary,
        success: palette.iced_success,
        danger: palette.iced_danger,
        warning: palette.iced_warning,
    }
}

/// Theme variant of the active document, or Dark when no file is open.
fn active_variant(app: &App) -> ThemeVariant {
    app.app
        .active_tab
        .and_then(|idx| app.app.documents.get(idx))
        .map(|doc| doc.state.theme_variant)
        .unwrap_or_default()
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("HexEdit")
        .theme(|app: &App| Theme::custom("HexEdit", seed_for_variant(active_variant(app))))
        .window_size((1100.0, 800.0))
        .run()
}

struct App {
    app: HexEditorApp,
    status: String,
}

/// Binary-local message enum — named `Msg` to avoid clashing with
/// `hexedit::AppMessage`.
#[derive(Debug, Clone)]
enum Msg {
    OpenFiles,
    FilesPicked(Option<Vec<PathBuf>>),
    Hex(hexedit::AppMessage),
}

impl App {
    fn new() -> (Self, Task<Msg>) {
        let paths: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();

        let persisted = load_settings();

        let mut app = HexEditorApp::new();
        // Only build documents when positional paths were given. With no paths
        // the app stays empty and the welcome screen is shown.
        if !paths.is_empty() {
            for p in &paths {
                app.documents.push(document_with_settings(
                    p,
                    persisted.write_mode,
                    &persisted.custom_encodings,
                ));
            }
            app.active_tab = Some(0);
        }

        (
            Self {
                app,
                status: "Open a file to start editing".to_string(),
            },
            Task::none(),
        )
    }

    /// Build the editor config from the active document. Saving flows through
    /// the `config.on_save` `SavePort` inside `hexedit::update`, which maps
    /// the returned `SaveOutcome` onto its internal `SavedIntoRecording`
    /// message, clears the dirty flag and sets `state.status_msg`.
    fn editor_config(&self) -> HexEditorConfig {
        let has_dirty = self
            .app
            .active_tab
            .and_then(|idx| self.app.documents.get(idx))
            .is_some_and(|doc| doc.state.provider.dirty_count() > 0);
        let settings_path = settings_path();
        let persisted = load_settings_from(&settings_path);

        let save_port: hexedit::SavePort = Arc::new(|request: SaveRequest| {
            let SaveRequest { path, bytes } = request;
            Task::perform(
                async move {
                    tokio::fs::write(&path, bytes)
                        .await
                        .map_err(|e| e.to_string())
                        .map(|_| "Saved".to_string())
                },
                SaveOutcome::from_result,
            )
        });

        let on_write_mode_changed: hexedit::WriteModeCallback = Arc::new(move |mode, encodings| {
            // Persist the write mode + the encodings current at callback time,
            // so custom-encoding changes are not lost on restart.
            let settings = PersistedSettings {
                write_mode: mode,
                custom_encodings: encodings.to_vec(),
            };
            match serde_json::to_string_pretty(&settings) {
                Ok(json) => {
                    if let Err(e) = std::fs::write(&settings_path, json) {
                        eprintln!("[hexedit] failed to persist settings: {e}");
                    }
                }
                Err(e) => eprintln!("[hexedit] failed to serialize settings: {e}"),
            }
        });

        standalone_config(
            has_dirty,
            persisted.custom_encodings,
            Vec::new(),
            save_port,
            Some(on_write_mode_changed),
        )
        .initial_write_mode(persisted.write_mode)
    }

    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::OpenFiles => {
                let future = rfd::AsyncFileDialog::new()
                    .set_title("Open files for hex editing")
                    .pick_files();
                Task::perform(future, |opt| {
                    Msg::FilesPicked(opt.map(|handles| {
                        handles
                            .into_iter()
                            .map(|h| h.path().to_path_buf())
                            .collect()
                    }))
                })
            }
            Msg::FilesPicked(Some(paths)) => {
                if !paths.is_empty() {
                    let n = paths.len();
                    let config = self.editor_config();
                    let task = app_update(&mut self.app, &config, AppMessage::OpenFiles(paths));
                    self.status = format!("Opened {n} file(s)");
                    task.map(Msg::Hex)
                } else {
                    Task::none()
                }
            }
            Msg::FilesPicked(None) => {
                // User cancelled the dialog — nothing to do.
                Task::none()
            }
            Msg::Hex(msg) => {
                let config = self.editor_config();
                app_update(&mut self.app, &config, msg).map(Msg::Hex)
            }
        }
    }

    fn view(&self) -> Element<'_, Msg> {
        let menu_bar = row![
            button(text("Open Files").size(11).font(Font::MONOSPACE))
                .padding([3, 10])
                .on_press(Msg::OpenFiles),
            if let Some(active) = self.app.active_tab {
                if let Some(doc) = self.app.documents.get(active) {
                    if doc.state.provider.dirty_count() > 0 {
                        Some(
                            button(text("Save").size(11).font(Font::MONOSPACE))
                                .padding([3, 10])
                                .on_press(Msg::Hex(AppMessage::Document(
                                    active,
                                    HexEditorMessage::SaveIntoRecording,
                                ))),
                        )
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            },
        ]
        .spacing(8);

        let status = text(&self.status).size(11).font(Font::MONOSPACE);

        let content: Element<'_, Msg> = if self.app.documents.is_empty() {
            container(
                column![
                    text("HexEdit").size(24).font(Font::MONOSPACE),
                    text("A standalone hex editor")
                        .size(12)
                        .font(Font::MONOSPACE),
                    button(text("Open Files").size(14).font(Font::MONOSPACE))
                        .padding([8, 24])
                        .on_press(Msg::OpenFiles),
                ]
                .spacing(16)
                .align_x(iced::Alignment::Center),
            )
            .width(Fill)
            .height(Fill)
            .align_x(iced::Alignment::Center)
            .into()
        } else {
            app_view(&self.app, &self.editor_config()).map(Msg::Hex)
        };

        column![
            container(menu_bar).padding([4, 12]).width(Fill),
            content,
            container(status).padding([4, 12]).width(Fill),
        ]
        .spacing(0)
        .width(Fill)
        .height(Fill)
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexedit::ui::theme::{DARK_THEME, LIGHT_THEME};
    use hexedit::{HexEditorDocument, HexEditorState};

    #[test]
    fn test_seed_for_variant_uses_that_palette() {
        let dark = seed_for_variant(ThemeVariant::Dark);
        let light = seed_for_variant(ThemeVariant::Light);
        assert_eq!(dark.background, DARK_THEME.iced_bg);
        assert_eq!(dark.text, DARK_THEME.iced_text);
        assert_eq!(light.background, LIGHT_THEME.iced_bg);
        assert_eq!(light.text, LIGHT_THEME.iced_text);
        assert_ne!(dark.background, light.background);
    }

    #[test]
    fn test_active_variant_defaults_to_dark_without_documents() {
        let mut app = App {
            app: HexEditorApp::new(),
            status: String::new(),
        };
        assert_eq!(active_variant(&app), ThemeVariant::Dark);
        app.app.documents.push(HexEditorDocument {
            state: HexEditorState::from_bytes("Invented.bin", vec![], None, None),
            pinned: false,
        });
        app.app.active_tab = Some(0);
        app.app.documents[0].state.theme_variant = ThemeVariant::Light;
        assert_eq!(active_variant(&app), ThemeVariant::Light);
    }

    #[test]
    fn test_files_picked_applies_persisted_settings() {
        let settings_file = settings_path();
        let previous = std::fs::read(&settings_file).ok();

        let invented = PersistedSettings {
            write_mode: WriteMode::Windows1250,
            custom_encodings: vec![EncodingEntry {
                label: "Mistvale Custom".to_string(),
                encoding_name: "windows-1250".to_string(),
            }],
        };
        std::fs::write(&settings_file, serde_json::to_string(&invented).unwrap()).unwrap();

        let dir =
            std::env::temp_dir().join(format!("hexedit_dialog_settings_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("GloomvalePadding.bin");
        std::fs::write(&file, vec![0u8; 8]).unwrap();

        let mut app = App {
            app: HexEditorApp::new(),
            status: String::new(),
        };
        let _task = app.update(Msg::FilesPicked(Some(vec![file.clone()])));

        let actual = {
            let state = &app.app.documents[0].state;
            (state.write_mode, state.custom_encodings.clone())
        };

        std::fs::remove_file(&file).unwrap();
        let _ = std::fs::remove_dir(&dir);
        match previous {
            Some(bytes) => std::fs::write(&settings_file, bytes).unwrap(),
            None => {
                let _ = std::fs::remove_file(&settings_file);
            }
        }

        assert_eq!(actual.0, WriteMode::Windows1250);
        assert_eq!(actual.1, invented.custom_encodings);
    }

    #[test]
    fn test_load_settings_drops_unsupported_custom_encodings() {
        let dir =
            std::env::temp_dir().join(format!("hexedit_sanitize_settings_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let mixed = dir.join("InventedMixed.json");
        let only_unsupported = dir.join("InventedUnsupported.json");

        std::fs::write(
            &mixed,
            r#"{"write_mode":"Custom#1","custom_encodings":[{"label":"UTF-16LE","encoding_name":"UTF-16LE"},{"label":"Mistvale Valid","encoding_name":"windows-1250"}]}"#,
        )
        .unwrap();
        std::fs::write(
            &only_unsupported,
            r#"{"write_mode":"Custom#0","custom_encodings":[{"label":"UTF-16BE","encoding_name":"UTF-16BE"}]}"#,
        )
        .unwrap();

        let loaded = load_settings_from(&mixed);
        assert_eq!(
            loaded.custom_encodings.len(),
            1,
            "the UTF-16 entry must be dropped on load"
        );
        assert_eq!(loaded.custom_encodings[0].label, "Mistvale Valid");
        assert_eq!(
            loaded.write_mode,
            WriteMode::Custom(0),
            "the active custom mode must follow the surviving entry"
        );

        let loaded = load_settings_from(&only_unsupported);
        assert!(loaded.custom_encodings.is_empty());
        assert_eq!(
            loaded.write_mode,
            WriteMode::Hex,
            "a mode pointing at the dropped entry must not stay custom"
        );

        std::fs::remove_file(&mixed).unwrap();
        std::fs::remove_file(&only_unsupported).unwrap();
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn test_load_settings_remaps_mode_after_multiple_removals() {
        let dir = std::env::temp_dir().join(format!(
            "hexedit_multi_removal_settings_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let surviving = dir.join("InventedSurviving.json");
        let removed = dir.join("InventedRemoved.json");
        let entries = r#"[{"label":"Mistvale UTF-16LE","encoding_name":"UTF-16LE"},{"label":"Duskhaven 1250","encoding_name":"windows-1250"},{"label":"Elderglen UTF-16BE","encoding_name":"UTF-16BE"},{"label":"Gloomvale 932","encoding_name":"Shift_JIS"}]"#;

        std::fs::write(
            &surviving,
            format!(r#"{{"write_mode":"Custom#3","custom_encodings":{entries}}}"#),
        )
        .unwrap();
        std::fs::write(
            &removed,
            format!(r#"{{"write_mode":"Custom#2","custom_encodings":{entries}}}"#),
        )
        .unwrap();

        let loaded = load_settings_from(&surviving);
        assert_eq!(
            loaded
                .custom_encodings
                .iter()
                .map(|e| e.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Duskhaven 1250", "Gloomvale 932"]
        );
        assert_eq!(
            loaded.write_mode,
            WriteMode::Custom(1),
            "the last surviving entry moves from index 3 to index 1"
        );

        let loaded = load_settings_from(&removed);
        assert_eq!(
            loaded.write_mode,
            WriteMode::Hex,
            "a mode pointing at a removed entry must not land on another encoding"
        );

        std::fs::remove_file(&surviving).unwrap();
        std::fs::remove_file(&removed).unwrap();
        let _ = std::fs::remove_dir(&dir);
    }
}
