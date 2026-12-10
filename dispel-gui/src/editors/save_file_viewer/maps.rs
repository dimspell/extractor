use iced::widget::{Column, Row, button, container, scrollable, text};
use iced::{Element, Fill};

use crate::editors::save_file_viewer::helpers::{label_row, labeled_input, section_header};
use crate::editors::save_file_viewer::inspector;
use crate::editors::save_file_viewer::map_fields::{self, TRAILER_FIELDS};
use crate::editors::save_file_viewer::message::{SaveFileViewerMessage, TableKey};
use crate::editors::save_file_viewer::state::{MapsTableKind, SaveFileViewerState};
use crate::message::Message;
use crate::message::MessageExt;
use crate::style;

/// Maps section: sidebar of map IDs + sub-nav to pick one entity table per map.
pub fn view<'a>(state: &'a SaveFileViewerState) -> Element<'a, Message> {
    let sf = match state.save_file.as_ref() {
        Some(sf) => sf,
        None => return container(text("No save file loaded")).into(),
    };

    if sf.maps.is_empty() {
        return container(text("No maps"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    }

    // ── Left sidebar: map ID buttons ─────────────────────────────────────
    let sidebar: Element<'a, Message> = {
        let mut col = iced::widget::Column::<Message>::new()
            .spacing(2)
            .padding(8)
            .width(120);
        for (i, map) in sf.maps.iter().enumerate() {
            let is_active = state.selected_map == Some(i);
            let label = state
                .map_name_lookup
                .get(&map.map_id)
                .map(|name| format!("[{}] {}", map.map_id, name))
                .unwrap_or_else(|| format!("Map {}", map.map_id));
            let mut btn = button(text(label).size(12));
            if is_active {
                btn = btn.style(style::selected_button);
            }
            col = col.push(
                btn.on_press(Message::save_file_viewer(SaveFileViewerMessage::SelectMap(
                    i,
                )))
                .padding([4, 8])
                .width(Fill),
            );
        }
        iced::widget::Scrollable::<Message>::new(col)
            .height(Fill)
            .into()
    };

    // ── Right panel: entity tables or map preview ─────────────────────────
    let main: Element<'a, Message> = if let Some(idx) = state.selected_map {
        let map = &sf.maps[idx];

        // Sub-navigation bar with Preview + entity type tabs
        let sub_nav: Element<'a, Message> = if state.show_preview {
            build_sub_nav_preview(map).into()
        } else {
            build_sub_nav(state, map).into()
        };

        if state.show_preview {
            // Show map preview canvas
            match &state.map_preview {
                Some(preview) => {
                    let preview_view =
                        crate::editors::save_file_viewer::map_preview::view_preview(preview);
                    let content = Column::<Message>::new()
                        .push(sub_nav)
                        .push(preview_view)
                        .spacing(8);
                    content.into()
                }
                None => {
                    let mut start_btn = button(text("Load Preview").size(13));
                    // Always render clickable; TogglePreview guards game_path
                    start_btn = start_btn.on_press(Message::save_file_viewer(
                        SaveFileViewerMessage::TogglePreview,
                    ));
                    let content = Column::<Message>::new()
                        .push(sub_nav)
                        .push(container(start_btn).width(Fill).height(Fill).padding(16))
                        .spacing(8);
                    content.into()
                }
            }
        } else if state.show_map_trailer {
            let content = Column::<Message>::new()
                .push(sub_nav)
                .push(trailer_view(state, idx))
                .spacing(8);
            content.into()
        } else {
            let kind = state.selected_entity_kind;
            // Render only the selected entity table
            let table = maps_table_element(state, idx, kind);

            // Table alone, or table + inspector aside in a pane grid (the
            // same layout as the standard spreadsheet editors).
            let body: Element<'a, Message> =
                if state.show_inspector && state.viewer_pane_state.is_some() {
                    maps_pane_grid_view(state, idx, kind)
                } else {
                    table
                };

            let content = Column::<Message>::new().push(sub_nav).push(body).spacing(8);
            content.into()
        }
    } else {
        container(text("Select a map from the sidebar"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into()
    };

    iced::widget::Row::<Message>::new()
        .push(sidebar)
        .push(main)
        .into()
}

/// Entity tables shown directly in the sub-nav.
const ENTITY_KINDS: [(MapsTableKind, &str); 4] = [
    (MapsTableKind::Monsters, "Monsters"),
    (MapsTableKind::Npcs, "NPCs"),
    (MapsTableKind::ExtraObjects, "Extra Objects"),
    (MapsTableKind::PendingPlacements, "Pending Drops"),
];

/// Ground-item category tabs grouped under the "Items on ground" tab.
const ITEM_KINDS: [(MapsTableKind, &str); 5] = [
    (MapsTableKind::Weapon, "Weapons"),
    (MapsTableKind::Heal, "Heals"),
    (MapsTableKind::Edit, "Edits"),
    (MapsTableKind::Misc, "Misc"),
    (MapsTableKind::Event, "Events"),
];

/// Whether `kind` is one of the ground-item category tabs.
fn is_item_kind(kind: MapsTableKind) -> bool {
    ITEM_KINDS.iter().any(|(k, _)| *k == kind)
}

/// Build the entity table element for the selected kind of a map (used both
/// standalone and as the Table pane of the inspector pane grid).
fn maps_table_element<'a>(
    state: &'a SaveFileViewerState,
    map_idx: usize,
    kind: MapsTableKind,
) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::build_table(
        state,
        TableKey::Map(map_idx, kind),
        crate::components::filter::FilterBarExtras::default(),
        iced::Fill,
    )
}

/// Table | Inspector pane grid for the selected map entity table, wired like
/// `view_spreadsheet`.
fn maps_pane_grid_view<'a>(
    state: &'a SaveFileViewerState,
    map_idx: usize,
    kind: MapsTableKind,
) -> Element<'a, Message> {
    crate::editors::save_file_viewer::helpers::table_inspector_pane_grid(
        state,
        move |s| maps_table_element(s, map_idx, kind),
        move |s| inspector::table_inspector(s, TableKey::Map(map_idx, kind)),
    )
}

/// Trailer tab body: the derived block size and pending drop count are shown
/// read-only (the codec validates `tail_size` against the actual payload on
/// save), while the three give-item offer fields are editable.
fn trailer_view<'a>(state: &'a SaveFileViewerState, map_idx: usize) -> Element<'a, Message> {
    let Some(map) = state.save_file.as_ref().and_then(|s| s.maps.get(map_idx)) else {
        return container(text("No map selected"))
            .width(Fill)
            .height(Fill)
            .padding(16)
            .into();
    };
    let trailer = &map.extra_objects_trailer;

    let mut body = Column::<Message>::new()
        .push(section_header("Ground-Item Trailer"))
        .push(label_row(
            "Block size (bytes)",
            trailer.tail_size.to_string(),
        ))
        .push(label_row(
            "Pending count",
            trailer.records.len().to_string(),
        ))
        .spacing(4)
        .padding(12);

    for (name, label) in TRAILER_FIELDS {
        let value = map_fields::get_trailer_field(map, name).unwrap_or_default();
        let field = name.to_string();
        body = body.push(labeled_input(*label, value, move |v| {
            Message::save_file_viewer(SaveFileViewerMessage::MapTrailerFieldChanged {
                field: field.clone(),
                value: v,
            })
        }));
    }

    scrollable(body).height(Fill).into()
}

/// Build the sub-navigation: a main tab row (entity tables, the
/// "Items on ground" group, Trailer, Preview) plus, while a ground-item
/// category is active, a second row with the category sub-menu.
fn build_sub_nav<'a>(
    state: &SaveFileViewerState,
    map: &dispel_core::references::save_file::MapSectionData,
) -> Column<'a, Message> {
    let mut nav = Row::new().spacing(4).padding(8);
    for (kind, base_label) in &ENTITY_KINDS {
        let is_active = !state.show_map_trailer && *kind == state.selected_entity_kind;
        let count = kind_count(map, *kind);
        let label = format!("{} ({})", base_label, count);
        let mut btn = button(text(label).size(12));
        if is_active {
            btn = btn.style(style::active_tab_button);
        } else {
            btn = btn.style(style::tab_button);
        }
        nav = nav.push(
            btn.on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectEntityKind(*kind),
            ))
            .padding([4, 8]),
        );
    }
    // "Items on ground" group tab: activates the current item category (or
    // Weapons when a non-item table is active).
    let items_active = !state.show_map_trailer && is_item_kind(state.selected_entity_kind);
    let group_target = if items_active {
        state.selected_entity_kind
    } else {
        MapsTableKind::Weapon
    };
    let item_total: usize = ITEM_KINDS.iter().map(|(k, _)| kind_count(map, *k)).sum();
    let mut group_btn = button(text(format!("Items on ground ({})", item_total)).size(12));
    if items_active {
        group_btn = group_btn.style(style::active_tab_button);
    } else {
        group_btn = group_btn.style(style::tab_button);
    }
    nav = nav.push(
        group_btn
            .on_press(Message::save_file_viewer(
                SaveFileViewerMessage::SelectEntityKind(group_target),
            ))
            .padding([4, 8]),
    );
    // Trailer tab (extra-objects trailer header of the selected map)
    let mut trailer_btn = button(text("Trailer").size(12));
    if state.show_map_trailer {
        trailer_btn = trailer_btn.style(style::active_tab_button);
    } else {
        trailer_btn = trailer_btn.style(style::tab_button);
    }
    nav = nav.push(
        trailer_btn
            .on_press(Message::save_file_viewer(
                SaveFileViewerMessage::ShowMapTrailer,
            ))
            .padding([4, 8]),
    );
    // Preview button (always visible; TogglePreview guards game_path)
    nav = nav.push(
        button(text("🗺 Map Preview").size(12))
            .on_press(Message::save_file_viewer(
                SaveFileViewerMessage::TogglePreview,
            ))
            .padding([4, 8]),
    );

    let mut col = Column::new().push(nav);
    // Sub-menu of the "Items on ground" group while one of its tabs is active.
    if items_active {
        let mut sub = Row::new().spacing(4).padding(iced::Padding {
            top: 0.0,
            right: 8.0,
            bottom: 8.0,
            left: 24.0,
        });
        for (kind, base_label) in &ITEM_KINDS {
            let is_active = *kind == state.selected_entity_kind;
            let count = kind_count(map, *kind);
            let label = format!("{} ({})", base_label, count);
            let mut btn = button(text(label).size(11));
            if is_active {
                btn = btn.style(style::active_tab_button);
            } else {
                btn = btn.style(style::tab_button);
            }
            sub = sub.push(
                btn.on_press(Message::save_file_viewer(
                    SaveFileViewerMessage::SelectEntityKind(*kind),
                ))
                .padding([2, 8]),
            );
        }
        col = col.push(sub);
    }
    col
}

/// Sub-nav bar shown when the map preview is active.
fn build_sub_nav_preview<'a>(
    map: &dispel_core::references::save_file::MapSectionData,
) -> Row<'a, Message> {
    let mut nav = Row::new().spacing(4).padding(8);
    let back_btn = button(text("← Back to Tables").size(12))
        .on_press(Message::save_file_viewer(
            SaveFileViewerMessage::TogglePreview,
        ))
        .padding([4, 8]);
    nav = nav.push(back_btn);

    // Also show entity + item counts as read-only labels
    for (kind, base_label) in ENTITY_KINDS.iter().chain(ITEM_KINDS.iter()) {
        let count = kind_count(map, *kind);
        let label = format!("{} ({})", base_label, count);
        nav = nav.push(container(text(label).size(11)).padding([4, 8]));
    }
    nav
}

/// Number of records for a given entity kind from the parsed map data.
fn kind_count(
    map: &dispel_core::references::save_file::MapSectionData,
    kind: MapsTableKind,
) -> usize {
    crate::editors::save_file_viewer::map_fields::row_count(map, kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_kinds_group_covers_exactly_the_ground_item_categories() {
        for kind in MapsTableKind::all() {
            let expected = matches!(
                kind,
                MapsTableKind::Weapon
                    | MapsTableKind::Heal
                    | MapsTableKind::Edit
                    | MapsTableKind::Misc
                    | MapsTableKind::Event
            );
            assert_eq!(is_item_kind(*kind), expected, "{kind:?}");
        }
        assert_eq!(ITEM_KINDS.len(), 5);
        assert_eq!(ENTITY_KINDS.len(), 4);
    }
}
