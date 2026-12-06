use super::{CONVERGENCE_EPOCH_SECS, SEC_PER_DAY, UnderworldCycle, format_duration, progress_bar};
use ratzilla::ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
};

const BACKGROUND: Color = Color::Rgb(9, 15, 23);
const GOLD: Color = Color::Rgb(240, 196, 120);
const TEAL: Color = Color::Rgb(112, 220, 199);
const ROSE: Color = Color::Rgb(232, 150, 155);
const TEXT: Color = Color::Rgb(221, 227, 222);
const MUTED: Color = Color::Rgb(126, 151, 155);
const DAY: Color = Color::Rgb(100, 235, 135);
const NIGHT: Color = Color::Rgb(255, 100, 100);

pub(super) struct Clock {
    pub unix_secs: f64,
    pub header_columns: Option<u16>,
}

const HEADER_TITLE: &str = "  MAYAN HARMONIC CLOCK";
const MAYA_NUMERALS: [char; 7] = ['𝋡', '𝋢', '𝋣', '𝋤', '𝋥', '𝋦', '𝋧'];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Clock,
    Cycles,
}

impl Tab {
    pub fn from_click(col: u16, row: u16, tabs: Rect) -> Option<Self> {
        if tabs.is_empty() || row != tabs.y || col < tabs.x || col >= tabs.right() {
            return None;
        }
        match col - tabs.x {
            0..=10 => Some(Self::Clock),
            12..=26 => Some(Self::Cycles),
            _ => None,
        }
    }
}

pub(super) fn clock_layout(area: Rect) -> [Rect; 3] {
    let [header, content, tabs] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    [
        header,
        content,
        Rect::new(tabs.x, tabs.y, tabs.width.min(27), tabs.height),
    ]
}

fn centered_width(area: Rect, width: u16) -> Rect {
    let width = width.min(area.width);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y,
        width,
        area.height,
    )
}

fn underworld_parts(name: &str) -> Option<(&str, &str)> {
    let (prefix, suffix) = name.split_once(" Underworld")?;
    (suffix.is_empty() || suffix.starts_with(" (")).then_some((prefix, suffix))
}

fn cycle_name(name: &str) -> &str {
    underworld_parts(name).map_or(name, |(prefix, _)| prefix)
}

fn compact_duration(secs: f64) -> String {
    let duration = format_duration(secs);
    for (suffix, unit) in [
        (" Billion Years", "B yr"),
        (" Million Years", "M yr"),
        (" Thousand Years", "k yr"),
        (" Years", " yr"),
        (" Days", " d"),
        (" Hours", " h"),
        (" Minutes", " min"),
        (" Seconds", " s"),
    ] {
        if let Some(value) = duration.strip_suffix(suffix) {
            return format!("{value}{unit}");
        }
    }
    duration
}

#[derive(Default)]
pub(super) struct TimelineScroll {
    offset: usize,
    max_offset: usize,
    page_size: usize,
    heading: Rect,
}

impl TimelineScroll {
    pub fn can_scroll(&self) -> bool {
        self.max_offset > 0
    }

    pub fn up(&mut self, amount: usize) {
        self.offset = self.offset.saturating_sub(amount);
    }

    pub fn down(&mut self, amount: usize) {
        self.offset = self.offset.saturating_add(amount).min(self.max_offset);
    }

    pub fn page_size(&self) -> usize {
        self.page_size.max(1)
    }

    pub fn home(&mut self) {
        self.offset = 0;
    }

    pub fn end(&mut self) {
        self.offset = self.max_offset;
    }

    pub fn click(&mut self, col: u16, row: u16) {
        if self.max_offset == 0 || row != self.heading.y {
            return;
        }
        let x = col.saturating_sub(self.heading.x);
        if col >= self.heading.x && (1..=3).contains(&x) {
            self.up(1);
        } else if col >= self.heading.x && (5..=7).contains(&x) {
            self.down(1);
        }
    }
}

const DIGITS: [[&str; 5]; 10] = [
    ["███", "█ █", "█ █", "█ █", "███"],
    ["  █", "  █", "  █", "  █", "  █"],
    ["███", "  █", "███", "█  ", "███"],
    ["███", "  █", "███", "  █", "███"],
    ["█ █", "█ █", "███", "  █", "  █"],
    ["███", "█  ", "███", "  █", "███"],
    ["███", "█  ", "███", "█ █", "███"],
    ["███", "  █", "  █", "  █", "  █"],
    ["███", "█ █", "███", "█ █", "███"],
    ["███", "█ █", "███", "  █", "███"],
];

fn elapsed_footer(seconds: f64, width: u16) -> String {
    let days = seconds / SEC_PER_DAY;
    let elapsed = format!("{days:+.10} DAYS");
    let full = format!("{elapsed} SINCE 28OCT2011");

    if full.len() <= width as usize {
        full
    } else if elapsed.len() <= width as usize {
        elapsed
    } else {
        (0..=10)
            .rev()
            .map(|precision| format!("{days:+.precision$}d"))
            .find(|short| short.len() <= width as usize)
            .unwrap_or_default()
    }
}

pub(super) fn render(
    frame: &mut Frame,
    clock: &Clock,
    cycles: &[UnderworldCycle],
    scroll: &mut TimelineScroll,
    tab: Tab,
) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(BACKGROUND).fg(TEXT)),
        area,
    );
    if area.is_empty() {
        return;
    }

    let header_columns = clock.header_columns.unwrap_or(area.width).min(area.width);
    let [header, content, tabs] = clock_layout(area);
    let title_area = Rect::new(header.x, header.y, header_columns, header.height.min(1));
    frame.render_widget(
        Paragraph::new(HEADER_TITLE).style(Style::default().fg(TEAL).add_modifier(Modifier::BOLD)),
        title_area,
    );
    let selected = Style::default().fg(GOLD).add_modifier(Modifier::BOLD);
    let unselected = Style::default().fg(MUTED);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                " [1] CLOCK ",
                if tab == Tab::Clock {
                    selected
                } else {
                    unselected
                },
            ),
            Span::raw(" "),
            Span::styled(
                "[2] LIVE CYCLES",
                if tab == Tab::Cycles {
                    selected
                } else {
                    unselected
                },
            ),
        ])),
        tabs,
    );
    let footer_x = tabs.right().saturating_add(1).min(area.right());
    let footer = Rect::new(footer_x, tabs.y, area.right() - footer_x, tabs.height);
    let elapsed = elapsed_footer(clock.unix_secs - CONVERGENCE_EPOCH_SECS, footer.width);
    frame.render_widget(
        Paragraph::new(elapsed)
            .style(Style::default().fg(MUTED))
            .alignment(Alignment::Right),
        footer,
    );

    match tab {
        Tab::Clock => render_hero(frame, content, clock, cycles),
        Tab::Cycles => render_timeline(frame, content, clock.unix_secs, cycles, scroll),
    }
}

fn render_hero(frame: &mut Frame, area: Rect, clock: &Clock, cycles: &[UnderworldCycle]) {
    if area.is_empty() {
        return;
    }

    let mut lines = Vec::new();
    let segments: Vec<_> = cycles
        .iter()
        .map(|cycle| {
            let state = cycle.state_at(clock.unix_secs);
            (
                cycle.level,
                state.heaven_index / 2 + 1,
                if state.heaven_index % 2 == 0 {
                    DAY
                } else {
                    NIGHT
                },
            )
        })
        .collect();
    let split = segments
        .iter()
        .position(|(level, _, _)| *level > 7)
        .unwrap_or(segments.len());
    let sections = [&segments[..split], &segments[split..]];
    let last_level = segments.last().map(|segment| segment.0);
    let large_capacity = (area.width.saturating_sub(1) as usize / 10).max(1);
    let large_groups: usize = sections
        .iter()
        .map(|section| section.len().div_ceil(large_capacity))
        .sum();
    let large = area.width >= 11 && large_groups * 6 + 1 <= area.height as usize;

    if large {
        for group in sections
            .iter()
            .flat_map(|section| section.chunks(large_capacity))
        {
            let mut labels = vec![Span::raw(" ")];
            for (level, _, _) in group {
                labels.push(Span::styled(
                    format!("L{level:02}    "),
                    Style::default().fg(MUTED),
                ));
                labels.push(Span::raw("   "));
            }
            lines.push(Line::from(labels));
            for row in 0..5 {
                let mut spans = vec![Span::raw(" ")];
                for (level, number, color) in group {
                    spans.push(Span::styled(
                        format!("{} {}", DIGITS[number / 10][row], DIGITS[number % 10][row]),
                        Style::default().fg(*color),
                    ));
                    if Some(*level) != last_level {
                        spans.push(Span::styled(
                            if row == 1 || row == 3 { " █ " } else { "   " },
                            Style::default().fg(MUTED),
                        ));
                    } else {
                        spans.push(Span::raw("   "));
                    }
                }
                lines.push(Line::from(spans));
            }
        }
    } else {
        let capacity = (area.width.saturating_sub(1) as usize / 3).max(1);
        for group in sections.iter().flat_map(|section| section.chunks(capacity)) {
            lines.push(Line::styled(
                format!(" LEVELS {:02}–{:02}", group[0].0, group[group.len() - 1].0),
                Style::default().fg(MUTED),
            ));
            let mut spans = vec![Span::raw(" ")];
            for (level, number, color) in group {
                spans.push(Span::styled(
                    format!("{number:02}"),
                    Style::default().fg(*color).add_modifier(Modifier::BOLD),
                ));
                if Some(*level) != last_level {
                    spans.push(Span::styled(":", Style::default().fg(MUTED)));
                } else {
                    spans.push(Span::raw(" "));
                }
            }
            lines.push(Line::from(spans));
        }
    }

    lines.push(Line::from(vec![
        Span::styled(" GREEN DAY", Style::default().fg(DAY)),
        Span::styled("  /  RED NIGHT", Style::default().fg(NIGHT)),
    ]));
    let height = (lines.len() as u16).min(area.height);
    let centered = Rect::new(
        area.x,
        area.y + (area.height - height) / 2,
        area.width,
        height,
    );
    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), centered);
}

fn render_timeline(
    frame: &mut Frame,
    area: Rect,
    now: f64,
    cycles: &[UnderworldCycle],
    scroll: &mut TimelineScroll,
) {
    if area.is_empty() {
        return;
    }

    let column_header_height = u16::from(area.height >= 3);
    let [_, _, rows] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(column_header_height),
        Constraint::Min(0),
    ])
    .areas(area);
    scroll.page_size = rows.height as usize;
    scroll.max_offset = cycles.len().saturating_sub(scroll.page_size.max(1));
    scroll.offset = scroll.offset.min(scroll.max_offset);
    let heading = if scroll.max_offset > 0 {
        let mut visible = cycles
            .iter()
            .rev()
            .skip(scroll.offset)
            .take(scroll.page_size.max(1));
        let first = visible.next().map(|cycle| cycle.level).unwrap_or_default();
        let last = visible.last().map(|cycle| cycle.level).unwrap_or(first);
        Line::styled(
            format!(" [<] [>]  {:02}–{:02}/{}", first, last, cycles.len()),
            Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
        )
    } else {
        Line::from(vec![
            Span::styled(
                "CYCLES",
                Style::default().fg(TEAL).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  ·  LEVELS", Style::default().fg(MUTED)),
        ])
    };
    let percent_width = if area.width >= 60 { 6 } else { 4 };
    let name_width = cycles
        .iter()
        .map(|cycle| cycle_name(&cycle.name).chars().count())
        .max()
        .unwrap_or(0)
        .max("Underworlds".len());
    let cycle_width = cycles
        .iter()
        .map(|cycle| compact_duration(cycle.total_duration_secs).len())
        .max()
        .unwrap_or(0)
        .max("Cycle length".len());
    let phase_width = cycles
        .iter()
        .map(|cycle| compact_duration(cycle.heaven_duration_secs).len())
        .max()
        .unwrap_or(0)
        .max("Phase length".len());
    let base_width = 3 + name_width + 1 + 3 + 2 + 1 + 2 + 1 + 2 + percent_width;
    let lengths_width = 2 + cycle_width + 2 + phase_width;
    let show_lengths = usize::from(area.width) >= base_width + lengths_width;
    let used_width = base_width + if show_lengths { lengths_width } else { 0 };
    let show_polarity = area.width >= 48 && usize::from(area.width) >= used_width + 9;
    let show_bar = usize::from(area.width) >= used_width + if show_polarity { 9 } else { 0 } + 9;
    let column_heading = if show_lengths {
        format!(
            "   {:<name_width$} {:width$}  {:<cycle_width$}  {:<phase_width$}",
            "Underworlds",
            "",
            "Cycle length",
            "Phase length",
            width = base_width - 3 - name_width - 1
        )
    } else {
        "   Underworlds".to_string()
    };
    let mut rendered_rows = Vec::new();
    for (index, cycle) in cycles.iter().rev().skip(scroll.offset).enumerate() {
        let y = index as u16;
        if y >= rows.height {
            break;
        }
        let row = Rect::new(rows.x, rows.y + y, rows.width, 1);
        let state = cycle.state_at(now);
        let color = if state.polarity >= 0.0 { TEAL } else { ROSE };
        let direction = if state.polarity >= 0.0 { "▲" } else { "▼" };

        let name = cycle_name(&cycle.name);
        let phase = state.heaven_name.split_whitespace().next().unwrap_or("");
        let day_night = if state.heaven_index % 2 == 0 {
            '☀'
        } else {
            '☾'
        };
        let phase_symbol = MAYA_NUMERALS[state.heaven_index / 2];
        let percent = if row.width >= 60 {
            format!("{:04.1}%", state.heaven_progress_pct)
        } else {
            format!("{:02.0}%", state.heaven_progress_pct)
        };
        let mut spans = vec![
            Span::styled(format!("{:02} ", cycle.level), Style::default().fg(GOLD)),
            Span::raw(format!("{name:<name_width$} ")),
            Span::styled(
                format!("{phase:<3}  {day_night}  {phase_symbol}  {percent:>percent_width$}"),
                Style::default().fg(color),
            ),
        ];
        if show_lengths {
            spans.push(Span::raw(format!(
                "  {:<cycle_width$}  {:<phase_width$}",
                compact_duration(cycle.total_duration_secs),
                compact_duration(cycle.heaven_duration_secs)
            )));
        }
        if show_polarity {
            spans.push(Span::styled(
                format!("  {direction} {:+.2}", state.polarity),
                Style::default().fg(color),
            ));
        }
        if show_bar {
            spans.push(Span::styled(
                format!("  {}", progress_bar(state.heaven_progress_pct, 7)),
                Style::default().fg(color),
            ));
        }
        rendered_rows.push(Line::from(spans));
    }

    let width = rendered_rows
        .iter()
        .map(Line::width)
        .chain(std::iter::once(heading.width()))
        .chain(std::iter::once(column_heading.len()))
        .max()
        .unwrap_or(0)
        .min(area.width as usize) as u16;
    let height =
        (1 + column_header_height as usize + rendered_rows.len()).min(area.height as usize) as u16;
    let table = centered_width(
        Rect::new(
            area.x,
            area.y + (area.height - height) / 2,
            area.width,
            height,
        ),
        width,
    );
    let [heading_area, column_header, rows] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(column_header_height),
        Constraint::Min(0),
    ])
    .areas(table);
    scroll.heading = heading_area;
    let heading_area = if scroll.can_scroll() {
        heading_area
    } else {
        Rect::new(area.x, heading_area.y, area.width, heading_area.height)
    };
    frame.render_widget(
        Paragraph::new(heading).alignment(if scroll.can_scroll() {
            Alignment::Left
        } else {
            Alignment::Center
        }),
        heading_area,
    );
    frame.render_widget(
        Paragraph::new(column_heading).style(Style::default().fg(MUTED)),
        column_header,
    );
    for (index, line) in rendered_rows.into_iter().enumerate() {
        let row = Rect::new(rows.x, rows.y + index as u16, rows.width, 1);
        frame.render_widget(Paragraph::new(line).alignment(Alignment::Left), row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratzilla::ratatui::{Terminal, backend::TestBackend};

    fn screen(width: u16, height: u16, scroll: &mut TimelineScroll, tab: Tab) -> String {
        screen_at(width, height, scroll, tab, CONVERGENCE_EPOCH_SECS)
    }

    fn screen_at(
        width: u16,
        height: u16,
        scroll: &mut TimelineScroll,
        tab: Tab,
        unix_secs: f64,
    ) -> String {
        screen_at_header_width(width, height, scroll, tab, unix_secs, None)
    }

    fn screen_at_header_width(
        width: u16,
        height: u16,
        scroll: &mut TimelineScroll,
        tab: Tab,
        unix_secs: f64,
        header_columns: Option<u16>,
    ) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let clock = Clock {
            unix_secs,
            header_columns,
        };
        let cycles: Vec<_> = (1..=14).map(UnderworldCycle::new).collect();
        terminal
            .draw(|frame| render(frame, &clock, &cycles, scroll, tab))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .chunks(width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn clock_tab_hides_cycle_table() {
        let screen = screen(100, 26, &mut TimelineScroll::default(), Tab::default());
        let rows: Vec<_> = screen.lines().collect();
        assert!(rows[25].contains("[1] CLOCK"));
        assert!(rows[25].contains("[2] LIVE CYCLES"));
        assert!(rows[25].contains("DAYS SINCE 28OCT2011"));
        assert!(!rows[0].contains("[1] CLOCK"));
        assert!(screen.contains("MAYAN HARMONIC CLOCK"));
        assert!(!screen.contains("CONVERGENCE  /"));
        assert!(!screen.contains(" LOCAL "));
        assert!(!screen.contains("17:34:56"));
        assert!(screen.contains("L01"));
        assert!(screen.contains("L14"));
        assert!(screen.contains("GREEN DAY"));
        assert!(screen.contains("RED NIGHT"));
        assert!(!screen.contains("Cellular Underworld"));
        assert!(!screen.contains("CYCLES  ·  LEVELS"));
    }

    #[test]
    fn clock_tab_content_is_centered() {
        let screen = screen(100, 30, &mut TimelineScroll::default(), Tab::Clock);
        let rows: Vec<_> = screen.lines().collect();
        let heading = rows
            .iter()
            .position(|row| row.contains("MAYAN HARMONIC CLOCK"))
            .unwrap();
        assert_eq!(heading, 0);
        assert!(rows[heading].starts_with("  MAYAN HARMONIC CLOCK"));
        assert_eq!(rows.iter().position(|row| row.contains("L01")), Some(8));
    }

    #[test]
    fn clock_margins_shrink_before_rows_wrap() {
        let wide = screen(100, 30, &mut TimelineScroll::default(), Tab::Clock);
        let narrow = screen(71, 30, &mut TimelineScroll::default(), Tab::Clock);
        let start = |screen: &str| {
            screen
                .lines()
                .find(|line| line.contains("L01"))
                .unwrap()
                .find("L01")
                .unwrap()
        };
        assert!(start(&narrow) < start(&wide));
        let first = narrow.lines().find(|line| line.contains("L01")).unwrap();
        assert!(first.contains("L07"));
    }

    #[test]
    fn clock_rows_align_with_and_without_final_separator() {
        let wide = screen(100, 30, &mut TimelineScroll::default(), Tab::Clock);
        let rows: Vec<_> = wide.lines().collect();
        let first = rows.iter().position(|row| row.contains("L01")).unwrap();
        let second = rows.iter().position(|row| row.contains("L08")).unwrap();
        assert_eq!(rows[first].find("L01"), rows[second].find("L08"));
        for offset in 1..=5 {
            assert_eq!(
                rows[first + offset].find('█'),
                rows[second + offset].find('█')
            );
        }

        let compact = screen(36, 22, &mut TimelineScroll::default(), Tab::Clock);
        let rows: Vec<_> = compact.lines().collect();
        let first = rows
            .iter()
            .position(|row| row.contains("LEVELS 01–07"))
            .unwrap();
        let second = rows
            .iter()
            .position(|row| row.contains("LEVELS 08–14"))
            .unwrap();
        assert_eq!(rows[first + 1].find("01:"), rows[second + 1].find("01:"));
    }

    #[test]
    fn cycles_tab_shows_all_cycles() {
        let screen = screen(100, 26, &mut TimelineScroll::default(), Tab::Cycles);
        let rows: Vec<_> = screen.lines().collect();
        assert!(rows[25].contains("[1] CLOCK"));
        assert!(rows[25].contains("[2] LIVE CYCLES"));
        assert!(rows[25].contains("DAYS SINCE 28OCT2011"));
        assert!(rows[0].contains("MAYAN HARMONIC CLOCK"));
        assert!(screen.contains("Cellular"));
        assert!(screen.contains("Galactic"));
        assert!(screen.contains("Millisecond"));
        assert!(screen.contains("Underworlds"));
        assert!(!screen.contains("Cellular Underworld"));
        assert!(screen.contains("CYCLES  ·  LEVELS"));
        assert!(!screen.contains("LIVE CYCLES  ·  LEVELS"));
        assert!(!screen.contains("14 → 01"));
        assert!(screen.contains("1st  ☀  𝋡"));
    }

    #[test]
    fn cycles_view_centers_and_reduces_margins_on_narrow_screens() {
        let wide = screen(120, 26, &mut TimelineScroll::default(), Tab::Cycles);
        let narrow = screen(60, 26, &mut TimelineScroll::default(), Tab::Cycles);
        let heading = wide
            .lines()
            .find(|line| line.contains("CYCLES  ·  LEVELS"))
            .unwrap();
        let left = heading.chars().take_while(|ch| *ch == ' ').count();
        let right = 120 - heading.trim_end().chars().count();
        assert!(left.abs_diff(right) <= 1);
        let row_start = |screen: &str| {
            screen
                .lines()
                .find(|line| line.contains("Cellular"))
                .unwrap()
                .find("01")
                .unwrap()
        };
        assert!(row_start(&narrow) < row_start(&wide));
        assert!(narrow.contains("Millisecond"));
    }

    #[test]
    fn compact_display_keeps_all_cycles_visible() {
        let screen = screen(36, 22, &mut TimelineScroll::default(), Tab::Cycles);
        assert!(
            screen
                .lines()
                .any(|line| line.trim_start().starts_with("01 Cellular"))
        );
        assert!(
            screen
                .lines()
                .any(|line| line.trim_start().starts_with("14 Millisecond"))
        );
        assert!(screen.contains("Cellular"));
        assert!(screen.contains("Millisecond"));
        assert!(screen.lines().last().unwrap().ends_with('d'));
    }

    #[test]
    fn cycle_columns_align_for_different_phases_and_progress() {
        let now = CONVERGENCE_EPOCH_SECS + 30.0 * SEC_PER_DAY;
        for width in [36, 100] {
            let screen = screen_at(width, 26, &mut TimelineScroll::default(), Tab::Cycles, now);
            let first = screen
                .lines()
                .find(|line| line.contains("Galactic"))
                .unwrap();
            let second = screen
                .lines()
                .find(|line| line.contains("Universal"))
                .unwrap();
            assert!(first.contains("1st  ☀  𝋡"));
            assert!(second.contains("1st  ☾  𝋡"));
            assert_eq!(first.find('%'), second.find('%'));
            assert_eq!(first.find("Galactic"), second.find("Universal"));
            assert!(first.trim_start().starts_with("08 Galactic"));
            assert!(second.trim_start().starts_with("09 Universal"));
            assert_eq!(first.find("08 "), second.find("09 "));
            assert_eq!(first.find("1st "), second.find("1st "));
            if width >= 100 {
                let direction = |line: &str| line.chars().position(|ch| ch == '▲' || ch == '▼');
                assert!(direction(first).is_some());
                assert_eq!(direction(first), direction(second));
            }
        }
    }

    #[test]
    fn cycles_show_aligned_cycle_and_phase_lengths_when_they_fit() {
        for width in [60, 100] {
            let screen = screen(width, 26, &mut TimelineScroll::default(), Tab::Cycles);
            let heading = screen
                .lines()
                .find(|line| line.contains("Cycle length"))
                .unwrap();
            let hyper = screen.lines().find(|line| line.contains("Hyper")).unwrap();
            let millisecond = screen
                .lines()
                .find(|line| line.contains("Millisecond"))
                .unwrap();
            let cellular = screen
                .lines()
                .find(|line| line.contains("Cellular"))
                .unwrap();
            let position =
                |line: &str, text: &str| line[..line.find(text).unwrap()].chars().count();
            assert_eq!(
                position(heading, "Cycle length"),
                position(hyper, "13.00 d")
            );
            assert_eq!(position(heading, "Phase length"), position(hyper, "1.00 d"));
            assert_eq!(position(hyper, "13.00 d"), position(millisecond, "7.020 s"));
            assert_eq!(
                position(hyper, "1.00 d"),
                position(millisecond, "540.000 ms")
            );
            assert!(cellular.contains("16.40B yr"));
            assert!(cellular.contains("1.26B yr"));
        }

        let narrow = screen(36, 26, &mut TimelineScroll::default(), Tab::Cycles);
        assert!(!narrow.contains("Cycle length"));
        assert!(narrow.contains("1st  ☀  𝋡"));
    }

    #[test]
    fn underworld_names_align_across_rows() {
        for (width, height) in [(60, 26), (100, 26), (60, 40), (100, 40)] {
            let screen = screen(width, height, &mut TimelineScroll::default(), Tab::Cycles);
            let tribal = screen.lines().find(|line| line.contains("Tribal")).unwrap();
            let universal = screen
                .lines()
                .find(|line| line.contains("Universal"))
                .unwrap();
            let hyper = screen.lines().find(|line| line.contains("Hyper")).unwrap();
            let quantum = screen
                .lines()
                .find(|line| line.contains("Quantum"))
                .unwrap();
            let chronos = screen
                .lines()
                .find(|line| line.contains("Chronos"))
                .unwrap();
            let subsecond = screen
                .lines()
                .find(|line| line.contains("Subsecond"))
                .unwrap();
            let millisecond = screen
                .lines()
                .find(|line| line.contains("Millisecond"))
                .unwrap();
            let heading = screen
                .lines()
                .find(|line| line.contains("Underworlds"))
                .unwrap();
            assert!(tribal.trim_start().starts_with("04 Tribal"));
            assert!(millisecond.trim_start().starts_with("14 Millisecond"));
            assert_eq!(tribal.find("Tribal"), universal.find("Universal"));
            assert_eq!(heading.find("Underworlds"), tribal.find("Tribal"));
            for row in [
                tribal,
                universal,
                hyper,
                quantum,
                chronos,
                subsecond,
                millisecond,
            ] {
                assert!(!row.contains("Underworld"));
                assert!(!row.contains("Ext."));
            }
        }
    }

    #[test]
    fn cycles_show_maya_numerals_for_each_day_and_night() {
        for width in [36, 100] {
            for index in 0..13 {
                let now = CONVERGENCE_EPOCH_SECS + (index as f64 * 20.0 + 1.0) * SEC_PER_DAY;
                let screen = screen_at(width, 40, &mut TimelineScroll::default(), Tab::Cycles, now);
                let row = screen
                    .lines()
                    .find(|line| line.contains("Universal"))
                    .unwrap();
                let day_night = if index % 2 == 0 { '☀' } else { '☾' };
                let symbol = char::from_u32(0x1d2e1 + (index / 2) as u32).unwrap();
                assert!(row.contains(&format!("{day_night}  {symbol}")), "{row}");
                assert!(!row.contains("Day"), "{row}");
                assert!(!row.contains("Night"), "{row}");
                for detail in [
                    "Breakthrough",
                    "Crisis",
                    "Flow",
                    "Consolidation",
                    "Fruition",
                ] {
                    assert!(!row.contains(detail), "{row}");
                }
            }
        }
    }

    #[test]
    fn cycle_footer_shows_tabs_without_legend() {
        for width in [36, 60, 120] {
            let screen = screen(width, 26, &mut TimelineScroll::default(), Tab::Cycles);
            let rows: Vec<_> = screen.lines().collect();
            let footer = rows.last().unwrap();
            assert!(footer.starts_with(" [1] CLOCK  [2] LIVE CYCLES"));
            assert!(!footer.contains("☀ Day"));
            assert!(screen.contains("Millisecond"));
        }
        let short = screen(27, 4, &mut TimelineScroll::default(), Tab::Cycles);
        assert!(short.contains("[2] LIVE CYCLES"));
    }

    #[test]
    fn cycle_progress_uses_zero_padded_percentages() {
        for (days, expected) in [(0.0, "00%"), (18.0, "90%"), (19.999, "100%")] {
            let screen = screen_at(
                36,
                22,
                &mut TimelineScroll::default(),
                Tab::Cycles,
                CONVERGENCE_EPOCH_SECS + days * SEC_PER_DAY,
            );
            let row = screen
                .lines()
                .find(|line| line.contains("Universal"))
                .unwrap();
            assert!(row.contains(expected), "{row}");
        }
        let tall = screen(100, 40, &mut TimelineScroll::default(), Tab::Cycles);
        assert!(tall.contains("00.0%"));
        let rounded = screen_at(
            100,
            40,
            &mut TimelineScroll::default(),
            Tab::Cycles,
            CONVERGENCE_EPOCH_SECS + 19.999 * SEC_PER_DAY,
        );
        let galactic = rounded
            .lines()
            .find(|line| line.contains("Galactic"))
            .unwrap();
        let universal = rounded
            .lines()
            .find(|line| line.contains("Universal"))
            .unwrap();
        assert!(universal.contains("100.0%"));
        assert_eq!(galactic.find("Galactic"), universal.find("Universal"));
    }

    #[test]
    fn tiny_display_does_not_panic() {
        let screen = screen(12, 4, &mut TimelineScroll::default(), Tab::Clock);
        assert!(screen.contains("[1] CLOCK"));
    }

    #[test]
    fn compact_clock_shows_every_level() {
        let screen = screen(36, 22, &mut TimelineScroll::default(), Tab::Clock);
        assert!(screen.contains("LEVELS 01–07"));
        assert!(screen.contains("LEVELS 08–14"));
        let mut lines = screen.lines();
        let first = lines
            .by_ref()
            .find(|line| line.contains("LEVELS 01–07"))
            .unwrap();
        assert!(first.contains("LEVELS 01–07"));
        let digits = lines.next().unwrap();
        assert!(digits.contains("01:01:01:01:01:01:01:"));
        lines
            .by_ref()
            .find(|line| line.contains("LEVELS 08–14"))
            .unwrap();
        let digits = lines.next().unwrap();
        assert!(digits.contains("01:01:01:01:01:01:01 "));
        assert!(screen.contains("GREEN DAY"));
        assert!(screen.contains("RED NIGHT"));
    }

    #[test]
    fn clock_breaks_after_level_seven_at_all_widths() {
        let wide = screen(200, 24, &mut TimelineScroll::default(), Tab::Clock);
        let first = wide.lines().find(|line| line.contains("L01")).unwrap();
        let second = wide.lines().find(|line| line.contains("L08")).unwrap();
        assert!(first.contains("L07"));
        assert!(!first.contains("L08"));
        assert!(second.contains("L14"));
        assert!(!second.contains("L07"));

        let narrow = screen(15, 22, &mut TimelineScroll::default(), Tab::Clock);
        assert!(narrow.contains("LEVELS 05–07"));
        assert!(narrow.contains("LEVELS 08–11"));
    }

    #[test]
    fn clock_digits_keep_their_shape_at_wide_viewports() {
        let small = screen(100, 24, &mut TimelineScroll::default(), Tab::Clock);
        let large = screen(200, 24, &mut TimelineScroll::default(), Tab::Clock);
        let first_digit_row = |screen: &str| {
            screen
                .lines()
                .find(|line| line.trim_start().starts_with('█'))
                .unwrap()
                .trim_start()
                .trim_end()
                .to_owned()
        };
        assert_eq!(first_digit_row(&large), first_digit_row(&small));
    }

    #[test]
    fn clock_segments_show_day_and_night_numbers_in_phase_colors() {
        let mut terminal = Terminal::new(TestBackend::new(12, 10)).unwrap();
        let clock = Clock {
            unix_secs: CONVERGENCE_EPOCH_SECS + 30.0 * SEC_PER_DAY,
            header_columns: None,
        };
        let cycles: Vec<_> = (8..=9).map(UnderworldCycle::new).collect();
        terminal
            .draw(|frame| {
                render(
                    frame,
                    &clock,
                    &cycles,
                    &mut TimelineScroll::default(),
                    Tab::Clock,
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer.cell((4, 4)).unwrap().symbol(), "0");
        assert_eq!(buffer.cell((5, 4)).unwrap().symbol(), "1");
        assert_eq!(buffer.cell((4, 4)).unwrap().fg, DAY);
        assert_eq!(buffer.cell((7, 4)).unwrap().symbol(), "0");
        assert_eq!(buffer.cell((8, 4)).unwrap().symbol(), "1");
        assert_eq!(buffer.cell((7, 4)).unwrap().fg, NIGHT);

        let cycle = UnderworldCycle::new(9);
        let second_day = cycle.state_at(CONVERGENCE_EPOCH_SECS + 50.0 * SEC_PER_DAY);
        assert_eq!(second_day.heaven_index / 2 + 1, 2);
        assert_eq!(second_day.heaven_index % 2, 0);
        let seventh_day = cycle.state_at(CONVERGENCE_EPOCH_SECS + 250.0 * SEC_PER_DAY);
        assert_eq!(seventh_day.heaven_index / 2 + 1, 7);
        assert_eq!(seventh_day.heaven_index % 2, 0);
    }

    #[test]
    fn tab_clicks_select_only_the_tab_bar() {
        let tabs = clock_layout(Rect::new(0, 0, 100, 26))[2];
        assert_eq!(tabs.y, 25);
        assert_eq!(tabs.x, 0);
        assert!(matches!(Tab::from_click(5, 25, tabs), Some(Tab::Clock)));
        assert!(matches!(Tab::from_click(18, 25, tabs), Some(Tab::Cycles)));
        assert!(Tab::from_click(11, 25, tabs).is_none());
        assert!(Tab::from_click(18, 0, tabs).is_none());
        assert!(Tab::from_click(18, 24, tabs).is_none());
        assert!(Tab::from_click(80, 25, tabs).is_none());
        let resized = clock_layout(Rect::new(0, 0, 100, 12))[2];
        assert!(matches!(
            Tab::from_click(18, 11, resized),
            Some(Tab::Cycles)
        ));
        assert!(Tab::from_click(18, 24, resized).is_none());
        assert!(Tab::from_click(18, 0, Rect::default()).is_none());
    }

    #[test]
    fn footer_tabs_are_left_aligned() {
        let screen = screen(100, 30, &mut TimelineScroll::default(), Tab::Clock);
        let rows: Vec<_> = screen.lines().collect();
        let tabs = rows[29];
        let left = tabs.find("[1] CLOCK").unwrap();
        assert_eq!(left, 1);
        assert!(tabs.contains("[2] LIVE CYCLES"));
        assert!(tabs.contains("DAYS SINCE 28OCT2011"));
    }

    #[test]
    fn elapsed_days_are_right_aligned_in_the_footer() {
        for tab in [Tab::Clock, Tab::Cycles] {
            let wide = screen_at_header_width(
                100,
                30,
                &mut TimelineScroll::default(),
                tab,
                CONVERGENCE_EPOCH_SECS + 5_517.94 * SEC_PER_DAY,
                Some(85),
            );
            let rows: Vec<_> = wide.lines().collect();
            assert!(rows[0].starts_with("  MAYAN HARMONIC CLOCK"));
            assert!(!rows[0].contains("DAYS"));
            assert!(!wide.contains("ANCHOR"));
            assert!(rows[29].contains("[2] LIVE CYCLES"));
            assert!(rows[29].ends_with("+5517.9400000000 DAYS SINCE 28OCT2011"));
        }
    }

    #[test]
    fn elapsed_time_shows_ten_decimal_places() {
        assert_eq!(
            elapsed_footer(5_517.94 * SEC_PER_DAY, 80),
            "+5517.9400000000 DAYS SINCE 28OCT2011"
        );
        assert_eq!(
            elapsed_footer(SEC_PER_DAY / 2.0, 36),
            "+0.5000000000 DAYS SINCE 28OCT2011"
        );
        assert_eq!(
            elapsed_footer(-SEC_PER_DAY / 2.0, 36),
            "-0.5000000000 DAYS SINCE 28OCT2011"
        );
        assert_eq!(
            elapsed_footer(0.0, 36),
            "+0.0000000000 DAYS SINCE 28OCT2011"
        );
        assert_eq!(
            elapsed_footer(0.001, 36),
            "+0.0000000116 DAYS SINCE 28OCT2011"
        );
    }

    #[test]
    fn elapsed_footer_fits_narrow_screens() {
        let seconds = 5_517.94 * SEC_PER_DAY;
        assert_eq!(elapsed_footer(seconds, 36), "+5517.9400000000 DAYS");
        assert_eq!(elapsed_footer(seconds, 21), "+5517.9400000000 DAYS");
        assert_eq!(elapsed_footer(seconds, 17), "+5517.9400000000d");
        let narrow = elapsed_footer(seconds, 12);
        assert!(narrow.len() <= 12);
        assert!(narrow.ends_with('d'));
        assert_eq!(elapsed_footer(seconds, 0), "");
    }

    #[test]
    fn short_display_can_navigate_and_clamps_after_resize() {
        let mut scroll = TimelineScroll::default();
        let first = screen(36, 12, &mut scroll, Tab::Cycles);
        assert!(scroll.can_scroll());
        assert!(first.contains("[<] [>]"));
        assert!(first.contains("14 Millisecond"));
        assert!(!first.contains("01 Cellular"));
        assert!(first.contains("14–07/14"));
        scroll.end();
        let last = screen(36, 12, &mut scroll, Tab::Cycles);
        assert!(last.contains("01 Cellular"));
        assert!(!last.contains("14 Millisecond"));
        assert!(last.contains("08–01/14"));
        scroll.click(scroll.heading.x + 2, scroll.heading.y);
        assert!(scroll.offset < scroll.max_offset);
        scroll.click(scroll.heading.x + 6, scroll.heading.y);
        assert_eq!(scroll.offset, scroll.max_offset);
        scroll.up(scroll.page_size());
        assert!(scroll.offset < scroll.max_offset);
        scroll.home();
        scroll.down(scroll.page_size());
        assert!(scroll.offset > 0);
        let resized = screen(100, 26, &mut scroll, Tab::Cycles);
        assert!(!scroll.can_scroll());
        assert_eq!(scroll.offset, 0);
        assert!(resized.contains("Cellular"));
        assert!(resized.contains("Millisecond"));
    }

    #[test]
    fn cycles_use_one_line_per_level_at_all_heights() {
        for (width, height) in [(36, 40), (100, 40), (120, 60)] {
            let screen = screen(width, height, &mut TimelineScroll::default(), Tab::Cycles);
            let lines: Vec<_> = screen.lines().collect();
            let first = lines
                .iter()
                .position(|line| line.contains("Millisecond"))
                .unwrap();
            let last = lines
                .iter()
                .position(|line| line.contains("Cellular"))
                .unwrap();
            assert_eq!(last - first, 13);
            for (index, line) in lines[first..=last].iter().enumerate() {
                assert!(
                    line.trim_start()
                        .starts_with(&format!("{:02} ", 14 - index)),
                    "{line}"
                );
                assert!(line.contains('%'), "{line}");
            }
        }
        let wide = screen(120, 60, &mut TimelineScroll::default(), Tab::Cycles);
        assert!(wide.contains("[░░░░░░░]"));
    }
}
