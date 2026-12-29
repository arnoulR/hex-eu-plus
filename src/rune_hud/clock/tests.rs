use std::time::Duration;

use rune::Runtime;
use rune::render::Gpu;
use rune::text::TextSystem;

use super::*;
use crate::dictation::indicator::IndicatorModel;
use crate::rune_hud::words::{MOST, PANEL_WIDTH};
use crate::rune_hud::{DotUniforms, Painter, Target};
use crate::rune_ui::offscreen;

const FRAME: f32 = 1.0 / 60.0;

/// A HUD recording for `seconds` with its clock on.
fn recording(seconds: f32, clock_from: Duration) -> Hud {
    let start = Instant::now() - Duration::from_secs(4_000);
    let mut hud = crate::rune_hud::tests::hud(true);
    hud.model = IndicatorModel::new(Tuning::default(), start);
    hud.model.handle(HudEvent::Started, start, false);
    hud.clock.started = Some(start - clock_from);
    run(&mut hud, start, seconds);
    hud
}

/// Steps `hud` as its compositor does, with a voice, for `seconds`.
fn run(hud: &mut Hud, from: Instant, seconds: f32) {
    for n in 1..=(seconds / FRAME) as u32 {
        let now = from + Duration::from_secs_f32(n as f32 * FRAME);
        let rms = 10_f32.powf(dot_scope::demo_loudness(n as f32 * FRAME) / 20.0);
        hud.model.handle(
            HudEvent::Meter {
                average: rms,
                peak: rms,
            },
            now,
            false,
        );
        hud.fill_bar();
        let frame = hud.model.step(now, FRAME, false);
        hud.clock.step(now, FRAME, false, &frame.pose);
        hud.drawn = Some(frame);
    }
}

#[test]
fn the_capsule_shows_the_time_only_where_it_has_room() {
    let tuning = Tuning::default();
    assert!(fits(false, false, IndicatorPosition::Top, &tuning));
    assert!(fits(false, false, IndicatorPosition::Bottom, &tuning));
    assert!(!fits(true, false, IndicatorPosition::Top, &tuning));
    assert!(!fits(false, true, IndicatorPosition::Top, &tuning));
    assert!(!fits(false, false, IndicatorPosition::Hidden, &tuning));
    let wide = Tuning {
        width: 280.0,
        ..tuning
    };
    assert!(!fits(false, false, IndicatorPosition::Top, &wide));
}

#[test]
fn the_capsule_grows_for_the_time_and_stays_centred() {
    let hud = recording(2.1, Duration::from_secs(10));
    let drawn = hud.drawn.as_ref().unwrap();
    assert_eq!(hud.clock.label, "00:12");
    assert!((hud.clock.width() - WING).abs() < 0.1);
    let uniforms = DotUniforms::new_with_hud(
        drawn,
        hud.clock.layout(hud.layout, &drawn.pose),
        Target::whole((640, 256), 2.0),
        false,
        hud.clock.grow(),
    );
    assert!((uniforms.width - drawn.pose.width - WING).abs() < 0.1);
    assert!(uniforms.plate_layout[0].abs() < 0.1, "still centred");
}

#[test]
fn an_hour_widens_the_capsule_again() {
    let hud = recording(2.1, Duration::from_secs(3_600));
    assert_eq!(hud.clock.label, "1:00:02");
    assert!((hud.clock.width() - HOUR_WING).abs() < 0.1);
}

#[test]
fn the_wing_closes_with_the_recording_and_keeps_its_last_time() {
    let mut hud = recording(2.1, Duration::from_secs(10));
    let now = Instant::now();
    hud.clock.handle(&HudEvent::Submitted { job_id: 1 }, now);
    hud.model
        .handle(HudEvent::Submitted { job_id: 1 }, now, false);
    run(&mut hud, now, 1.0);
    assert_eq!(hud.clock.label, "00:12");
    assert_eq!(hud.clock.width(), 0.0);
    assert!(!hud.clock.active(), "the stock frame path is back");
}

#[test]
fn a_clock_that_is_off_changes_nothing() {
    let mut hud = recording(1.0, Duration::ZERO);
    hud.clock = Clock::default();
    hud.clock.handle(&HudEvent::Started, Instant::now());
    let pose = hud.drawn.as_ref().unwrap().pose;
    assert!(!hud.clock.step(Instant::now(), FRAME, false, &pose));
    assert!(!hud.clock.active());
    assert_eq!(hud.clock.layout(hud.layout, &pose), hud.layout);
}

/// The capsule and its time as the compositor draws them, over a desktop.
fn draw(gpu: &Gpu, hud: Hud, scale: f32) -> Vec<u8> {
    let size = ((WINDOW.0 * scale) as u32, (WINDOW.1 * scale) as u32);
    let mut rt: Runtime<Hud> = offscreen::runtime(
        hud,
        view,
        WINDOW,
        rune::Env {
            system_dark: true,
            scale,
        },
        TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES),
    );
    rt.settle_all();
    rt.frame(0.0);
    let target = offscreen::target(&gpu.device, size.0, size.1);
    let mut renderer = offscreen::renderer(&gpu.device);
    let painter = Painter::with_color_space(&gpu.device, offscreen::format(), false);
    renderer.set_fade_stops(rt.fade_stops());
    renderer.prepare(
        &gpu.device,
        &gpu.queue,
        &mut rt.text.atlas,
        &rt.instances,
        size,
    );
    let drawn = rt.state.drawn.clone().unwrap();
    let uniforms = painter.write_with_hud(
        &drawn,
        rt.state.clock.layout(rt.state.layout, &drawn.pose),
        Target::whole(size, scale),
        false,
        rt.state.clock.grow(),
        |buffer, data| gpu.queue.write_buffer(buffer, 0, data),
    );
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    renderer.encode_layers(&mut encoder);
    painter.draw(&mut encoder, &target.view, &uniforms);
    renderer.draw_target_range_with(
        &mut encoder,
        &target.view,
        offscreen::format(),
        wgpu::LoadOp::Load,
        0..rt.instances.len() as u32,
        &mut |_, _| {},
    );
    target.copy(&mut encoder);
    gpu.queue.submit([encoder.finish()]);
    let mut rgba = target.read(&gpu.device);
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let left = 255 - u32::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = (u32::from(*channel) + 0xd8 * left / 255).min(255) as u8;
        }
        pixel[3] = 255;
    }
    rgba
}

/// The window size and text smoothing differ per OS, and only macOS ships, so
/// the images are macOS renders.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "HUD goldens are checked on macOS")]
fn the_time_in_the_capsule_matches_its_golden() {
    let Ok(gpu) = Gpu::try_new(Gpu::instance(), None) else {
        eprintln!("skipping: no GPU adapter");
        return;
    };
    let mut failures = Vec::new();
    for (name, clock) in [("minutes", 10), ("hours", 3_600)] {
        let hud = recording(2.1, Duration::from_secs(clock));
        let rgba = draw(&gpu, hud, 2.0);
        // The digits, right of the dots: bright pixels on the dark capsule.
        let lit = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(i, pixel)| {
                let width = (WINDOW.0 * 2.0) as usize;
                let (x, y) = (i % width, i / width);
                let (middle, row) = (width / 2, WINDOW.1 as usize);
                (middle + 70..middle + 150).contains(&x)
                    && (row - 16..row + 16).contains(&y)
                    && pixel[0] > 180
            })
            .count();
        assert!(lit > 100, "{name}: the time is drawn: {lit}");
        let name = format!("hud-clock-{name}");
        let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden")
            .join(format!("{name}.png"));
        let (width, height) = ((WINDOW.0 * 2.0) as u32, (WINDOW.1 * 2.0) as u32);
        if let Err(error) = offscreen::compare_golden(&name, &golden, width, height, &rgba) {
            failures.push(error);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

const SHORT: (&str, &str) = ("Also ich wollte dir kurz", " sagen, dass");
const LONG: (&str, &str) = (
    "Also ich wollte dir kurz sagen, dass wir den Termin am Donnerstag verschieben \
     müssen. Der Kunde hat gestern angerufen und möchte vorher noch einmal über das Budget \
     sprechen, weil sich die Anforderungen geändert",
    " haben. Könntest",
);

/// A recording at 00:12 whose words have been on for `seconds`.
fn speaking((stable, tentative): (&str, &str), seconds: f32) -> Hud {
    let mut hud = recording(2.1, Duration::from_secs(10));
    say(&mut hud, stable, tentative);
    hud.clock.started = Some(Instant::now() - Duration::from_secs(12));
    run(&mut hud, Instant::now(), seconds);
    hud
}

fn say(hud: &mut Hud, stable: &str, tentative: &str) {
    hud.clock
        .words
        .set(Some(crate::transcription::engine::Partial {
            stable: stable.into(),
            tentative: tentative.into(),
        }));
    let mut text = TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
    hud.clock.words.measure(&mut text, 2.0);
}

#[test]
fn words_make_the_capsule_one_centred_panel_that_grows_by_the_line() {
    let hud = speaking(SHORT, 1.0);
    let drawn = hud.drawn.as_ref().unwrap();
    let grow = hud.clock.grow();
    assert!((grow[0] + drawn.pose.width - PANEL_WIDTH).abs() < 0.1);
    let one_line = grow[1];
    let uniforms = DotUniforms::new_with_hud(
        drawn,
        hud.clock.layout(hud.layout, &drawn.pose),
        Target::whole((640, 256), 2.0),
        false,
        grow,
    );
    assert!(uniforms.plate_layout[0].abs() < 0.1, "still centred");
    assert_eq!(uniforms.wing[2], one_line);
    let three = speaking(LONG, 1.0);
    let most = three.clock.grow()[1];
    assert!((most - MOST).abs() < 0.1, "{most}");
    assert!((most - one_line - 40.0).abs() < 0.1, "two more lines");
}

/// The dots reach the time, or the panel's end without one, and give the
/// bar back without a jump.
#[test]
fn the_dots_fill_the_bar() {
    for timed in [true, false] {
        let mut hud = speaking(SHORT, 1.0);
        if !timed {
            hud.clock.started = None;
            run(&mut hud, Instant::now(), 1.0);
        }
        let room = PANEL_WIDTH - if timed { WING } else { 0.0 };
        let frame = hud.drawn.clone().unwrap();
        assert!((frame.pose.width - room).abs() < 0.1);
        assert_eq!(frame.dots.len(), frame.columns * frame.rows);
        // The panel is drawn behind the words with or without a time.
        let grow = hud.clock.grow();
        let layout = Layout {
            center: [240.0, 40.0],
            fit: 1.0,
            island: None,
            anchor_left: false,
        };
        let target = Target::whole((480, 228), 1.0);
        let drawn = DotUniforms::new_with_hud(&frame, layout, target, false, grow);
        assert!(grow[1].abs() > 1.0 && drawn.wing[2] == grow[1]);
        assert!(frame.dots.len() <= dot_scope::MAX_DOTS);
        let last = frame.pose.shift + (frame.columns - 1) as f32 * frame.tuning.spacing * 0.5;
        assert!((last - room * 0.5).abs() <= 2.0 * frame.tuning.spacing);
        hud.clock.words.set(None);
        let mut width = frame.pose.width;
        for _ in 0..90 {
            run(&mut hud, Instant::now(), FRAME * 1.5);
            let next = hud.drawn.as_ref().unwrap().pose.width;
            assert!((width - next).abs() < 60.0, "{width} to {next}");
            width = next;
        }
        let frame = hud.drawn.as_ref().unwrap();
        assert_eq!((frame.columns, frame.pose.shift), (43, 0.0));
    }
}

/// Every place the HUD can sit leaves the panel and its shadow in the window.
#[test]
fn the_window_holds_the_panel() {
    let shadow = 18.0;
    assert!(PANEL_WIDTH + 2.0 * (SINGLE_WING + 8.0) <= WINDOW.0);
    let plate = dot_scope::PLATE_HEIGHT * 0.5;
    #[cfg(target_os = "macos")]
    let room = WINDOW.1 * 0.5;
    #[cfg(not(target_os = "macos"))]
    let room = WINDOW.1 - PLATE_ROOM.1 * 0.5;
    assert!(plate + MOST + shadow <= room);
}

#[test]
fn the_panel_closes_with_the_recording_and_the_next_starts_empty() {
    let mut hud = speaking(LONG, 1.0);
    hud.clock.words.set(None);
    hud.clock.started = None;
    run(&mut hud, Instant::now(), 0.05);
    let closing = hud.clock.grow();
    assert!(closing[1] > 0.0 && closing[1] < MOST, "{closing:?}");
    run(&mut hud, Instant::now(), 2.0);
    assert_eq!(hud.clock.grow(), [0.0; 2]);
    assert!(!hud.clock.active(), "the stock frame path is back");
    hud.clock.handle(&HudEvent::Started, Instant::now());
    assert!(!hud.clock.words.active());
}

/// A long dictation lays out only its end, from the same word for a while.
#[test]
fn a_long_dictation_keeps_its_line_breaks_as_it_grows() {
    let mut hud = recording(0.5, Duration::ZERO);
    let mut said = String::new();
    let mut starts = std::collections::BTreeSet::new();
    for n in 0..600 {
        said.push_str(&format!("wörter{n} "));
        say(&mut hud, &said, "ende");
        let shown = hud.clock.words.said();
        assert!(shown.len() < 1_700 && shown.ends_with("ende"));
        starts.insert(shown.split(' ').next().unwrap().to_owned());
    }
    assert!(starts.len() <= said.len() / 800 + 1, "{starts:?}");
}

#[test]
fn a_blank_first_update_opens_nothing() {
    let mut hud = recording(0.5, Duration::ZERO);
    say(&mut hud, "", " ");
    assert!(!hud.clock.words.active());
}

/// The window size and text smoothing differ per OS, and only macOS ships, so
/// the images are macOS renders.
#[test]
#[cfg_attr(not(target_os = "macos"), ignore = "HUD goldens are checked on macOS")]
fn the_words_in_the_capsule_match_their_goldens() {
    let Ok(gpu) = Gpu::try_new(Gpu::instance(), None) else {
        eprintln!("skipping: no GPU adapter");
        return;
    };
    let mut failures = Vec::new();
    for (name, words, up) in [
        ("one-line", SHORT, false),
        ("three-lines", LONG, false),
        ("rising", LONG, true),
        ("untimed", LONG, false),
    ] {
        let mut hud = speaking(words, 1.0);
        if name == "untimed" {
            hud.clock.started = None;
            run(&mut hud, Instant::now(), 1.0);
        }
        hud.clock.words.up = up;
        let rgba = draw(&gpu, hud, 2.0);
        let name = format!("hud-words-{name}");
        let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/golden")
            .join(format!("{name}.png"));
        let (width, height) = ((WINDOW.0 * 2.0) as u32, (WINDOW.1 * 2.0) as u32);
        if let Err(error) = offscreen::compare_golden(&name, &golden, width, height, &rgba) {
            failures.push(error);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
