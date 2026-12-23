use super::*;

fn typed(text: &str) -> TextEdit {
    let mut edit = TextEdit::default();
    edit.replace(0..0, text);
    edit
}

#[test]
fn delete_removes_whole_letters() {
    let mut edit = typed("ışğ");
    edit.delete(false);
    assert_eq!(edit.text, "ış");
    edit.move_to(0, false);
    edit.delete(true);
    assert_eq!(edit.text, "ş");
    edit.delete(false);
    assert_eq!(edit.text, "ş");
}

#[test]
fn typing_replaces_selection() {
    let mut edit = typed("yazıcı");
    edit.select_all();
    edit.replace(edit.selection(), "disk\n");
    assert_eq!(edit.text, "disk ");
    assert_eq!(edit.selection(), 5..5);
}

#[test]
fn arrow_collapses_selection_to_its_edge() {
    let mut edit = typed("ağ");
    edit.select_all();
    edit.step(false, false);
    assert_eq!(edit.selection(), 0..0);
    edit.step(true, true);
    assert_eq!(edit.selected_text(), "a");
}

#[test]
fn positions_convert_between_encodings() {
    let edit = typed("ş😀a");
    assert_eq!(edit.to_utf16(&(2..6)), 1..3);
    assert_eq!(edit.from_utf16(&(1..3)), 2..6);
    assert_eq!(edit.from_utf16(&(3..99)), 6..7);
}

#[test]
fn lines_are_kept_only_where_they_are_wanted() {
    let mut edit = TextEdit { has_lines: true, ..TextEdit::default() };
    edit.replace(0..0, "bir\r\nişi\nson");
    assert_eq!(edit.text, "bir\nişi\nson");
    edit.move_to(7, false);
    assert_eq!(edit.line(), 4..8);
    edit.move_to(0, false);
    assert_eq!(edit.line(), 0..3);
}
