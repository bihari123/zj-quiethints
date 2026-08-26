use ansi_term::{ANSIString, ANSIStrings};
use ansi_term::{
    Color::{Fixed, RGB},
    Style,
};
use std::collections::BTreeSet;
use std::collections::HashMap;
use zellij_tile::prelude::actions::Action;
use zellij_tile::prelude::*;
use zellij_tile_utils::palette_match;

use crate::first_line::{to_char, KeyAction, KeyMode, KeyShortcut};
use crate::second_line::{system_clipboard_error, text_copied_hint};
use crate::{action_key, action_key_group, color_elements, MORE_MSG, TO_NORMAL};
use crate::{ColoredElements, LinePart};
use unicode_width::UnicodeWidthStr;

pub fn one_line_ui(
    help: &ModeInfo,
    tab_info: Option<&TabInfo>,
    max_len: usize,
    separator: &str,
    base_mode_is_locked: bool,
    text_copied_to_clipboard_destination: Option<CopyDestination>,
    clipboard_failure: bool,
) -> LinePart {
    if let Some(text_copied_to_clipboard_destination) = text_copied_to_clipboard_destination {
        return text_copied_hint(text_copied_to_clipboard_destination);
    }
    if clipboard_failure {
        return system_clipboard_error(&help.style.colors);
    }
    // zj-quiethints: walk the density ladder and use the first level that fits.
    // Full is the original ribbon look, so a wide terminal renders exactly as
    // before; narrower ones step down through compact styles rather than losing
    // whole sections. Minimal always fits because it sheds, so the loop is
    // guaranteed to produce something.
    let mut best: Option<LinePart> = None;
    for density in Density::ladder() {
        let candidate = render_at_density(
            help,
            tab_info,
            max_len,
            separator,
            base_mode_is_locked,
            density,
        );
        let fits = candidate.len <= max_len;
        let is_last = density == Density::Minimal;
        if fits || is_last {
            best = Some(candidate);
            break;
        }
    }
    best.unwrap_or_default()
}

// zj-quiethints: compose the whole line at one density.
fn render_at_density(
    help: &ModeInfo,
    tab_info: Option<&TabInfo>,
    max_len: usize,
    separator: &str,
    base_mode_is_locked: bool,
    density: Density,
) -> LinePart {
    let mut line_part_to_render = LinePart::default();
    let mut remaining = max_len;
    // At the last density level this is the final word on width, so a section
    // that still does not fit is dropped rather than allowed to overflow — an
    // over-long line wraps and corrupts the row below it. Above Minimal we let
    // it overflow, because the caller will simply try a denser level.
    let must_fit = density.may_shed();
    let mut append = |line_part: &LinePart, remaining: &mut usize| {
        if must_fit && line_part.len > *remaining {
            return;
        }
        line_part_to_render.append(line_part);
        *remaining = remaining.saturating_sub(line_part.len);
    };

    if let Some(mode_key_indicators) =
        render_mode_key_indicators(help, remaining, separator, base_mode_is_locked, density)
    {
        append(&mode_key_indicators, &mut remaining);
    }
    match help.mode {
        InputMode::Normal | InputMode::Locked => {
            if let Some(secondary_info) =
                render_secondary_info(help, tab_info, remaining, density)
            {
                append(&secondary_info, &mut remaining);
            }
        },
        _ => {
            if let Some(sep) = add_keygroup_separator(help, remaining) {
                append(&sep, &mut remaining);
            }
            if let Some(kb) = keybinds(help, remaining) {
                append(&kb, &mut remaining);
            }
        },
    }
    line_part_to_render
}

fn to_base_mode(base_mode: InputMode) -> Action {
    Action::SwitchToMode {
        input_mode: base_mode,
    }
}

fn base_mode_locked_mode_indicators(help: &ModeInfo) -> HashMap<InputMode, Vec<KeyShortcut>> {
    let locked_binds = &help.get_keybinds_for_mode(InputMode::Locked);
    let normal_binds = &help.get_keybinds_for_mode(InputMode::Normal);
    let pane_binds = &help.get_keybinds_for_mode(InputMode::Pane);
    let tab_binds = &help.get_keybinds_for_mode(InputMode::Tab);
    let resize_binds = &help.get_keybinds_for_mode(InputMode::Resize);
    let move_binds = &help.get_keybinds_for_mode(InputMode::Move);
    let scroll_binds = &help.get_keybinds_for_mode(InputMode::Scroll);
    let session_binds = &help.get_keybinds_for_mode(InputMode::Session);
    HashMap::from([
        (
            InputMode::Locked,
            vec![KeyShortcut::new(
                KeyMode::Unselected,
                KeyAction::Unlock,
                to_char(action_key(
                    locked_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Normal,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Pane,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Pane,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Tab,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Tab,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Resize,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Resize,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Move,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Move,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Search,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Scroll,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Session,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Session,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Quit,
                    to_char(action_key(normal_binds, &[Action::Quit])),
                ),
            ],
        ),
        (
            InputMode::Pane,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        pane_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Pane,
                    to_char(action_key(
                        pane_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Normal,
                        }],
                    )),
                ),
            ],
        ),
        (
            InputMode::Tab,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        tab_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Tab,
                    to_char(action_key(
                        tab_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Normal,
                        }],
                    )),
                ),
            ],
        ),
        (
            InputMode::Resize,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        resize_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Resize,
                    to_char(action_key(
                        resize_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Normal,
                        }],
                    )),
                ),
            ],
        ),
        (
            InputMode::Move,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        move_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Move,
                    to_char(action_key(
                        move_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Normal,
                        }],
                    )),
                ),
            ],
        ),
        (
            InputMode::Scroll,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        scroll_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Search,
                    to_char(action_key(
                        scroll_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Normal,
                        }],
                    )),
                ),
            ],
        ),
        (
            InputMode::Session,
            vec![
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Unlock,
                    to_char(action_key(
                        session_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Selected,
                    KeyAction::Session,
                    to_char(action_key(
                        session_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Normal,
                        }],
                    )),
                ),
            ],
        ),
    ])
}

fn base_mode_normal_mode_indicators(help: &ModeInfo) -> HashMap<InputMode, Vec<KeyShortcut>> {
    let locked_binds = &help.get_keybinds_for_mode(InputMode::Locked);
    let normal_binds = &help.get_keybinds_for_mode(InputMode::Normal);
    let pane_binds = &help.get_keybinds_for_mode(InputMode::Pane);
    let tab_binds = &help.get_keybinds_for_mode(InputMode::Tab);
    let resize_binds = &help.get_keybinds_for_mode(InputMode::Resize);
    let move_binds = &help.get_keybinds_for_mode(InputMode::Move);
    let scroll_binds = &help.get_keybinds_for_mode(InputMode::Scroll);
    let session_binds = &help.get_keybinds_for_mode(InputMode::Session);
    HashMap::from([
        (
            InputMode::Locked,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Lock,
                to_char(action_key(
                    locked_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Normal,
            vec![
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Lock,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Locked,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Pane,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Pane,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Tab,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Tab,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Resize,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Resize,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Move,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Move,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Search,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Scroll,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::Unselected,
                    KeyAction::Session,
                    to_char(action_key(
                        normal_binds,
                        &[Action::SwitchToMode {
                            input_mode: InputMode::Session,
                        }],
                    )),
                ),
                KeyShortcut::new(
                    KeyMode::UnselectedAlternate,
                    KeyAction::Quit,
                    to_char(action_key(normal_binds, &[Action::Quit])),
                ),
            ],
        ),
        (
            InputMode::Pane,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Pane,
                to_char(action_key(
                    pane_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Tab,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Tab,
                to_char(action_key(
                    tab_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Resize,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Resize,
                to_char(action_key(
                    resize_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Move,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Move,
                to_char(action_key(
                    move_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Scroll,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Search,
                to_char(action_key(
                    scroll_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
        (
            InputMode::Session,
            vec![KeyShortcut::new(
                KeyMode::Selected,
                KeyAction::Session,
                to_char(action_key(
                    session_binds,
                    &[Action::SwitchToMode {
                        input_mode: InputMode::Normal,
                    }],
                )),
            )],
        ),
    ])
}

fn render_mode_key_indicators(
    help: &ModeInfo,
    budget: usize,
    separator: &str,
    base_mode_is_locked: bool,
    density: Density,
) -> Option<LinePart> {
    let mut line_part_to_render = LinePart::default();
    let supports_arrow_fonts = !help.capabilities.arrow_fonts;
    let colored_elements = color_elements(help.style.colors, !supports_arrow_fonts);
    let default_keys = if base_mode_is_locked {
        base_mode_locked_mode_indicators(help)
    } else {
        base_mode_normal_mode_indicators(help)
    };
    match common_modifiers_in_all_modes(&default_keys) {
        Some(modifiers) => {
            if let Some(default_keys) = default_keys.get(&help.mode) {
                let keys_without_common_modifiers: Vec<KeyShortcut> = default_keys
                    .iter()
                    .map(|key_shortcut| {
                        let key = key_shortcut
                            .get_key()
                            .map(|k| k.strip_common_modifiers(&modifiers));
                        let mode = key_shortcut.get_mode();
                        let action = key_shortcut.get_action();
                        KeyShortcut::new(mode, action, key)
                    })
                    .collect();
                render_common_modifiers(
                    &colored_elements,
                    help,
                    &modifiers,
                    &mut line_part_to_render,
                    separator,
                );
                let list = mode_indicators_at_density(
                    &keys_without_common_modifiers,
                    help,
                    density,
                    budget.saturating_sub(line_part_to_render.len),
                );
                line_part_to_render.append(&list);
            }
        },
        None => {
            if let Some(default_keys) = default_keys.get(&help.mode) {
                let list = mode_indicators_at_density(
                    default_keys,
                    help,
                    density,
                    budget.saturating_sub(line_part_to_render.len),
                );
                line_part_to_render.append(&list);
            }
        },
    }
    // zj-quiethints: no cliff. The original returned None whenever the strip did
    // not fit, and because one_line_ui chains this with .map(..).and_then(..),
    // that blanked the ENTIRE bar rather than just this section. Density
    // selection in one_line_ui is what keeps us within budget now; this only
    // reports the width it used.
    Some(line_part_to_render)
}

// zj-quiethints: build the mode strip at a given density. Replaces the old
// full_/shortened_ pair, which hard-coded a two-step fallback.
fn mode_indicators_at_density(
    keys: &Vec<KeyShortcut>,
    help: &ModeInfo,
    density: Density,
    budget: usize,
) -> LinePart {
    let mut list = LinePart::default();
    for key in keys {
        // At Minimal the strip sheds from the tail like the secondary row does.
        // Without this a very narrow terminal blows the budget no matter which
        // density is chosen, because the strip alone is wider than the screen.
        if density.may_shed() && list.len >= budget {
            break;
        }
        let is_selected = key.is_selected();
        let keyvec = key
            .key
            .as_ref()
            .map(|k| vec![k.clone()])
            .unwrap_or_else(|| vec![]);
        let shortcut = if density.mode_strip_keys_only() {
            add_shortcut_key_only_compact(&keyvec, is_selected)
        } else if density.uses_ribbons() {
            add_shortcut_with_inline_key(help, &key.full_text(), keyvec, is_selected)
        } else if density.short_labels() {
            // KeyShortcut::short_text gives "Pa"/"Ta"/"Re" — two chars instead of
            // PANE/TAB/RESIZE, still readable next to the mnemonic key.
            add_shortcut_compact(&key.short_text(), &keyvec, is_selected)
        } else {
            add_shortcut_compact(&key.full_text(), &keyvec, is_selected)
        };
        if density.may_shed() && list.len + shortcut.len > budget {
            break;
        }
        list.append(&shortcut);
    }
    list
}

fn common_modifiers_in_all_modes(
    key_shortcuts: &HashMap<InputMode, Vec<KeyShortcut>>,
) -> Option<Vec<KeyModifier>> {
    // zj-quiethints: skip unbound entries instead of bailing out.
    //
    // The original returned None the moment ANY shortcut in ANY mode had no key
    // bound. That disabled modifier factoring for the whole bar, so every key
    // rendered as " Ctrl g" (7 cols) rather than a single "Ctrl + " prefix plus
    // " g" (2 cols) each — about 28 wasted columns on a 7-entry strip.
    //
    // It was easy to trigger: the Normal strip lists a Quit shortcut, so simply
    // not binding Quit (e.g. moving it into session mode) silently made the
    // entire bar far wider than it needed to be.
    let mut common: Option<BTreeSet<KeyModifier>> = None;
    for (_mode, shortcuts) in key_shortcuts {
        for shortcut in shortcuts {
            let Some(key) = shortcut.get_key() else {
                continue;
            };
            common = Some(match common {
                None => key.key_modifiers.clone(),
                Some(acc) => acc.intersection(&key.key_modifiers).cloned().collect(),
            });
        }
    }
    let common = common?;
    if common.is_empty() {
        return None;
    }
    Some(common.into_iter().collect())
}
fn render_common_modifiers(
    palette: &ColoredElements,
    mode_info: &ModeInfo,
    common_modifiers: &Vec<KeyModifier>,
    line_part_to_render: &mut LinePart,
    separator: &str,
) {
    let prefix_text = if mode_info.capabilities.arrow_fonts {
        // Add extra space in simplified ui
        format!(
            " {} + ",
            common_modifiers
                .iter()
                .map(|m| m.to_string())
                .collect::<Vec<_>>()
                .join("-")
        )
    } else {
        format!(
            " {} +",
            common_modifiers
                .iter()
                .map(|m| m.to_string())
                .collect::<Vec<_>>()
                .join("-")
        )
    };

    let suffix_separator = palette.superkey_suffix_separator.paint(separator);
    line_part_to_render.part = format!(
        "{}{}{}",
        line_part_to_render.part,
        serialize_text(&Text::new(&prefix_text).opaque()),
        suffix_separator
    );
    line_part_to_render.len += prefix_text.chars().count() + separator.chars().count();
}

fn render_secondary_info(
    help: &ModeInfo,
    tab_info: Option<&TabInfo>,
    max_len: usize,
    density: Density,
) -> Option<LinePart> {
    let mut secondary_info = LinePart::default();
    let supports_arrow_fonts = !help.capabilities.arrow_fonts;
    let colored_elements = color_elements(help.style.colors, !supports_arrow_fonts);
    let secondary_keybinds = secondary_keybinds(&help, tab_info, max_len, density);
    secondary_info.append(&secondary_keybinds);
    let remaining_space = max_len.saturating_sub(secondary_info.len).saturating_sub(1); // 1 for the end padding of the line
    let mut padding = String::new();
    let mut padding_len = 0;
    for _ in 0..remaining_space {
        padding.push_str(&ANSIStrings(&[colored_elements.superkey_prefix.paint(" ")]).to_string());
        padding_len += 1;
    }
    secondary_info.part = format!("{}{}", padding, secondary_info.part);
    secondary_info.len += padding_len;
    // zj-quiethints: no cliff — at Minimal density secondary_keybinds() has
    // already shed items to fit, so returning None here would throw away a line
    // that is known to be within budget.
    Some(secondary_info)
}

fn should_show_focus_and_resize_shortcuts(tab_info: Option<&TabInfo>) -> bool {
    let Some(tab_info) = tab_info else {
        return false;
    };
    let are_floating_panes_visible = tab_info.are_floating_panes_visible;
    if are_floating_panes_visible {
        tab_info.selectable_floating_panes_count > 1
    } else {
        tab_info.selectable_tiled_panes_count > 1
    }
}

fn secondary_keybinds(
    help: &ModeInfo,
    tab_info: Option<&TabInfo>,
    max_len: usize,
    density: Density,
) -> LinePart {
    let mut secondary_info = LinePart::default();
    let binds = &help.get_mode_keybinds();
    let should_show_focus_and_resize_shortcuts = should_show_focus_and_resize_shortcuts(tab_info);
    // New Pane
    let new_pane_action_key = action_key(
        binds,
        &[Action::NewPane {
            direction: None,
            pane_name: None,
            start_suppressed: false,
        }],
    );
    let mut new_pane_key_to_display = new_pane_action_key
        .iter()
        .find(|k| k.is_key_with_alt_modifier(BareKey::Char('n')))
        .or_else(|| new_pane_action_key.iter().next());
    let new_pane_key_to_display =
        if let Some(new_pane_key_to_display) = new_pane_key_to_display.take() {
            vec![new_pane_key_to_display.clone()]
        } else {
            vec![]
        };

    // Resize
    let resize_increase_action_key = action_key(
        binds,
        &[Action::Resize {
            resize: Resize::Increase,
            direction: None,
        }],
    );
    let resize_increase_key = resize_increase_action_key
        .iter()
        .find(|k| k.bare_key == BareKey::Char('+'))
        .or_else(|| resize_increase_action_key.iter().next());
    let resize_decrease_action_key = action_key(
        binds,
        &[Action::Resize {
            resize: Resize::Decrease,
            direction: None,
        }],
    );
    let resize_decrease_key = resize_decrease_action_key
        .iter()
        .find(|k| k.bare_key == BareKey::Char('-'))
        .or_else(|| resize_increase_action_key.iter().next());
    let mut resize_shortcuts = vec![];
    if let Some(resize_increase_key) = resize_increase_key {
        resize_shortcuts.push(resize_increase_key.clone());
    }
    if let Some(resize_decrease_key) = resize_decrease_key {
        resize_shortcuts.push(resize_decrease_key.clone());
    }

    // Move focus
    let mut move_focus_shortcuts: Vec<KeyWithModifier> = vec![];

    // Left
    let move_focus_left_action_key = action_key(
        binds,
        &[Action::MoveFocusOrTab {
            direction: Direction::Left,
        }],
    );
    let move_focus_left_key = move_focus_left_action_key
        .iter()
        .find(|k| k.bare_key == BareKey::Left)
        .or_else(|| move_focus_left_action_key.iter().next());
    if let Some(move_focus_left_key) = move_focus_left_key {
        move_focus_shortcuts.push(move_focus_left_key.clone());
    }
    // Down
    let move_focus_left_action_key = action_key(
        binds,
        &[Action::MoveFocus {
            direction: Direction::Down,
        }],
    );
    let move_focus_left_key = move_focus_left_action_key
        .iter()
        .find(|k| k.bare_key == BareKey::Down)
        .or_else(|| move_focus_left_action_key.iter().next());
    if let Some(move_focus_left_key) = move_focus_left_key {
        move_focus_shortcuts.push(move_focus_left_key.clone());
    }
    // Up
    let move_focus_left_action_key = action_key(
        binds,
        &[Action::MoveFocus {
            direction: Direction::Up,
        }],
    );
    let move_focus_left_key = move_focus_left_action_key
        .iter()
        .find(|k| k.bare_key == BareKey::Up)
        .or_else(|| move_focus_left_action_key.iter().next());
    if let Some(move_focus_left_key) = move_focus_left_key {
        move_focus_shortcuts.push(move_focus_left_key.clone());
    }
    // Right
    let move_focus_left_action_key = action_key(
        binds,
        &[Action::MoveFocusOrTab {
            direction: Direction::Right,
        }],
    );
    let move_focus_left_key = move_focus_left_action_key
        .iter()
        .find(|k| k.bare_key == BareKey::Right)
        .or_else(|| move_focus_left_action_key.iter().next());
    if let Some(move_focus_left_key) = move_focus_left_key {
        move_focus_shortcuts.push(move_focus_left_key.clone());
    }

    let toggle_floating_action_key = action_key(binds, &[Action::ToggleFloatingPanes]);
    let mut toggle_floating_action_key = toggle_floating_action_key
        .iter()
        .find(|k| k.is_key_with_alt_modifier(BareKey::Char('f')))
        .or_else(|| toggle_floating_action_key.iter().next());
    let toggle_floating_key_to_display =
        if let Some(toggle_floating_key_to_display) = toggle_floating_action_key.take() {
            vec![toggle_floating_key_to_display.clone()]
        } else {
            vec![]
        };
    let are_floating_panes_visible = tab_info
        .map(|t| t.are_floating_panes_visible)
        .unwrap_or(false);

    // zj-quiethints: surface the zj-pomodoro toggle alongside the other
    // Alt-prefixed shortcuts. Empty vec when there is no MessagePlugin bind (or
    // more than one), in which case nothing is rendered for it.
    let pomodoro_key_to_display = sole_keybind_pipe_key(binds);

    // zj-quiethints: one ordered list, rendered once. The original had two large
    // near-duplicate branches (common-modifier vs not) each hard-coding the item
    // order inline, which made both priority ordering and shedding impossible.
    //
    // ORDER IS PRIORITY: at Minimal density items are dropped from the tail, so
    // whatever matters least belongs last.
    let mut items: Vec<(&str, &str, Vec<KeyWithModifier>, bool)> = vec![
        ("New Pane", "New", new_pane_key_to_display.clone(), false),
    ];
    if should_show_focus_and_resize_shortcuts {
        items.push(("Change Focus", "Focus", move_focus_shortcuts.clone(), false));
    }
    items.push((
        "Floating",
        "Float",
        toggle_floating_key_to_display.clone(),
        are_floating_panes_visible,
    ));
    items.push(("Pomodoro", "Pomo", pomodoro_key_to_display.clone(), false));
    if should_show_focus_and_resize_shortcuts {
        items.push(("Resize", "Size", resize_shortcuts.clone(), false));
    }

    let common_modifiers = get_common_modifiers(
        items
            .iter()
            .map(|(_, _, keys, _)| keys)
            .flatten()
            .collect(),
    );
    let no_common_modifier = common_modifiers.is_empty();

    if !no_common_modifier {
        // Factor the shared "Alt + " out to the front, once.
        secondary_info.append(&text_as_line_part_with_emphasis(
            format!(
                "{} + ",
                common_modifiers
                    .iter()
                    .map(|m| m.to_string())
                    .collect::<Vec<_>>()
                    .join("-")
            ),
            0,
        ));
    }

    for (long, short, keys, selected) in items.into_iter() {
        let keys: Vec<KeyWithModifier> = if no_common_modifier {
            keys
        } else {
            keys.iter()
                .map(|k| k.strip_common_modifiers(&common_modifiers))
                .collect()
        };
        let label = if density.short_labels() { short } else { long };
        let shortcut = if density.uses_ribbons() {
            if no_common_modifier {
                add_shortcut(help, label, &keys, selected, Some(0))
            } else {
                add_shortcut_with_inline_key(help, label, keys, selected)
            }
        } else {
            add_shortcut_compact(label, &keys, selected)
        };
        // Shed from the tail rather than letting the caller drop the whole row.
        if density.may_shed()
            && secondary_info.len + shortcut.len + MORE_MSG.chars().count() > max_len
        {
            secondary_info.append(&text_as_line_part_with_emphasis(
                MORE_MSG.to_owned(),
                0,
            ));
            break;
        }
        secondary_info.append(&shortcut);
    }
    secondary_info
}

fn text_as_line_part_with_emphasis(text: String, emphases_index: usize) -> LinePart {
    let part = serialize_text(&Text::new(&text).color_range(emphases_index, ..).opaque());
    LinePart {
        part,
        len: text.width(),
    }
}

fn keybinds(help: &ModeInfo, max_width: usize) -> Option<LinePart> {
    let full_shortcut_list = full_shortcut_list(help);
    if full_shortcut_list.len <= max_width {
        return Some(full_shortcut_list);
    }
    let shortened_shortcut_list = shortened_shortcut_list(help);
    if shortened_shortcut_list.len <= max_width {
        return Some(shortened_shortcut_list);
    }
    Some(best_effort_shortcut_list(help, max_width))
}

fn add_shortcut(
    help: &ModeInfo,
    text: &str,
    keys: &Vec<KeyWithModifier>,
    selected: bool,
    key_color_index: Option<usize>,
) -> LinePart {
    let mut ret = LinePart::default();
    if keys.is_empty() {
        return ret;
    }

    ret.append(&style_key_with_modifier(&keys, key_color_index)); // TODO: alternate
                                                                  //
    let ribbon = if selected {
        serialize_ribbon(&Text::new(format!("{}", text)).selected())
    } else {
        serialize_ribbon(&Text::new(format!("{}", text)))
    };
    ret.part = format!("{}{}", ret.part, ribbon);
    let supports_arrow_fonts = !help.capabilities.arrow_fonts;
    ret.len += if supports_arrow_fonts {
        text.width() + 4 // padding and arrow fonts
    } else {
        text.width() + 2 // padding
    };
    ret
}

fn add_shortcut_with_inline_key(
    help: &ModeInfo,
    text: &str,
    key: Vec<KeyWithModifier>,
    is_selected: bool,
) -> LinePart {
    let capabilities = help.capabilities;

    let mut ret = LinePart::default();
    if key.is_empty() {
        return ret;
    }

    let key_separator = match key
        .iter()
        .map(|k| k.to_string())
        .collect::<Vec<_>>()
        .join("")
        .as_str()
    {
        "HJKL" => "",
        "hjkl" => "",
        "←↓↑→" => "",
        "←→" => "",
        "↓↑" => "",
        "[]" => "",
        "+-" => "",
        _ => "|",
    };

    let key_string = format!(
        "{}",
        key.iter()
            .map(|k| k.to_string())
            .collect::<Vec<_>>()
            .join(key_separator)
    );

    let ribbon = if is_selected {
        serialize_ribbon(
            &Text::new(format!("<{}> {}", key_string, text))
                .color_range(0, 1..key_string.width() + 1)
                .selected(),
        )
    } else {
        serialize_ribbon(
            &Text::new(format!("<{}> {}", key_string, text))
                .color_range(0, 1..key_string.width() + 1),
        )
    };
    ret.part = ribbon;
    let supports_arrow_fonts = !capabilities.arrow_fonts;
    ret.len += if supports_arrow_fonts {
        text.width() + key_string.width() + 7 // padding, group boundaries and arrow fonts
    } else {
        text.width() + key_string.width() + 5 // padding and group boundaries
    };

    ret
}

// zj-quiethints: ── compact renderers ──────────────────────────────────────
//
// The ribbon renderers charge a lot for decoration: add_shortcut_with_inline_key
// costs `text + key + 7` and add_shortcut_with_key_only `key + 4`, all of it
// arrow glyphs and ribbon padding. On a 12-item Normal-mode bar that is ~84
// columns of chrome — wider than an 80-column terminal — which is why the hints
// were being dropped entirely rather than merely looking cramped.
//
// These render the same information with a plain space separator and no ribbon:
// `key + text + 2` and `key + 1`. The key still gets its colour range so it
// stays visually distinct from the label.

fn compact_key_string(keys: &[KeyWithModifier]) -> String {
    keys.iter()
        .map(|k| k.to_string())
        .collect::<Vec<_>>()
        .join("|")
}

/// ` <key> <label>` — costs key + label + 2.
fn add_shortcut_compact(text: &str, keys: &[KeyWithModifier], is_selected: bool) -> LinePart {
    if keys.is_empty() {
        return LinePart::default();
    }
    let key_string = compact_key_string(keys);
    let content = format!(" {} {}", key_string, text);
    let styled = Text::new(&content).color_range(0, 1..key_string.width() + 1);
    let styled = if is_selected { styled.selected() } else { styled };
    LinePart {
        part: serialize_text(&styled),
        len: content.width(),
    }
}

/// ` <key>` — costs key + 1. Used for the mode strip at narrow widths, where the
/// keys are mnemonic (Ctrl p -> PANE) and the words are the redundant part.
fn add_shortcut_key_only_compact(keys: &[KeyWithModifier], is_selected: bool) -> LinePart {
    if keys.is_empty() {
        return LinePart::default();
    }
    let key_string = compact_key_string(keys);
    let content = format!(" {}", key_string);
    let styled = Text::new(&content).color_range(0, ..);
    let styled = if is_selected { styled.selected() } else { styled };
    LinePart {
        part: serialize_text(&styled),
        len: content.width(),
    }
}

/// How densely to draw the bar. `one_line_ui` walks these in order and uses the
/// first that fits, so L0 keeps the original ribbon appearance whenever the
/// terminal is wide enough for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    /// Ribbons, full labels — the original look.
    Full,
    /// Compact, full labels.
    Compact,
    /// Compact, short labels in the secondary row.
    CompactShort,
    /// Mode strip collapses to keys only; secondary row compact + short.
    KeysOnly,
    /// As KeysOnly, but the secondary row sheds items and marks with MORE_MSG.
    Minimal,
}

impl Density {
    fn ladder() -> [Density; 5] {
        [
            Density::Full,
            Density::Compact,
            Density::CompactShort,
            Density::KeysOnly,
            Density::Minimal,
        ]
    }
    fn uses_ribbons(self) -> bool {
        self == Density::Full
    }
    fn short_labels(self) -> bool {
        !matches!(self, Density::Full | Density::Compact)
    }
    fn mode_strip_keys_only(self) -> bool {
        matches!(self, Density::KeysOnly | Density::Minimal)
    }
    fn may_shed(self) -> bool {
        self == Density::Minimal
    }
}

fn add_keygroup_separator(help: &ModeInfo, max_len: usize) -> Option<LinePart> {
    let supports_arrow_fonts = !help.capabilities.arrow_fonts;
    let separator = if supports_arrow_fonts {
        crate::ARROW_SEPARATOR
    } else {
        " "
    };
    let palette = help.style.colors;

    let mut ret = LinePart::default();

    let separator_color = palette_match!(palette.text_unselected.emphasis_0);
    let bg_color = palette_match!(palette.ribbon_selected.base);
    let mut bits: Vec<ANSIString> = vec![];
    let mode_help_text = match help.mode {
        InputMode::RenamePane => Some("RENAMING PANE"),
        InputMode::RenameTab => Some("RENAMING TAB"),
        InputMode::EnterSearch => Some("ENTERING SEARCH TERM"),
        InputMode::Search => Some("SEARCHING"),
        _ => None,
    };
    if let Some(mode_help_text) = mode_help_text {
        bits.push(
            Style::new()
                .fg(separator_color)
                .on(bg_color)
                .bold()
                .paint(format!(" {} ", mode_help_text)),
        );
        ret.len += mode_help_text.width() + 2; // 2 => padding
    }
    bits.push(
        Style::new()
            .fg(bg_color)
            .on(separator_color)
            .bold()
            .paint(format!("{}", separator)),
    );
    bits.push(
        Style::new()
            .fg(separator_color)
            .on(separator_color)
            .bold()
            .paint(format!(" ")),
    );
    bits.push(
        Style::new()
            .fg(separator_color)
            .on(bg_color)
            .bold()
            .paint(format!("{}", separator)),
    );
    ret.part = format!("{}{}", ret.part, ANSIStrings(&bits));
    ret.len += 3; // padding and arrow fonts

    if ret.len <= max_len {
        Some(ret)
    } else {
        None
    }
}

fn full_shortcut_list(help: &ModeInfo) -> LinePart {
    match help.mode {
        InputMode::Normal => LinePart::default(),
        InputMode::Locked => LinePart::default(),
        _ => full_shortcut_list_nonstandard_mode(help),
    }
}

fn full_shortcut_list_nonstandard_mode(help: &ModeInfo) -> LinePart {
    let mut line_part = LinePart::default();
    let keys_and_hints = get_keys_and_hints(help);

    for (long, _short, keys) in keys_and_hints.into_iter() {
        line_part.append(&add_shortcut(help, &long, &keys.to_vec(), false, Some(2)));
    }
    line_part
}

#[rustfmt::skip]
fn get_keys_and_hints(mi: &ModeInfo) -> Vec<(String, String, Vec<KeyWithModifier>)> {
    use Action as A;
    use InputMode as IM;
    use Direction as Dir;
    use actions::SearchDirection as SDir;
    use actions::SearchOption as SOpt;

    let mut old_keymap = mi.get_mode_keybinds();
    let s = |string: &str| string.to_string();

    // Find a keybinding to get back to "Normal" input mode. In this case we prefer '\n' over other
    // choices. Do it here before we dedupe the keymap below!
    let base_mode = mi.base_mode;
    let to_basemode_keys = base_mode.map(|b| action_key(&old_keymap, &[to_base_mode(b)])).unwrap_or_else(|| action_key(&old_keymap, &[TO_NORMAL]));
    let to_basemode_key = if to_basemode_keys.contains(&KeyWithModifier::new(BareKey::Enter)) {
        vec![KeyWithModifier::new(BareKey::Enter)]
    } else {
        // Yield `vec![key]` if `to_normal_keys` has at least one key, or an empty vec otherwise.
        to_basemode_keys.into_iter().take(1).collect()
    };

    // Sort and deduplicate the keybindings first. We sort after the `Key`s, and deduplicate by
    // their `Action` vectors. An unstable sort is fine here because if the user maps anything to
    // the same key again, anything will happen...
    old_keymap.sort_unstable_by(|(keya, _), (keyb, _)| keya.partial_cmp(keyb).unwrap());

    let mut known_actions: Vec<Vec<Action>> = vec![];
    let mut km = vec![];
    for (key, acvec) in old_keymap {
        if known_actions.contains(&acvec) {
            // This action is known already
            continue;
        } else {
            known_actions.push(acvec.to_vec());
            km.push((key, acvec));
        }
    }

    if mi.mode == IM::Pane { vec![
        (s("New"), s("New"), single_action_key(&km, &[A::NewPane{direction: None, pane_name: None, start_suppressed: false}, TO_NORMAL])),
        (s("Change Focus"), s("Move"),
            action_key_group(&km, &[&[A::MoveFocus{direction: Dir::Left}], &[A::MoveFocus{direction: Dir::Down}],
                &[A::MoveFocus{direction: Dir::Up}], &[A::MoveFocus{direction: Dir::Right}]])),
        (s("Close"), s("Close"), single_action_key(&km, &[A::CloseFocus, TO_NORMAL])),
        (s("Rename"), s("Rename"),
            single_action_key(&km, &[A::SwitchToMode{input_mode: IM::RenamePane}, A::PaneNameInput{input: vec![0]}])),
        (s("Toggle Fullscreen"), s("Fullscreen"), single_action_key(&km, &[A::ToggleFocusFullscreen, TO_NORMAL])),
        (s("Toggle Floating"), s("Floating"),
            single_action_key(&km, &[A::ToggleFloatingPanes, TO_NORMAL])),
        (s("Toggle Embed"), s("Embed"), single_action_key(&km, &[A::TogglePaneEmbedOrFloating, TO_NORMAL])),
        (s("Split Right"), s("Right"), single_action_key(&km, &[A::NewPane{direction: Some(Direction::Right), pane_name: None, start_suppressed: false}, TO_NORMAL])),
        (s("Split Down"), s("Down"), single_action_key(&km, &[A::NewPane{direction: Some(Direction::Down), pane_name: None, start_suppressed: false}, TO_NORMAL])),
        (s("Stack"), s("Stack"), single_action_key(&km, &[A::NewStackedPane{command: None, pane_name: None, near_current_pane: false, tab_id: None}, TO_NORMAL])),
        (s("Select pane"), s("Select"), to_basemode_key),
    ]} else if mi.mode == IM::Tab {
        // With the default bindings, "Move focus" for tabs is tricky: It binds all the arrow keys
        // to moving tabs focus (left/up go left, right/down go right). Since we sort the keys
        // above and then dedpulicate based on the actions, we will end up with LeftArrow for
        // "left" and DownArrow for "right". What we really expect is to see LeftArrow and
        // RightArrow.
        // FIXME: So for lack of a better idea we just check this case manually here.
        let old_keymap = mi.get_mode_keybinds();
        let focus_keys_full: Vec<KeyWithModifier> = action_key_group(&old_keymap,
            &[&[A::GoToPreviousTab], &[A::GoToNextTab]]);
        let focus_keys = if focus_keys_full.contains(&KeyWithModifier::new(BareKey::Left))
            && focus_keys_full.contains(&KeyWithModifier::new(BareKey::Right)) {
            vec![KeyWithModifier::new(BareKey::Left), KeyWithModifier::new(BareKey::Right)]
        } else {
            action_key_group(&km, &[&[A::GoToPreviousTab], &[A::GoToNextTab]])
        };

        vec![
        (s("New"), s("New"), single_action_key(&km, &[A::NewTab{
            tiled_layout: None,
            floating_layouts: vec![],
            swap_tiled_layouts: None,
            swap_floating_layouts: None,
            tab_name: None,
            should_change_focus_to_new_tab: true,
            cwd: None,
            initial_panes: None,
            first_pane_unblock_condition: None,
        }, TO_NORMAL])),
        (s("Change focus"), s("Move"), focus_keys),
        (s("Close"), s("Close"), single_action_key(&km, &[A::CloseTab, TO_NORMAL])),
        (s("Rename"), s("Rename"),
            single_action_key(&km, &[A::SwitchToMode{input_mode: IM::RenameTab}, A::TabNameInput{input: vec![0]}])),
        (s("Sync"), s("Sync"), single_action_key(&km, &[A::ToggleActiveSyncTab, TO_NORMAL])),
        (s("Break pane to new tab"), s("Break out"), single_action_key(&km, &[A::BreakPane, TO_NORMAL])),
        (s("Break pane left/right"), s("Break"), action_key_group(&km, &[
            &[Action::BreakPaneLeft, TO_NORMAL],
            &[Action::BreakPaneRight, TO_NORMAL],
        ])),
        (s("Toggle"), s("Toggle"), single_action_key(&km, &[A::ToggleTab])),
        (s("Select pane"), s("Select"), to_basemode_key),
    ]} else if mi.mode == IM::Resize { vec![
        (s("Increase/Decrease size"), s("Increase/Decrease"),
            action_key_group(&km, &[
                &[A::Resize{resize: Resize::Increase, direction: None}],
                &[A::Resize{resize: Resize::Decrease, direction: None}]
            ])),
        (s("Increase to"), s("Increase"), action_key_group(&km, &[
            &[A::Resize{resize: Resize::Increase, direction: Some(Dir::Left)}],
            &[A::Resize{resize: Resize::Increase, direction: Some(Dir::Down)}],
            &[A::Resize{resize: Resize::Increase, direction: Some(Dir::Up)}],
            &[A::Resize{resize: Resize::Increase, direction: Some(Dir::Right)}]
            ])),
        (s("Decrease from"), s("Decrease"), action_key_group(&km, &[
            &[A::Resize{resize: Resize::Decrease, direction: Some(Dir::Left)}],
            &[A::Resize{resize: Resize::Decrease, direction: Some(Dir::Down)}],
            &[A::Resize{resize: Resize::Decrease, direction: Some(Dir::Up)}],
            &[A::Resize{resize: Resize::Decrease, direction: Some(Dir::Right)}]
            ])),
        (s("Select pane"), s("Select"), to_basemode_key),
    ]} else if mi.mode == IM::Move { vec![
        (s("Switch Location"), s("Move"), action_key_group(&km, &[
            &[Action::MovePane{direction: Some(Dir::Left)}], &[Action::MovePane{direction: Some(Dir::Down)}],
            &[Action::MovePane{direction: Some(Dir::Up)}], &[Action::MovePane{direction: Some(Dir::Right)}]])),
        (s("When done"), s("Back"), to_basemode_key),
    ]} else if mi.mode == IM::Scroll { vec![
        (s("Enter search term"), s("Search"),
            action_key(&km, &[A::SwitchToMode{input_mode: IM::EnterSearch}, A::SearchInput{input: vec![0]}])),
        (s("Scroll"), s("Scroll"),
            action_key_group(&km, &[&[Action::ScrollDown], &[Action::ScrollUp]])),
        (s("Scroll page"), s("Scroll"),
            action_key_group(&km, &[&[Action::PageScrollDown], &[Action::PageScrollUp]])),
        (s("Scroll half page"), s("Scroll"),
            action_key_group(&km, &[&[Action::HalfPageScrollDown], &[Action::HalfPageScrollUp]])),
        (s("Edit scrollback in default editor"), s("Edit"),
            single_action_key(&km, &[Action::EditScrollback { ansi: false }, TO_NORMAL])),
        (s("Select pane"), s("Select"), to_basemode_key),
    ]} else if mi.mode == IM::EnterSearch { vec![
        (s("When done"), s("Done"), action_key(&km, &[A::SwitchToMode{input_mode: IM::Search}])),
        (s("Cancel"), s("Cancel"),
            action_key(&km, &[A::SearchInput{input: vec![27]}, A::SwitchToMode{input_mode: IM::Scroll}])),
    ]} else if mi.mode == IM::Search { vec![
        (s("Enter Search term"), s("Search"),
            action_key(&km, &[A::SwitchToMode{input_mode: IM::EnterSearch}, A::SearchInput{input: vec![0]}])),
        (s("Scroll"), s("Scroll"),
            action_key_group(&km, &[&[Action::ScrollDown], &[Action::ScrollUp]])),
        (s("Scroll page"), s("Scroll"),
            action_key_group(&km, &[&[Action::PageScrollDown], &[Action::PageScrollUp]])),
        (s("Scroll half page"), s("Scroll"),
            action_key_group(&km, &[&[Action::HalfPageScrollDown], &[Action::HalfPageScrollUp]])),
        (s("Search down"), s("Down"), action_key(&km, &[A::Search{direction: SDir::Down}])),
        (s("Search up"), s("Up"), action_key(&km, &[A::Search{direction: SDir::Up}])),
        (s("Case sensitive"), s("Case"),
            action_key(&km, &[A::SearchToggleOption{option: SOpt::CaseSensitivity}])),
        (s("Wrap"), s("Wrap"),
            action_key(&km, &[A::SearchToggleOption{option: SOpt::Wrap}])),
        (s("Whole words"), s("Whole"),
            action_key(&km, &[A::SearchToggleOption{option: SOpt::WholeWord}])),
    ]} else if mi.mode == IM::Session { vec![
        (s("Detach"), s("Detach"), action_key(&km, &[Action::Detach])),
        (s("Quit"), s("Quit"), action_key(&km, &[Action::Quit])),
        (s("Session Manager"), s("Manager"), session_manager_key(&km)),
        (s("Share"), s("Share"), share_key(&km)),
        (s("Configure"), s("Config"), configuration_key(&km)),
        (s("Layout Manager"), s("Layouts"), layout_manager_key(&km)),
        (s("Plugin Manager"), s("Plugins"), plugin_manager_key(&km)),
        (s("About"), s("About"), about_key(&km)),
        (s("Select pane"), s("Select"), to_basemode_key),
    ]} else if mi.mode == IM::Tmux { vec![
        (s("Move focus"), s("Move"), action_key_group(&km, &[
            &[A::MoveFocus{direction: Dir::Left}], &[A::MoveFocus{direction: Dir::Down}],
            &[A::MoveFocus{direction: Dir::Up}], &[A::MoveFocus{direction: Dir::Right}]])),
        (s("Split down"), s("Down"), action_key(&km, &[A::NewPane{direction: Some(Dir::Down), pane_name: None, start_suppressed: false}, TO_NORMAL])),
        (s("Split right"), s("Right"), action_key(&km, &[A::NewPane{direction: Some(Dir::Right), pane_name: None, start_suppressed: false}, TO_NORMAL])),
        (s("Fullscreen"), s("Fullscreen"), action_key(&km, &[A::ToggleFocusFullscreen, TO_NORMAL])),
        (s("New tab"), s("New"), action_key(&km, &[A::NewTab{
            tiled_layout: None,
            floating_layouts: vec![],
            swap_tiled_layouts: None,
            swap_floating_layouts: None,
            tab_name: None,
            should_change_focus_to_new_tab: true,
            cwd: None,
            initial_panes: None,
            first_pane_unblock_condition: None,
        }, TO_NORMAL])),
        (s("Rename tab"), s("Rename"),
            action_key(&km, &[A::SwitchToMode{input_mode: IM::RenameTab}, A::TabNameInput{input: vec![0]}])),
        (s("Previous Tab"), s("Previous"), action_key(&km, &[A::GoToPreviousTab, TO_NORMAL])),
        (s("Next Tab"), s("Next"), action_key(&km, &[A::GoToNextTab, TO_NORMAL])),
        (s("Select pane"), s("Select"), to_basemode_key),
    ]} else if matches!(mi.mode, IM::RenamePane | IM::RenameTab) { vec![
        (s("When done"), s("Done"), to_basemode_key),
    ]} else { vec![] }
}

fn shortened_shortcut_list_nonstandard_mode(help: &ModeInfo) -> LinePart {
    let mut line_part = LinePart::default();
    let keys_and_hints = get_keys_and_hints(help);

    for (_, short, keys) in keys_and_hints.into_iter() {
        line_part.append(&add_shortcut(help, &short, &keys.to_vec(), false, Some(2)));
    }
    line_part
}

fn shortened_shortcut_list(help: &ModeInfo) -> LinePart {
    match help.mode {
        InputMode::Normal => LinePart::default(),
        InputMode::Locked => LinePart::default(),
        _ => shortened_shortcut_list_nonstandard_mode(help),
    }
}

fn best_effort_shortcut_list(help: &ModeInfo, max_len: usize) -> LinePart {
    let mut line_part = LinePart::default();
    let keys_and_hints = get_keys_and_hints(help);
    for (_, short, keys) in keys_and_hints.into_iter() {
        let shortcut = add_shortcut(help, &short, &keys.to_vec(), false, Some(2));
        if line_part.len + shortcut.len + MORE_MSG.chars().count() > max_len {
            line_part.part = format!("{}{}", line_part.part, MORE_MSG);
            line_part.len += MORE_MSG.chars().count();
            break;
        } else {
            line_part.append(&shortcut);
        }
    }
    line_part
}

fn single_action_key(
    keymap: &[(KeyWithModifier, Vec<Action>)],
    action: &[Action],
) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        if acvec.iter().next() == action.iter().next() {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

// zj-quiethints: find the key bound to a `MessagePlugin { … }` (Action::KeybindPipe).
//
// We CANNOT match on the pipe name: zellij does not round-trip KeybindPipe through
// the plugin API. plugin_api/action.rs serialises it as `KeybindPipe { .. }` with
// `optional_payload: None` (dropping every field) and deserialises it back with
// `name: None`. So by the time a plugin sees the keybinds, every MessagePlugin bind
// looks identical.
//
// Instead: match the variant, and only report a key when exactly ONE such bind
// exists — then it is unambiguously the one we mean, and the key is read from the
// real keymap so it still follows a rebind. With two or more we return nothing
// rather than risk labelling the wrong key.
fn sole_keybind_pipe_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut found: Vec<KeyWithModifier> = keymap
        .iter()
        .filter(|(_, acvec)| {
            acvec
                .iter()
                .any(|a| matches!(a, Action::KeybindPipe { .. }))
        })
        .map(|(key, _)| key.clone())
        .collect();
    if found.len() == 1 {
        vec![found.remove(0)]
    } else {
        vec![]
    }
}

fn session_manager_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        let has_match = acvec
            .iter()
            .find(|a| a.launches_plugin("session-manager"))
            .is_some();
        if has_match {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

fn share_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        let has_match = acvec
            .iter()
            .find(|a| a.launches_plugin("zellij:share"))
            .is_some();
        if has_match {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

fn plugin_manager_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        let has_match = acvec
            .iter()
            .find(|a| a.launches_plugin("plugin-manager"))
            .is_some();
        if has_match {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

fn layout_manager_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        let has_match = acvec
            .iter()
            .find(|a| a.launches_plugin("zellij:layout-manager"))
            .is_some();
        if has_match {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

fn about_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        let has_match = acvec
            .iter()
            .find(|a| a.launches_plugin("zellij:about"))
            .is_some();
        if has_match {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

fn configuration_key(keymap: &[(KeyWithModifier, Vec<Action>)]) -> Vec<KeyWithModifier> {
    let mut matching = keymap.iter().find_map(|(key, acvec)| {
        let has_match = acvec
            .iter()
            .find(|a| a.launches_plugin("configuration"))
            .is_some();
        if has_match {
            Some(key.clone())
        } else {
            None
        }
    });
    if let Some(matching) = matching.take() {
        vec![matching]
    } else {
        vec![]
    }
}

fn style_key_with_modifier(keyvec: &[KeyWithModifier], color_index: Option<usize>) -> LinePart {
    if keyvec.is_empty() {
        return LinePart::default();
    }

    let common_modifiers = get_common_modifiers(keyvec.iter().collect());

    let no_common_modifier = common_modifiers.is_empty();
    let modifier_str = common_modifiers
        .iter()
        .map(|m| m.to_string())
        .collect::<Vec<_>>()
        .join("-");

    // Prints the keys
    let key = keyvec
        .iter()
        .map(|key| {
            if no_common_modifier || keyvec.len() == 1 {
                format!("{}", key)
            } else {
                format!("{}", key.strip_common_modifiers(&common_modifiers))
            }
        })
        .collect::<Vec<String>>();

    // Special handling of some pre-defined keygroups
    let key_string = key.join("");
    let key_separator = match &key_string[..] {
        "HJKL" => "",
        "hjkl" => "",
        "←↓↑→" => "",
        "←→" => "",
        "↓↑" => "",
        "[]" => "",
        _ => "|",
    };

    if no_common_modifier || key.len() == 1 {
        let key_string_text = format!(" {} ", key.join(key_separator));
        let text = if let Some(color_index) = color_index {
            Text::new(&key_string_text)
                .color_range(color_index, ..)
                .opaque()
        } else {
            Text::new(&key_string_text).opaque()
        };
        LinePart {
            part: serialize_text(&text),
            len: key_string_text.width(),
        }
    } else {
        let key_string_without_modifier = format!("{}", key.join(key_separator));
        let key_string_text = format!(" {} <{}> ", modifier_str, key_string_without_modifier);
        let text = if let Some(color_index) = color_index {
            Text::new(&key_string_text)
                .color_range(color_index, ..modifier_str.width() + 1)
                .color_range(
                    color_index,
                    modifier_str.width() + 3
                        ..modifier_str.width() + 3 + key_string_without_modifier.width(),
                )
                .opaque()
        } else {
            Text::new(&key_string_text).opaque()
        };
        LinePart {
            part: serialize_text(&text),
            len: key_string_text.width(),
        }
    }
}

fn get_common_modifiers(mut keyvec: Vec<&KeyWithModifier>) -> Vec<KeyModifier> {
    if keyvec.is_empty() {
        return vec![];
    }
    let mut common_modifiers = keyvec.pop().unwrap().key_modifiers.clone();
    for key in keyvec {
        common_modifiers = common_modifiers
            .intersection(&key.key_modifiers)
            .cloned()
            .collect();
    }
    common_modifiers.into_iter().collect()
}

#[cfg(test)]
/// zj-quiethints: width tests.
///
/// The bar's failure mode was arithmetic, not styling: sections were computed
/// wider than the terminal and then dropped wholesale. These tests pin the
/// arithmetic — the rendered line must never exceed the width it was given, at
/// any terminal size — and pin the priority order that decides what survives.
///
/// They matter more than usual here because `zellij action dump-screen` cannot
/// read plugin panes, so the rendered bar is not machine-inspectable at runtime.
mod width_tests {
    use super::*;

    fn alt(c: char) -> KeyWithModifier {
        KeyWithModifier::new(BareKey::Char(c)).with_alt_modifier()
    }
    fn ctrl(c: char) -> KeyWithModifier {
        KeyWithModifier::new(BareKey::Char(c)).with_ctrl_modifier()
    }

    /// A ModeInfo close to the real config: Ctrl-prefixed mode switches and an
    /// Alt-prefixed secondary row, including the pomodoro MessagePlugin bind.
    fn mode_info(mode: InputMode) -> ModeInfo {
        let normal = vec![
            (ctrl('g'), vec![Action::SwitchToMode { input_mode: InputMode::Locked }]),
            (ctrl('p'), vec![Action::SwitchToMode { input_mode: InputMode::Pane }]),
            (ctrl('t'), vec![Action::SwitchToMode { input_mode: InputMode::Tab }]),
            (ctrl('n'), vec![Action::SwitchToMode { input_mode: InputMode::Resize }]),
            (ctrl('h'), vec![Action::SwitchToMode { input_mode: InputMode::Move }]),
            (ctrl('s'), vec![Action::SwitchToMode { input_mode: InputMode::Scroll }]),
            (ctrl('o'), vec![Action::SwitchToMode { input_mode: InputMode::Session }]),
            (alt('n'), vec![Action::NewPane { direction: None, pane_name: None, start_suppressed: false }]),
            (alt('f'), vec![Action::ToggleFloatingPanes]),
            (alt('h'), vec![Action::MoveFocusOrTab { direction: Direction::Left }]),
            (alt('l'), vec![Action::MoveFocusOrTab { direction: Direction::Right }]),
            (alt('j'), vec![Action::MoveFocus { direction: Direction::Down }]),
            (alt('k'), vec![Action::MoveFocus { direction: Direction::Up }]),
            (alt('='), vec![Action::Resize { resize: Resize::Increase, direction: None }]),
            (alt('-'), vec![Action::Resize { resize: Resize::Decrease, direction: None }]),
            (alt('m'), vec![Action::KeybindPipe {
                name: None, payload: None, args: None, plugin: None, plugin_id: None,
                configuration: None, launch_new: false, skip_cache: false,
                floating: None, in_place: None, cwd: None, pane_title: None,
            }]),
        ];
        // Every mode gets the same binds, so common_modifiers_in_all_modes() can
        // factor "Ctrl + " out to the front the way it does with the real config.
        // With only some modes populated the lookups return None, no common
        // modifier is found, and each key renders as a full " Ctrl g" (7 cols).
        let all_modes = [
            InputMode::Normal, InputMode::Locked, InputMode::Pane, InputMode::Tab,
            InputMode::Resize, InputMode::Move, InputMode::Scroll, InputMode::Search,
            InputMode::Session, InputMode::Tmux, InputMode::RenameTab,
            InputMode::RenamePane, InputMode::EnterSearch, InputMode::Prompt,
        ];
        ModeInfo {
            mode,
            keybinds: all_modes.iter().map(|m| (*m, normal.clone())).collect(),
            ..Default::default()
        }
    }

    fn tab_info() -> TabInfo {
        TabInfo {
            selectable_tiled_panes_count: 3, // so focus/resize hints are shown
            ..Default::default()
        }
    }

    /// The core invariant: whatever the width, the line fits in it.
    #[test]
    fn line_never_exceeds_its_budget() {
        for width in [20, 40, 60, 80, 100, 120, 160, 200, 300] {
            let mi = mode_info(InputMode::Normal);
            let line = one_line_ui(&mi, Some(&tab_info()), width, "", false, None, false);
            assert!(
                line.len <= width,
                "width {width}: rendered {} columns, over budget",
                line.len
            );
        }
    }

    /// Same invariant in a non-Normal mode, which takes the keybinds() path.
    #[test]
    fn line_never_exceeds_its_budget_in_pane_mode() {
        for width in [20, 40, 60, 80, 100, 120, 160, 200] {
            let mi = mode_info(InputMode::Pane);
            let line = one_line_ui(&mi, Some(&tab_info()), width, "", false, None, false);
            assert!(
                line.len <= width,
                "pane mode width {width}: rendered {} columns",
                line.len
            );
        }
    }

    /// The regression this whole change is about: at 80 columns the bar used to
    /// render only the mode strip, because the Alt row was all-or-nothing.
    #[test]
    fn secondary_row_survives_at_eighty_columns() {
        let mi = mode_info(InputMode::Normal);
        let line = one_line_ui(&mi, Some(&tab_info()), 80, "", false, None, false);
        let text = unstyle(&line);
        assert!(
            text.contains("New") || text.contains("New Pane"),
            "expected a New Pane hint at 80 cols, got: {text:?}"
        );
    }

    /// Priority order: the pomodoro toggle must outrank Resize, so it is still
    /// there when the tail gets shed.
    #[test]
    fn pomodoro_outranks_resize_when_shedding() {
        let mi = mode_info(InputMode::Normal);
        let line = one_line_ui(&mi, Some(&tab_info()), 80, "", false, None, false);
        let text = unstyle(&line);
        if !text.contains("Size") && !text.contains("Resize") {
            assert!(
                text.contains("Pomo"),
                "Resize was shed but Pomodoro went with it: {text:?}"
            );
        }
    }

    /// A wide terminal must still get the original ribbon look (Density::Full),
    /// i.e. full-length labels rather than the compact abbreviations.
    #[test]
    fn wide_terminal_keeps_full_labels() {
        let mi = mode_info(InputMode::Normal);
        let line = one_line_ui(&mi, Some(&tab_info()), 300, "", false, None, false);
        let text = unstyle(&line);
        assert!(
            text.contains("New Pane"),
            "expected full labels at 300 cols, got: {text:?}"
        );
    }

    /// Degrading must never produce an empty bar, which is what the old cliffs did.
    #[test]
    fn bar_is_never_blank() {
        for width in [30, 50, 70, 90] {
            let mi = mode_info(InputMode::Normal);
            let line = one_line_ui(&mi, Some(&tab_info()), width, "", false, None, false);
            assert!(line.len > 0, "width {width}: bar rendered completely blank");
        }
    }

    /// Not an assertion — prints the bar across widths so the degradation ladder
    /// can be eyeballed. `cargo test preview -- --nocapture`
    #[test]
    fn preview() {
        for width in [200, 160, 120, 100, 80, 60, 40] {
            let mi = mode_info(InputMode::Normal);
            let line = one_line_ui(&mi, Some(&tab_info()), width, "", false, None, false);
            println!("{:>3} |{}| -> {} cols", width, unstyle(&line), line.len);
        }
    }

    /// Zellij plugins do not emit plain SGR — they emit a private protocol where
    /// the text is comma-separated decimal bytes:
    ///   \x1bPztext;<params>$32,110,32,78,101,119\x1b\\   ->  " n New"
    /// A naive SGR-stripping regex reads as gibberish, so decode properly.
    fn unstyle(line_part: &LinePart) -> String {
        // Zellij plugins emit a private protocol, not plain SGR. Text runs look
        // like \x1bPztext;<params><bytes>\x1b\\ where <bytes> is comma-separated
        // decimals. Two shapes exist: with colour ranges the payload is
        // "<flags><ranges>$<bytes>", without them the "$" is omitted entirely and
        // the payload is just "<flags><bytes>". Handle both, then strip any plain
        // SGR (the padding cells use ansi_term directly).
        let re = regex::Regex::new(r"\x1bPz[a-z]+;([^\x1b]*)\x1b\\").unwrap();
        let src = &line_part.part;
        let mut out = String::new();
        let mut last = 0;
        for cap in re.captures_iter(src) {
            let m = cap.get(0).unwrap();
            out.push_str(&src[last..m.start()]);
            let payload = &cap[1];
            let digits = match payload.split_once('$') {
                Some((_, after)) => after,
                None => payload.trim_start_matches(|c: char| c.is_ascii_alphabetic()),
            };
            let bytes: Vec<u8> = digits
                .split(',')
                .filter_map(|n| n.parse::<u8>().ok())
                .collect();
            out.push_str(&String::from_utf8_lossy(&bytes));
            last = m.end();
        }
        out.push_str(&src[last..]);
        let sgr = regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap();
        sgr.replace_all(&out, "").to_string()
    }
}

