use rune::{El, SurfaceFit, Tx, col, el, row};

use crate::{Ink, Print, Screen, Studio, action, label, photo, reference_notes, viewer};

pub(crate) const CAMPAIGN_PRINTS: [&str; 2] =
    ["higher-than-before.jpg", "higher-than-before-poster.jpg"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pair {
    Campaign,
    Local(usize, usize),
}

pub(crate) fn start(s: &mut Studio, pair: Pair) {
    s.viewer.reset();
    s.comparison_square = false;
    s.reference_editor = None;
    s.comparison_return = None;
    s.screen = Screen::Compare(pair);
}

fn open(s: &mut Studio, tx: &mut Tx, pair: Pair) {
    let origin = s.screen;
    start(s, pair);
    if matches!(origin, Screen::Preview | Screen::Hosted) {
        s.comparison_return = Some(origin);
    }
    tx.focus("close-comparison", tx.by_keys() || tx.focus_visible());
}

pub(crate) fn return_to_workspace(s: &mut Studio, tx: &mut Tx) {
    s.reference_editor = None;
    if let Some(origin) = s.comparison_return.take() {
        s.screen = origin;
        s.viewer.reset();
        tx.focus(
            match origin {
                Screen::Preview => "compare-local",
                Screen::Draft => "draft-input",
                _ => "hosted-full-view",
            },
            tx.by_keys() || tx.focus_visible(),
        );
        return;
    }
    let key = match s.screen {
        Screen::Compare(Pair::Campaign) => "compare-editions",
        Screen::Compare(Pair::Local(..)) => {
            match s.selected.and_then(|index| s.assets.get(index)) {
                Some(asset) if asset.path().is_some() || first_local(s).is_some() => {
                    "compare-local"
                }
                Some(asset)
                    if asset
                        .edition()
                        .is_some_and(|edition| CAMPAIGN_PRINTS.contains(&edition.filename)) =>
                {
                    "compare-editions"
                }
                _ => "featured-image",
            }
        }
        _ => return,
    };
    s.screen = Screen::Workspace;
    tx.focus(key, tx.by_keys() || tx.focus_visible());
}

fn first_local(s: &Studio) -> Option<usize> {
    let id = s.comparison_first.as_ref()?;
    s.assets
        .iter()
        .position(|asset| asset.id() == id && asset.available())
}

pub(crate) fn caption(s: &Studio, asset: &Print) -> String {
    if asset.available()
        && let Some(first) = first_local(s)
    {
        return if s.selected == Some(first) {
            "Select a second image to compare.".into()
        } else {
            format!("Compare with {}", s.assets[first].title)
        };
    }
    asset.caption().into()
}

pub(crate) fn control(s: &Studio, asset: &Print, p: Ink) -> Option<El> {
    let first = first_local(s);
    if first.is_none()
        && asset
            .edition()
            .is_some_and(|edition| CAMPAIGN_PRINTS.contains(&edition.filename))
    {
        return Some(action(
            "compare-editions",
            "Compare formats",
            p,
            false,
            |s, tx| open(s, tx, Pair::Campaign),
        ));
    }
    let current = s.selected?;
    if first.is_none() && asset.path().is_none() && asset.connected().is_none() {
        return None;
    }
    let id = asset.id().clone();
    if !asset.available() {
        return None;
    }
    let button = match first {
        None => action(
            "choose-comparison",
            "Set first image",
            p,
            false,
            move |s, tx| {
                s.comparison_first = Some(id.clone());
                s.touch();
                if s.selected
                    .is_some_and(|index| s.assets[index].connected().is_some())
                {
                    s.status =
                        "Choose a second image in Archive, Local imports or Prints library.".into();
                }
                tx.focus("clear-comparison", tx.by_keys() || tx.focus_visible());
            },
        ),
        Some(first) if first == current => {
            action("clear-comparison", "Clear comparison", p, false, |s, tx| {
                s.comparison_first = None;
                s.status.clear();
                s.touch();
                tx.focus("choose-comparison", tx.by_keys() || tx.focus_visible());
            })
        }
        Some(first) => action("compare-local", "Compare images", p, false, move |s, tx| {
            open(s, tx, Pair::Local(first, current));
        }),
    };
    Some(button)
}

fn panel(s: &Studio, asset: &Print, title: &str, p: Ink, pane: usize) -> El {
    if s.comparison_square {
        return el().grow(1.0).min_w(0.0).shrink().center().child(
            col()
                .gap(8.0)
                .items_center()
                .child(label(title, 17.0, 650.0, p.primary).truncate())
                .child(
                    el().w(180.0)
                        .h(180.0)
                        .child(photo(s, asset, SurfaceFit::Fill, p)),
                )
                .child(reference_notes::control(s, asset, pane, p)),
        );
    }
    col()
        .grow(1.0)
        .shrink()
        .gap(8.0)
        .min_w(0.0)
        .child(label(title, 18.0, 650.0, p.primary).truncate())
        .child(el().w_full().grow(1.0).shrink().child(viewer::stage(
            &s.viewer,
            s.original(asset).map(|picture| &picture.image),
            asset.available(),
            p,
            pane,
        )))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    label(&asset.filename, 12.0, 500.0, p.muted)
                        .grow(1.0)
                        .shrink()
                        .truncate_middle(),
                )
                .child(reference_notes::control(s, asset, pane, p)),
        )
}

pub(crate) fn view(s: &Studio, pair: Pair, p: Ink) -> El {
    let (key, title, images) = match pair {
        Pair::Campaign => (
            "campaign-comparison",
            "Higher Than Before",
            CAMPAIGN_PRINTS.map(|name| {
                s.assets.iter().find(|asset| {
                    asset
                        .edition()
                        .is_some_and(|edition| edition.filename == name)
                })
            }),
        ),
        Pair::Local(first, second) => (
            "local-comparison",
            "Compare images",
            [s.assets.get(first), s.assets.get(second)],
        ),
    };
    let panels = match images {
        [Some(first), Some(second)] => {
            let [first_title, second_title] = match pair {
                Pair::Campaign => ["Album cover", "Release poster"],
                Pair::Local(..) => [first.title.as_str(), second.title.as_str()],
            };
            row()
                .w_full()
                .grow(1.0)
                .shrink()
                .gap(15.0)
                .child(panel(s, first, first_title, p, 0))
                .child(panel(s, second, second_title, p, 1))
        }
        _ => label(
            "The comparison formats are unavailable.",
            14.0,
            500.0,
            p.muted,
        ),
    };
    col()
        .key(key)
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(12.0)
                .child(
                    label(title, 27.0, 650.0, p.primary)
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .truncate(),
                )
                .child(action(
                    "compare-square",
                    if s.comparison_square {
                        "Full view"
                    } else {
                        "Square crop"
                    },
                    p,
                    s.comparison_square,
                    |s, _| s.comparison_square = !s.comparison_square,
                ))
                .child(action(
                    "close-comparison",
                    if s.comparison_return == Some(Screen::Draft) {
                        "Back to draft"
                    } else {
                        "Back to contact sheet"
                    },
                    p,
                    false,
                    return_to_workspace,
                )),
        )
        .children((!s.comparison_square).then(|| {
            row()
                .key("comparison-material")
                .w_full()
                .padding(8.0)
                .items_center()
                .gap(8.0)
                .fill(if s.comparison_solid { p.rail } else { p.panel })
                .border(1.0, if s.comparison_solid { p.muted } else { p.line })
                .radius(10.0)
                .child(viewer::controls(&s.viewer, p, s.viewer.active(), true))
                .child(viewer::toggle(
                    "comparison-solid",
                    "Solid comparison controls",
                    "Solid controls",
                    s.comparison_solid,
                    p,
                    |s, _| s.toggle_comparison_solid(),
                ))
        }))
        .children(s.comparison_appearance_error.then(|| {
            label(
                "The comparison appearance could not be saved.",
                13.0,
                600.0,
                p.primary,
            )
            .wrap()
        }))
        .children(
            s.comparison_square
                .then(|| label("180 × 180 point centre crop", 13.0, 500.0, p.muted)),
        )
        .child(panels)
        .children(reference_notes::panel(s, p))
        .children(
            (s.reference_editor.is_none() && crate::comparison_handoff::supported(s)).then(|| {
                row()
                    .gap(8.0)
                    .items_center()
                    .child(action(
                        "save-comparison-handoff",
                        "Save comparison handoff",
                        p,
                        false,
                        crate::comparison_handoff::save,
                    ))
                    .child(
                        col()
                            .gap(4.0)
                            .child(
                                label(
                                    "Includes your full prompt draft and this pair’s notes.",
                                    12.0,
                                    500.0,
                                    p.muted,
                                )
                                .wrap(),
                            )
                            .child(label(&s.status, 12.0, 500.0, p.muted).wrap()),
                    )
            }),
        )
}
