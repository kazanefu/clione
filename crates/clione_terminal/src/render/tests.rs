use clione_core::*;

use super::*;
use clione_core::Size;
use std::cell::RefCell;
use std::io;
use std::rc::Rc;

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
