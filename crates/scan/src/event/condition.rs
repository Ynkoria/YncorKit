use crate::finding::Status;
use crate::rule::Rule;
use yncorkit_platform::service;

pub fn status(rule: &Rule) -> Status {
    if !rule.check_service {
        return rule.status;
    }
    let services = rule.contains_any.iter().filter_map(|name| service::status(name).ok());
    let broken: Vec<_> = services.filter(|status| status.is_broken()).collect();
    if broken.is_empty() {
        Status::Hidden
    } else if broken.iter().any(|status| status.can_start()) {
        rule.status
    } else {
        Status::Manual
    }
}
