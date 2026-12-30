use super::*;

fn mask(content: &str) -> Vec<u8> {
    let text = format!("<?xml version=\"1.0\"?><!-- > --><svg viewBox='0 0 8 8'>{content}</svg>");
    Picture::read(&text).map(|picture| picture.mask(8, 8)).unwrap_or_default()
}

fn sum(content: &str) -> f32 {
    mask(content).iter().map(|pixel| f32::from(*pixel) / 255.).sum()
}

fn near(content: &str, wanted: f32) {
    let found = sum(content);
    assert!((found - wanted).abs() < 0.25, "{content}: {found}");
}

#[test]
fn every_shape_is_drawn() {
    near(r#"<rect x="1" y="1" width="4" height="3"/>"#, 12.);
    near(r#"<rect x="1" y="1" width="4" height="4" rx="2"/>"#, 12.57);
    near(r#"<circle cx="4" cy="4" r="3"/>"#, 28.27);
    near(r#"<ellipse cx="4" cy="4" rx="3" ry="1"/>"#, 9.42);
    near(r#"<polygon points="0,0 4,0 4,4"/>"#, 8.);
    near(r#"<line x1="1" y1="4" x2="7" y2="4" stroke="red" stroke-width="2"/>"#, 12.);
    near(r#"<path d="M1 1h4v4H1zm1 1v2h2v-2z"/>"#, 12.);
    near(r#"<path d="M4 1a3 3 0 0 1 0 6A3 3 0 014 1"/>"#, 28.27);
    near(r#"<path d="M1 1.5.5.5"/>"#, 0.);
}

#[test]
fn groups_pass_on_their_look() {
    near(r#"<g fill="none" stroke="black"><path d="M1 4H7"/></g><path d="M0 0H1V1H0"/>"#, 7.);
    near(r#"<g transform="translate(2 2) scale(2)"><rect width="2" height="2"/></g>"#, 16.);
    near(r#"<g opacity=".5"><rect width="4" height="4" style="fill:black;fill-opacity:50%"/></g>"#, 4.);
    near(r##"<defs><rect width="8" height="8"/></defs><use href="#a"/><rect width="2" height="2"/>"##, 4.);
    near(r#"<rect width="4" height="4" fill="none"/>"#, 0.);
}

#[test]
fn bad_pictures_are_refused() {
    for text in ["", "<svg/>", "<svg viewBox='0 0 0 4'/>", "nothing", "<html></html>", "<svg", "<svg a='"] {
        assert!(Picture::read(text).is_none(), "{text}");
    }
    let wide = Picture::read(r#"<svg width="16" height="8" viewBox="0 0 4 4"><rect width="4" height="4"/></svg>"#);
    let row = wide.map(|wide| wide.mask(4, 2)[..4].to_vec());
    assert_eq!(row, Some(vec![0, 255, 255, 0]));
}
