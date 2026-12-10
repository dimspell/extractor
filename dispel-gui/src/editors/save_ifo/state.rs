//! State for the Save.ifo editor.
//!
//! Slot rows are display-only (timestamps are written by the game itself on
//! save); the editable surface is the global tail block plus slot swapping.
//! Tail edits go through [`EditHistory`] so Ctrl+Z/Ctrl+Y work; swaps are
//! confirmed, immediately persisted, and intentionally NOT undoable.

use crate::components::edit_history::{EditAction, EditHistory};
use crate::components::generic_editor::UndoRedo;
use crate::components::loading_state::LoadingState;
use dispel_core::{SaveIfo, SlotSummary};

/// Read a stride index from the current field path.
fn stride_index(path: &str) -> Option<usize> {
    path.strip_prefix("tail.journal_strides.")
        .and_then(|s| s.parse::<usize>().ok())
}

/// Loaded editor payload.
#[derive(Debug, Clone)]
pub struct EditorData {
    pub summaries: Vec<SlotSummary>,
    pub ifo: SaveIfo,
    pub dirty: bool,
}

/// String buffers for the tail text inputs (source of truth while typing).
#[derive(Debug, Clone, Default)]
pub struct TailBuffers {
    pub game_version: String,
    pub all_map_ini_id: String,
    pub entrance_row_index: String,
    pub reserved: String,
    pub journal_strides: [String; 4],
}

#[derive(Debug, Clone)]
pub struct SaveIfoEditorState {
    pub data: Option<EditorData>,
    pub loading_state: LoadingState<()>,
    pub status_msg: String,
    pub tail_buffers: TailBuffers,
    pub edit_history: EditHistory,
    /// Slots awaiting confirmation: `(a, b)`.
    pub pending_swap: Option<(usize, usize)>,
}

impl Default for SaveIfoEditorState {
    fn default() -> Self {
        Self {
            data: None,
            loading_state: LoadingState::Idle,
            status_msg: String::new(),
            tail_buffers: TailBuffers::default(),
            edit_history: EditHistory::default(),
            pending_swap: None,
        }
    }
}

impl SaveIfoEditorState {
    /// Install freshly loaded data and reset transient editing state.
    pub fn load_completed(&mut self, summaries: Vec<SlotSummary>, ifo: SaveIfo) {
        self.data = Some(EditorData {
            summaries,
            ifo,
            dirty: false,
        });
        self.sync_tail_buffers();
        self.edit_history = EditHistory::default();
        self.pending_swap = None;
    }

    /// Splice in post-swap data: slot records and summaries are replaced from
    /// the fresh on-disk state, but unsaved tail edits (and their buffers)
    /// survive — a swap never touches the global tail.
    pub fn apply_swapped(&mut self, summaries: Vec<SlotSummary>, fresh: SaveIfo) {
        let Some(data) = &mut self.data else {
            self.load_completed(summaries, fresh);
            return;
        };
        data.summaries = summaries;
        data.ifo.slots = fresh.slots;
        // Tail fields and buffers intentionally left as-is (dirty stays true).
    }

    /// Refresh tail buffers from the loaded record.
    pub fn sync_tail_buffers(&mut self) {
        let Some(data) = &self.data else { return };
        let ifo = &data.ifo;
        self.tail_buffers = TailBuffers {
            game_version: ifo.game_version.to_string(),
            all_map_ini_id: ifo.all_map_ini_id.to_string(),
            entrance_row_index: ifo.entrance_row_index.to_string(),
            reserved: ifo.reserved.to_string(),
            journal_strides: ifo.journal_strides.map(|v| v.to_string()),
        };
    }

    /// Read a tail field as its string representation. `None` for unknown paths.
    pub fn field_value(ifo: &SaveIfo, path: &str) -> Option<String> {
        match path {
            "tail.game_version" => Some(ifo.game_version.to_string()),
            "tail.all_map_ini_id" => Some(ifo.all_map_ini_id.to_string()),
            "tail.entrance_row_index" => Some(ifo.entrance_row_index.to_string()),
            "tail.reserved" => Some(ifo.reserved.to_string()),
            other => {
                let index = stride_index(other)?;
                ifo.journal_strides.get(index).map(|v| v.to_string())
            }
        }
    }

    /// Parse and apply a tail field. Returns `false` when the path is unknown
    /// or the value does not parse (the model is left untouched then).
    fn apply_field(ifo: &mut SaveIfo, path: &str, value: &str) -> bool {
        match path {
            "tail.game_version" => match value.parse::<f32>() {
                Ok(v) => {
                    ifo.game_version = v;
                    true
                }
                Err(_) => false,
            },
            "tail.all_map_ini_id" => Self::apply_u32(&mut ifo.all_map_ini_id, value),
            "tail.entrance_row_index" => Self::apply_u32(&mut ifo.entrance_row_index, value),
            "tail.reserved" => Self::apply_u32(&mut ifo.reserved, value),
            other => match stride_index(other) {
                Some(i) if i < ifo.journal_strides.len() => {
                    Self::apply_u32(&mut ifo.journal_strides[i], value)
                }
                _ => false,
            },
        }
    }

    fn apply_u32(target: &mut u32, value: &str) -> bool {
        match value.parse::<u32>() {
            Ok(v) => {
                *target = v;
                true
            }
            Err(_) => false,
        }
    }

    /// Commit a tail edit: validates, applies to the model, marks dirty, and
    /// records history. Invalid input only updates the status message.
    pub fn update_field(&mut self, path: String, value: String) {
        let Some(data) = &mut self.data else {
            return;
        };
        let Some(old_value) = Self::field_value(&data.ifo, &path) else {
            return;
        };
        if old_value == value {
            return;
        }
        if !Self::apply_field(&mut data.ifo, &path, &value) {
            self.status_msg = format!("Invalid value for {path}: '{value}'");
            return;
        }
        data.dirty = true;
        self.set_tail_buffer(&path, value.clone());
        self.edit_history.push(EditAction::FieldChange {
            record_idx: 0,
            field: path,
            old_value,
            new_value: value,
        });
    }

    fn set_tail_buffer(&mut self, path: &str, value: String) {
        match path {
            "tail.game_version" => self.tail_buffers.game_version = value,
            "tail.all_map_ini_id" => self.tail_buffers.all_map_ini_id = value,
            "tail.entrance_row_index" => self.tail_buffers.entrance_row_index = value,
            "tail.reserved" => self.tail_buffers.reserved = value,
            other => {
                if let Some(i) = stride_index(other)
                    && i < self.tail_buffers.journal_strides.len()
                {
                    self.tail_buffers.journal_strides[i] = value;
                }
            }
        }
    }
}

impl UndoRedo for SaveIfoEditorState {
    fn undo(&mut self) -> Option<String> {
        let action = self.edit_history.undo()?;
        if let EditAction::FieldChange {
            ref field,
            ref old_value,
            ..
        } = action
        {
            if let Some(data) = &mut self.data {
                Self::apply_field(&mut data.ifo, field, old_value);
            }
            self.set_tail_buffer(field, old_value.clone());
        }
        Some(format!("Undo: {}", action.display_text()))
    }

    fn redo(&mut self) -> Option<String> {
        let action = self.edit_history.redo()?;
        // The redo action is the inverted undo action: old_value holds the
        // value to re-apply (same convention as the store editor).
        if let EditAction::FieldChange {
            ref field,
            ref old_value,
            ..
        } = action
        {
            if let Some(data) = &mut self.data {
                Self::apply_field(&mut data.ifo, field, old_value);
            }
            self.set_tail_buffer(field, old_value.clone());
        }
        Some(format!("Redo: {}", action.display_text()))
    }

    fn can_undo(&self) -> bool {
        self.edit_history.can_undo()
    }

    fn can_redo(&self) -> bool {
        self.edit_history.can_redo()
    }

    fn edit_history(&self) -> &EditHistory {
        &self.edit_history
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor_with_data() -> SaveIfoEditorState {
        let mut editor = SaveIfoEditorState::default();
        editor.load_completed(
            Vec::new(),
            SaveIfo {
                all_map_ini_id: 6,
                entrance_row_index: 12,
                ..SaveIfo::default()
            },
        );
        editor
    }

    #[test]
    fn test_field_change_updates_model_and_marks_dirty() {
        let mut editor = editor_with_data();
        editor.update_field("tail.entrance_row_index".into(), "13".into());
        let data = editor.data.as_ref().unwrap();
        assert_eq!(data.ifo.entrance_row_index, 13);
        assert!(data.dirty);
        assert!(editor.edit_history.can_undo());
    }

    #[test]
    fn test_field_change_invalid_value_is_rejected() {
        let mut editor = editor_with_data();
        editor.update_field("tail.entrance_row_index".into(), "abc".into());
        assert_eq!(editor.data.as_ref().unwrap().ifo.entrance_row_index, 12);
        assert!(!editor.data.as_ref().unwrap().dirty);
        assert!(!editor.edit_history.can_undo());
        assert!(editor.status_msg.contains("Invalid value"));
    }

    #[test]
    fn test_undo_reverts_tail_field_and_buffer() {
        let mut editor = editor_with_data();
        editor.update_field("tail.all_map_ini_id".into(), "99".into());
        let msg = editor.undo();
        assert!(msg.is_some());
        assert_eq!(editor.data.as_ref().unwrap().ifo.all_map_ini_id, 6);
        assert_eq!(editor.tail_buffers.all_map_ini_id, "6");
    }

    #[test]
    fn test_redo_reapplies_tail_field() {
        let mut editor = editor_with_data();
        editor.update_field("tail.journal_strides.0".into(), "350".into());
        editor.undo();
        editor.redo();
        assert_eq!(editor.data.as_ref().unwrap().ifo.journal_strides[0], 350);
        assert_eq!(editor.tail_buffers.journal_strides[0], "350");
    }

    #[test]
    fn test_no_change_skips_history() {
        let mut editor = editor_with_data();
        editor.update_field("tail.entrance_row_index".into(), "12".into());
        assert!(!editor.edit_history.can_undo());
    }

    #[test]
    fn test_load_completed_resets_history_and_dirty() {
        let mut editor = editor_with_data();
        editor.update_field("tail.entrance_row_index".into(), "20".into());
        editor.load_completed(Vec::new(), SaveIfo::default());
        assert!(!editor.data.as_ref().unwrap().dirty);
        assert!(!editor.edit_history.can_undo());
        assert_eq!(editor.tail_buffers.entrance_row_index, "0");
    }

    #[test]
    fn swapdone_preserves_unsaved_tail_edits() {
        let mut editor = editor_with_data();
        editor.update_field("tail.entrance_row_index".into(), "99".into());

        // Fresh on-disk state after a swap: different slots, different tail.
        let mut fresh = SaveIfo {
            all_map_ini_id: 7,
            entrance_row_index: 55,
            ..SaveIfo::default()
        };
        fresh.slots[0].flags = [1, 0, 0, 0];
        fresh.slots[0].month = 9;
        let summaries = vec![SlotSummary {
            index: 0,
            occupied: true,
            sav_present: true,
            month: 9,
            day: 1,
            hour: 2,
            minute: 3,
            all_map_ini_id: Some(7),
            entrance_row_index: Some(55),
        }];

        editor.apply_swapped(summaries, fresh);

        let data = editor.data.as_ref().unwrap();
        // Slots + summaries replaced from fresh…
        assert_eq!(data.ifo.slots[0].month, 9);
        assert_eq!(data.summaries.len(), 1);
        assert_eq!(data.summaries[0].month, 9);
        // …but unsaved tail edits survive.
        assert_eq!(data.ifo.entrance_row_index, 99);
        assert!(data.dirty);
        assert_eq!(editor.tail_buffers.entrance_row_index, "99");
    }
}
