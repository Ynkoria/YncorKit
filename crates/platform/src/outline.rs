use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN, D2D1_FIGURE_END, D2D1_FILL_MODE, D2D1_PATH_SEGMENT,
    ID2D1SimplifiedGeometrySink, ID2D1SimplifiedGeometrySink_Impl,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_GLYPH_RUN, DWRITE_GLYPH_RUN_DESCRIPTION, DWRITE_MATRIX,
    DWRITE_MEASURING_MODE, DWRITE_STRIKETHROUGH, DWRITE_UNDERLINE, DWriteCreateFactory,
    IDWriteFactory, IDWriteInlineObject, IDWritePixelSnapping_Impl, IDWriteTextRenderer,
    IDWriteTextRenderer_Impl,
};
use windows::core::{BOOL, Error, HSTRING, IUnknown, Ref, Result, implement, w};
use windows_numerics::Vector2;

const DRAWN_SIZE: f32 = 100.;
const ROOM: f32 = 100_000.;

pub type Place = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stroke {
    Start(Place),
    Line(Place),
    Curve([Place; 3]),
    End,
}

#[derive(Clone, Debug, Default)]
pub struct Letter {
    pub middle: f32,
    pub strokes: Vec<Stroke>,
}

#[derive(Clone, Debug, Default)]
pub struct Outline {
    pub width: f32,
    pub letters: Vec<Letter>,
}

pub fn outline(text: &str, font: &str) -> Result<Outline> {
    let outline = Rc::new(RefCell::new(Outline::default()));
    let text: Vec<u16> = text.encode_utf16().collect();
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let format = factory.CreateTextFormat(
            &HSTRING::from(font),
            None,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            DRAWN_SIZE,
            w!(""),
        )?;
        let layout = factory.CreateTextLayout(&text, &format, ROOM, ROOM)?;
        let writer: IDWriteTextRenderer = Writer(outline.clone()).into();
        layout.Draw(None, &writer, 0., 0.)?;
    }
    Ok(outline.take())
}

#[implement(IDWriteTextRenderer)]
struct Writer(Rc<RefCell<Outline>>);

impl IDWritePixelSnapping_Impl for Writer_Impl {
    fn IsPixelSnappingDisabled(&self, _: *const c_void) -> Result<BOOL> {
        Ok(true.into())
    }

    fn GetCurrentTransform(&self, _: *const c_void, transform: *mut DWRITE_MATRIX) -> Result<()> {
        let unchanged = DWRITE_MATRIX { m11: 1., m22: 1., ..Default::default() };
        unsafe { transform.write(unchanged) };
        Ok(())
    }

    fn GetPixelsPerDip(&self, _: *const c_void) -> Result<f32> {
        Ok(1.)
    }
}

impl IDWriteTextRenderer_Impl for Writer_Impl {
    fn DrawGlyphRun(
        &self,
        _: *const c_void,
        left: f32,
        _: f32,
        _: DWRITE_MEASURING_MODE,
        run: *const DWRITE_GLYPH_RUN,
        _: *const DWRITE_GLYPH_RUN_DESCRIPTION,
        _: Ref<IUnknown>,
    ) -> Result<()> {
        let run = unsafe { &*run };
        let face = run.fontFace.as_ref().ok_or_else(Error::empty)?;
        let mut left = left / DRAWN_SIZE;
        for index in 0..run.glyphCount as usize {
            let strokes = Rc::new(RefCell::new(Vec::new()));
            let pen: ID2D1SimplifiedGeometrySink = Pen(strokes.clone()).into();
            let advance = unsafe {
                let offset = (!run.glyphOffsets.is_null()).then(|| run.glyphOffsets.add(index));
                let glyph = run.glyphIndices.add(index);
                face.GetGlyphRunOutline(run.fontEmSize, glyph, None, offset, 1, false, false, &pen)?;
                *run.glyphAdvances.add(index) / DRAWN_SIZE
            };
            let mut outline = self.0.borrow_mut();
            let mut strokes = strokes.take();
            strokes.iter_mut().for_each(|stroke| stroke.shift(-advance / 2.));
            outline.letters.push(Letter { middle: left + advance / 2., strokes });
            left += advance;
            outline.width = outline.width.max(left);
        }
        Ok(())
    }

    fn DrawUnderline(
        &self,
        _: *const c_void,
        _: f32,
        _: f32,
        _: *const DWRITE_UNDERLINE,
        _: Ref<IUnknown>,
    ) -> Result<()> {
        Ok(())
    }

    fn DrawStrikethrough(
        &self,
        _: *const c_void,
        _: f32,
        _: f32,
        _: *const DWRITE_STRIKETHROUGH,
        _: Ref<IUnknown>,
    ) -> Result<()> {
        Ok(())
    }

    fn DrawInlineObject(
        &self,
        _: *const c_void,
        _: f32,
        _: f32,
        _: Ref<IDWriteInlineObject>,
        _: BOOL,
        _: BOOL,
        _: Ref<IUnknown>,
    ) -> Result<()> {
        Ok(())
    }
}

impl Stroke {
    fn shift(&mut self, way: f32) {
        match self {
            Self::Start(place) | Self::Line(place) => place[0] += way,
            Self::Curve(places) => places.iter_mut().for_each(|place| place[0] += way),
            Self::End => {}
        }
    }
}

#[implement(ID2D1SimplifiedGeometrySink)]
struct Pen(Rc<RefCell<Vec<Stroke>>>);

impl ID2D1SimplifiedGeometrySink_Impl for Pen_Impl {
    fn SetFillMode(&self, _: D2D1_FILL_MODE) {}

    fn SetSegmentFlags(&self, _: D2D1_PATH_SEGMENT) {}

    fn BeginFigure(&self, start: &Vector2, _: D2D1_FIGURE_BEGIN) {
        self.0.borrow_mut().push(Stroke::Start([start.X / DRAWN_SIZE, start.Y / DRAWN_SIZE]));
    }

    fn AddLines(&self, places: *const Vector2, count: u32) {
        let places = unsafe { std::slice::from_raw_parts(places, count as usize) };
        let lines = places.iter().map(|to| Stroke::Line([to.X / DRAWN_SIZE, to.Y / DRAWN_SIZE]));
        self.0.borrow_mut().extend(lines);
    }

    fn AddBeziers(&self, curves: *const D2D1_BEZIER_SEGMENT, count: u32) {
        let curves = unsafe { std::slice::from_raw_parts(curves, count as usize) };
        let place = |x: f32, y: f32| [x / DRAWN_SIZE, y / DRAWN_SIZE];
        let curves = curves.iter().map(|curve| {
            let places = [curve.point1, curve.point2, curve.point3];
            Stroke::Curve(places.map(|to| place(to.X, to.Y)))
        });
        self.0.borrow_mut().extend(curves);
    }

    fn EndFigure(&self, _: D2D1_FIGURE_END) {
        self.0.borrow_mut().push(Stroke::End);
    }

    fn Close(&self) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_a_shape_and_a_place() {
        for font in ["Segoe UI Variable Text", "Segoe UI", "No Such Font"] {
            let outline = outline("Hız Testi", font).unwrap_or_default();
            assert_eq!(outline.letters.len(), 9, "{font}");
            assert!(outline.letters.is_sorted_by(|one, next| one.middle < next.middle));
            assert!((3. ..6.).contains(&outline.width), "{}", outline.width);
            assert!(outline.letters.iter().filter(|letter| letter.strokes.is_empty()).count() == 1);
        }
    }

    #[test]
    fn other_scripts_are_drawn_too() {
        for text in ["Тест", "計算機", "계산기", "计算器"] {
            let outline = outline(text, "Segoe UI Variable Text").unwrap_or_default();
            assert!(!outline.letters.is_empty());
            assert!(outline.letters.iter().all(|letter| !letter.strokes.is_empty()), "{text}");
        }
    }
}
