use crate::component::puzzle::rule::PuzzleRule;
use einstein_puzzle::puzzle::Puzzle;
use einstein_puzzle::rules::Rule;
use gtk::{gio, glib, prelude::*};

#[derive(Clone, Copy)]
struct RuleModel {
    rule: Rule,
    paused: bool,
}

pub fn puzzle_rules_model(puzzle: &Puzzle, paused: bool) -> gio::ListModel {
    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    for rule in &puzzle.rules {
        if rule.is_non_trivial() {
            store.append(&glib::BoxedAnyObject::new(RuleModel {
                rule: *rule,
                paused,
            }));
        }
    }
    store.upcast()
}

pub fn rule_factory() -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_factory, list_item| {
        let Some(list_item) = list_item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        list_item.set_child(Some(&PuzzleRule::default()));
    });
    factory.connect_bind(|_factory, list_item| {
        let Some(list_item) = list_item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(any) = list_item.item().and_downcast::<glib::BoxedAnyObject>() else {
            return;
        };
        let Ok(rule_model) = any.try_borrow::<RuleModel>() else {
            return;
        };
        let Some(rule_widget) = list_item.child().and_downcast::<PuzzleRule>() else {
            return;
        };
        rule_widget.set_rule(rule_model.rule);
        rule_widget.set_paused(rule_model.paused);
    });
    factory
}
