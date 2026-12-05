use std::f64::consts::PI;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(any(target_arch = "wasm32", test))]
#[path = "clock_display.rs"]
mod clock_display;

/// Exact Unix timestamp (seconds) for October 28, 2011, 00:00:00 UTC
const CONVERGENCE_EPOCH_SECS: f64 = 1_319_760_000.0;

/// Seconds in a standard day and Gregorian year
const SEC_PER_DAY: f64 = 86_400.0;
const SEC_PER_GREGORIAN_YEAR: f64 = 365.25 * SEC_PER_DAY;

/// Mayan Tun = 360 days; Tzolk'in = 260 days
const TUN_SECS: f64 = 360.0 * SEC_PER_DAY;
const TZOLKIN_SECS: f64 = 260.0 * SEC_PER_DAY;

/// Every Underworld is divided into 13 equal Heavens (7 Days, 6 Nights)
const HEAVENS_PER_CYCLE: usize = 13;

const HEAVEN_NAMES: [&str; 13] = [
    "1st Day",
    "1st Night",
    "2nd Day",
    "2nd Night",
    "3rd Day",
    "3rd Night",
    "4th Day",
    "4th Night",
    "5th Day (Breakthrough)",
    "5th Night (Crisis/Shift)",
    "6th Day (Flow/Integration)",
    "6th Night (Consolidation)",
    "7th Day (Fruition)",
];

#[derive(Debug, Clone)]
struct UnderworldCycle {
    level: i32,
    name: String,
    chart_start_label: &'static str,
    total_duration_secs: f64,
    heaven_duration_secs: f64,
}

impl UnderworldCycle {
    /// Aligns exact Mayan Tun (360-day) progression for Levels 1-8,
    /// Tzolk'in (260-day) for Level 9, and 20x compression for Levels 10+.
    fn new(level: i32) -> Self {
        let total_duration_secs = match level {
            // Levels 1..=8 scale by 13 * (20^(8 - level)) * 360-day Tun
            // Level 8 = 13 * 360 days = 4,680 days = 12.813 Gregorian years
            // Level 7 = 260 Tun = 256.26 Gregorian years
            // Level 6 = 5,200 Tun = 5,125.26 Gregorian years
            // Level 1 = 16.64 Billion Tun = 16.40 Billion Gregorian years
            l if l <= 8 => {
                let tun_multiplier = 13.0 * 20.0_f64.powi(8 - l);
                tun_multiplier * TUN_SECS
            }
            // Level 9 = 13 * 20 days = 260 days (Tzolk'in)
            9 => TZOLKIN_SECS,
            // Levels 10+ = Recursive 20x compression of the 260-day cycle
            l => TZOLKIN_SECS / 20.0_f64.powi(l - 9),
        };

        let heaven_duration_secs = total_duration_secs / (HEAVENS_PER_CYCLE as f64);

        let (name, chart_start_label) = match level {
            1 => ("Cellular Underworld", "Big Bang (~16.4 BYA)"),
            2 => ("Mammalian Underworld", "1st Animals (~820 MYA)"),
            3 => ("Familial Underworld", "1st Monkeys (~41 MYA)"),
            4 => ("Tribal Underworld", "1st Humans (~2.1 MYA)"),
            5 => ("Regional Underworld", "1st Language (~102 KYA)"),
            6 => ("National Underworld", "1st Writing (3115 BC)"),
            7 => ("Planetary Underworld", "1st Industry (1755 AD)"),
            8 => ("Galactic Underworld", "Jan 5, 1999"),
            9 => ("Universal Underworld", "Feb 11, 2011"),
            10 => ("Hyper Underworld (Ext. I)", "Oct 28, 2011 (13d loop)"),
            11 => ("Quantum Underworld (Ext. II)", "Oct 28, 2011 (15.6h loop)"),
            12 => ("Chronos Underworld (Ext. III)", "Oct 28, 2011 (46.8m loop)"),
            13 => (
                "Subsecond Underworld (Ext. IV)",
                "Oct 28, 2011 (2.34m loop)",
            ),
            14 => (
                "Millisecond Underworld (Ext. V)",
                "Oct 28, 2011 (7.02s loop)",
            ),
            _ => ("Singularity Harmonic", "Oct 28, 2011 (20^-n loop)"),
        };

        Self {
            level,
            name: if level > 14 {
                format!("Extended Underworld L{}", level)
            } else {
                name.to_string()
            },
            chart_start_label,
            total_duration_secs,
            heaven_duration_secs,
        }
    }

    fn state_at(&self, unix_secs: f64) -> CycleState {
        let delta_from_convergence = unix_secs - CONVERGENCE_EPOCH_SECS;
        let cycle_pos = delta_from_convergence.rem_euclid(self.total_duration_secs);
        let cycle_progress = cycle_pos / self.total_duration_secs;

        let heaven_index = ((cycle_pos / self.heaven_duration_secs).floor() as usize).min(12);
        let heaven_pos = cycle_pos - (heaven_index as f64 * self.heaven_duration_secs);
        let heaven_progress = heaven_pos / self.heaven_duration_secs;

        let wave_angle = cycle_progress * 13.0 * PI;
        let polarity = wave_angle.sin();
        let cycle_number = (delta_from_convergence / self.total_duration_secs).floor() as i64;

        CycleState {
            cycle_number,
            heaven_name: HEAVEN_NAMES[heaven_index],
            heaven_progress_pct: heaven_progress * 100.0,
            polarity,
            #[cfg(any(target_arch = "wasm32", test))]
            heaven_index,
        }
    }
}

#[derive(Debug)]
struct CycleState {
    cycle_number: i64,
    heaven_name: &'static str,
    heaven_progress_pct: f64,
    polarity: f64,
    #[cfg(any(target_arch = "wasm32", test))]
    heaven_index: usize,
}

fn format_duration(secs: f64) -> String {
    const SEC_PER_MIN: f64 = 60.0;
    const SEC_PER_HOUR: f64 = 3_600.0;

    if secs >= 1_000_000_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!(
            "{:.2} Billion Years",
            secs / (1_000_000_000.0 * SEC_PER_GREGORIAN_YEAR)
        )
    } else if secs >= 1_000_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!(
            "{:.2} Million Years",
            secs / (1_000_000.0 * SEC_PER_GREGORIAN_YEAR)
        )
    } else if secs >= 10_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!(
            "{:.0} Thousand Years",
            secs / (1_000.0 * SEC_PER_GREGORIAN_YEAR)
        )
    } else if secs >= 1_000.0 * SEC_PER_GREGORIAN_YEAR {
        format!("{:.0} Years", secs / SEC_PER_GREGORIAN_YEAR)
    } else if secs >= SEC_PER_GREGORIAN_YEAR {
        format!("{:.1} Years", secs / SEC_PER_GREGORIAN_YEAR)
    } else if secs >= SEC_PER_DAY {
        format!("{:.2} Days", secs / SEC_PER_DAY)
    } else if secs >= SEC_PER_HOUR {
        format!("{:.2} Hours", secs / SEC_PER_HOUR)
    } else if secs >= SEC_PER_MIN {
        format!("{:.2} Minutes", secs / SEC_PER_MIN)
    } else if secs >= 1.0 {
        format!("{:.3} Seconds", secs)
    } else {
        format!("{:.3} ms", secs * 1_000.0)
    }
}

fn progress_bar(pct: f64, width: usize) -> String {
    let filled = ((pct / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    format!("[{}{}]", "█".repeat(filled), "░".repeat(empty))
}

fn current_unix_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System clock before Unix epoch")
        .as_secs_f64()
}

pub fn run_native() {
    let cycles: Vec<UnderworldCycle> = (1..=14).map(UnderworldCycle::new).collect();

    loop {
        print!("\x1b[H\x1b[2J");

        println!(
            "==================================================================================================="
        );
        println!("  ALIGNED MAYAN UNDERWORLD HARMONIC CLOCK (TUN-CALIBRATED 1-9 + EXTENDED 10-14)");
        println!("  Convergence Anchor: October 28, 2011 00:00:00 UTC");
        println!(
            "===================================================================================================\n"
        );

        println!(
            "{:<4} | {:<27} | {:<18} | {:<16} | {}",
            "LVL", "UNDERWORLD CYCLE", "TOTAL DURATION", "7th DAY (1/13)", "CHART START / ANCHOR"
        );
        println!("{}", "-".repeat(99));

        for c in &cycles {
            let marker = if c.level == 9 {
                "*"
            } else if c.level > 9 {
                "+"
            } else {
                " "
            };
            println!(
                "{}{:<3} | {:<27} | {:<18} | {:<16} | {}",
                marker,
                c.level,
                c.name,
                format_duration(c.total_duration_secs),
                format_duration(c.heaven_duration_secs),
                c.chart_start_label
            );
        }

        println!("\nLive Harmonic Ticker (Levels 8 through 14) — Press Ctrl+C to stop:\n");

        let now = current_unix_secs();
        let days_post_2011 = (now - CONVERGENCE_EPOCH_SECS) / SEC_PER_DAY;

        println!(
            "--- Unix: {:.2} | Days Post-Oct 28, 2011: {:.4} ---",
            now, days_post_2011
        );

        for c in &cycles[7..=13] {
            let state = c.state_at(now);
            let bar = progress_bar(state.heaven_progress_pct, 10);
            let wave = if state.polarity >= 0.0 {
                format!("▲ +{:.2}", state.polarity)
            } else {
                format!("▼ {:.2}", state.polarity)
            };

            println!(
                "L{:<2} {:<26} | Iter {:+<7} | {:<26} | {} {:>5.1}% | {}",
                c.level,
                c.name,
                state.cycle_number,
                state.heaven_name,
                bar,
                state.heaven_progress_pct,
                wave
            );
        }

        println!();
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(target_arch = "wasm32")]
struct BrowserBackend {
    inner: ratzilla::DomBackend,
    viewport: std::rc::Rc<std::cell::Cell<ratzilla::ratatui::layout::Size>>,
}

#[cfg(target_arch = "wasm32")]
impl ratzilla::ratatui::backend::Backend for BrowserBackend {
    type Error = std::io::Error;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a ratzilla::ratatui::buffer::Cell)>,
    {
        self.inner.draw(content)
    }

    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.hide_cursor()
    }

    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.inner.show_cursor()
    }

    fn get_cursor_position(&mut self) -> Result<ratzilla::ratatui::layout::Position, Self::Error> {
        self.inner.get_cursor_position()
    }

    fn set_cursor_position<P: Into<ratzilla::ratatui::layout::Position>>(
        &mut self,
        position: P,
    ) -> Result<(), Self::Error> {
        self.inner.set_cursor_position(position)
    }

    fn clear(&mut self) -> Result<(), Self::Error> {
        self.inner.clear()
    }

    fn clear_region(
        &mut self,
        clear_type: ratzilla::ratatui::backend::ClearType,
    ) -> Result<(), Self::Error> {
        self.inner.clear_region(clear_type)
    }

    fn size(&self) -> Result<ratzilla::ratatui::layout::Size, Self::Error> {
        Ok(self.viewport.get())
    }

    fn window_size(&mut self) -> Result<ratzilla::ratatui::backend::WindowSize, Self::Error> {
        self.inner.window_size()
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        self.inner.flush()
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn measured_viewport(
    width: f64,
    height: f64,
    cell_width: f64,
    cell_height: f64,
) -> Option<ratzilla::ratatui::layout::Size> {
    if !width.is_finite()
        || !height.is_finite()
        || !cell_width.is_finite()
        || !cell_height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || cell_width <= 0.0
        || cell_height <= 0.0
    {
        return None;
    }
    Some(ratzilla::ratatui::layout::Size::new(
        (width / cell_width) as u16,
        (height / cell_height) as u16,
    ))
}

#[cfg(target_arch = "wasm32")]
fn grid_content_line(grid: &ratzilla::web_sys::Element) -> Option<ratzilla::web_sys::Element> {
    grid.first_element_child()?.next_element_sibling()
}

#[cfg(target_arch = "wasm32")]
fn grid_cell_at_target(
    grid: &ratzilla::web_sys::Element,
    cell: ratzilla::web_sys::Element,
) -> Option<(u16, u16)> {
    let line = cell.parent_element()?;
    if line.parent_element().as_ref() != Some(grid) {
        return None;
    }

    fn index(element: ratzilla::web_sys::Element) -> Option<u16> {
        let mut count: u16 = 0;
        let mut previous = element.previous_element_sibling();
        while let Some(element) = previous {
            count = count.checked_add(1)?;
            previous = element.previous_element_sibling();
        }
        Some(count)
    }

    Some((index(cell)?, index(line)?))
}

#[cfg(target_arch = "wasm32")]
pub fn run() -> std::io::Result<()> {
    use js_sys::Date;
    use ratzilla::DomBackend;
    use ratzilla::ratatui::{Terminal, backend::Backend};
    use ratzilla::web_sys::{
        Event,
        wasm_bindgen::{JsCast, closure::Closure},
    };
    use std::{
        cell::{Cell, RefCell},
        io,
        rc::Rc,
    };

    let cycles: Vec<UnderworldCycle> = (1..=14).map(UnderworldCycle::new).collect();
    let scroll = Rc::new(RefCell::new(clock_display::TimelineScroll::default()));
    let tab = Rc::new(Cell::new(clock_display::Tab::default()));
    let tabs_area = Rc::new(Cell::new(ratzilla::ratatui::layout::Rect::default()));
    let redraw = Rc::new(Cell::new(false));
    let mut inner = DomBackend::new()?;
    let viewport = Rc::new(Cell::new(inner.window_size()?.columns_rows));
    let backend = BrowserBackend {
        inner,
        viewport: Rc::clone(&viewport),
    };
    let mut terminal = Terminal::new(backend)?;
    register_timeline_navigation(
        Rc::clone(&scroll),
        Rc::clone(&tab),
        Rc::clone(&tabs_area),
        Rc::clone(&redraw),
    )?;

    let window = ratzilla::web_sys::window()
        .ok_or_else(|| io::Error::other("browser window unavailable"))?;
    let resize_redraw = Rc::clone(&redraw);
    let resize = Closure::<dyn FnMut(Event)>::new(move |_: Event| resize_redraw.set(true));
    window
        .add_event_listener_with_callback("resize", resize.as_ref().unchecked_ref())
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    resize.forget();

    let animation = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
    let next_animation = Rc::clone(&animation);
    let animation_window = window.clone();
    *animation.borrow_mut() = Some(Closure::new(move || {
        if let Some(size) = animation_window
            .document()
            .and_then(|document| document.get_element_by_id("grid"))
            .and_then(|grid| grid_content_line(&grid))
            .and_then(|line| {
                let cell = line.first_element_child()?;
                measured_viewport(
                    animation_window.inner_width().ok()?.as_f64()?,
                    animation_window.inner_height().ok()?.as_f64()?,
                    cell.get_bounding_client_rect().width(),
                    line.get_bounding_client_rect().height(),
                )
            })
        {
            viewport.set(size);
        }
        if redraw.replace(false) {
            terminal.clear().expect("failed to redraw browser clock");
        }
        terminal
            .draw(|frame| {
                let header_columns = animation_window
                    .document()
                    .and_then(|document| document.get_element_by_id("grid"))
                    .and_then(|grid| grid.first_element_child())
                    .and_then(|line| line.first_element_child())
                    .map(|cell| cell.get_bounding_client_rect().width())
                    .filter(|width| *width > 0.0)
                    .and_then(|cell| {
                        animation_window
                            .inner_width()
                            .ok()?
                            .as_f64()
                            .map(|width| ((width / cell) as u16).saturating_sub(1))
                    });
                tabs_area.set(clock_display::clock_layout(frame.area())[2]);
                if let Some(window) = ratzilla::web_sys::window()
                    && let Some(grid) = window
                        .document()
                        .and_then(|document| document.get_element_by_id("grid"))
                {
                    let offset = if tab.get() == clock_display::Tab::Clock {
                        window
                            .inner_width()
                            .ok()
                            .and_then(|width| width.as_f64())
                            .zip(
                                grid_content_line(&grid)
                                    .and_then(|line| line.first_element_child())
                                    .map(|cell| cell.get_bounding_client_rect().width()),
                            )
                            .map(|(width, cell)| {
                                ((width - f64::from(frame.area().width) * cell) / 2.0).max(0.0)
                            })
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    let style = format!("transform: translateX({offset}px)");
                    if grid.get_attribute("style").as_deref() != Some(&style) {
                        let _ = grid.set_attribute("style", &style);
                    }
                }
                let date = Date::new_0();
                let clock = clock_display::Clock {
                    unix_secs: date.get_time() / 1000.0,
                    header_columns,
                };
                clock_display::render(frame, &clock, &cycles, &mut scroll.borrow_mut(), tab.get());
            })
            .expect("failed to draw browser clock");
        if let Some(callback) = next_animation.borrow().as_ref() {
            let _ = animation_window.request_animation_frame(callback.as_ref().unchecked_ref());
        }
    }));
    window
        .request_animation_frame(
            animation
                .borrow()
                .as_ref()
                .unwrap()
                .as_ref()
                .unchecked_ref(),
        )
        .map_err(|error| io::Error::other(format!("{error:?}")))?;

    Ok(())
}

#[cfg(any(target_arch = "wasm32", test))]
fn is_zoom_shortcut(meta: bool, ctrl: bool, alt: bool, key: &str) -> bool {
    (meta || ctrl) && !alt && matches!(key, "+" | "=" | "-" | "_" | "0")
}

#[cfg(target_arch = "wasm32")]
fn register_timeline_navigation(
    scroll: std::rc::Rc<std::cell::RefCell<clock_display::TimelineScroll>>,
    tab: std::rc::Rc<std::cell::Cell<clock_display::Tab>>,
    tabs_area: std::rc::Rc<std::cell::Cell<ratzilla::ratatui::layout::Rect>>,
    redraw: std::rc::Rc<std::cell::Cell<bool>>,
) -> std::io::Result<()> {
    use ratzilla::web_sys::{
        KeyboardEvent, MouseEvent,
        wasm_bindgen::{JsCast, closure::Closure},
    };
    use std::{io, rc::Rc};

    let document = ratzilla::web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| io::Error::other("browser document unavailable"))?;
    let keyboard_scroll = Rc::clone(&scroll);
    let keyboard_tab = Rc::clone(&tab);
    let keyboard = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if is_zoom_shortcut(
            event.meta_key(),
            event.ctrl_key(),
            event.alt_key(),
            &event.key(),
        ) {
            redraw.set(true);
            return;
        }
        if event.ctrl_key() || event.alt_key() || event.meta_key() {
            return;
        }
        match event.key().as_str() {
            "1" => {
                keyboard_tab.set(clock_display::Tab::Clock);
                event.prevent_default();
                return;
            }
            "2" => {
                keyboard_tab.set(clock_display::Tab::Cycles);
                event.prevent_default();
                return;
            }
            _ => {}
        }
        if keyboard_tab.get() != clock_display::Tab::Cycles {
            return;
        }
        let mut scroll = keyboard_scroll.borrow_mut();
        if !scroll.can_scroll() {
            return;
        }
        match event.key().as_str() {
            "ArrowUp" | "ArrowLeft" => scroll.up(1),
            "ArrowDown" | "ArrowRight" => scroll.down(1),
            "PageUp" => {
                let amount = scroll.page_size();
                scroll.up(amount);
            }
            "PageDown" => {
                let amount = scroll.page_size();
                scroll.down(amount);
            }
            "Home" => scroll.home(),
            "End" => scroll.end(),
            _ => return,
        }
        event.prevent_default();
    });
    document
        .add_event_listener_with_callback("keydown", keyboard.as_ref().unchecked_ref())
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    keyboard.forget();

    let click_document = document.clone();
    let click = Closure::<dyn FnMut(MouseEvent)>::new(move |event: MouseEvent| {
        if event.button() != 0 {
            return;
        }
        let Some(grid) = click_document.get_element_by_id("grid") else {
            return;
        };
        let Some((col, row)) = event
            .target()
            .and_then(|target| target.dyn_into().ok())
            .and_then(|cell| grid_cell_at_target(&grid, cell))
        else {
            return;
        };
        if let Some(selected) = clock_display::Tab::from_click(col, row, tabs_area.get()) {
            tab.set(selected);
        } else if tab.get() == clock_display::Tab::Cycles {
            scroll.borrow_mut().click(col, row);
        }
    });
    document
        .add_event_listener_with_callback("click", click.as_ref().unchecked_ref())
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    click.forget();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{is_zoom_shortcut, measured_viewport};
    use ratzilla::ratatui::layout::Size;

    #[test]
    fn detects_zoom_shortcuts_without_treating_normal_keys_as_zoom() {
        for key in ["+", "=", "-", "_", "0"] {
            assert!(is_zoom_shortcut(true, false, false, key));
            assert!(is_zoom_shortcut(false, true, false, key));
            assert!(!is_zoom_shortcut(false, false, false, key));
            assert!(!is_zoom_shortcut(true, false, true, key));
        }
        assert!(!is_zoom_shortcut(true, false, false, "1"));
    }

    #[test]
    fn viewport_uses_measured_cell_size() {
        assert_eq!(
            measured_viewport(800.0, 600.0, 8.0, 20.0),
            Some(Size::new(100, 30))
        );
        assert_eq!(
            measured_viewport(600.0, 600.0, 8.0, 20.0),
            Some(Size::new(75, 30))
        );
        assert_eq!(measured_viewport(600.0, 600.0, 0.0, 20.0), None);
    }
}
