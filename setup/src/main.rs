//! OrganDonor-Setup: a small window round `install`. Without one, for tests and scripts:
//!   OrganDonor-Setup --quiet --port <the port's folder> [--game <game folder>]
#![windows_subsystem = "windows"]
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use odsetup::install::{self, Event, Left};
use odsetup::port::{self, Port};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const W: f32 = 940.0;
const H: f32 = 612.0;
const SIDE: f32 = 370.0;
const INK: Color32 = Color32::from_rgb(16, 16, 19);
const CARD: Color32 = Color32::from_rgb(25, 25, 30);
const LINE: Color32 = Color32::from_rgb(48, 48, 56);
const TEXT: Color32 = Color32::from_rgb(238, 238, 242);
const DIM: Color32 = Color32::from_rgb(150, 150, 160);
const RED: Color32 = Color32::from_rgb(200, 22, 18);
const HOT: Color32 = Color32::from_rgb(226, 38, 30);
const GOOD: Color32 = Color32::from_rgb(104, 200, 120);
const BAD: Color32 = Color32::from_rgb(240, 110, 100);
const WARN: Color32 = Color32::from_rgb(232, 178, 84);
const ISSUES: &str = "https://github.com/sKarreku/organ-donor/issues";

#[derive(Default, Clone, PartialEq)]
enum At { #[default] Ready, Working, Done(Vec<Left>), Failed(String) }
#[derive(Default, Clone)]
struct State { at: At, looking: bool, copied: Option<usize>, models: (usize, usize), badges: (usize, usize), notes: Vec<String> }

struct App { port: Option<Result<Port, String>>, game: Option<PathBuf>, state: Arc<Mutex<State>>, head: egui::TextureHandle, shown: [f32; 2], said: String, shot: Option<(String, u32)> }
fn font(size: f32) -> FontId { FontId::new(size, FontFamily::Proportional) }
fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("bold".into())) }
fn picture(b: &[u8]) -> egui::ColorImage {
    let mut r = png::Decoder::new(std::io::Cursor::new(b)).read_info().unwrap();
    let mut o = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut o).unwrap();
    let size = [i.width as usize, i.height as usize];
    if i.color_type == png::ColorType::Rgba { egui::ColorImage::from_rgba_unmultiplied(size, &o) } else { egui::ColorImage::from_rgb(size, &o) }
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>, at: Option<PathBuf>, game: Option<PathBuf>) -> App {
        // Windows' own letters, as everywhere else on the PC
        let mut f = egui::FontDefinitions::default();
        let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into())).join("Fonts");
        let mut has = vec![];
        for (name, file) in [("plain", "segoeui.ttf"), ("semi", "seguisb.ttf")] { if let Ok(b) = std::fs::read(dir.join(file)) { f.font_data.insert(name.into(), Arc::new(egui::FontData::from_owned(b))); has.push(name) } }
        let rest = f.families[&FontFamily::Proportional].clone();
        let with = |n: &str| has.iter().filter(|x| **x == n).map(|x| x.to_string()).chain(rest.iter().cloned()).collect::<Vec<_>>();
        f.families.insert(FontFamily::Name("bold".into()), with("semi"));
        f.families.insert(FontFamily::Proportional, with("plain"));
        cc.egui_ctx.set_fonts(f);
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        let head = cc.egui_ctx.load_texture("head", picture(include_bytes!("../art/head.png")), egui::TextureOptions::LINEAR);
        let port = at.map(|p| port::find(&p)).or_else(|| install::around().map(Ok));
        let game = game.or_else(|| port.as_ref()?.as_ref().ok().and_then(port::game));
        let shot = std::env::var("OD_SHOT").ok().map(|s| (s, 0));
        let mut a = App { port, game, state: Default::default(), head, shown: [0.0; 2], said: String::new(), shot };
        if a.shot.is_some() { a.pose() }
        a
    }
    /// For our own pictures of the window (OD_SHOT=state|file.png; three parts: with folders as anybody's).
    fn pose(&mut self) {
        let mut s = State { models: (0, 2469), badges: (0, 71), ..Default::default() };
        match self.shot.as_ref().unwrap().0.split('|').next().unwrap() {
            "working" => { s.at = At::Working; s.models = (1532, 2469) }
            "badges" => { s.at = At::Working; s.models = (2469, 2469); s.badges = (29, 71) }
            "left" => { s.at = At::Done(vec![Left::ViceHook, Left::Host]); s.models = (2469, 2469); s.badges = (71, 71) }
            "done" => { s.at = At::Done(vec![]); s.models = (2469, 2469); s.badges = (71, 71) }
            "failed" => s.at = At::Failed("this is another version of the game (its program is number 1794000000). ORGAN DONOR 1.0.0 is made for 1.0.2.1 only".into()),
            "empty" => { self.port = None; self.game = None }
            "wrong" => self.port = Some(Err("That's the game itself. Choose the port you play it with".into())),
            _ => {}
        }
        if self.anybody() {
            let new = self.shot.as_ref().unwrap().0.ends_with("new");
            let root = PathBuf::from(if new { "C:\\Games\\Tequila" } else { "C:\\Games\\larp-more-better" });
            self.port = Some(Ok(Port { name: if new { "Tequila".into() } else { port::TESTED.into() }, mods: root.join("mods"), root, tested: !new }));
            self.game = Some("C:\\Games\\Your game".into())
        }
        *self.state.lock().unwrap() = s;
    }
    fn anybody(&self) -> bool { self.shot.as_ref().is_some_and(|s| s.0.split('|').count() > 2) }
    fn start(&mut self, ctx: &egui::Context) {
        let (Some(Ok(port)), Some(game)) = (self.port.clone(), self.game.clone()) else { return };
        let (state, ctx) = (self.state.clone(), ctx.clone());
        *state.lock().unwrap() = State { at: At::Working, ..Default::default() };
        self.said.clear();
        std::thread::spawn(move || {
            let tell = |e: Event| {
                let mut s = state.lock().unwrap();
                match e {
                    Event::Copied(n) => s.copied = Some(n),
                    Event::Looking => s.looking = true,
                    Event::Models(n, of) => { s.looking = false; s.models = (n.max(s.models.0), of) }
                    Event::Badges(n, of) => s.badges = (n.max(s.badges.0), of),
                    Event::Note(t) => s.notes.push(t),
                }
                drop(s);
                ctx.request_repaint();
            };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| install::run(&port, &game, &tell)));
            state.lock().unwrap().at = match r { Ok(Ok(l)) => At::Done(l), Ok(Err(e)) => At::Failed(format!("{e:#}")), Err(_) => At::Failed("something unexpected happened. Try again, and if it happens again, open an issue on GitHub".into()) };
            ctx.request_repaint();
        });
    }
}
/// A button; true: pressed.
fn button(ui: &mut egui::Ui, id: &str, r: Rect, text: &str, on: bool, main: bool) -> bool {
    let a = ui.interact(r, egui::Id::unique(id), if on { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let (fill, line, ink) = if !on { (CARD, LINE, DIM) } else if main { (if a.hovered() { HOT } else { RED }, Color32::TRANSPARENT, Color32::WHITE) } else { (if a.hovered() { LINE } else { CARD }, LINE, TEXT) };
    p.rect(r, 6.0, fill, Stroke::new(1.0, line), StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, text, if main { bold(17.0) } else { font(13.5) }, ink);
    if on && a.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand) }
    if a.has_focus() { ui.painter().rect_stroke(r.expand(2.0), 7.0, Stroke::new(1.0, DIM), StrokeKind::Outside); }
    a.clicked()
}
/// Text no wider than `w`: its middle goes when it's too long (a path's ends say the most).
fn short(ui: &egui::Ui, s: &str, f: FontId, w: f32) -> String {
    let wide = |s: &str| ui.painter().layout_no_wrap(s.into(), f.clone(), TEXT).size().x;
    if wide(s) <= w { return s.into() }
    let c: Vec<char> = s.chars().collect();
    for n in (6..c.len()).rev() { let a = n / 3; let t: String = c[..a].iter().chain(['\u{2026}'].iter()).chain(c[c.len() - (n - a)..].iter()).collect(); if wide(&t) <= w { return t } }
    s.chars().take(6).collect()
}
fn wrapped(ui: &egui::Ui, at: Pos2, w: f32, s: &str, f: FontId, c: Color32) -> f32 {
    let g = ui.painter().layout(s.into(), f, c, w);
    let h = g.size().y;
    ui.painter().galley(at, g, c);
    h
}
fn number(n: usize) -> String { if n >= 1000 { format!("{},{:03}", n / 1000, n % 1000) } else { n.to_string() } }
fn open(what: &str) { let _ = std::process::Command::new("explorer").arg(what).spawn(); }

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let s = self.state.lock().unwrap().clone();
        let working = s.at == At::Working;
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0.0, INK);
        // ---- the heart
        let side = Rect::from_min_size(all.min, Vec2::new(SIDE, all.height()));
        ui.painter().rect_filled(side, 0.0, Color32::BLACK);
        let w = SIDE - 44.0;
        let head = Rect::from_min_size(side.min + Vec2::new(22.0, 112.0), Vec2::new(w, w * 0.75));
        ui.painter().image(self.head.id(), head, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        ui.painter().text(Pos2::new(side.center().x, head.max.y + 26.0), Align2::CENTER_CENTER, "Engine swaps for story mode", font(14.0), DIM);
        ui.painter().text(Pos2::new(side.center().x, side.max.y - 26.0), Align2::CENTER_CENTER, format!("Version {}  \u{00B7}  a mod by sKarreku", env!("CARGO_PKG_VERSION")), font(12.5), Color32::from_rgb(110, 110, 120));

        let (l, r) = (all.min.x + SIDE + 34.0, all.max.x - 34.0);
        let mut y = all.min.y + 30.0;
        ui.painter().text(Pos2::new(l, y), Align2::LEFT_TOP, "Setup", bold(25.0), TEXT);
        y += 37.0;
        y += wrapped(ui, Pos2::new(l, y), r - l, "Builds the mod's engines and badges out of your own copy of the game. Your game's files are only read, never changed.", font(13.5), DIM) + 16.0;
        // ---- the two folders
        let ok_game = self.anybody() || self.game.as_deref().is_some_and(install::is_game);
        let known = self.port.as_ref().and_then(|p| p.as_ref().ok()).cloned();
        for k in 0..2 {
            let high = if k == 0 { 68.0 } else { 50.0 };
            let row = Rect::from_min_max(Pos2::new(l, y), Pos2::new(r, y + high));
            let room = row.width() - 128.0;
            let (name, value, ok, wrong) = if k == 0 {
                let want = "Its folder: larp-more-better, Tequila, Vodka or any other port";
                match &self.port { None => ("The port you play with", (want.to_string(), DIM), false, false), Some(Ok(p)) => ("The port you play with", (p.root.display().to_string(), TEXT), true, false), Some(Err(e)) => ("The port you play with", (e.clone(), BAD), false, true) }
            } else {
                match &self.game { None => ("Your game", (format!("The folder with {}", odsetup::EXE), DIM), false, false), Some(p) if ok_game => ("Your game", (p.display().to_string(), TEXT), true, false), Some(p) => ("Your game", (format!("Not in {}", p.display()), BAD), false, true) }
            };
            ui.painter().rect(row, 6.0, CARD, Stroke::new(1.0, if wrong { BAD } else { LINE }), StrokeKind::Inside);
            ui.painter().text(row.min + Vec2::new(14.0, 8.0), Align2::LEFT_TOP, name, font(12.0), DIM);
            ui.painter().text(row.min + Vec2::new(14.0, 24.0), Align2::LEFT_TOP, short(ui, &value.0, font(14.0), room), font(14.0), value.1);
            if k == 0 {
                let (t, c) = match &known { Some(p) if p.tested => (format!("{}: tested, works", p.name), GOOD), Some(p) => (format!("{}: not tested yet, it may not work", p.name), WARN), None => (format!("Tested with {}. Others: not yet", port::TESTED), DIM) };
                ui.painter().text(row.min + Vec2::new(14.0, 45.0), Align2::LEFT_TOP, short(ui, &t, font(12.5), room), font(12.5), c);
            }
            if button(ui, name, Rect::from_min_size(Pos2::new(r - 98.0, y + (high - 30.0) / 2.0), Vec2::new(86.0, 30.0)), if ok { "Change" } else { "Choose" }, !working, false) {
                if let Some(p) = rfd::FileDialog::new().set_title(if k == 0 { "The folder of the port you play with" } else { "Your game: the folder with game_scarlett_master.exe" }).pick_folder() {
                    if k == 0 {
                        let p = port::find(&p);
                        if !ok_game { if let Some(g) = p.as_ref().ok().and_then(port::game) { self.game = Some(g) } }
                        self.port = Some(p);
                    } else { self.game = Some(p) }
                    self.state.lock().unwrap().at = At::Ready;
                }
            }
            y += high + 8.0;
        }
        y += 6.0;
        // ---- what it makes
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        for (k, (name, what, (n, of), whole)) in [("Engines and turbos", "3D models, 1.6 GB, from the cars in your game", s.models, 2469), ("Car makers' badges", "The badge you see as you enter the garage", s.badges, 71)].into_iter().enumerate() {
            let of = if of == 0 { whole } else { of };
            let full = n as f32 / of as f32;
            self.shown[k] = if self.shot.is_some() || full < self.shown[k] { full } else { self.shown[k] + (full - self.shown[k]) * (1.0 - (-dt * 9.0).exp()) };
            if (full - self.shown[k]).abs() > 0.001 { ctx.request_repaint() }
            let row = Rect::from_min_max(Pos2::new(l, y), Pos2::new(r, y + 72.0));
            ui.painter().rect(row, 6.0, CARD, Stroke::new(1.0, LINE), StrokeKind::Inside);
            ui.painter().text(row.min + Vec2::new(14.0, 10.0), Align2::LEFT_TOP, name, bold(15.0), TEXT);
            ui.painter().text(row.min + Vec2::new(14.0, 31.0), Align2::LEFT_TOP, what, font(12.5), DIM);
            let done = n == of;
            let t = if done { "Done".to_string() } else if k == 0 && s.looking { "Checking what is there".into() } else if working || n > 0 { format!("{} of {}", number(n), number(of)) } else { number(of) };
            ui.painter().text(Pos2::new(r - 14.0, y + 11.0), Align2::RIGHT_TOP, t, font(14.0), if done { GOOD } else { TEXT });
            let bar = Rect::from_min_max(Pos2::new(l + 14.0, y + 56.0), Pos2::new(r - 14.0, y + 61.0));
            ui.painter().rect_filled(bar, 2.5, LINE);
            if self.shown[k] > 0.0 { ui.painter().rect_filled(Rect::from_min_size(bar.min, Vec2::new((bar.width() * self.shown[k]).max(5.0), bar.height())), 2.5, if done && self.shown[k] > 0.995 { GOOD } else { HOT }); }
            y += 80.0;
        }
        y += 6.0;
        // ---- the button, or what is left
        let ready = known.is_some() && ok_game;
        let new = known.as_ref().filter(|p| !p.tested).map(|p| p.name.clone());
        let big = |y: f32| Rect::from_min_max(Pos2::new(l, y), Pos2::new(r, y + 46.0));
        match &s.at {
            At::Ready => {
                if button(ui, "go", big(y), "Install", ready, true) { self.start(&ctx) }
                let h = wrapped(ui, Pos2::new(l, y + 56.0), r - l, if ready { "Close the game first. It takes a minute or two and needs 1.6 GB of free space." } else { "Choose both folders first." }, font(13.0), DIM);
                if ready { if let Some(n) = &new { wrapped(ui, Pos2::new(l, y + 60.0 + h), r - l, &format!("ORGAN DONOR isn't tested with {n} yet. You can try it: back up your saves first."), font(13.0), WARN); } }
            }
            At::Working => {
                button(ui, "go", big(y), if s.models.0 < s.models.1 || s.models.1 == 0 { "Building the engines\u{2026}" } else { "Making the badges\u{2026}" }, false, true);
                wrapped(ui, Pos2::new(l, y + 58.0), r - l, "You can use your PC meanwhile. Just don't start the game yet.", font(13.0), DIM);
            }
            At::Failed(why) => {
                if button(ui, "go", big(y), "Try again", ready, true) { self.start(&ctx) }
                let mut why = why.clone();
                if let Some(c) = why.get_mut(0..1) { c.make_ascii_uppercase() }
                wrapped(ui, Pos2::new(l, y + 56.0), r - l, &format!("It didn't work. {why}."), font(13.0), BAD);
            }
            At::Done(left) if left.is_empty() => {
                if button(ui, "go", big(y), "Close", true, true) { ctx.send_viewport_cmd(egui::ViewportCommand::Close) }
                let t = s.notes.iter().find(|n| n.starts_with("The makers'")).cloned().unwrap_or("All done. Start the game: Abandoned Garage is on your map, in Port Gellhorn.".into());
                let h = wrapped(ui, Pos2::new(l, y + 56.0), r - l, &t, font(14.0), if t.starts_with("All") { GOOD } else { BAD });
                if let Some(n) = &new {
                    ui.painter().text(Pos2::new(l, y + 82.0 + h), Align2::LEFT_CENTER, short(ui, &format!("Does it work with {n}? Tell us, and it gets on the list."), font(13.0), r - l - 100.0), font(13.0), WARN);
                    if button(ui, "tell", Rect::from_min_size(Pos2::new(r - 86.0, y + 67.0 + h), Vec2::new(86.0, 30.0)), "Tell us", true, false) { open(ISSUES) }
                }
            }
            At::Done(left) => {
                ui.painter().text(Pos2::new(l, y - 4.0), Align2::LEFT_TOP, if left.len() == 1 { "Built. One thing left:" } else { "Built. Two things left:" }, bold(15.0), TEXT);
                let mut y = y + 22.0;
                for x in left {
                    let (t, b) = match x { Left::ViceHook => ("Get ViceHook and put ViceHook.dll in the mods folder", "Open page"), Left::Host => ("Turn ViceHook on in larp-more-better (one line in lmb.toml)", "Do it for me") };
                    ui.painter().text(Pos2::new(l, y + 15.0), Align2::LEFT_CENTER, short(ui, t, font(13.5), r - l - 122.0), font(13.5), TEXT);
                    if button(ui, b, Rect::from_min_size(Pos2::new(r - 112.0, y), Vec2::new(112.0, 30.0)), b, true, false) {
                        if *x == Left::ViceHook { open(install::VICEHOOK); if let Some(p) = &known { open(&p.mods.display().to_string()) } }
                        else if let Some(p) = &known { if let Err(e) = install::set_host(p) { self.said = format!("{e:#}.") } }
                    }
                    y += 36.0;
                }
                if !self.said.is_empty() { wrapped(ui, Pos2::new(l, y + 2.0), r - l, &self.said, font(12.5), BAD); }
                // (looked at again once a second: it goes from the list as soon as it's done)
                if self.shot.is_none() {
                    if let Some(p) = &known { let now = install::left(p); if now != *left { self.state.lock().unwrap().at = At::Done(now) } }
                    ctx.request_repaint_after(std::time::Duration::from_secs(1));
                }
            }
        }
        if let Some((what, n)) = &mut self.shot {
            *n += 1;
            if *n == 4 {
                let to = what.split('|').nth(1).unwrap_or("shot.png").to_string();
                ctx.request_screenshot(move |i| {
                    let mut e = png::Encoder::new(std::fs::File::create(to).unwrap(), i.resolution()[0] as u32, i.resolution()[1] as u32);
                    e.set_color(png::ColorType::Rgba);
                    e.write_header().unwrap().write_image_data(&i.pixels().iter().flat_map(|c| c.to_array()).collect::<Vec<_>>()).unwrap();
                    std::process::exit(0);
                });
            }
            ctx.request_repaint();
        }
    }
}
fn quiet(at: Option<PathBuf>, game: Option<PathBuf>) -> anyhow::Result<()> {
    use anyhow::Context;
    let port = match at { Some(p) => port::find(&p).map_err(|e| anyhow::anyhow!(e))?, None => install::around().context("no port: --port <its folder>")? };
    println!("{} ({}), mods in {}", port.name, if port.tested { "tested" } else { "not tested yet" }, port.mods.display());
    let game = game.or_else(|| port::game(&port)).context("no game folder")?;
    let last = Mutex::new((0, 0));
    let left = install::run(&port, &game, &|e| match e {
        Event::Copied(n) => println!("the mod: {n} files copied"),
        Event::Looking => println!("looking at what is there"),
        Event::Models(n, of) => { let mut l = last.lock().unwrap(); if n == of || n * 10 / of > l.0 { l.0 = n * 10 / of; println!("models: {n} of {of}") } }
        Event::Badges(n, of) => { let mut l = last.lock().unwrap(); if n == of || n * 10 / of > l.1 { l.1 = n * 10 / of; println!("badges: {n} of {of}") } }
        Event::Note(t) => println!("{t}"),
    })?;
    println!("done; left to do: {left:?}");
    Ok(())
}
fn main() {
    let (mut at, mut game, mut silent) = (None, None, false);
    let mut a = std::env::args_os().skip(1);
    while let Some(x) = a.next() {
        match x.to_str() { Some("--port" | "--lmb") => at = a.next().map(PathBuf::from), Some("--game") => game = a.next().map(PathBuf::from), Some("--quiet") => silent = true, _ => {} }
    }
    if silent {
        let r = quiet(at, game);
        if let Err(e) = &r { println!("It didn't work: {e:#}.") }
        std::process::exit(r.is_err() as i32);
    }
    let i = picture(include_bytes!("../art/icon.png"));
    let icon = egui::IconData { width: i.resolution()[0] as u32, height: i.resolution()[1] as u32, rgba: i.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect() };
    let o = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([W, H]).with_resizable(false).with_maximize_button(false).with_icon(icon), centered: true, ..Default::default() };
    if let Err(e) = eframe::run_native("ORGAN DONOR Setup", o, Box::new(|cc| Ok(Box::new(App::new(cc, at, game))))) {
        rfd::MessageDialog::new().set_title("ORGAN DONOR Setup").set_description(format!("The window couldn't be opened: {e}\n\nUpdate your graphics driver, or start it with --quiet --port <the port's folder>.")).show();
    }
}
