use clione_core::*;

#[derive(Debug, Clone, Default)]
pub struct Image {
    pub size: Size,
    pub cells: Vec<Cell>,
}

impl Image {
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

#[derive(Debug, Clone, Default)]
pub struct ImageAtlas {
    pub index: usize,
    pub size: Size,
    pub cells: Vec<Cell>,
}

impl ImageAtlas {
    pub fn new(index: usize, size: Size, cells: Vec<Cell>) -> Self {
        Self { index, size, cells }
    }
    pub fn from_image(index: usize, image: &Image) -> Self {
        Self {
            index,
            size: image.size,
            cells: image.cells.clone(),
        }
    }

    pub fn add_image(&mut self, image: &Image) {
        self.cells.extend_from_slice(&image.cells);
    }

    pub fn from_images(index: usize, images: &[Image]) -> Self {
        let mut atlas = Self::new(index, Size::default(), Vec::new());
        for image in images {
            atlas.add_image(image);
        }
        atlas
    }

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

    pub fn current_cells(&self) -> Option<&[Cell]> {
        self.cells_at(self.index)
    }

    pub fn step_index(&mut self) {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        self.index = (self.index + 1) % image_count;
    }

    pub fn back_index(&mut self) {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        if self.index == 0 {
            self.index = image_count - 1;
        } else {
            self.index -= 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &[Cell]> {
        let image_count =
            self.cells.len() / (usize::from(self.size.width) * usize::from(self.size.height));
        (0..image_count).map(move |i| self.cells_at(i).unwrap())
    }
}

#[derive(Debug, Clone)]
pub enum ImageSource {
    Single(Image),
    Atlas(ImageAtlas),
}

impl Default for ImageSource {
    fn default() -> Self {
        Self::Single(Image::default())
    }
}

impl ImageSource {
    pub fn size(&self) -> Size {
        match self {
            ImageSource::Single(image) => image.size,
            ImageSource::Atlas(atlas) => atlas.size,
        }
    }

    pub fn cells(&self) -> &[Cell] {
        match self {
            ImageSource::Single(image) => &image.cells,
            ImageSource::Atlas(atlas) => &atlas.current_cells().unwrap_or(&[]),
        }
    }
}
