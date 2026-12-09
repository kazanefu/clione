use clione_core::*;

/// An image is a collection of cells that can be rendered.
#[derive(Debug, Clone, Default)]
pub struct Image {
    /// The size of the image. This is the width and height of the image in cells.
    pub size: Size,
    /// The cells of the image. This is the collection of cells that will be rendered.
    pub cells: Vec<Cell>,
}

impl Image {
    /// Creates a new image with the given size and text.
    pub fn from_raw_text(text: &str) -> Self {
        let lines: Vec<&str> = text.lines().collect();
        let height = lines.len() as u16;
        let width = lines
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0) as u16;

        let mut cells = Vec::with_capacity((width * height) as usize);
        for line in lines {
            for ch in line.chars() {
                cells.push(Cell::new(ch));
            }
            // Fill the rest of the line with transparent cells if it's shorter than the max width
            for _ in line.chars().count()..width as usize {
                cells.push(Cell::transparent());
            }
        }

        Self {
            size: Size { width, height },
            cells,
        }
    }
}

/// An image atlas is a collection of cells that can be rendered, where each image is a sub-region of the atlas.
#[derive(Debug, Clone, Default)]
pub struct ImageAtlas {
    /// The index of the current image in the atlas. This is used to determine which image to render.
    pub index: usize,
    /// The size of the atlas. This is the width and height of the atlas in cells.
    pub size: Size,
    /// The cells of the atlas. This is the collection of cells that will be rendered.
    pub cells: Vec<Cell>,
}

impl ImageAtlas {
    /// Creates a new image atlas with the given index, size, and cells.
    pub fn new(index: usize, size: Size, cells: Vec<Cell>) -> Self {
        Self { index, size, cells }
    }
    /// Creates a new image atlas from a single image.
    pub fn from_image(index: usize, image: &Image) -> Self {
        Self {
            index,
            size: image.size,
            cells: image.cells.clone(),
        }
    }

    /// Adds an image to the atlas. The image is appended to the end of the cells vector.
    pub fn add_image(&mut self, image: &Image) {
        self.cells.extend_from_slice(&image.cells);
    }

    /// Creates a new image atlas from a slice of images.
    pub fn from_images(index: usize, images: &[Image]) -> Self {
        let mut atlas = Self::new(index, Size::default(), Vec::new());
        for image in images {
            atlas.add_image(image);
        }
        atlas
    }

    /// Returns cells of index.
    pub fn cells_at(&self, index: usize) -> Option<&[Cell]> {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        if index >= image_count {
            return None;
        }
        let start = index * usize::from(self.size.width) * usize::from(self.size.height);
        let end = start + usize::from(self.size.width) * usize::from(self.size.height);
        Some(&self.cells[start..end])
    }

    /// Returns cells of current index.
    pub fn current_cells(&self) -> Option<&[Cell]> {
        self.cells_at(self.index)
    }

    /// Steps the index to the next image in the atlas. If the index is at the last image, it wraps around to the first image.
    pub fn step_index(&mut self) {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        self.index = (self.index + 1) % image_count;
    }

    /// Steps the index to the previous image in the atlas. If the index is at the first image, it wraps around to the last image.
    pub fn back_index(&mut self) {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        if self.index == 0 {
            self.index = image_count - 1;
        } else {
            self.index -= 1;
        }
    }

    /// Returns an iterator over the images in the atlas.
    pub fn iter(&self) -> impl Iterator<Item = &[Cell]> {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        (0..image_count).map(move |i| self.cells_at(i).unwrap())
    }
}

/// An image source is either a single image or an image atlas.
#[derive(Debug, Clone)]
pub enum ImageSource {
    /// A single image.
    Single(Image),
    /// An image atlas.
    Atlas(ImageAtlas),
}

impl Default for ImageSource {
    fn default() -> Self {
        Self::Single(Image::default())
    }
}

impl ImageSource {
    /// Returns the size of the image source. If it's a single image, it returns the size of that image. If it's an atlas, it returns the size of the atlas.
    pub fn size(&self) -> Size {
        match self {
            ImageSource::Single(image) => image.size,
            ImageSource::Atlas(atlas) => atlas.size,
        }
    }

    /// Returns the cells of the image source. If it's a single image, it returns the cells of that image. If it's an atlas, it returns the cells of the current image in the atlas.
    pub fn cells(&self) -> Option<&[Cell]> {
        match self {
            ImageSource::Single(image) => Some(&image.cells),
            ImageSource::Atlas(atlas) => atlas.current_cells(),
        }
    }

    /// Returns the cells of the image source at the given index. If it's a single image, it returns the cells of that image if the index is 0, otherwise it returns None. If it's an atlas, it returns the cells of the image at the given index in the atlas.
    pub fn cells_at(&self, index: usize) -> Option<&[Cell]> {
        match self {
            ImageSource::Single(image) => {
                if index == 0 {
                    Some(&image.cells)
                } else {
                    None
                }
            }
            ImageSource::Atlas(atlas) => atlas.cells_at(index),
        }
    }
}
