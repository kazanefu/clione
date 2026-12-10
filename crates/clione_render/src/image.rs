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
    /// Creates an image from raw text, padding shorter lines with transparent
    /// cells to match the longest line.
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

/// An image atlas stores equally sized images as consecutive cell slices.
#[derive(Debug, Clone, Default)]
pub struct ImageAtlas {
    /// The index of the current image in the atlas. This is used to determine which image to render.
    pub index: usize,
    /// The size of each image in the atlas, in cells.
    pub size: Size,
    /// The cells of the atlas. This is the collection of cells that will be rendered.
    pub cells: Vec<Cell>,
}

impl ImageAtlas {
    /// Creates an atlas from pre-packed cells.
    ///
    /// `cells` should contain a whole number of images of `size`.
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

    /// Adds an image to the end of the atlas.
    ///
    /// All images in an atlas must have the same size. If the atlas has no
    /// cells yet, its size is set to the image's size. Panics if the image's
    /// size differs from the existing images.
    pub fn add_image(&mut self, image: &Image) {
        if self.cells.is_empty() {
            self.size = image.size;
        } else {
            assert_eq!(
                self.size, image.size,
                "all images in an atlas must have the same size"
            );
        }
        self.cells.extend_from_slice(&image.cells);
    }

    /// Creates an atlas from equally sized images.
    ///
    /// An empty slice creates an empty atlas with the supplied index. Panics
    /// if image sizes differ.
    pub fn from_images(index: usize, images: &[Image]) -> Self {
        let Some(first) = images.first() else {
            return Self::new(index, Size::default(), Vec::new());
        };
        let mut atlas = Self::new(index, first.size, Vec::new());
        for image in images {
            atlas.add_image(image);
        }
        atlas
    }

    /// Returns the cells of the image at `index`, or `None` if it is out of range.
    pub fn cells_at(&self, index: usize) -> Option<&[Cell]> {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        if image_size == 0 {
            return None;
        }
        let image_count = self.cells.len() / image_size;
        if index >= image_count {
            return None;
        }
        let start = index * image_size;
        let end = start + image_size;
        Some(&self.cells[start..end])
    }

    /// Returns cells of current index.
    pub fn current_cells(&self) -> Option<&[Cell]> {
        self.cells_at(self.index)
    }

    /// Steps to the next image, wrapping to the first after the last.
    ///
    /// Does nothing if the atlas contains no complete images.
    pub fn step_index(&mut self) {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        if image_size == 0 {
            return;
        }
        let image_count = self.cells.len() / image_size;
        if image_count == 0 {
            return;
        }
        self.index = if self.index >= image_count - 1 {
            0
        } else {
            self.index + 1
        };
    }

    /// Steps to the previous image, wrapping to the last before the first.
    ///
    /// Does nothing if the atlas contains no complete images.
    pub fn back_index(&mut self) {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        if image_size == 0 {
            return;
        }
        let image_count = self.cells.len() / image_size;
        if image_count == 0 {
            return;
        }
        if self.index == 0 || self.index >= image_count {
            self.index = image_count - 1;
        } else {
            self.index -= 1;
        }
    }

    /// Returns an iterator over complete images in the atlas.
    pub fn iter(&self) -> impl Iterator<Item = &[Cell]> {
        let image_size = usize::from(self.size.width) * usize::from(self.size.height);
        let image_count = if image_size == 0 {
            0
        } else {
            self.cells.len() / image_size
        };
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
