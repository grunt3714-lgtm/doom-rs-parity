//! Pictures and the screen they are drawn on (`v_patch.h`, `v_video.c`).
//!
//! The original draws to a current buffer (`V_UseBuffer`); here every function
//! gets the buffer. It is `WIDTH` pixels wide; the status bar's own buffer has
//! fewer rows than the screen. Limits are checked against the whole screen, as
//! in the original. The errors are its fatal errors.

use crate::wad::Lump;

/// `SCREENWIDTH`
pub const WIDTH: usize = 320;
/// `SCREENHEIGHT`
pub const HEIGHT: usize = 200;

/// A picture made of columns (`patch_t`).
#[derive(Debug, Clone, Copy)]
pub struct Patch<'a>(Lump<'a>);

impl<'a> Patch<'a> {
    pub fn new(lump: Lump<'a>) -> Patch<'a> {
        Patch(lump)
    }

    fn short(self, offset: isize) -> i32 {
        i16::from_le_bytes([self.0.at(offset), self.0.at(offset + 1)]).into()
    }

    pub fn width(self) -> i32 {
        self.short(0)
    }

    pub fn height(self) -> i32 {
        self.short(2)
    }

    /// Pixels to the left of the origin.
    pub fn left_offset(self) -> i32 {
        self.short(4)
    }

    /// Pixels above the origin.
    pub fn top_offset(self) -> i32 {
        self.short(6)
    }

    /// Where column `col` starts in the lump (`columnofs`).
    pub fn column_offset(self, col: usize) -> i32 {
        let at = 8 + 4 * col as isize;
        i32::from_le_bytes([0, 1, 2, 3].map(|i| self.0.at(at + i)))
    }

    /// Column `col`, starting at its first post.
    pub fn column(self, col: usize) -> Column<'a> {
        Column::new(self.0.bytes(), self.column_offset(col) as isize)
    }
}

/// A pointer into a lump or a composite texture. Reads outside it are 0
/// (`docs/FORMAT.md`), also before the start: the renderer steps back 3 bytes
/// from a texture column's pixels to reach its first post.
#[derive(Debug, Clone, Copy)]
pub struct Column<'a> {
    data: &'a [u8],
    start: isize,
}

impl<'a> Column<'a> {
    pub fn new(data: &'a [u8], start: isize) -> Column<'a> {
        Column { data, start }
    }

    /// The byte `offset` bytes after the start.
    pub fn at(self, offset: isize) -> u8 {
        usize::try_from(self.start + offset)
            .ok()
            .and_then(|i| self.data.get(i))
            .copied()
            .unwrap_or(0)
    }

    /// The same data, `offset` bytes further on.
    pub fn offset(self, offset: isize) -> Column<'a> {
        Column::new(self.data, self.start + offset)
    }

    /// The posts from here to the end mark. Data without an end mark ends with
    /// its last byte; the original would go on into other memory.
    pub fn posts(self) -> Posts<'a> {
        Posts(self)
    }
}

/// A run of opaque pixels in a column (`column_t`).
#[derive(Debug, Clone, Copy)]
pub struct Post<'a> {
    /// Rows from the top of the picture.
    pub top: i32,
    pub length: i32,
    /// Starts at the first pixel.
    pub pixels: Column<'a>,
}

#[derive(Debug, Clone)]
pub struct Posts<'a>(Column<'a>);

impl<'a> Iterator for Posts<'a> {
    type Item = Post<'a>;

    fn next(&mut self) -> Option<Post<'a>> {
        let c = self.0;
        if c.at(0) == 0xff || c.start >= c.data.len() as isize {
            return None;
        }
        let length = c.at(1);
        self.0 = c.offset(isize::from(length) + 4);
        Some(Post {
            top: c.at(0).into(),
            length: length.into(),
            pixels: c.offset(3),
        })
    }
}

/// Whether a rectangle lies on the screen.
fn on_screen(x: i32, y: i32, width: i32, height: i32) -> bool {
    x >= 0 && x + width <= WIDTH as i32 && y >= 0 && y + height <= HEIGHT as i32
}

/// `V_DrawPatch`, `V_DrawPatchDirect`
pub fn draw_patch(dest: &mut [u8], x: i32, y: i32, patch: Patch) -> Result<(), String> {
    draw(dest, x, y, patch, false)
}

/// `V_DrawPatchFlipped`: mirrored left to right.
pub fn draw_patch_flipped(dest: &mut [u8], x: i32, y: i32, patch: Patch) -> Result<(), String> {
    draw(dest, x, y, patch, true)
}

fn draw(dest: &mut [u8], x: i32, y: i32, patch: Patch, flipped: bool) -> Result<(), String> {
    let (x, y) = (x - patch.left_offset(), y - patch.top_offset());
    if !on_screen(x, y, patch.width(), patch.height()) {
        return Err("Bad V_DrawPatch".into());
    }
    let (x, y) = (x as usize, y as usize);
    let width = usize::try_from(patch.width()).unwrap_or(0);
    for col in 0..width {
        let source = if flipped { width - 1 - col } else { col };
        for post in patch.column(source).posts() {
            let top = (y + post.top as usize) * WIDTH + x + col;
            for i in 0..post.length as usize {
                // A post may be longer than the header's height says.
                if let Some(d) = dest.get_mut(top + i * WIDTH) {
                    *d = post.pixels.at(i as isize);
                }
            }
        }
    }
    Ok(())
}

/// `V_CopyRect`: copies `size` (width, height) from one buffer to another;
/// positions are (x, y).
pub fn copy_rect(
    source: &[u8],
    from: (i32, i32),
    size: (i32, i32),
    dest: &mut [u8],
    to: (i32, i32),
) -> Result<(), String> {
    if !on_screen(from.0, from.1, size.0, size.1) || !on_screen(to.0, to.1, size.0, size.1) {
        return Err("Bad V_CopyRect".into());
    }
    let start = |(x, y): (i32, i32)| y as usize * WIDTH + x as usize;
    copy_rows(&source[start(from)..], WIDTH, size, &mut dest[start(to)..]);
    Ok(())
}

/// `V_DrawBlock`: `source` holds only the block, row after row.
pub fn draw_block(
    dest: &mut [u8],
    (x, y): (i32, i32),
    size: (i32, i32),
    source: &[u8],
) -> Result<(), String> {
    if !on_screen(x, y, size.0, size.1) {
        return Err("Bad V_DrawBlock".into());
    }
    let start = y as usize * WIDTH + x as usize;
    copy_rows(source, size.0.max(0) as usize, size, &mut dest[start..]);
    Ok(())
}

fn copy_rows(source: &[u8], pitch: usize, (width, height): (i32, i32), dest: &mut [u8]) {
    let width = width.max(0) as usize;
    for row in 0..height.max(0) as usize {
        let (s, d) = (row * pitch, row * WIDTH);
        dest[d..d + width].copy_from_slice(&source[s..s + width]);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::wad::{tests::build, Wad};

    /// A picture; each column is a list of posts (top, pixels).
    pub(crate) fn picture(
        size: (i16, i16),
        offset: (i16, i16),
        columns: &[&[(u8, &[u8])]],
    ) -> Vec<u8> {
        let mut out: Vec<u8> = [size.0, size.1, offset.0, offset.1]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let mut body = Vec::new();
        for posts in columns {
            let at = 8 + 4 * columns.len() + body.len();
            out.extend((at as i32).to_le_bytes());
            for (top, pixels) in *posts {
                body.extend([*top, pixels.len() as u8, 0]);
                body.extend(*pixels);
                body.push(0);
            }
            body.push(0xff);
        }
        out.extend(body);
        out
    }

    #[test]
    fn draws_posts_at_the_offset_and_mirrored() {
        let p = picture((2, 3), (1, -1), &[&[(0, &[1]), (2, &[2])], &[(1, &[3, 4])]]);
        let w = Wad::new(build(b"IWAD", &[(b"P", &p)])).unwrap();
        let p = Patch::new(w.lump(0).unwrap());
        let mut s = vec![0; WIDTH * HEIGHT];
        draw_patch(&mut s, 1, 0, p).unwrap();
        let row = |s: &[u8], y: usize| [s[y * WIDTH], s[y * WIDTH + 1]];
        assert_eq!([1, 2, 3].map(|y| row(&s, y)), [[1, 0], [0, 3], [2, 4]]);
        s.fill(0);
        draw_patch_flipped(&mut s, 1, 0, p).unwrap();
        assert_eq!([1, 2, 3].map(|y| row(&s, y)), [[0, 1], [3, 0], [4, 2]]);
        // Partly off the screen is a fatal error, on every side.
        for (x, y) in [(0, 0), (1, -2), (320, 0), (1, 197)] {
            assert!(draw_patch(&mut s, x, y, p).is_err(), "{x} {y}");
        }
        assert!(draw_patch(&mut s, 319, 196, p).is_ok());
    }

    #[test]
    fn copies_rectangles_and_blocks() {
        let mut a = vec![0; WIDTH * HEIGHT];
        draw_block(&mut a, (318, 198), (2, 2), &[1, 2, 3, 4]).unwrap();
        assert_eq!(a[198 * WIDTH + 318..199 * WIDTH], [1, 2]);
        assert_eq!(a[199 * WIDTH + 318..], [3, 4]);
        let mut b = vec![0; WIDTH * 2];
        copy_rect(&a, (318, 198), (2, 2), &mut b, (0, 0)).unwrap();
        assert_eq!((&b[..3], &b[WIDTH..WIDTH + 3]), (&[1, 2, 0][..], &[3, 4, 0][..]));
        assert!(copy_rect(&a, (319, 0), (2, 1), &mut b, (0, 0)).is_err());
        assert!(draw_block(&mut a, (0, 199), (1, 2), &[0; 2]).is_err());
    }

    #[test]
    fn a_column_without_an_end_mark_ends() {
        assert_eq!(Column::new(&[0, 1, 0, 7, 0], 0).posts().count(), 1);
        assert_eq!(Column::new(&[0, 0], 0).posts().count(), 1);
        assert_eq!(Column::new(&[9], 0).offset(-3).at(3), 9);
    }
}
