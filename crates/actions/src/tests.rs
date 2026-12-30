use super::*;
use yncorkit_risk::{Assessment, Level};

fn level(action: Action, disk_problem: bool) -> Level {
    Assessment::of(&[action.step()], disk_problem).level
}

#[test]
fn every_action_above_low_risk_asks_first() {
    for action in ALL_ACTIONS.into_iter().chain(ALL_REPAIRS) {
        let level = level(action, false);
        assert!(level < Level::Forbidden, "{action:?}");
        assert!(level == Level::Low || action.needs_approval(), "{action:?}");
    }
}

#[test]
fn the_risk_follows_what_an_action_does() {
    assert_eq!(level(Action::DnsCache, true), Level::Low);
    assert_eq!(level(Action::NameLookup, true), Level::Low);
    assert_eq!(level(Action::Proxy, false), Level::Medium);
    assert_eq!(level(Action::PrintQueue, false), Level::Medium);
    assert_eq!(level(Action::StoreCache, false), Level::High);
}
