use crate::language::Translation;
use crate::taskbar::settings::*;
use crate::taskbar::visuals::corners::{Model, Nook};
use crate::taskbar::visuals::frames::Figure;
use crate::taskbar::visuals::{Group, Kind};
use yncorkit_audio::Emphasis;
use yncorkit_platform::bar::Edge;

const VARIANTS: usize = 3;

fn names<T: Copy>(group: &str, all: &[T], name: fn(T) -> &'static str) -> Vec<String> {
    let names = all.iter().map(|item| format!("taskbar.{group}.{}", name(*item)));
    names.chain([format!("taskbar.{group}.title")]).collect()
}

fn items<T: Copy>(group: &str, all: &[T], name: fn(T) -> &'static str) -> Vec<String> {
    let mut names = names(group, all, name);
    names.pop();
    names
}

fn wanted() -> Vec<String> {
    [
        names("align", Align::ALL, Align::name),
        names("at_rest", AtRest::ALL, AtRest::name),
        names("bunch", Bunch::ALL, Bunch::name),
        names("edge", &Edge::ALL, Edge::name),
        names("emphasis", &Emphasis::ALL, Emphasis::name),
        names("fill", Fill::ALL, Fill::name),
        names("guard", Guard::ALL, Guard::name),
        names("ink", Ink::ALL, Ink::name),
        names("layer", Layer::ALL, Layer::name),
        names("low", Low::ALL, Low::name),
        names("mark", Mark::ALL, Mark::name),
        names("mood", Mood::ALL, Mood::name),
        names("near", Near::ALL, Near::name),
        names("nook", Nook::ALL, Nook::name),
        names("on_battery", Saving::ALL, Saving::name),
        names("place", Place::ALL, Place::name),
        names("room", Room::ALL, Room::name),
        names("shade", Shade::ALL, Shade::name),
        names("shape", Shape::ALL, Shape::name),
        names("share", Share::ALL, Share::name),
        names("space", Space::ALL, Space::name),
        names("span", Span::ALL, Span::name),
        names("tint", Tint::ALL, Tint::name),
        items("ready", Ready::ALL, Ready::name),
        items("family", Group::ALL, Group::name),
        items("kind", Kind::ALL, Kind::name),
        items("model", Model::ALL, Model::name),
        items("figure", Figure::ALL, Figure::name),
    ]
    .concat()
}

#[test]
fn every_choice_has_a_text_in_every_language() {
    for (code, _) in Translation::languages() {
        let translation = Translation::new(code);
        for name in wanted() {
            let text = translation.get(&name);
            assert!(!text.is_empty() && *text != *name, "{code}: {name}");
        }
    }
}

#[test]
fn every_kind_names_its_three_variants() {
    let kinds = items("variant_of", Kind::ALL, Kind::name);
    let models = items("model_variant", Model::ALL, Model::name);
    let figures = items("figure_variant", Figure::ALL, Figure::name);
    for (code, _) in Translation::languages() {
        let translation = Translation::new(code);
        for name in kinds.iter().chain(&models).chain(&figures) {
            assert_eq!(translation.get(name).split(" / ").count(), VARIANTS, "{code}: {name}");
        }
    }
}
