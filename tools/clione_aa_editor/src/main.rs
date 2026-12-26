//! A terminal ASCII-art editor for Clione image files.
//!
//! See the README for the keys and commands.

use std::{env, process::ExitCode};

use clione::{DefaultPlugin, Size, prelude::App};

mod cli;
mod file;
mod ui;

fn main() -> ExitCode {
    let arguments = match cli::parse_arguments(env::args().skip(1)) {
        Ok(Some(arguments)) => arguments,
        Ok(None) => {
            println!("{}", cli::usage());
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("{error}\n\n{}", cli::usage());
            return ExitCode::FAILURE;
        }
    };

    if !arguments.path.exists() {
        if let Err(error) = cli::frame_size(
            Size::new(arguments.width, arguments.height),
            arguments.frame_width,
            arguments.frame_height,
        ) {
            eprintln!("Cannot edit image: {error}");
            return ExitCode::FAILURE;
        }
    }

    let source = match cli::open_or_create(&arguments.path, arguments.width, arguments.height) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let frame_size =
        match cli::frame_size(source.size(), arguments.frame_width, arguments.frame_height) {
            Ok(frame_size) => frame_size,
            Err(error) => {
                eprintln!("Cannot edit image: {error}");
                return ExitCode::FAILURE;
            }
        };
    let state = match ui::EditorState::new(source, arguments.path) {
        Ok(state) => state,
        Err(error) => {
            eprintln!("Cannot edit image: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut app = App::new();
    app.add_plugins(DefaultPlugin {
        output_frame_size: frame_size,
    })
    .add_plugins(ui::EditorPlugin { state, frame_size });
    app.run();
    ExitCode::SUCCESS
}
