//! Editable fields of the `post_events` block (screen shake scalars and the
//! four tabular collections), with display labels derived from the documented
//! save-file layout.

use dispel_core::references::save_file::{
    DismissedCompanionProgression, PostEventsData, WalkCompletionRecord, WalkMilestoneRecord,
};

use super::state::PostEventTableKind;

/// Editable scalar fields of `PostEventsData` as `(field name, display label)`.
pub static SCALAR_FIELDS: &[(&str, &str)] = &[
    ("shake_active", "Shake Active"),
    ("shake_frames_remaining", "Shake Frames Remaining"),
];

/// Read a scalar field of the post-events block as a string.
pub fn get_scalar(post: &PostEventsData, name: &str) -> Option<String> {
    match name {
        "shake_active" => Some(post.shake_active.to_string()),
        "shake_frames_remaining" => Some(post.shake_frames_remaining.to_string()),
        _ => None,
    }
}

/// Parse `value` and assign it to the named scalar field.
pub fn set_scalar(post: &mut PostEventsData, name: &str, value: &str) -> Result<(), String> {
    let parsed = value
        .parse::<u32>()
        .map_err(|_| format!("{name} expects a u32 value, got \"{value}\""))?;
    match name {
        "shake_active" => post.shake_active = parsed,
        "shake_frames_remaining" => post.shake_frames_remaining = parsed,
        _ => return Err(format!("unknown post-event scalar \"{name}\"")),
    }
    Ok(())
}

macro_rules! define_post_event_fields {
    ($( $kind:ident => $get:ident : $ty:ty { $( $name:ident : $t:ty => $label:expr ),* $(,)? } ),* $(,)?) => {
        /// Editable fields of a post-event table kind as `(field name, label)`.
        pub fn fields(kind: PostEventTableKind) -> &'static [(&'static str, &'static str)] {
            match kind {
                $( PostEventTableKind::$kind => &[$((stringify!($name), $label)),*], )*
                // Array-backed kinds are served by the hand-written accessors below.
                _ => &[],
            }
        }

        /// Read a field of the record at `idx`.
        pub fn get_field(
            post: &PostEventsData,
            kind: PostEventTableKind,
            idx: usize,
            name: &str,
        ) -> Option<String> {
            match kind {
                $(
                    PostEventTableKind::$kind => {
                        let record: &$ty = post.$get.get(idx)?;
                        match name {
                            $( stringify!($name) => Some(record.$name.to_string()), )*
                            _ => None,
                        }
                    }
                )*
                _ => None,
            }
        }

        /// Parse `value` and assign it to the named field of the record at `idx`.
        pub fn set_field(
            post: &mut PostEventsData,
            kind: PostEventTableKind,
            idx: usize,
            name: &str,
            value: &str,
        ) -> Result<(), String> {
            match kind {
                $(
                    PostEventTableKind::$kind => {
                        let record: &mut $ty = post.$get.get_mut(idx)
                            .ok_or_else(|| format!("no {kind:?} record at index {idx}"))?;
                        match name {
                            $(
                                stringify!($name) => {
                                    record.$name = value.parse::<$t>().map_err(|_| {
                                        format!("{} expects a {} value, got \"{}\"", $label, stringify!($t), value)
                                    })?;
                                    Ok(())
                                }
                            )*
                            _ => Err(format!("unknown post-event field \"{name}\"")),
                        }
                    }
                )*
                _ => Err(format!("{kind:?} is not a Vec-backed post-event table")),
            }
        }
    };
}

define_post_event_fields! {
    WalkMilestones => walk_milestones : WalkMilestoneRecord {
        decal_ttl: u32 => "Decal TTL",
        footprint_group: u32 => "Footprint Group",
        mirror_byte: u32 => "Mirror Byte",
        decal_slot: u32 => "Decal Slot",
        x: u32 => "X",
        y: u32 => "Y",
    },
    WalkCompletions => walk_completions : WalkCompletionRecord {
        task_tag: u32 => "Task Tag",
        direction: u32 => "Direction",
        diagonal: u32 => "Diagonal",
        character_index: u32 => "Character Index",
        x: u32 => "X",
        y: u32 => "Y",
    },
}

// The two companion tables are arrays, not Vecs, so they get hand-written
// accessors (the macro above only handles Vec-backed collections).

/// Editable fields of the companion world-presence table.
pub fn presence_fields() -> &'static [(&'static str, &'static str)] {
    &[("presence", "In World")]
}

/// Editable fields of the dismissed-companion progression table.
pub fn dismissed_fields() -> &'static [(&'static str, &'static str)] {
    &[
        ("released", "Released"),
        ("companion_level", "Companion Level"),
        ("player_level", "Player Level"),
    ]
}

/// All editable fields of a post-event table kind.
pub fn table_fields(kind: PostEventTableKind) -> &'static [(&'static str, &'static str)] {
    match kind {
        PostEventTableKind::WalkMilestones | PostEventTableKind::WalkCompletions => fields(kind),
        PostEventTableKind::CompanionPresence => presence_fields(),
        PostEventTableKind::DismissedProgression => dismissed_fields(),
    }
}

/// Number of records in a post-event table.
pub fn table_row_count(post: &PostEventsData, kind: PostEventTableKind) -> usize {
    match kind {
        PostEventTableKind::WalkMilestones => post.walk_milestones.len(),
        PostEventTableKind::WalkCompletions => post.walk_completions.len(),
        PostEventTableKind::CompanionPresence => post.recruitable_companion_world_presence.len(),
        PostEventTableKind::DismissedProgression => post.dismissed_companion_progression.len(),
    }
}

/// Read a field of a post-event table record.
pub fn get_table_field(
    post: &PostEventsData,
    kind: PostEventTableKind,
    idx: usize,
    name: &str,
) -> Option<String> {
    match kind {
        PostEventTableKind::WalkMilestones | PostEventTableKind::WalkCompletions => {
            get_field(post, kind, idx, name)
        }
        PostEventTableKind::CompanionPresence => {
            let presence = post.recruitable_companion_world_presence.get(idx)?;
            match name {
                "presence" => Some(presence.to_string()),
                _ => None,
            }
        }
        PostEventTableKind::DismissedProgression => {
            let record: &DismissedCompanionProgression =
                post.dismissed_companion_progression.get(idx)?;
            match name {
                "released" => Some(record.released.to_string()),
                "companion_level" => Some(record.companion_level.to_string()),
                "player_level" => Some(record.player_level.to_string()),
                _ => None,
            }
        }
    }
}

/// Parse `value` and assign it to the named field of a post-event table record.
pub fn set_table_field(
    post: &mut PostEventsData,
    kind: PostEventTableKind,
    idx: usize,
    name: &str,
    value: &str,
) -> Result<(), String> {
    match kind {
        PostEventTableKind::WalkMilestones | PostEventTableKind::WalkCompletions => {
            set_field(post, kind, idx, name, value)
        }
        PostEventTableKind::CompanionPresence => {
            let presence = post
                .recruitable_companion_world_presence
                .get_mut(idx)
                .ok_or_else(|| format!("no companion presence slot at index {idx}"))?;
            match name {
                "presence" => {
                    *presence = value
                        .parse::<u32>()
                        .map_err(|_| format!("In World expects a u32 value, got \"{value}\""))?;
                    Ok(())
                }
                _ => Err(format!("unknown post-event field \"{name}\"")),
            }
        }
        PostEventTableKind::DismissedProgression => {
            let record = post
                .dismissed_companion_progression
                .get_mut(idx)
                .ok_or_else(|| format!("no dismissed companion slot at index {idx}"))?;
            let parsed = value
                .parse::<u8>()
                .map_err(|_| format!("{name} expects a u8 value, got \"{value}\""))?;
            match name {
                "released" => record.released = parsed,
                "companion_level" => record.companion_level = parsed,
                "player_level" => record.player_level = parsed,
                _ => return Err(format!("unknown post-event field \"{name}\"")),
            }
            Ok(())
        }
    }
}

/// A parsed `post:` history field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostHistoryField {
    /// `post:scalar:<field>` — a shake scalar.
    Scalar(String),
    /// `post:<Kind>:<index>:<field>` — a table record field.
    Table(PostEventTableKind, usize, String),
}

/// History field for a post-event edit.
pub fn history_field(kind: PostEventTableKind, idx: usize, field: &str) -> String {
    format!("post:{kind:?}:{idx}:{field}")
}

/// History field for a post-event scalar edit.
pub fn scalar_history_field(field: &str) -> String {
    format!("post:scalar:{field}")
}

/// Parse a `post:` history field back.
pub fn parse_history_field(field: &str) -> Option<PostHistoryField> {
    let rest = field.strip_prefix("post:")?;
    if let Some(scalar) = rest.strip_prefix("scalar:") {
        return Some(PostHistoryField::Scalar(scalar.to_string()));
    }
    let (kind, rest) = rest.split_once(':')?;
    let (idx, field) = rest.split_once(':')?;
    let kind = match kind {
        "WalkMilestones" => PostEventTableKind::WalkMilestones,
        "WalkCompletions" => PostEventTableKind::WalkCompletions,
        "CompanionPresence" => PostEventTableKind::CompanionPresence,
        "DismissedProgression" => PostEventTableKind::DismissedProgression,
        _ => return None,
    };
    Some(PostHistoryField::Table(
        kind,
        idx.parse().ok()?,
        field.to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post_events() -> PostEventsData {
        PostEventsData {
            shake_active: 1,
            shake_frames_remaining: 12,
            walk_milestones: vec![WalkMilestoneRecord {
                decal_ttl: 400,
                footprint_group: 2,
                mirror_byte: 1,
                decal_slot: 0,
                x: 10,
                y: 20,
            }],
            walk_completions: vec![WalkCompletionRecord {
                task_tag: 2000,
                direction: 3,
                diagonal: 1,
                character_index: 0,
                x: 5,
                y: 6,
            }],
            recruitable_companion_world_presence: [1; 8],
            dismissed_companion_progression: [DismissedCompanionProgression {
                released: 1,
                companion_level: 7,
                player_level: 9,
            }; 8],
        }
    }

    #[test]
    fn test_scalar_get_set_round_trip() {
        let mut post = post_events();
        assert_eq!(get_scalar(&post, "shake_active").unwrap(), "1");
        set_scalar(&mut post, "shake_frames_remaining", "30").unwrap();
        assert_eq!(post.shake_frames_remaining, 30);
        assert!(set_scalar(&mut post, "shake_active", "x").is_err());
        assert!(set_scalar(&mut post, "nope", "1").is_err());
    }

    #[test]
    fn test_table_get_set_round_trip_all_kinds() {
        let mut post = post_events();
        for kind in PostEventTableKind::all() {
            let count = table_row_count(&post, *kind);
            for (name, _) in table_fields(*kind) {
                let before = get_table_field(&post, *kind, 0, name).unwrap();
                set_table_field(&mut post, *kind, 0, name, "3").unwrap();
                assert_eq!(
                    get_table_field(&post, *kind, 0, name).unwrap(),
                    "3",
                    "{kind:?} {name}"
                );
                set_table_field(&mut post, *kind, 0, name, &before).unwrap();
            }
            assert!(set_table_field(&mut post, *kind, count, "x", "1").is_err());
        }
        // u8 fields reject out-of-range values.
        assert!(
            set_table_field(
                &mut post,
                PostEventTableKind::DismissedProgression,
                0,
                "released",
                "300"
            )
            .is_err()
        );
    }

    #[test]
    fn test_history_field_round_trip() {
        let f = history_field(PostEventTableKind::WalkMilestones, 2, "decal_ttl");
        assert_eq!(
            parse_history_field(&f),
            Some(PostHistoryField::Table(
                PostEventTableKind::WalkMilestones,
                2,
                "decal_ttl".into()
            ))
        );
        let s = scalar_history_field("shake_active");
        assert_eq!(
            parse_history_field(&s),
            Some(PostHistoryField::Scalar("shake_active".into()))
        );
        assert_eq!(parse_history_field("gold"), None);
    }
}
