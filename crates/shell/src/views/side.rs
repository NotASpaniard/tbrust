//! The bar standing at the left or right of the screen: the same islands with little room for words.
//! They keep to icons, rings and short numbers; what is left out is a click or a tip away.
use super::bar::*;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Detail, DiskShows, Edge, Island};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::i18n::{span, tr, weekday_short};
use smooth_core::{rect, Rect};

/// Free on both sides of a text.
const PAD: f32 = 3.0;
/// Text is not set smaller than this; it goes on two lines before.
const LEAST: f32 = 9.5;

/// Lays things out from the top down. Without a painter it only measures.
struct Stack<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    y: f32,
    w: f32,
}
impl<'a, 'p> Stack<'_, 'a, 'p> {
    fn add(&mut self, h: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(0.0, self.y, self.w, h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.y += h;
    }
    fn gap(&mut self, h: f32) {
        self.y += h;
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 3.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
    /// One line, smaller if it has to be; words go below each other if that is not enough.
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        let room = self.w - 2.0 * PAD;
        let (whole, fits) = fit(self.sh, s, size, weight, room);
        let lines: Vec<&str> = if fits { vec![s] } else { s.split(' ').collect() };
        for l in lines {
            let z = if fits { whole } else { fit(self.sh, l, size, weight, room).0 };
            // The height does not depend on what the text says, so the bar does not twitch.
            self.add((size * 1.35).ceil(), |ui, r| ui.center(l, r, z, weight, col));
        }
    }
}

/// The largest size up to `size` at which the text has room, and whether there is one.
fn fit(sh: &Shared, s: &str, size: f32, weight: u16, room: f32) -> (f32, bool) {
    let mut z = size;
    while sh.measure(s, z, weight, None).0 > room {
        if z - 0.5 < LEAST {
            return (LEAST, false);
        }
        z -= 0.5;
    }
    (z, true)
}

/// News are read, not looked up: for them the pill spreads into the screen and looks as it does on a lying bar.
pub fn wide(p: &Pill) -> bool {
    matches!(p, Pill::Toast | Pill::Shot | Pill::Code)
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let w = if i == Island::Pill { PILL_H } else { H };
    let mut f = Stack { ui: None, sh, c: st.pal, y: 0.0, w };
    island(&mut f, st, ctx, i);
    (w, f.y.ceil())
}
pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c, w) = (ui.st, ui.ctx, ui.c, ui.p.area().w);
    let sh = ui.p.shared();
    island(&mut Stack { ui: Some(ui), sh, c, y: 0.0, w }, st, ctx, i);
}

fn island(f: &mut Stack, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let s = &st.stats;
    let gauge = |f: &mut Stack, v: f32, glyph: char, text: &str| {
        f.gap(8.0);
        f.add(24.0, |ui, r| {
            ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
            ui.p.icon(glyph, r, 10.0, c.dim);
        });
        f.gap(2.0);
        f.text(text, 11.5, 600, c.text);
        f.gap(7.0);
    };
    match i {
        Island::Pill => pill(f, st),
        Island::Apps => apps(f, st, ctx),
        Island::Tray => tray(f, st, ctx),
        Island::Status => status(f, st),
        Island::ShowDesktop => f.add(H, |ui, r| ui.p.icon(g::SCREEN, r, 18.0, c.text)),
        Island::Memory => {
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            gauge(f, v, g::MEMORY, &percent(v));
        }
        Island::Cpu => gauge(f, s.cpu, g::CPU, &percent(s.cpu)),
        Island::Disk => {
            let d = s.disks.first().cloned().unwrap_or_default();
            match st.cfg.bar.disk {
                DiskShows::Free => gauge(f, if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 }, g::DISK, &bytes(d.free)),
                DiskShows::Activity => gauge(f, d.busy, g::DISK, &percent(d.busy)),
            }
        }
        Island::Network => {
            f.gap(8.0);
            for (sign, v) in [("↓", s.down), ("↑", s.up)] {
                let all = bytes(v as u64);
                let (n, unit) = all.rsplit_once(' ').unwrap_or((&all, ""));
                f.add(15.0, |ui, r| {
                    ui.center(sign, rect(r.x + 2.0, r.y, 10.0, r.h), 11.5, 600, c.accent);
                    let q = rect(r.x + 12.0, r.y, r.w - 14.0, r.h);
                    ui.center(n, q, fit(ui.p.shared(), n, 11.5, 600, q.w).0, 600, c.text);
                });
                f.text(&format!("{unit}{}", tr("/s")), 10.0, 400, c.dim);
                f.gap(if sign == "↓" { 4.0 } else { 7.0 });
            }
        }
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(_, w)| w.used / 100.0).collect();
            let cfg = &st.cfg.ai;
            f.gap(8.0);
            if all.is_empty() {
                f.add(24.0, |ui, r| ui.p.icon(g::BOLT, r, 16.0, c.dim));
            } else if cfg.detail == Detail::Rings {
                f.add(24.0, |ui, r| {
                    for (i, v) in all.iter().copied().take(3).enumerate() {
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
                    }
                });
            } else {
                for (i, v) in all.into_iter().enumerate() {
                    f.gap(if i > 0 { 7.0 } else { 0.0 });
                    f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, cfg.shown(v), load_color(&c, v), load_track(&c, v)));
                    f.gap(2.0);
                    f.text(&percent(cfg.shown(v)), 11.5, 600, c.text);
                }
            }
            f.gap(8.0);
        }
        Island::Github => {
            let day = Date::of(st.now);
            let today = st.github.iter().find(|d| d.0 == day).map_or((0, 0), |d| (d.1, d.2));
            f.gap(9.0);
            f.icon(g::CODE, 14.0, if today.0 > 0 { c.accent } else { c.dim });
            f.gap(1.0);
            f.text(&today.1.to_string(), 12.5, 600, c.text);
            f.gap(8.0);
        }
        Island::ScreenTime => {
            let day = Date::of(st.now);
            f.gap(9.0);
            let top = st.screen.top(day, 3);
            if top.is_empty() {
                f.icon(g::TIMER, 15.0, c.dim);
            }
            for (id, _) in top {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(4.0);
            }
            // Hours and minutes always below each other, or the bar would twitch as they grow longer.
            for part in span(st.screen.total(day)).split(' ') {
                f.text(part, 11.5, 600, c.text);
            }
            f.gap(8.0);
        }
        Island::Wallpaper => f.add(H, |ui, r| {
            let r = r.center(30.0, 30.0);
            match &st.wallpaper {
                Some(b) => ui.p.image(b, r, 15.0, 1.0),
                None => ui.p.fill(r, 15.0, c.track),
            }
        }),
    }
}

/// From the top as at the side in Windows: signs first, then the time, the date last.
fn status(f: &mut Stack, st: &State) {
    let c = f.c;
    let chunk = |f: &mut Stack, label: &str, detail: String, act: Act, draw: &mut dyn FnMut(&mut Stack)| {
        let from = f.y;
        f.gap(6.0);
        draw(f);
        f.gap(6.0);
        let r = rect(3.0, from, f.w - 6.0, f.y - from);
        if let Some(ui) = &mut f.ui {
            let s = ui.spot(r, label, 14.0, act);
            s.alt = Act::Open(What::Menu(Menu::Bar));
            s.detail = detail;
        }
    };
    f.gap(4.0);
    if let Some(w) = &st.weather {
        chunk(f, tr("Weather"), degrees(st, w.temp), Act::Toggle(What::Weather), &mut |f| {
            f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
            f.text(&degrees(st, w.temp), 12.0, 600, c.text);
        });
    }
    chunk(f, tr("Quick settings"), quick_detail(st), Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
        for (on, glyph, col) in [(!st.in_use.microphone.is_empty(), g::MIC, c.warn), (!st.in_use.camera.is_empty(), g::CAMERA, c.good)] {
            if on {
                f.icon(glyph, 13.0, col);
                f.gap(5.0);
            }
        }
        f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim });
        f.gap(5.0);
        f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text });
        if let Some(b) = &st.battery {
            f.gap(5.0);
            f.icon(battery_glyph(b), 17.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
            f.text(&smooth_core::i18n::percent(b.percent), 11.0, 400, c.dim);
        }
    });
    let day = Date::of(st.now);
    let now = st.clock(minutes(st.now));
    chunk(f, tr("Home"), smooth_core::i18n::long_date(day) + ", " + &now, Act::Toggle(What::Home), &mut |f| {
        // `AM` always has a line of its own, or the bar would grow at ten o'clock.
        for (i, part) in now.split(' ').enumerate() {
            f.text(part, if i == 0 { 13.0 } else { 10.5 }, 600, c.text);
        }
        f.text(weekday_short(day.weekday()), 11.0, 400, c.dim);
        f.text(&day.d.to_string(), 11.5, 400, c.dim);
    });
    f.gap(4.0);
}

fn tray(f: &mut Stack, st: &State, ctx: Ctx) {
    let pins: Vec<_> = pinned_tray(st).collect();
    if pins.is_empty() {
        return;
    }
    let slots = ((ctx.h * 0.18 / 32.0) as usize).max(2);
    let visible = if pins.len() > slots { slots - 1 } else { pins.len() };
    f.gap(5.0);
    for &i in &pins[..visible] {
        f.add(32.0, |ui, r| super::quick::tray_icon(ui, i, r.center(32.0, 32.0)));
    }
    if visible < pins.len() {
        f.add(32.0, |ui, r| {
            let q = r.center(34.0, 30.0);
            ui.center(&format!("+{}", pins.len() - visible), q, 12.0, 600, ui.c.dim);
            ui.spot(q, tr("In the background"), 11.0, Act::Open(What::Quick(Quick::Main)));
        });
    }
    f.gap(5.0);
}

fn apps(f: &mut Stack, st: &State, ctx: Ctx) {
    f.gap(5.0);
    f.add(SLOT, |ui, r| start(ui, r.center(32.0, 36.0)));
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(SLOT, |ui, r| {
            // The mark of an open app lies at the edge of the screen, the icon a little away from it.
            let left = st.cfg.bar.edge == Edge::Left;
            let long = dot_length(st, t);
            let dot = rect(if left { 2.6 } else { r.w - 6.0 }, r.cy() - long / 2.0, 3.4, long);
            app(ui, t, r.center(34.0, 38.0), if left { (1.0, 0.0) } else { (-1.0, 0.0) }, dot);
        });
    }
    if n < tasks.len() {
        f.add(SLOT, |ui, r| more(ui, r, r.center(32.0, 36.0), &tasks[n..]));
    }
    f.gap(5.0);
}

fn pill(f: &mut Stack, st: &State) {
    let c = f.c;
    match st.pill() {
        // Drawn by `bar`.
        Pill::Toast | Pill::Shot | Pill::Code => {}
        Pill::Idle => f.add(PILL_H, |ui, r| ui.p.circle(r.cx(), r.cy(), 4.5, c.accent)),
        Pill::Agents => {
            let list = st.busy_agents();
            let waits = list.first().is_some_and(|a| a.phase.waits());
            f.gap(10.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(3.0);
            f.text(&list.len().to_string(), 12.5, 600, if waits { c.warn } else { c.text });
            f.gap(9.0);
        }
        Pill::Media => {
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                match (&st.cover, &st.track) {
                    (Some(k), _) => ui.p.image(&k.1, r, 9.0, 1.0),
                    (None, Some(t)) => ui.picture(&IconRef::App(t.app.clone()), r),
                    _ => {}
                }
            });
            f.gap(7.0);
            f.add(18.0, |ui, r| ui.out.wave = Some((r.center(26.0, 18.0), music_color(st))));
            f.gap(10.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(9.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                let sign = if t.paused.is_some() {
                    g::PAUSE
                } else if t.focus {
                    g::FOCUS
                } else {
                    g::TIMER
                };
                ui.p.icon(sign, r, 11.0, c.dim);
            });
            f.gap(3.0);
            f.text(&countdown(left.ceil() as i64), 12.5, 600, c.text);
            f.gap(9.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(9.0);
            f.add(30.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 13.0, 3.0, v, c.accent, c.track);
                ui.p.icon(volume_glyph(st), r, 13.0, c.text);
            });
            f.gap(3.0);
            f.text(&percent(v), 12.0, 600, c.text);
            f.gap(9.0);
        }
        Pill::Next(start, _) => {
            let min = (start - st.now + 59) / 60;
            f.gap(11.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(3.0);
            f.text(&min.max(0).to_string(), 13.0, 600, c.text);
            f.text(tr("min"), 10.5, 400, c.dim);
            f.gap(9.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;

    fn state(edge: Edge, h24: bool) -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.bar.edge = edge;
        st
    }
    const CTX: Ctx = Ctx { apps: 10, monitor: 0, w: 1920.0, h: 1080.0 };

    #[test]
    fn everything_is_slim() {
        let sh = Gfx::fonts().unwrap();
        for edge in [Edge::Left, Edge::Right] {
            for h24 in [true, false] {
                let st = state(edge, h24);
                for i in Island::ALL.iter().copied().filter(|i| *i != Island::Tray) {
                    let (w, h) = super::super::bar::size(&st, &sh, CTX, i);
                    assert_eq!(w, if i == Island::Pill { PILL_H } else { H }, "{i:?}");
                    assert!(h >= w, "{i:?} is {h} high");
                }
            }
        }
    }
    #[test]
    fn short_texts_have_room() {
        let sh = Gfx::fonts().unwrap();
        for s in ["12:59", "100%", "%100", "100 %", "-88°", "AM", "888 GB", "888 ГБ", "Wed", "Thứ", "MB/s", "МБ/с"] {
            assert!(fit(&sh, s, 13.0, 600, H - 2.0 * PAD).1, "{s}");
        }
        assert!(fit(&sh, "1:59:59", 12.5, 600, PILL_H - 2.0 * PAD).1);
        assert!(!fit(&sh, "Northern Lights", 13.0, 600, H).1);
    }
    #[test]
    fn news_is_wide() {
        let sh = Gfx::fonts().unwrap();
        let mut st = state(Edge::Left, true);
        let note = smooth_platform::notify::Note { id: 1, app: "Mail".into(), aumid: String::new(), title: "Ada".into(), body: "Are we still on for tomorrow?".into(), at: 0, face: None, link: None };
        st.toast = Some(Toast { note, until: std::time::Instant::now() + std::time::Duration::from_secs(60), to: To::Sender });
        assert!(wide(&st.pill()));
        assert!(super::super::bar::size(&st, &sh, CTX, Island::Pill).0 > 150.0);
    }
}
