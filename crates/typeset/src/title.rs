//! Titles that are put into boxes: as high as their letters reach.

use crate::Failed;
use crate::canvas::Canvas;
use crate::paragraph::Paragraph;

#[derive(Clone, Debug)]
pub struct Title {
    pub paragraph: Paragraph,
    /// The room its letters need below the last line.
    below: f64,
}

impl Title {
    pub fn new(paragraph: Paragraph) -> Title {
        Title { paragraph: paragraph.with_high_lines(), below: 0.0 }
    }

    pub(crate) fn wrap(&mut self, width: f64) -> Result<(f64, f64), Failed> {
        let (width, _) = self.paragraph.wrap(width)?;
        let (height, top, bottom) = self.paragraph.letter_reach()?;
        self.below = (bottom - height).max(0.0);
        Ok((width, height + (-top).max(0.0) + self.below))
    }

    pub(crate) fn draw(&self, canvas: &mut Canvas) -> Result<(), Failed> {
        canvas.save();
        canvas.translate(0.0, self.below);
        self.paragraph.draw(canvas)?;
        canvas.restore();
        Ok(())
    }
}
