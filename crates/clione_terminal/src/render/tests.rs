use clione_core::*;

use super::*;
use clione_core::Size;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn make_frame(width: u16, height: u16, glyph: char) -> Frame {
    let mut frame = Frame::new(Size::new(width, height));

    for y in 0..height {
        for x in 0..width {
            frame.set(Vec2i::new(x as i32, y as i32), Cell::new(glyph));
        }
    }

    frame
}

fn take_output(renderer: &mut TerminalRenderer<Vec<u8>>) -> String {
    String::from_utf8(std::mem::take(&mut renderer.writer)).unwrap()
}

#[test]
fn first_render_draws_entire_frame() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let frame = make_frame(2, 1, 'A');

    renderer.render(&frame).unwrap();

    let output = take_output(&mut renderer);

    assert!(output.contains("\x1b[1;1H"));
    assert!(output.contains("AA"));
}

#[test]
fn rendering_unchanged_frame_produces_no_output() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let frame = make_frame(2, 1, 'A');

    renderer.render(&frame).unwrap();
    take_output(&mut renderer);

    renderer.render(&frame).unwrap();

    assert!(renderer.writer.is_empty());
}

#[test]
fn only_changed_cells_are_redrawn() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let frame = make_frame(2, 1, 'A');

    renderer.render(&frame).unwrap();
    take_output(&mut renderer);

    let mut next_frame = frame.clone();
    next_frame.set(Vec2i::new(1, 0), Cell::new('B'));

    renderer.render(&next_frame).unwrap();

    let output = take_output(&mut renderer);

    assert_eq!(output, "\x1b[1;2HB");
}

#[test]
fn resizing_frame_triggers_full_redraw() {
    let mut renderer = TerminalRenderer::new(Vec::new());

    let first_frame = make_frame(2, 1, 'A');
    renderer.render(&first_frame).unwrap();
    take_output(&mut renderer);

    let resized_frame = make_frame(3, 1, 'B');
    renderer.render(&resized_frame).unwrap();

    let output = take_output(&mut renderer);

    assert!(output.contains("\x1b[1;1H"));
    assert!(output.contains("BBB"));
}

#[test]
fn invalidate_triggers_full_redraw() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let frame = make_frame(2, 1, 'A');

    renderer.render(&frame).unwrap();
    take_output(&mut renderer);

    renderer.invalidate();
    renderer.render(&frame).unwrap();

    let output = take_output(&mut renderer);

    assert!(output.contains("\x1b[1;1H"));
    assert!(output.contains("AA"));
}

#[test]
fn foreground_and_background_colors_are_written() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let mut frame = Frame::new(Size::new(1, 1));

    frame.set(
        Vec2i::new(0, 0),
        Cell::new('X')
            .foreground(Color::Indexed(12))
            .background(Color::Rgb {
                r: 10,
                g: 20,
                b: 30,
            }),
    );

    renderer.render(&frame).unwrap();

    let output = take_output(&mut renderer);

    assert!(output.contains("\x1b[38;5;12m"));
    assert!(output.contains("\x1b[48;2;10;20;30m"));
    assert!(output.contains('X'));
}

#[test]
fn terminal_modes_are_enabled_and_restored() {
    let mut renderer = TerminalRenderer::new(Vec::new());

    renderer.enter_alternate_screen().unwrap();
    renderer.hide_cursor().unwrap();
    renderer.disable_wrap().unwrap();

    renderer.restore_terminal().unwrap();

    let output = take_output(&mut renderer);

    assert!(output.contains("\x1b[?1049h"));
    assert!(output.contains("\x1b[?25l"));
    assert!(output.contains("\x1b[?7l"));

    assert!(output.contains("\x1b[0m"));
    assert!(output.contains("\x1b[?1049l"));
    assert!(output.contains("\x1b[?25h"));
    assert!(output.contains("\x1b[?7h"));
}

#[test]
fn enabling_terminal_modes_twice_does_not_write_twice() {
    let mut renderer = TerminalRenderer::new(Vec::new());

    renderer.enter_alternate_screen().unwrap();
    renderer.hide_cursor().unwrap();
    renderer.disable_wrap().unwrap();

    let first_output = take_output(&mut renderer);

    renderer.enter_alternate_screen().unwrap();
    renderer.hide_cursor().unwrap();
    renderer.disable_wrap().unwrap();

    assert!(renderer.writer.is_empty());

    // 1回目の呼び出しでは各モードのシーケンスが出力されている
    assert!(first_output.contains("\x1b[?1049h"));
    assert!(first_output.contains("\x1b[?25l"));
    assert!(first_output.contains("\x1b[?7l"));
}

#[test]
fn restoring_terminal_twice_does_not_restore_modes_twice() {
    let mut renderer = TerminalRenderer::new(Vec::new());

    renderer.enter_alternate_screen().unwrap();
    renderer.hide_cursor().unwrap();
    renderer.disable_wrap().unwrap();

    renderer.restore_terminal().unwrap();
    let first_output = take_output(&mut renderer);

    renderer.restore_terminal().unwrap();
    let second_output = take_output(&mut renderer);

    assert!(first_output.contains("\x1b[?1049l"));
    assert!(first_output.contains("\x1b[?25h"));
    assert!(first_output.contains("\x1b[?7h"));

    assert!(!second_output.contains("\x1b[?1049l"));
    assert!(!second_output.contains("\x1b[?25h"));
    assert!(!second_output.contains("\x1b[?7h"));
}

#[test]
fn drop_restores_terminal_modes() {
    let output = Rc::new(RefCell::new(Vec::new()));

    {
        let writer = SharedWriter(Rc::clone(&output));
        let mut renderer = TerminalRenderer::new(writer);

        renderer.enter_alternate_screen().unwrap();
        renderer.hide_cursor().unwrap();
        renderer.disable_wrap().unwrap();
    }

    let output = String::from_utf8(output.borrow().clone()).unwrap();

    assert!(output.contains("\x1b[?1049l"));
    assert!(output.contains("\x1b[?25h"));
    assert!(output.contains("\x1b[?7h"));
}

#[test]
fn render_failure_invalidates_previous_frame() {
    let writer = FailOnceWriter {
        bytes: Vec::new(),
        fail_next_write: true,
    };

    let mut renderer = TerminalRenderer::new(writer);
    let frame = make_frame(2, 1, 'A');

    assert!(renderer.render(&frame).is_err());
    assert!(renderer.previous_frame.is_none());

    // 次の描画では全画面描画される
    renderer.render(&frame).unwrap();

    let output = String::from_utf8(std::mem::take(&mut renderer.writer.bytes)).unwrap();

    assert!(output.contains("\x1b[1;1H"));
    assert!(output.contains("AA"));
}

struct SharedWriter(Rc<RefCell<Vec<u8>>>);

use std::io::Write;

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct FailOnceWriter {
    bytes: Vec<u8>,
    fail_next_write: bool,
}

impl Write for FailOnceWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.fail_next_write {
            self.fail_next_write = false;
            return Err(io::Error::other("intentional test failure"));
        }

        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn row(glyphs: &[char]) -> Frame {
    let mut frame = Frame::new(Size::new(glyphs.len() as u16, 1));
    for (x, &glyph) in glyphs.iter().enumerate() {
        frame.set(Vec2i::new(x as i32, 0), Cell::new(glyph));
    }
    frame
}

/// A minimal terminal that knows cursor movement, wide characters, and clearing.
struct Screen {
    rows: Vec<Vec<String>>,
    cursor: (usize, usize),
}

impl Screen {
    fn new(width: usize, height: usize) -> Self {
        Self {
            rows: vec![vec![" ".to_owned(); width]; height],
            cursor: (0, 0),
        }
    }

    fn erase(&mut self, x: usize, y: usize) {
        let row = &mut self.rows[y];
        if row[x].is_empty() {
            row[x - 1] = " ".to_owned();
        }
        if x + 1 < row.len() && row[x + 1].is_empty() {
            row[x + 1] = " ".to_owned();
        }
        row[x] = " ".to_owned();
    }

    fn feed(&mut self, output: &str) {
        let mut chars = output.chars();
        while let Some(c) = chars.next() {
            if c != '\x1b' {
                let (x, y) = self.cursor;
                let width = usize::from(char_width(c));
                self.erase(x, y);
                if width == 2 {
                    self.erase(x + 1, y);
                    self.rows[y][x + 1] = String::new();
                }
                self.rows[y][x] = c.to_string();
                self.cursor.0 += width;
                continue;
            }
            assert_eq!(chars.next(), Some('['));
            let mut parameters = String::new();
            let end = loop {
                let c = chars.next().unwrap();
                if c.is_ascii_alphabetic() {
                    break c;
                }
                parameters.push(c);
            };
            match end {
                'H' => {
                    let (y, x) = parameters.split_once(';').unwrap();
                    self.cursor = (
                        x.parse::<usize>().unwrap() - 1,
                        y.parse::<usize>().unwrap() - 1,
                    );
                }
                'C' => self.cursor.0 += parameters.parse().unwrap_or(1),
                'J' => self
                    .rows
                    .iter_mut()
                    .flatten()
                    .for_each(|c| *c = " ".to_owned()),
                _ => {}
            }
        }
    }

    fn line(&self, y: usize) -> String {
        self.rows[y].concat()
    }
}

#[test]
fn wide_characters_keep_later_columns_aligned() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let mut screen = Screen::new(6, 1);
    renderer
        .render(&row(&[
            '水',
            Cell::WIDE_TAIL,
            'a',
            '火',
            Cell::WIDE_TAIL,
            'b',
        ]))
        .unwrap();
    screen.feed(&take_output(&mut renderer));
    assert_eq!(screen.line(0), "水a火b");
}

#[test]
fn broken_wide_characters_become_spaces() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let mut screen = Screen::new(4, 1);
    renderer
        .render(&row(&[Cell::WIDE_TAIL, '水', 'x', '水']))
        .unwrap();
    screen.feed(&take_output(&mut renderer));
    assert_eq!(screen.line(0), "  x ");
}

#[test]
fn incremental_updates_with_wide_characters_match_a_full_redraw() {
    // Every row of three glyphs followed by every other one.
    let glyphs = ['a', '水', Cell::WIDE_TAIL, ' '];
    let rows: Vec<Frame> = (0..256_usize)
        .map(|n| row(&[0, 1, 2, 3].map(|digit| glyphs[n >> (2 * digit) & 3])))
        .collect();
    let full: Vec<String> = rows
        .iter()
        .map(|frame| {
            let mut renderer = TerminalRenderer::new(Vec::new());
            renderer.render(frame).unwrap();
            let mut screen = Screen::new(4, 1);
            screen.feed(&take_output(&mut renderer));
            screen.line(0)
        })
        .collect();

    for first in &rows {
        for (second, expected) in rows.iter().zip(&full) {
            let mut renderer = TerminalRenderer::new(Vec::new());
            let mut screen = Screen::new(4, 1);
            renderer.render(first).unwrap();
            renderer.render(second).unwrap();
            screen.feed(&take_output(&mut renderer));
            assert_eq!(&screen.line(0), expected, "{first:?} -> {second:?}");
        }
    }
}

#[test]
fn cells_outside_the_visible_size_are_not_written() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    renderer.set_visible_size(Some(Size::new(2, 1)));
    renderer.render(&make_frame(5, 3, 'A')).unwrap();
    assert_eq!(take_output(&mut renderer).matches('A').count(), 2);

    renderer.set_visible_size(Some(Size::new(9, 9)));
    renderer.render(&make_frame(5, 3, 'A')).unwrap();
    let output = take_output(&mut renderer);
    assert!(output.contains("\x1b[2J"));
    assert_eq!(output.matches('A').count(), 15);
}

#[test]
fn synchronized_frames_are_enclosed_in_marks() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    renderer.set_synchronized(true);
    let frame = make_frame(2, 1, 'A');
    renderer.render(&frame).unwrap();
    let output = take_output(&mut renderer);
    assert!(output.starts_with("\x1b[?2026h") && output.ends_with("\x1b[?2026l"));

    renderer.render(&frame).unwrap();
    assert!(renderer.writer.is_empty());
}

#[test]
fn glyphs_in_the_background_color_are_written_as_spaces() {
    let mut renderer = TerminalRenderer::new(Vec::new());
    let color = Color::rgb(1, 2, 3);
    let mut frame = Frame::new(Size::new(1, 1));
    frame.set(
        Vec2i::new(0, 0),
        Cell::new('▀').foreground(color).background(color),
    );
    renderer.render(&frame).unwrap();
    assert_eq!(take_output(&mut renderer), "\x1b[1;1H\x1b[48;2;1;2;3m ");
}

/// A writer that can be blocked and inspected from the test thread.
#[derive(Clone, Default)]
struct SlowWriter {
    bytes: Arc<Mutex<Vec<u8>>>,
    gate: Arc<Mutex<()>>,
}

impl Write for SlowWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let _gate = self.gate.lock().unwrap();
        self.bytes.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn slow_terminal_skips_frames_but_shows_the_last_one() {
    let writer = SlowWriter::default();
    let output = TerminalOutput::start(TerminalRenderer::new(writer.clone()), None, None).unwrap();
    let gate = writer.gate.lock().unwrap();
    for glyph in 'α'..='ω' {
        // Does not block although the terminal accepts nothing.
        output.submit(&make_frame(1, 1, glyph));
    }
    drop(gate);
    output.flush();

    let text = String::from_utf8(writer.bytes.lock().unwrap().clone()).unwrap();
    assert!(text.ends_with('ω'));
    let shown = text.chars().filter(|c| !c.is_ascii()).count();
    assert!(shown <= 2, "{text:?}");
}

#[test]
fn closing_the_output_restores_the_terminal() {
    let writer = SlowWriter::default();
    let mut renderer = TerminalRenderer::new(writer.clone());
    renderer.enter_alternate_screen().unwrap();
    let mut output = TerminalOutput::start(renderer, None, None).unwrap();
    output.submit(&make_frame(1, 1, 'A'));
    output.close();
    output.close();
    output.submit(&make_frame(1, 1, 'B'));
    output.flush();
    let text = String::from_utf8(writer.bytes.lock().unwrap().clone()).unwrap();
    assert_eq!(text.matches("\x1b[?1049l").count(), 1);
    assert!(!text.contains('B'));
}

#[test]
fn output_error_stops_the_thread_and_is_reported() {
    let writer = FailOnceWriter {
        bytes: Vec::new(),
        fail_next_write: true,
    };
    let output = TerminalOutput::start(TerminalRenderer::new(writer), None, None).unwrap();
    output.submit(&make_frame(1, 1, 'A'));
    output.flush();
    while !output.is_stopped() {
        std::thread::yield_now();
    }
    assert!(output.take_error().is_some());
}
