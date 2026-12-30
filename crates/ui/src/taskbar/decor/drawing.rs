use gpui::prelude::*;
use gpui::*;
use std::rc::Rc;

pub type Drawing = Rc<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;

const LEAST_SEEN: f32 = 0.004;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub area: [f32; 4],
    pub opacity: f32,
}

#[derive(Default)]
pub struct Glass {
    pub drawing: Option<Drawing>,
    pub pieces: Vec<Piece>,
}

impl Piece {
    pub fn whole(opacity: f32) -> Self {
        Self { area: [0., 0., 1., 1.], opacity }
    }
}

pub fn painted(drawing: &Drawing, Piece { area: [left, top, width, height], opacity }: Piece) -> Div {
    let drawing = drawing.clone();
    let picture = canvas(
        |_, _, _| (),
        move |area, (), window, cx| {
            let place = point(area.left() + area.size.width * left, area.top() + area.size.height * top);
            let mask = bounds(place, size(area.size.width * width, area.size.height * height));
            window.with_content_mask(Some(ContentMask { bounds: mask }), |window| drawing(area, window, cx));
        },
    );
    div().absolute().inset_0().overflow_hidden().opacity(opacity).child(picture.size_full())
}

impl Render for Glass {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let pieces = self.pieces.iter().filter(|piece| piece.opacity > LEAST_SEEN && piece.area[2] * piece.area[3] > 0.);
        let drawing = self.drawing.as_ref();
        let pieces = drawing.into_iter().flat_map(|drawing| pieces.clone().map(|piece| painted(drawing, *piece)));
        div().relative().size_full().children(pieces)
    }
}
