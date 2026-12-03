use rune::{El, TextEdit, Tx, col, el, row, text_input, tok::TextStyle};

use crate::{
    Ink, Print, Screen, Studio, action, comparison,
    draft::DraftAsset,
    label,
    workspace::{AssetId, ReferenceDisposition, ReferenceView},
};

pub(crate) const MAX_PURPOSE: usize = 100;
pub(crate) const MAX_REASON: usize = 500;

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub(crate) struct ReferenceNote {
    pub asset: DraftAsset,
    pub comparison: [DraftAsset; 2],
    pub disposition: ReferenceDisposition,
    pub purpose: String,
    pub reason: String,
    #[serde(default)]
    pub agent_suggestion: Option<String>,
    #[serde(default)]
    pub suggestion_needs_review: bool,
}

impl ReferenceNote {
    pub fn matches(&self, asset: &AssetId, compared_with: &AssetId) -> bool {
        &self.asset.id == asset
            && self
                .comparison
                .iter()
                .any(|image| &image.id == compared_with)
    }

    fn key(&self) -> String {
        format!(
            "{}--{}",
            self.asset.id.as_str(),
            self.comparison
                .iter()
                .find(|image| image.id != self.asset.id)
                .map_or("", |image| image.id.as_str())
        )
    }

    pub fn view(&self) -> ReferenceView {
        ReferenceView {
            asset: self.asset.id.clone(),
            comparison: self.comparison.each_ref().map(|image| image.id.clone()),
            disposition: self.disposition,
            purpose: self.purpose.clone(),
            reason: self.reason.clone(),
            agent_suggestion: self.agent_suggestion.clone(),
            suggestion_needs_review: self.suggestion_needs_review,
        }
    }
}

pub(crate) struct Editor {
    id: AssetId,
    compared_with: AssetId,
    pane: usize,
    disposition: ReferenceDisposition,
    purpose: TextEdit,
    reason: TextEdit,
}

fn open(studio: &mut Studio, tx: &mut Tx, id: AssetId, pane: usize) {
    let Some(pair) = studio.comparison_assets() else {
        return;
    };
    let compared_with = studio.assets[pair[1 - pane]].id().clone();
    let previous = studio
        .working
        .references
        .iter()
        .find(|note| note.matches(&id, &compared_with));
    studio.reference_editor = Some(Editor {
        id,
        compared_with,
        pane,
        disposition: previous.map_or(ReferenceDisposition::Candidate, |note| note.disposition),
        purpose: TextEdit::new(previous.map_or("", |note| note.purpose.as_str())),
        reason: TextEdit::new(previous.map_or("", |note| note.reason.as_str())),
    });
    tx.focus("reference-purpose", tx.by_keys() || tx.focus_visible());
}

pub(crate) fn close(studio: &mut Studio, tx: &mut Tx) {
    if let Some(editor) = studio.reference_editor.take() {
        tx.focus(
            &format!("reference-note-{}", editor.pane),
            tx.by_keys() || tx.focus_visible(),
        );
    }
}

pub(crate) fn control(studio: &Studio, print: &Print, pane: usize, ink: Ink) -> El {
    let id = print.id().clone();
    let saved = studio.comparison_assets().and_then(|pair| {
        let compared_with = studio.assets[pair[1 - pane]].id();
        studio
            .working
            .references
            .iter()
            .find(|note| note.matches(&id, compared_with))
    });
    action(
        &format!("reference-note-{pane}"),
        saved.map_or("Reference notes", |note| note.disposition.label()),
        ink,
        false,
        move |studio, tx| open(studio, tx, id.clone(), pane),
    )
    .label(format!("Reference notes for {}", print.title))
}

fn save(studio: &mut Studio, tx: &mut Tx) {
    let Some(editor) = &studio.reference_editor else {
        return;
    };
    let Some(pair) = studio.comparison_assets() else {
        return;
    };
    if editor.purpose.text.chars().count() > MAX_PURPOSE
        || editor.reason.text.chars().count() > MAX_REASON
    {
        studio.status = "Use up to 100 characters for purpose and 500 for the reason.".into();
        return;
    }
    let comparison = pair.map(|index| DraftAsset::of(&studio.assets[index]));
    let Some(asset) = comparison
        .iter()
        .find(|image| image.id == editor.id)
        .cloned()
    else {
        return;
    };
    let previous = studio
        .working
        .references
        .iter()
        .position(|note| note.matches(&editor.id, &editor.compared_with));
    let prior = previous.map(|index| &studio.working.references[index]);
    let note = ReferenceNote {
        asset,
        comparison,
        disposition: editor.disposition,
        purpose: editor.purpose.text.clone(),
        reason: editor.reason.text.clone(),
        agent_suggestion: prior.and_then(|note| note.agent_suggestion.clone()),
        suggestion_needs_review: prior.is_some_and(|note| {
            note.agent_suggestion.is_some()
                && (note.suggestion_needs_review
                    || note.reason != editor.reason.text
                    || note.purpose != editor.purpose.text
                    || note.disposition != editor.disposition)
        }),
    };
    if let Some(index) = previous {
        studio.working.references[index] = note;
    } else {
        studio.working.references.push(note);
    }
    studio.touch();
    if crate::draft::persist(studio) {
        studio.status.clear();
        close(studio, tx);
    } else {
        studio.status = "Couldn’t save the reference notes. Try saving again.".into();
    }
}

pub(crate) fn panel(studio: &Studio, ink: Ink) -> Option<El> {
    let editor = studio.reference_editor.as_ref()?;
    let title = studio
        .asset_index(&editor.id)
        .map(|index| studio.assets[index].title.as_str())
        .unwrap_or("Reference");
    let choices = [
        (ReferenceDisposition::Candidate, "reference-candidate"),
        (ReferenceDisposition::Selected, "reference-selected"),
        (ReferenceDisposition::Rejected, "reference-rejected"),
    ]
    .into_iter()
    .fold(row().gap(5.0), |row, (choice, key)| {
        row.child(action(
            key,
            choice.label(),
            ink,
            editor.disposition == choice,
            move |studio, _| {
                if let Some(editor) = &mut studio.reference_editor {
                    editor.disposition = choice;
                }
            },
        ))
    });
    let input = |text, key, placeholder| {
        text_input(text, TextStyle::new(14.0, 450.0))
            .key(key)
            .label(placeholder)
            .w_full()
            .padding(8.0)
            .radius(6.0)
            .fill(ink.field)
            .color(ink.primary)
            .focus_ring(2.0, 2.0, ink.accent)
            .placeholder(placeholder, ink.muted)
    };
    Some(
        col()
            .w_full()
            .gap(6.0)
            .child(el().w_full().h(1.0).fill(ink.line))
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .child(
                        label(
                            format!("Reference notes · {title}"),
                            15.0,
                            650.0,
                            ink.primary,
                        )
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                    )
                    .child(choices),
            )
            .child(
                input(&editor.purpose, "reference-purpose", "Purpose (optional)")
                    .h(34.0)
                    .on_edit(|studio: &mut Studio| {
                        &mut studio
                            .reference_editor
                            .as_mut()
                            .expect("editor is open")
                            .purpose
                    }),
            )
            .child(
                input(
                    &editor.reason,
                    "reference-reason",
                    "What would you keep or avoid?",
                )
                .h(56.0)
                .wrap()
                .on_edit(|studio: &mut Studio| {
                    &mut studio
                        .reference_editor
                        .as_mut()
                        .expect("editor is open")
                        .reason
                }),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(action(
                        "save-reference-note",
                        "Save reference",
                        ink,
                        true,
                        save,
                    ))
                    .child(action("cancel-reference-note", "Cancel", ink, false, close))
                    .child(label(&studio.status, 12.0, 500.0, ink.muted).wrap()),
            ),
    )
}

pub(crate) fn draft_list(studio: &Studio, ink: Ink) -> Option<El> {
    if studio.working.references.is_empty() {
        return None;
    }
    let mut list =
        col()
            .w_full()
            .gap(7.0)
            .child(label("Comparison notes", 17.0, 650.0, ink.primary));
    for note in &studio.working.references {
        let index = studio.asset_index(&note.asset.id);
        let title = index
            .map(|index| studio.assets[index].title.as_str())
            .unwrap_or("Reference unavailable");
        let key = note.key();
        let pair = note
            .comparison
            .each_ref()
            .map(|image| studio.asset_index(&image.id));
        let mut item = col()
            .w_full()
            .gap(4.0)
            .child(el().w_full().h(1.0).fill(ink.line))
            .child(
                label(
                    format!("{title} · {}", note.disposition.label()),
                    14.0,
                    650.0,
                    ink.primary,
                )
                .wrap(),
            );
        if !note.purpose.is_empty() {
            item = item.child(label(&note.purpose, 13.0, 500.0, ink.muted).wrap());
        }
        if !note.reason.is_empty() {
            item = item.child(label(&note.reason, 13.0, 450.0, ink.primary).wrap());
        }
        if let Some(suggestion) = &note.agent_suggestion {
            item = item.child(
                label(
                    format!(
                        "{} · {suggestion}",
                        if note.suggestion_needs_review {
                            "Earlier agent suggestion"
                        } else {
                            "Agent suggestion"
                        }
                    ),
                    13.0,
                    450.0,
                    ink.muted,
                )
                .wrap(),
            );
        }
        let mut actions = row().gap(7.0);
        if let [Some(first), Some(second)] = pair {
            actions = actions.child(action(
                &format!("resume-reference-{key}"),
                "Reopen comparison",
                ink,
                false,
                move |studio, tx| {
                    comparison::start(studio, comparison::Pair::Local(first, second));
                    studio.comparison_return = Some(Screen::Draft);
                    tx.focus("close-comparison", tx.by_keys() || tx.focus_visible());
                },
            ));
        } else {
            actions = actions
                .child(label("A comparison source is missing.", 12.0, 500.0, ink.muted).wrap());
        }
        if let Some(index) = index.filter(|&index| studio.assets[index].available())
            && note.disposition == ReferenceDisposition::Selected
        {
            actions = actions.child(action(
                &format!("use-reference-{key}"),
                "Open selected print",
                ink,
                true,
                move |studio, tx| {
                    studio.show_agent_asset(index);
                    let focus = if studio.screen == Screen::Hosted {
                        "hosted-full-view"
                    } else {
                        "featured-image"
                    };
                    tx.focus(focus, tx.by_keys() || tx.focus_visible());
                },
            ));
        }
        if let Some(index) = index.filter(|&index| {
            studio.assets[index].connected().is_some() && !studio.assets[index].available()
        }) {
            actions = actions.child(action(
                &format!("find-reference-{key}"),
                "Find in Prints",
                ink,
                false,
                move |studio, tx| crate::draft::open(studio, index, tx),
            ));
        }
        list = list.child(item.child(actions));
    }
    Some(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_matches_only_its_asset_and_comparison() {
        let cover = AssetId::bundled("archive", "cover");
        let poster = AssetId::bundled("archive", "poster");
        let booklet = AssetId::bundled("archive", "booklet");
        let note: ReferenceNote = serde_json::from_value(serde_json::json!({
            "asset": {"id": &cover, "Bundled": "cover"},
            "comparison": [{"id": &poster, "Bundled": "poster"}, {"id": &cover, "Bundled": "cover"}],
            "disposition": "rejected",
            "purpose": "Square album tile",
            "reason": "Keep the edge clear."
        })).unwrap();
        assert!(note.matches(&cover, &poster));
        assert!(!note.matches(&cover, &booklet));
        assert!(!note.matches(&poster, &cover));
        assert_eq!(note.view().reason, "Keep the edge clear.");
    }
}
