use crate::components::editable::EditableRecord;
use dispel_core::{MagicSpell, MagicType, TargetSelectionFlag};

use crate::editable_record_fields;

editable_record_fields!(MagicSpell, {
    { requires_target = Enum(TargetSelectionFlag, ["NotRequired", "Required"]) / "Requires Target:" },
    { effect_visual_blends_with_background = Boolean / "Effect Visual Blends:" },
    { base_damage = Integer / "Base Damage:" },
    { base_success_rate = Integer / "Base Success Rate:" },
    { mana_cost = Integer / "Mana Cost:" },
    { reserved_0x14 = Integer / "Reserved (0x14):" },
    { reserved_0x18 = Integer / "Reserved (0x18):" },
    { effect_animation_repeats = Boolean / "Effect Animation Repeats:" },
    { range = Integer / "Max Target Magic Power:" },
    { reserved_0x24 = Integer / "Reserved (0x24):" },
    { cast_duration = Integer / "Cast Duration:" },
    { animation_data_index = Integer / "Animation Data Index:" },
    { effect_value = Integer / "Effect Value:" },
    { effect_type = Integer / "Effect Type:" },
    { effect_modifier = Integer / "Effect Modifier:" },
    { reserved_0x3c = Integer / "Reserved (0x3C):" },
    { magic_type = Enum(MagicType, ["Magic", "HolyMagic", "DarkMagic", "Fire (no proficiency)", "Water (no proficiency)", "Earth (no proficiency)", "Air (no proficiency)"]) / "Magic Type:" },
    { target_animation_blends_with_background = Boolean / "Target Animation Blends:" },
    { animation_set_id = Integer / "Animation Set ID:" },
    { effect_visual_id = Integer / "Effect Visual ID:" },
    { icon_id = Integer / "Icon ID:" },
    { target_animation_cycles = Integer / "Target FX Cycles:" },
});

impl EditableRecord for MagicSpell {
    fn field_descriptors() -> &'static [crate::components::editable::FieldDescriptor] {
        <Self as crate::components::editable::EditableRecordGenerated>::__editable_fields()
    }

    fn get_field(&self, f: &str) -> String {
        if f == "magic_type"
            && matches!(
                self.magic_type,
                MagicType::Fire | MagicType::Water | MagicType::Earth | MagicType::Air
            )
        {
            return format!("{:?} (no proficiency)", self.magic_type);
        }
        <Self as crate::components::editable::EditableRecordGenerated>::__editable_get(self, f)
    }

    fn set_field(&mut self, f: &str, v: String) -> bool {
        <Self as crate::components::editable::EditableRecordGenerated>::__editable_set(self, f, v)
    }

    fn list_label(&self) -> String {
        format!(
            "[{}] School:{:?} Mana:{} DMG:{} Duration:{}",
            self.id, self.magic_type, self.mana_cost, self.base_damage, self.cast_duration
        )
    }

    fn detail_title() -> &'static str {
        "Spell Details"
    }
    fn empty_selection_text() -> &'static str {
        "No spell selected"
    }
    fn save_button_label() -> &'static str {
        "Save Spells"
    }
    fn detail_width() -> f32 {
        380.0
    }
}
