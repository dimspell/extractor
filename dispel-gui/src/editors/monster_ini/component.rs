use crate::components::editable::EditableRecord;
use dispel_core::MonsterIni;

use crate::editable_record_fields;

editable_record_fields!(MonsterIni, {
    { id = Integer / "ID:" },
    { name = OptStr / "Name:" },
    { sprite_filename = OptStr / "Sprite:" },
    { attack = Integer / "Approach SFX:" },
    { hit = Integer / "Attack SFX:" },
    { death = Integer / "Death SFX:" },
    { walking = Integer / "Post-strike SFX:" },
    { casting_magic = Integer / "Magic SFX:" },
});

impl EditableRecord for MonsterIni {
    crate::editable_record_delegate!();

    fn list_label(&self) -> String {
        match &self.name {
            Some(name) => format!("[{}] {}", self.id, name),
            None => format!("[{}]", self.id),
        }
    }

    fn detail_title() -> &'static str {
        "Monster Details"
    }
    fn empty_selection_text() -> &'static str {
        "Select a monster to view details"
    }
    fn save_button_label() -> &'static str {
        "Save Monster Ini"
    }
}
