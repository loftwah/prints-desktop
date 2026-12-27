//! Drive the application view without launching a window or reading a user profile.
use super::*;
use rune::{Env, Runtime};

struct AppTest(Runtime<Studio>);

impl AppTest {
    fn new(size: (f32, f32), light: bool) -> Self {
        let mut studio = Studio::with_preferences(Prefs::memory(), false);
        studio.theme_light = light;
        // Load the real bundled collection once per test process. Clone only
        // the records and shared pixel handles. Each test owns its own edits,
        // preferences, cache for local imports and runtime.
        static BUNDLED: std::sync::OnceLock<Vec<Print>> = std::sync::OnceLock::new();
        studio.assets = BUNDLED
            .get_or_init(|| {
                let mut source = Studio::with_preferences(Prefs::memory(), false);
                source.load(Arc::new(|| {}));
                source.assets
            })
            .clone();
        studio.cache = Some(Arc::new(ImageCache::new(Arc::new(|| {}))));
        let mut rt = Runtime::new(studio, view, size, Env::new(!light, 1.0));
        rt.on_key = Some(keyboard);
        rt.set_system_reduced_motion(true);
        rt.frame(0.);
        Self(rt)
    }

    fn check(&self, present: &[&str], absent: &[&str]) {
        for (keys, expected) in [(present, true), (absent, false)] {
            for &key in keys {
                assert_eq!(self.0.find(key).is_some(), expected, "{key}");
            }
        }
    }

    fn click(&mut self, key: &str) {
        let (x, y) = self.0.find(key).unwrap_or_else(|| panic!("missing {key}"));
        self.0.pointer_down(x, y);
        self.0.pointer_up(x, y);
        self.0.frame(1. / 60.);
    }

    fn key(&mut self, key: Key) {
        self.0.key(KeyEvent {
            key,
            mods: Default::default(),
        });
        self.0.frame(1. / 60.);
    }

    fn selected(&self, i: usize) {
        assert_eq!(self.0.state.selected, Some(i));
        let keys: Vec<_> = self
            .0
            .elements()
            .into_iter()
            .filter(|e| {
                !e.exiting
                    && e.item_selected
                    && e.key.as_deref().is_some_and(|k| k.starts_with("print-"))
            })
            .map(|e| e.key.clone().unwrap())
            .collect();
        assert_eq!(keys, [format!("print-{i}")]);
        self.check(&["featured-image", "preview"], &[]);
    }

    fn archive(&mut self) {
        self.selected(AFTERLIGHT.len());
        self.check(
            &["compare-editions", "inspector", "contact-sheet"],
            &["full-view"],
        );
        self.click("compare-editions");
        self.check(&["campaign-comparison", "close-comparison"], &["gallery"]);
        let linked = self.0.state.viewer.linked();
        self.click("viewer-link");
        assert_ne!(self.0.state.viewer.linked(), linked);
        self.click("compare-square");
        assert!(self.0.state.comparison_square);
        self.check(&[], &["comparison-solid", "viewer-controls"]);
        self.click("compare-square");
        self.click("comparison-solid");
        assert!(self.0.state.comparison_solid);
        self.key(Key::Escape);
        self.selected(AFTERLIGHT.len());
        self.click("inspector-toggle");
        self.check(&["gallery"], &["inspector", "favourite"]);
        self.click("inspector-toggle");
        self.check(&["inspector", "favourite"], &[]);
    }

    fn samples(&mut self) {
        self.click("afterlight");
        for i in 0..AFTERLIGHT.len() {
            self.click(&format!("print-{i}"));
            self.selected(i);
        }
        self.click("print-2");
        self.click("preview");
        self.check(
            &["full-view", "close-preview", "export-preview"],
            &["gallery", "navigation"],
        );
        self.click("viewer-zoom-in");
        assert!(self.0.state.viewer.zoomed(0));
        self.key(Key::Right);
        assert_eq!(self.0.state.selected, Some(2));
        self.click("viewer-fit");
        assert!(!self.0.state.viewer.zoomed(0));
        self.key(Key::Right);
        assert_eq!(self.0.state.selected, Some(3));
        self.key(Key::Left);
        self.key(Key::Escape);
        self.selected(2);
        self.click("featured-image");
        self.click("close-preview");
        self.selected(2);
        self.click("favourite");
        self.click("favourites");
        self.selected(2);
        assert_eq!(self.0.state.visible(), [2]);
        self.click("favourite");
        self.check(&["gallery"], &["preview", "inspector", "export"]);
        assert!(self.0.state.favourites.is_empty());
    }

    fn search_and_draft(&mut self) {
        self.click("afterlight");
        self.click("search-input");
        self.0.paste("no-such-study-999");
        self.0.frame(1. / 60.);
        self.check(&["search-input"], &["featured-image", "export"]);
        assert!(self.0.state.visible().is_empty());
        self.key(Key::Escape);
        self.selected(0);
        self.click("keep-with-draft");
        assert_eq!(self.0.state.draft_shortlist, [0]);
        self.click("draft");
        self.check(&["draft-open-0", "draft-remove-0"], &[]);
        self.click("draft-remove-0");
        self.check(&["draft-shortlist"], &["draft-open-0", "draft-remove-0"]);
        assert!(self.0.state.draft_shortlist.is_empty());
        self.click("afterlight");
        self.click("use-prompt");
        self.check(&["draft-view", "draft-input", "save-draft"], &["gallery"]);
        assert!(self.0.state.draft.text.contains(AFTERLIGHT[0].prompt));
        self.click("clear-draft");
        assert!(self.0.state.draft.text.is_empty());
        self.click("draft-input");
        self.0.paste("A light in the window");
        self.0.frame(1. / 60.);
        self.click("save-draft");
        self.click("imports");
        self.check(&["import"], &["inspector", "preview"]);
        self.click("draft");
        assert_eq!(self.0.state.draft.text, "A light in the window");
    }

    fn missing_original(&mut self) {
        self.0.state.open_local_library();
        let mut print = Print::linked(
            PathBuf::from("/nonexistent/sample.jpg"),
            None,
            AssetId::bundled("fixture", "sample.jpg"),
        );
        let Original::Linked { available, .. } = &mut print.original else {
            unreachable!()
        };
        *available = false;
        self.0.state.assets.push(print);
        self.click("imports");
        self.check(
            &["locate-original", "refresh-original", "remove-local"],
            &["export"],
        );
        self.click("remove-local");
        self.check(
            &["import"],
            &["locate-original", "inspector", "remove-local"],
        );
        assert!(self.0.state.visible().is_empty());
    }

    fn storyboard(&mut self) {
        self.0.poll = Some(super::poll);
        self.click("storyboard");
        self.check(&["board-example", "board-import"], &["board-save"]);
        self.click("board-example");
        self.check(&["shot-4", "board-save", "shot-direction"], &["shot-5"]);
        assert_eq!(self.0.state.draft_shortlist, [1, 2, 3, 4, 0]);
        self.click("longer");
        self.click("later");
        assert_eq!(board::current(&self.0.state), Some(1));
        self.check(&["earlier"], &[]);
        self.click("earlier");
        self.click("board-play");
        // Run a frame at each observation point. The poll loop uses Rune's
        // virtual clock, so rendering 300 idle frames would only slow CI.
        self.0.frame(3.5);
        assert_eq!(board::current(&self.0.state), Some(1));
        self.click("board-play");
        self.0.frame(0.75);
        assert_eq!(board::current(&self.0.state), Some(1));
        self.click("board-play");
        self.0.frame(0.75);
        assert_eq!(board::current(&self.0.state), Some(2));
        self.click("shot-3");
        self.key(Key::Right);
        assert_eq!(board::current(&self.0.state), Some(0));
        self.click("board-remove");
        assert_eq!(self.0.state.draft_shortlist, [1, 2, 3, 4]);
        self.click("board-open");
        self.selected(4);
    }

    fn navigation(&mut self) {
        self.click("hosted-library");
        self.check(
            &["connection-view", "connect-hosted", "prints-key"],
            &["hosted-view", "disconnect-hosted"],
        );
        self.click("agent-access");
        self.check(&["agent-view"], &["connection-view", "gallery"]);
        self.click("connection");
        self.check(&["connection-view"], &["agent-view"]);
        self.key(Key::Escape);
        self.check(&["gallery"], &["connection-view"]);
        let light = self.0.state.theme_light;
        self.click("theme");
        assert_ne!(self.0.state.theme_light, light);
        self.click("creative-archive");
        self.selected(AFTERLIGHT.len());
    }
}

macro_rules! window {
    ($name:ident, $size:expr, $light:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn storyboard() {
                AppTest::new($size, $light).storyboard();
            }
            #[test]
            fn archive() {
                AppTest::new($size, $light).archive();
            }
            #[test]
            fn samples() {
                AppTest::new($size, $light).samples();
            }
            #[test]
            fn search_and_draft() {
                AppTest::new($size, $light).search_and_draft();
            }
            #[test]
            fn missing_original() {
                AppTest::new($size, $light).missing_original();
            }
            #[test]
            fn navigation() {
                AppTest::new($size, $light).navigation();
            }
        }
    };
}

window!(minimum_dark, (940., 660.), false);
window!(default_light, (1350., 830.), true);

#[test]
fn copy_selected_still_and_preserve_clipboard_on_refusal() {
    let mut app = AppTest::new((940., 660.), false);
    let board = rune::clipboard::memory();
    app.0.use_clipboard(&board);
    app.click("preview");
    app.check(&["copy-image"], &[]);
    let index = app.0.state.selected.unwrap();
    let picture = app.0.state.original(&app.0.state.assets[index]).unwrap();
    picture.image.wait().unwrap();
    let (w, h, rgba) = picture.image.to_rgba().unwrap();
    app.click("copy-image");
    let content = board.content().unwrap();
    let image = content.image().unwrap();
    assert_eq!(image.size(), (w, h));
    assert_eq!(
        image::load_from_memory(image.png())
            .unwrap()
            .to_rgba8()
            .as_raw(),
        &rgba
    );
    assert!(content.text().is_empty() && content.files().is_empty());
    app.0.frame(1. / 60.);
    assert_eq!(app.0.state.status, "Image copied.");
    let revision = board.revision();
    app.0.secondary_down(460., 300.);
    app.0.secondary_up(460., 300.);
    app.0.frame(0.);
    assert!(app.0.popup_menu().is_some());
    app.0.state.step(1);
    app.0.resolve_popup(Some("copy-image")).unwrap();
    app.0.frame(0.);
    assert_eq!(board.revision(), revision);
    assert!(app.0.state.status.starts_with("The print changed"));
    assert_ne!(app.0.state.selected, Some(index));
    app.0
        .state
        .original(&app.0.state.assets[app.0.state.selected.unwrap()])
        .unwrap()
        .image
        .wait()
        .unwrap();
    board.fail_writes(Some("test refusal"));
    app.key(Key::Command('c'));
    app.0.frame(1. / 60.);
    assert_eq!(board.revision(), revision);
    assert!(app.0.state.status.starts_with("Couldn’t copy"));
    app.0.state.status.clear();
    app.0.secondary_down(460., 300.);
    app.0.secondary_up(460., 300.);
    app.0.frame(0.);
    app.0.resolve_popup(Some("copy-image")).unwrap();
    app.0.frame(0.);
    app.0.frame(0.);
    assert_eq!(board.revision(), revision);
    assert!(app.0.state.status.starts_with("Couldn’t copy"));
    board.fail_writes(None);
    let index = app.0.state.selected.unwrap();
    let identity: Identity=serde_json::from_str(r#"{"origin":"https://fixture.invalid","installation":"prints","computer":"one","output":"art","created_at":42}"#).unwrap();
    app.0.state.assets[index].original = Original::Hosted {
        identity: identity.clone(),
        picture: None,
    };
    app.key(Key::Command('c'));
    app.0.frame(1. / 60.);
    assert_eq!(board.revision(), revision);
    let mut encoded = std::io::Cursor::new(Vec::new());
    let pixels = image::RgbaImage::from_raw(2, 1, vec![0, 0, 0, 0, 255, 0, 0, 128]).unwrap();
    pixels
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    let picture = Picture::new(
        encoded.into_inner().into(),
        app.0.state.cache.as_ref().unwrap(),
    );
    picture.image.wait().unwrap();
    app.0.state.assets[index].original = Original::Hosted {
        identity,
        picture: Some(picture),
    };
    app.key(Key::Command('c'));
    app.0.frame(1. / 60.);
    let copied = board.content().unwrap();
    assert_eq!(
        image::load_from_memory(copied.image().unwrap().png())
            .unwrap()
            .to_rgba8(),
        pixels
    );
    assert!(copied.text().is_empty() && copied.files().is_empty());
}

#[test]
fn oversized_and_corrupt_originals_cannot_be_copied() {
    let cache = ImageCache::new(Arc::new(|| {}));
    let mut encoded = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(8193, 1)
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    for bytes in [encoded.into_inner(), b"\x89PNG\r\n\x1a\ninvalid".to_vec()] {
        assert!(Picture::new(bytes.into(), &cache).image.wait().is_err());
    }
}

#[test]
fn solid_controls_follow_the_user_across_views_and_respect_system_overrides() {
    let mut app = AppTest::new((940.0, 660.0), false);
    app.click("solid-controls");
    assert!(app.0.state.comparison_solid);
    app.click("compare-editions");
    app.click("comparison-solid");
    app.key(Key::Escape);
    assert!(!app.0.state.comparison_solid);
    app.0.set_system_reduced_transparency(true);
    app.0.frame(1.0 / 60.0);
    app.click("solid-controls");
    assert!(!app.0.state.comparison_solid);
    app.0.set_system_reduced_transparency(false);
    app.0.set_system_increased_contrast(true);
    app.0.frame(1.0 / 60.0);
    app.click("solid-controls");
    assert!(!app.0.state.comparison_solid);
    app.0.set_system_increased_contrast(false);
    app.0.frame(1.0 / 60.0);
    app.click("solid-controls");
    assert!(app.0.state.comparison_solid);
}
