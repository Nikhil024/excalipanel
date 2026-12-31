//! Frames as an animated GIF. It's the one kind of film that opens everywhere and that nobody asks money for.
//!
//! All frames have the same 255 colours, chosen from some of them beforehand, and each only has what's another than before.

use gif::{DisposalMethod, Encoder, Frame, Repeat};
use std::borrow::Cow;
use std::collections::HashMap;

/// The place for what stays as it was.
const SAME: u8 = 255;

pub struct Gif {
    out: Encoder<Vec<u8>>,
    size: [usize; 2],
    colors: Vec<[u8; 3]>,
    known: HashMap<[u8; 3], u8>,
    last: Option<Vec<u8>>,
    /// The one that's only written once it's known how long it's there.
    waits: Option<Frame<'static>>,
}

fn apart(a: [u8; 3], b: [u8; 3]) -> i32 {
    let d = |i: usize| a[i] as i32 - b[i] as i32;
    // eyes see green best
    2 * d(0) * d(0) + 4 * d(1) * d(1) + 3 * d(2) * d(2)
}

/// The colours that stand for all in these pictures: those there's most of, and none that's nearly another.
fn choose(samples: &[Vec<u8>]) -> Vec<[u8; 3]> {
    let mut count: HashMap<[u8; 3], usize> = HashMap::new();
    for p in samples.iter().flat_map(|s| s.as_chunks::<4>().0) {
        *count.entry([p[0], p[1], p[2]]).or_default() += 1;
    }
    let mut all: Vec<([u8; 3], usize)> = count.into_iter().collect();
    all.sort_by_key(|c| (std::cmp::Reverse(c.1), c.0));
    let mut out: Vec<[u8; 3]> = vec![];
    // first those that differ much, then what's between them
    for near in [48i32, 22, 11, 6, 3, 1] {
        for (c, _) in &all {
            if out.len() == SAME as usize {
                return out;
            }
            if out.iter().all(|o| apart(*o, *c) >= near * near) {
                out.push(*c);
            }
        }
    }
    out
}

impl Gif {
    /// `samples` are some of the frames, as red, green, blue and strength for each dot, or parts of them.
    pub fn new(width: usize, height: usize, samples: &[Vec<u8>]) -> Result<Gif, String> {
        let side = |n: usize| u16::try_from(n).map_err(|_| "The picture is too large.".to_string());
        let colors = choose(samples);
        let mut flat: Vec<u8> = colors.concat();
        flat.resize(256 * 3, 0);
        let mut out = Encoder::new(vec![], side(width)?, side(height)?, &flat).map_err(|e| e.to_string())?;
        out.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
        Ok(Gif { out, size: [width, height], colors, known: HashMap::new(), last: None, waits: None })
    }

    fn index(&mut self, c: [u8; 3]) -> u8 {
        let colors = &self.colors;
        *self.known.entry(c).or_insert_with(|| {
            let near = colors.iter().enumerate().min_by_key(|(_, o)| apart(**o, c));
            near.map_or(0, |n| n.0 as u8)
        })
    }

    /// Adds a frame that's there for so many hundredths of a second.
    pub fn add(&mut self, pixels: &[u8], hundredths: u16) -> Result<(), String> {
        let [w, h] = self.size;
        let new: Vec<u8> = pixels.as_chunks::<4>().0.iter().map(|p| self.index([p[0], p[1], p[2]])).collect();
        if new.len() != w * h {
            return Err("A frame has another size.".into());
        }
        // where something is another
        let (mut left, mut right, mut top, mut bottom) = (w, 0, h, 0);
        for y in 0..h {
            let row = y * w..(y + 1) * w;
            let (now, was) = (&new[row.clone()], self.last.as_ref().map(|l| &l[row]));
            let differs = |x: &usize| was.is_none_or(|w| w[*x] != now[*x]);
            let Some(first) = (0..w).find(differs) else { continue };
            let last = (0..w).rev().find(differs).unwrap_or(first);
            (left, right, top, bottom) = (left.min(first), right.max(last + 1), top.min(y), y + 1);
        }
        if right == 0 {
            if let Some(f) = &mut self.waits {
                f.delay = f.delay.saturating_add(hundredths);
            }
            return Ok(());
        }
        let mut buffer = Vec::with_capacity((right - left) * (bottom - top));
        for y in top..bottom {
            for x in left..right {
                let i = y * w + x;
                buffer.push(if self.last.as_ref().is_some_and(|l| l[i] == new[i]) { SAME } else { new[i] });
            }
        }
        self.write()?;
        self.waits = Some(Frame {
            delay: hundredths,
            dispose: DisposalMethod::Keep,
            transparent: Some(SAME),
            left: left as u16,
            top: top as u16,
            width: (right - left) as u16,
            height: (bottom - top) as u16,
            buffer: Cow::Owned(buffer),
            ..Default::default()
        });
        self.last = Some(new);
        Ok(())
    }

    fn write(&mut self) -> Result<(), String> {
        let Some(f) = self.waits.take() else { return Ok(()) };
        self.out.write_frame(&f).map_err(|e| e.to_string())
    }

    pub fn finish(mut self) -> Result<Vec<u8>, String> {
        self.write()?;
        self.out.into_inner().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::AnimationDecoder;

    fn picture(color: [u8; 3], dot: Option<usize>) -> Vec<u8> {
        (0..12 * 8).flat_map(|i| if dot == Some(i) { [255, 0, 0, 255] } else { [color[0], color[1], color[2], 255] }).collect()
    }

    #[test]
    fn frames_come_back_as_they_were() {
        let all = [picture([250, 250, 250], None), picture([250, 250, 250], Some(30)), picture([250, 250, 250], Some(30)), picture([20, 40, 60], None)];
        let mut g = Gif::new(12, 8, &all).unwrap();
        all.iter().for_each(|f| g.add(f, 8).unwrap());
        let b = g.finish().unwrap();
        let read = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(b)).unwrap().into_frames().collect_frames().unwrap();
        // the two that are the same are one that's there for longer
        assert_eq!(read.iter().map(|f| f.delay().numer_denom_ms().0).collect::<Vec<_>>(), [80, 160, 80]);
        for (f, i) in read.iter().zip([0, 1, 3]) {
            assert_eq!(f.buffer().as_raw(), &all[i], "frame {i}");
        }
    }

    #[test]
    fn there_are_never_too_many_colours() {
        let many: Vec<u8> = (0..5000u32).flat_map(|i| [(i % 251) as u8, (i * 7 % 253) as u8, (i / 20) as u8, 255]).collect();
        let c = choose(&[many]);
        assert_eq!(c.len(), 255);
    }
}
