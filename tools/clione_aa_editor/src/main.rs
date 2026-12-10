use std::{env, path::PathBuf, process::ExitCode};

use clione::{DefaultPlugin, Size, prelude::App};
use clione_image::{load_ron, save_ron};

mod ui;

const DEFAULT_WIDTH: u16 = 32;
const DEFAULT_HEIGHT: u16 = 16;
const MIN_FRAME_WIDTH: u16 = 80;
const MAX_IMAGE_CELLS: usize = 65_536;
const MAX_FRAME_CELLS: usize = 131_072;

struct Arguments {
    path: PathBuf,
    width: u16,
    height: u16,
}

fn main() -> ExitCode {
    let arguments = match parse_arguments(env::args().skip(1)) {
        Ok(Some(arguments)) => arguments,
        Ok(None) => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("{error}\n\n{}", usage());
            return ExitCode::FAILURE;
        }
    };

    let source = match open_or_create(&arguments.path, arguments.width, arguments.height) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let frame_size = match frame_size(source.size()) {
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

fn open_or_create(
    path: &std::path::Path,
    width: u16,
    height: u16,
) -> Result<clione::ImageSource, String> {
    if path.exists() {
        return load_ron(path)
            .map_err(|error| format!("Failed to load {}: {error}", path.display()));
    }

    let size = Size::new(width, height);
    let source = clione::ImageSource::Single(clione::Image {
        size,
        cells: vec![
            clione::Cell::transparent();
            usize::from(size.width) * usize::from(size.height)
        ],
    });
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create directory {}: {error}", parent.display()))?;
    }
    save_ron(path, &source)
        .map_err(|error| format!("Failed to create {}: {error}", path.display()))?;
    Ok(source)
}

fn parse_arguments(
    arguments: impl IntoIterator<Item = String>,
) -> Result<Option<Arguments>, String> {
    let mut path = None;
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut arguments = arguments.into_iter();

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--help" => return Ok(None),
            "--width" => width = parse_dimension("--width", arguments.next())?,
            "--height" | "--hight" => height = parse_dimension("--height", arguments.next())?,
            _ if argument.starts_with('-') => {
                return Err(format!("unknown option: {argument}"));
            }
            _ if path.is_none() => path = Some(PathBuf::from(argument)),
            _ => return Err(format!("unexpected argument: {argument}")),
        }
    }

    let Some(path) = path else {
        return Err("an output .climage file path is required".to_owned());
    };
    let path = with_extension(path)?;
    let area = usize::from(width) * usize::from(height);
    if area > MAX_IMAGE_CELLS {
        return Err(format!(
            "image area must not exceed {MAX_IMAGE_CELLS} cells"
        ));
    }

    Ok(Some(Arguments {
        path,
        width,
        height,
    }))
}

fn parse_dimension(option: &str, value: Option<String>) -> Result<u16, String> {
    let value = value.ok_or_else(|| format!("{option} requires a positive integer"))?;
    let dimension = value
        .parse::<u16>()
        .map_err(|_| format!("{option} must be an integer between 1 and 65535"))?;
    if dimension == 0 {
        return Err(format!("{option} must be greater than zero"));
    }
    Ok(dimension)
}

fn with_extension(mut path: PathBuf) -> Result<PathBuf, String> {
    match path.extension().and_then(|extension| extension.to_str()) {
        None => {
            path.set_extension("climage");
        }
        Some(extension) if extension.eq_ignore_ascii_case("climage") => {}
        Some(_) => return Err("output file must use the .climage extension".to_owned()),
    }
    Ok(path)
}

fn frame_size(image_size: Size) -> Result<Size, String> {
    let image_area = usize::from(image_size.width) * usize::from(image_size.height);
    if image_area > MAX_IMAGE_CELLS {
        return Err(format!(
            "image area must not exceed {MAX_IMAGE_CELLS} cells"
        ));
    }
    let frame_size = Size::new(
        image_size.width.max(MIN_FRAME_WIDTH),
        image_size
            .height
            .checked_add(5)
            .ok_or_else(|| "image height leaves no room for the editor UI".to_owned())?,
    );
    if usize::from(frame_size.width) * usize::from(frame_size.height) > MAX_FRAME_CELLS {
        return Err(format!(
            "editor frame must not exceed {MAX_FRAME_CELLS} cells"
        ));
    }
    Ok(frame_size)
}

fn usage() -> &'static str {
    "Usage: clione-aa-editor <file.climage> [--width N] [--height N]\n\
     Existing files keep their saved image dimensions. New files default to 32x16.\n\
     --hight is accepted as an alias for --height."
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn strings(arguments: &[&str]) -> Vec<String> {
        arguments.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn parses_dimensions_and_appends_climage_extension() {
        let arguments = parse_arguments(strings(&["hero", "--width", "10", "--hight", "5"]))
            .unwrap()
            .unwrap();
        assert_eq!(arguments.path, Path::new("hero.climage"));
        assert_eq!(arguments.width, 10);
        assert_eq!(arguments.height, 5);
    }

    #[test]
    fn rejects_zero_dimensions_and_unknown_options() {
        assert!(parse_arguments(strings(&["hero.climage", "--width", "0"])).is_err());
        assert!(parse_arguments(strings(&["hero.climage", "--unknown"])).is_err());
        assert!(parse_arguments(strings(&["hero.ron"])).is_err());
    }

    #[test]
    fn creates_missing_files_with_requested_dimensions() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "clione-aa-editor-create-{}-{nonce}",
            std::process::id(),
        ));
        let path = directory.join("nested").join("player.climage");

        let source = open_or_create(&path, 4, 3).unwrap();
        let loaded = load_ron(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory.join("nested")).unwrap();
        std::fs::remove_dir(directory).unwrap();

        assert_eq!(source.size(), Size::new(4, 3));
        assert_eq!(loaded.size(), Size::new(4, 3));
    }
}
