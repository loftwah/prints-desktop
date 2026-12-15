//! The shortlist owns membership and order. Cues follow stable asset IDs across moves.
use super::*;

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub(super) struct Cue {
    asset: AssetId,
    seconds: u32,
    direction: String,
}

#[derive(Default)]
pub(super) struct Board {
    cues: Vec<Cue>,
    position: usize,
    edit: TextEdit,
    until: Option<f64>,
    remaining: Option<f64>,
}

impl Board {
    pub(super) fn from_workspace(workspace: Option<&draft::Workspace>) -> Self {
        Self {
            cues: workspace.map(|w| w.shots.clone()).unwrap_or_default(),
            ..Self::default()
        }
    }
    fn cue(&self, asset: &AssetId) -> Cue {
        self.cues
            .iter()
            .find(|c| &c.asset == asset)
            .cloned()
            .unwrap_or_else(|| Cue {
                asset: asset.clone(),
                seconds: 3,
                direction: String::new(),
            })
    }
}

pub(super) fn snapshot(s: &Studio) -> Vec<Cue> {
    s.draft_shortlist
        .iter()
        .filter_map(|&i| s.assets.get(i))
        .map(|a| {
            let mut cue = s.board.cue(a.id());
            cue.seconds = cue.seconds.clamp(1, 30);
            cue
        })
        .collect()
}

pub(super) fn current(s: &Studio) -> Option<usize> {
    s.draft_shortlist.get(s.board.position).copied()
}

fn select(s: &mut Studio, pos: usize, tx: &mut Tx) {
    s.board.until = None;
    s.board.remaining = None;
    s.board.position = pos.min(s.draft_shortlist.len().saturating_sub(1));
    let text = current(s)
        .map(|i| s.board.cue(s.assets[i].id()).direction)
        .unwrap_or_default();
    s.board.edit = TextEdit::new(text);
    tx.blur();
    tx.scroll_into_view_in("board-strip", format!("shot-{}", s.board.position));
}

pub(super) fn open(s: &mut Studio, tx: &mut Tx) {
    s.open_local_library();
    s.screen = Screen::Board;
    s.status.clear();
    s.board.cues = snapshot(s);
    select(s, 0, tx);
}

pub(super) fn add_imports(s: &mut Studio, start: usize, tx: &mut Tx) {
    let pos = s.draft_shortlist.len();
    let count = (s.assets.len() - start).min(draft::SHORTLIST_LIMIT.saturating_sub(pos));
    if count > 0 {
        s.draft_shortlist.extend(start..start + count);
        s.board.cues = snapshot(s);
        select(s, pos, tx);
    }
    s.status = if start + count < s.assets.len() {
        "The board holds 12 shots. Extra images are in Local imports.".into()
    } else {
        "Added to the storyboard and draft.".into()
    };
}

fn example(s: &mut Studio, tx: &mut Tx) {
    if !s.draft_shortlist.is_empty() {
        return;
    }
    let sequence = [
        (
            1,
            3,
            "Start wide on the relay tower. Follow the blowing sand to the right.",
        ),
        (
            2,
            2,
            "Cut straight down to the salt. Match the dark rock to the tower.",
        ),
        (
            3,
            4,
            "Move slowly towards the violet beacon. Keep the mountains still.",
        ),
        (
            4,
            3,
            "Follow the light down through the ferns to the circular doorway.",
        ),
        (
            0,
            3,
            "Cut to the ring on the beach. Hold on the sun until the last frame.",
        ),
    ];
    s.draft_shortlist = sequence.iter().map(|&(i, _, _)| i).collect();
    s.board.cues = sequence
        .into_iter()
        .map(|(i, seconds, text)| Cue {
            asset: s.assets[i].id.clone(),
            seconds,
            direction: text.into(),
        })
        .collect();
    s.touch();
    s.save_draft();
    select(s, 0, tx);
}

fn adjust(s: &mut Studio, tx: &mut Tx, delta: i32) {
    let Some(i) = current(s) else { return };
    let id = s.assets[i].id();
    if let Some(c) = s.board.cues.iter_mut().find(|c| &c.asset == id) {
        c.seconds = c.seconds.saturating_add_signed(delta).clamp(1, 30);
        c.direction = s.board.edit.text.clone();
        s.board.until = None;
        s.board.remaining = None;
        s.status.clear();
        s.touch();
        s.working.pending(tx);
    }
}

fn reorder(s: &mut Studio, tx: &mut Tx, delta: isize) {
    let pos = s.board.position;
    let next = pos.saturating_add_signed(delta);
    if next != pos && next < s.draft_shortlist.len() {
        s.draft_shortlist.swap(pos, next);
        s.touch();
        select(s, next, tx);
        s.status.clear();
        s.save_draft();
    }
}

fn start(s: &mut Studio, tx: &mut Tx) {
    if let Some(end) = s.board.until.take() {
        s.board.remaining = Some((end - tx.clock()).max(0.));
        return;
    }
    if s.board.remaining.is_none() && s.board.position + 1 == s.draft_shortlist.len() {
        select(s, 0, tx);
    }
    if let Some(i) = current(s) {
        tx.blur();
        let until = tx.clock()
            + s.board
                .remaining
                .take()
                .unwrap_or_else(|| s.board.cue(s.assets[i].id()).seconds as f64);
        s.board.until = Some(until);
        tx.wake_at(until);
    }
}

pub(super) fn poll(s: &mut Studio, time: f64, tx: &mut Tx) -> bool {
    if s.screen != Screen::Board {
        s.board.until = None;
        s.board.remaining = None;
        return false;
    }
    let mut changed = false;
    // An agent can replace the shortlist while the board is open.
    if s.board.cues.len() != s.draft_shortlist.len()
        || s.draft_shortlist
            .iter()
            .any(|&i| !s.board.cues.iter().any(|c| c.asset == s.assets[i].id))
    {
        s.board.cues = snapshot(s);
        select(s, 0, tx);
        changed = true;
    }
    while let Some(end) = s.board.until {
        if time < end {
            tx.wake_at(end);
            break;
        }
        changed = true;
        if s.board.position + 1 >= s.draft_shortlist.len() {
            s.board.until = None;
            s.board.remaining = None;
            break;
        }
        select(s, s.board.position + 1, tx);
        if let Some(i) = current(s) {
            s.board.until = Some(end + s.board.cue(s.assets[i].id()).seconds as f64);
        }
    }
    changed
}

pub(super) fn keyboard(s: &mut Studio, event: &KeyEvent, tx: &mut Tx) -> bool {
    if tx.focused() == Some("shot-direction") {
        return false;
    }
    match event.key {
        Key::Left => select(s, s.board.position.saturating_sub(1), tx),
        Key::Right => select(s, s.board.position + 1, tx),
        Key::Command('s') => save(s, tx),
        _ => return false,
    }
    true
}

enum Source {
    Loaded(Arc<[u8]>),
    Linked(PathBuf, Option<Provenance>),
}

fn collect(s: &Studio) -> Result<Vec<(Source, Cue)>, &'static str> {
    if s.draft_shortlist.is_empty() {
        return Err("Keep a print with your draft first.");
    }
    snapshot(s)
        .into_iter()
        .zip(&s.draft_shortlist)
        .map(|(cue, &i)| {
            if cue.direction.chars().count() > 2000 {
                return Err("Shorten each shot direction to 2,000 characters before saving.");
            }
            let asset = &s.assets[i];
            let source = if let Some(pic) = asset.picture() {
                Source::Loaded(pic.bytes.clone())
            } else if let Some(path) = asset.path() {
                Source::Linked(path.to_owned(), asset.provenance.clone())
            } else {
                return Err("Open the missing print in your library or remove it from the board.");
            };
            Ok((source, cue))
        })
        .collect()
}

fn render(items: Vec<(Source, Cue)>) -> std::io::Result<Arc<[u8]>> {
    use std::io::Error;
    let mut images = Vec::new();
    for (source, cue) in items {
        let bytes = match source {
            Source::Loaded(bytes) => bytes,
            Source::Linked(path, link) => {
                let file = read_original(&path).map_err(|_| Error::other("Missing original"))?;
                if link.is_some_and(|p| !p.matches(&blake3::hash(&file.bytes))) {
                    return Err(Error::other("Original changed"));
                }
                file.bytes
            }
        };
        images.push((bytes, cue));
    }
    let shots: Vec<_> = images
        .iter()
        .map(|(bytes, c)| board_export::Shot {
            bytes,
            seconds: c.seconds,
            direction: &c.direction,
        })
        .collect();
    board_export::encode(&shots)
        .map(Arc::from)
        .map_err(Error::other)
}

fn save(s: &mut Studio, tx: &mut Tx) {
    if !matches!(s.local_export, LocalExport::Idle) {
        return;
    }
    s.board.until = None;
    s.board.remaining = None;
    let items = match collect(s) {
        Ok(items) => items,
        Err(message) => {
            s.status = message.into();
            return;
        }
    };
    s.local_export = LocalExport::ChooseDestination;
    s.status.clear();
    tx.save_file(
        FileDialogOptions {
            title: "Save storyboard with previews and shot directions".into(),
            file_name: Some("storyboard.html".into()),
            ..Default::default()
        }
        .filter("Offline storyboard", &["html"]),
        move |s: &mut Studio, result, _| {
            s.local_export = LocalExport::Idle;
            match result {
                Ok(Some(path))
                    if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("html")) =>
                {
                    match OriginalWrite::produce(path, s.wake.clone(), move || render(items)) {
                        Ok(write) => s.local_export = LocalExport::WriteBoard(write),
                        Err(_) => s.status = "Couldn’t start saving. Try another folder.".into(),
                    }
                }
                Ok(Some(_)) => s.status = "Choose a filename ending in .html.".into(),
                Err(_) => s.status = "Couldn’t open the Save dialog.".into(),
                Ok(None) => {}
            }
        },
    );
}

fn clock(t: u32) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}

pub(super) fn view(s: &Studio, p: Ink) -> El {
    let base = col()
        .key("board")
        .grow(1.)
        .min_w(0.)
        .h_full()
        .padding(20.)
        .gap(14.);
    let Some(i) = current(s) else {
        let mut samples = row().gap(8.).w_full().grow(1.);
        for i in [1, 2, 3, 4, 0] {
            if let Some(asset) = s.assets.get(i) {
                samples = samples.child(
                    el().grow(1.)
                        .min_w(0.)
                        .h_full()
                        .child(thumbnail(s, asset, p)),
                );
            }
        }
        return base.child(label("Storyboard",34.,700.,p.primary))
        .child(label("Play your prints in sequence",22.,600.,p.primary))
        .child(label("Drop up to 12 images here or choose Keep with draft in the library. Set each shot’s timing and send the board to anyone with a browser.",15.,450.,p.muted).wrap())
        .child(samples)
        .child(label("Afterlight    /    Five shots    /    15 seconds",16.,600.,p.primary))
        .child(label("Follow a signal from the dunes to the coast. Add five images to your empty shortlist and keep your current brief.",14.,450.,p.muted).wrap())
        .child(row().gap(8.).child(action("board-example","Use Afterlight",p,true,example)).child(action("board-library","Choose prints",p,false,|s,_|s.show_shelf(Shelf::Archive))).child(action("board-import","Add image",p,false,file_open)))
        .child(label(&s.status,13.,500.,p.muted).wrap());
    };
    let asset = &s.assets[i];
    let cues = snapshot(s);
    let pos = s.board.position;
    let cue = &cues[pos];
    let total: u32 = cues.iter().map(|c| c.seconds).sum();
    let mut elapsed = 0;
    let mut strip = row()
        .key("board-strip")
        .role("listbox")
        .gap(8.)
        .w_full()
        .h(121.)
        .scroll_x();
    for (j, (&index, shot)) in s.draft_shortlist.iter().zip(&cues).enumerate() {
        let a = &s.assets[index];
        strip = strip.child(
            col()
                .key(format!("shot-{j}"))
                .role("option")
                .label(format!(
                    "Shot {}, {}, {} seconds",
                    j + 1,
                    a.title,
                    shot.seconds
                ))
                .focusable(true)
                .focus_selected(j == pos)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .w(120.)
                .h(106.)
                .gap(5.)
                .padding(4.)
                .radius(10.)
                .border(2., if j == pos { p.accent } else { p.line })
                .child(el().w_full().h(69.).child(thumbnail(s, a, p)))
                .child(label(
                    format!("{:02}    {}    {}s", j + 1, clock(elapsed), shot.seconds),
                    12.,
                    600.,
                    if j == pos { p.accent } else { p.primary },
                ))
                .on_press_tx(move |s: &mut Studio, tx| select(s, j, tx)),
        );
        elapsed += shot.seconds;
    }
    let mut tools = col()
        .w(268.)
        .gap(10.)
        .child(label(
            format!("SHOT {:02}   /   {:02}", pos + 1, cues.len()),
            12.,
            700.,
            p.accent,
        ))
        .child(label(&asset.title, 19., 650., p.primary).truncate())
        .child(
            row()
                .items_center()
                .gap(12.)
                .child(action("shorter", "− 1s", p, false, |s, tx| {
                    adjust(s, tx, -1)
                }))
                .child(label(format!("{} sec", cue.seconds), 15., 600., p.primary))
                .child(action("longer", "+ 1s", p, false, |s, tx| adjust(s, tx, 1))),
        )
        .child(label("Shot direction", 14., 600., p.primary))
        .child(
            text_input(&s.board.edit, TextStyle::new(14., 450.))
                .key("shot-direction")
                .label("Shot direction")
                .placeholder("What moves? Where does the shot end?", p.muted)
                .w_full()
                .h(94.)
                .padding(10.)
                .radius(8.)
                .fill(p.field)
                .color(p.primary)
                .wrap()
                .on_edit(|s: &mut Studio| &mut s.board.edit)
                .on_input_change(|s: &mut Studio, tx| adjust(s, tx, 0)),
        )
        .child(
            row()
                .gap(6.)
                .child(action("copy-shot", "Copy direction", p, false, |s, tx| {
                    if !s.board.edit.text.trim().is_empty() {
                        tx.copy(s.board.edit.text.clone());
                        s.status = "Direction copied.".into()
                    } else {
                        s.status = "Write a direction first.".into()
                    }
                }))
                .child(action(
                    "board-web",
                    if s.hosted.connected() {
                        "Web Prints"
                    } else {
                        "Connect Prints"
                    },
                    p,
                    false,
                    hosted::open_web,
                )),
        );
    let mut order = row().gap(6.);
    if pos > 0 {
        order = order.child(action("earlier", "Earlier", p, false, |s, tx| {
            reorder(s, tx, -1)
        }))
    }
    if pos + 1 < cues.len() {
        order = order.child(action("later", "Later", p, false, |s, tx| {
            reorder(s, tx, 1)
        }))
    }
    tools = tools.child(
        order.child(action("board-remove", "Remove", p, false, move |s, tx| {
            draft::toggle(s, i);
            s.board.cues = snapshot(s);
            select(s, pos, tx)
        })),
    );
    let status = if matches!(s.local_export, LocalExport::WriteBoard(_)) {
        "Saving storyboard…"
    } else if !s.status.is_empty() {
        s.status.as_str()
    } else {
        s.working.status()
    };
    base.child(row().items_center().gap(12.)
        .child(label("Storyboard",30.,680.,p.primary)).child(label(clock(total),19.,600.,p.accent)).child(el().grow(1.))
        .child(action("board-play",if s.board.until.is_some(){"Pause"}else{"Play"},p,false,start))
        .child(action("board-import","Add image",p,false,file_open))
        .child(action("board-open","Open print",p,false,move|s,tx|draft::open(s,i,tx)))
        .child(action("board-save","Save HTML",p,true,save)))
    .child(row().gap(18.).grow(1.).min_h(0.).w_full().child(el().grow(1.).min_w(0.).h_full().child(photo(s,asset,SurfaceFit::Fit,p))).child(tools))
    .child(strip)
    .child(label("HTML includes every preview and shot direction. Your original files and prompt draft stay here.",13.,450.,p.muted).wrap())
    .child(label(status,13.,550.,p.primary).role("status").wrap())
}
