use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

use rune::{FileDialogOptions, TextEdit, Tx};
use serde::{Deserialize, Serialize};

use crate::{
    LocalExport, Screen, Studio,
    comparison::{self, Pair},
    disk::OriginalWrite,
    draft::{self, DraftAsset},
    reference_notes::{MAX_REASON, ReferenceNote},
    workspace::{AssetId, ReferenceDisposition, ReferenceView},
};

const FORMAT: &str = "prints-comparison/1";
const MAX_BYTES: u64 = 64 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Handoff {
    format: String,
    sources: [Source; 2],
    square_crop: bool,
    selected_original: Option<AssetId>,
    brief: String,
    notes: Vec<ReferenceView>,
}

#[derive(Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    id: AssetId,
    blake3: String,
}

fn bundled(print: &crate::Print) -> bool {
    print.edition().is_some() || print.study().is_some()
}

fn source(studio: &Studio, index: usize) -> Option<Source> {
    let print = studio.assets.get(index).filter(|print| bundled(print))?;
    let bytes = &print.picture()?.bytes;
    Some(Source {
        id: print.id().clone(),
        blake3: blake3::hash(bytes).to_hex().to_string(),
    })
}

pub(crate) fn supported(studio: &Studio) -> bool {
    studio.comparison_assets().is_some_and(|pair| {
        pair.iter()
            .all(|&index| studio.assets.get(index).is_some_and(bundled))
    })
}

fn includes(pair: &[&AssetId; 2], id: &AssetId) -> bool {
    pair.contains(&id)
}

fn same_pair(pair: &[&AssetId; 2], note: &ReferenceView) -> bool {
    note.comparison[0] != note.comparison[1] && note.comparison.iter().all(|id| includes(pair, id))
}

fn selected(notes: &[ReferenceView]) -> Option<AssetId> {
    let mut kept = notes
        .iter()
        .filter(|note| note.disposition == ReferenceDisposition::Selected);
    let first = kept.next()?;
    kept.next().is_none().then(|| first.asset.clone())
}

fn encode(studio: &Studio) -> Result<Vec<u8>, &'static str> {
    let Some([a, b]) = studio.comparison_assets() else {
        return Err("Open a comparison first.");
    };
    let [Some(a), Some(b)] = [source(studio, a), source(studio, b)] else {
        return Err("This handoff supports bundled images. Export other originals separately.");
    };
    let pair = [&a.id, &b.id];
    let notes: Vec<_> = studio
        .working
        .references
        .iter()
        .filter_map(|note| {
            let view = note.view();
            same_pair(&pair, &view).then_some(view)
        })
        .collect();
    if notes.is_empty() {
        return Err("Save a reference note for this pair before handing it off.");
    }
    let handoff = Handoff {
        format: FORMAT.into(),
        selected_original: selected(&notes),
        sources: [a, b],
        square_crop: studio.comparison_square,
        brief: studio.draft.text.clone(),
        notes,
    };
    let bytes = serde_json::to_vec_pretty(&handoff)
        .map_err(|_| "Couldn’t prepare this comparison handoff.")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("This handoff is too large. Shorten the prompt draft and try again.");
    }
    Ok(bytes)
}

pub(crate) fn save(studio: &mut Studio, tx: &mut Tx) {
    if !matches!(studio.local_export, LocalExport::Idle) {
        return;
    }
    let bytes = match encode(studio) {
        Ok(bytes) => Arc::<[u8]>::from(bytes),
        Err(message) => {
            studio.status = message.into();
            return;
        }
    };
    studio.local_export = LocalExport::ChooseDestination;
    studio.status.clear();
    tx.save_file(
        FileDialogOptions {
            title: "Save comparison handoff".into(),
            file_name: Some("prints-comparison.json".into()),
            ..Default::default()
        }
        .filter("Prints comparison", &["json"]),
        move |studio: &mut Studio, result, _| match result {
            Ok(Some(path)) => match OriginalWrite::start(path, bytes, studio.wake.clone()) {
                Ok(write) => studio.local_export = LocalExport::WriteHandoff(write),
                Err(_) => {
                    studio.local_export = LocalExport::Idle;
                    studio.status = "Couldn’t write the handoff. Try another folder.".into();
                }
            },
            Ok(None) => studio.local_export = LocalExport::Idle,
            Err(_) => {
                studio.local_export = LocalExport::Idle;
                studio.status = "Couldn’t open the Save dialog.".into();
            }
        },
    );
}

fn decode(path: &Path) -> Result<Handoff, &'static str> {
    if !std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file()) {
        return Err("Choose a Prints comparison JSON file.");
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| "Couldn’t read this comparison handoff.")?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("This comparison handoff exceeds the 64 KB limit.");
    }
    let handoff: Handoff = serde_json::from_slice(&bytes)
        .map_err(|_| "This file is not a supported Prints comparison handoff.")?;
    let pair = handoff.sources.each_ref().map(|source| &source.id);
    if handoff.format != FORMAT
        || pair[0] == pair[1]
        || !matches!(handoff.notes.len(), 1 | 2)
        || (handoff.notes.len() == 2 && handoff.notes[0].asset == handoff.notes[1].asset)
        || handoff.selected_original != selected(&handoff.notes)
        || handoff.notes.iter().any(|note| {
            !includes(&pair, &note.asset)
                || !same_pair(&pair, note)
                || note.purpose.chars().count() > crate::reference_notes::MAX_PURPOSE
                || note.reason.chars().count() > MAX_REASON
                || note
                    .agent_suggestion
                    .as_ref()
                    .is_some_and(|text| text.chars().count() > MAX_REASON)
        })
    {
        return Err("The comparison handoff has invalid or unsupported details.");
    }
    Ok(handoff)
}

fn apply(studio: &mut Studio, handoff: Handoff, tx: &mut Tx) -> Result<(), &'static str> {
    let find = |expected: &Source| {
        studio
            .asset_index(&expected.id)
            .filter(|&index| source(studio, index).as_ref() == Some(expected))
    };
    let [Some(first), Some(second)] = handoff.sources.each_ref().map(find) else {
        return Err("This release does not have both exact originals in the handoff.");
    };
    if !studio.draft.text.is_empty()
        && !handoff.brief.is_empty()
        && studio.draft.text != handoff.brief
    {
        return Err("This handoff has a different brief. Open it from an empty or matching draft.");
    }

    let mut new_notes = Vec::new();
    for view in handoff.notes {
        let [a, b] = view.comparison.each_ref().map(|id| {
            DraftAsset::of(
                &studio.assets[if id == studio.assets[first].id() {
                    first
                } else {
                    second
                }],
            )
        });
        let (asset, partner) = if a.id == view.asset {
            (&a, &b)
        } else {
            (&b, &a)
        };
        if let Some(existing) = studio
            .working
            .references
            .iter()
            .find(|note| note.matches(&asset.id, &partner.id))
        {
            if existing.view() != view {
                return Err("This draft already has different notes for the pair.");
            }
            continue;
        }
        new_notes.push(ReferenceNote {
            asset: asset.clone(),
            comparison: [a, b],
            disposition: view.disposition,
            purpose: view.purpose,
            reason: view.reason,
            agent_suggestion: view.agent_suggestion,
            suggestion_needs_review: view.suggestion_needs_review,
        });
    }

    let previous_count = studio.working.references.len();
    let old_brief = (studio.draft.text.is_empty() && !handoff.brief.is_empty())
        .then(|| std::mem::replace(&mut studio.draft, TextEdit::new(handoff.brief)));
    studio.working.references.extend(new_notes);
    if (old_brief.is_some() || studio.working.references.len() != previous_count)
        && !draft::persist(studio)
    {
        studio.working.references.truncate(previous_count);
        if let Some(previous) = old_brief {
            studio.draft = previous;
        }
        return Err("Couldn’t save the handoff. Check available storage and try again.");
    }

    if let Some(index) = handoff
        .selected_original
        .as_ref()
        .and_then(|id| studio.asset_index(id))
    {
        studio.selected = Some(index);
    }
    comparison::start(studio, Pair::Local(first, second));
    studio.comparison_square = handoff.square_crop;
    studio.comparison_return = Some(Screen::Draft);
    studio.status = "Opened the exact originals and their saved notes.".into();
    studio.touch();
    tx.focus("close-comparison", tx.by_keys() || tx.focus_visible());
    Ok(())
}

pub(crate) fn open(studio: &mut Studio, tx: &mut Tx) {
    studio.status.clear();
    tx.open_file(
        FileDialogOptions {
            title: "Open comparison handoff".into(),
            ..Default::default()
        }
        .filter("Prints comparison", &["json"]),
        |studio: &mut Studio, result, tx| match result {
            Ok(Some(path)) => {
                if let Err(message) = decode(&path).and_then(|handoff| apply(studio, handoff, tx)) {
                    studio.status = message.into();
                }
            }
            Ok(None) => (),
            Err(_) => studio.status = "Couldn’t open the file dialog.".into(),
        },
    );
}
