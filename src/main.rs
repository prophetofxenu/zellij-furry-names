use zellij_tile::prelude::*;

use std::collections::BTreeMap;
use rand::seq::IndexedRandom;

const ADJECTIVES: &[&str] = &[
    "annoying",
    "cringe",
    "dumb",
    "frantic",
    "funny",
    "gay",
    "obnoxious",
    "shy",
    "silly",
    "smart",
    "smelly",
    "stinky",
    "stupid",
    "trashy",
];

const NOUNS: &[&str] = &[
    "badger",
    "bat",
    "bear",
    "bird",
    "cat",
    "chee",
    "dhole",
    "dog",
    "dook",
    "dragon",
    "ferret",
    "fox",
    "kobold",
    "lizard",
    "moth",
    "mink",
    "novabeast",
    "otter",
    "possum",
    "protogen",
    "raccoon",
    "sergal",
    "serval",
    "snake",
    "snep",
    "synth",
    "wah",
    "wolf",
    "yeen",
    "yote",
];

fn get_furry_name() -> String {
    let rng = &mut rand::rng();
    let adjective = match ADJECTIVES.choose(rng) {
        Some(&s) => s,
        None     => "stupid",
    };
    let noun = match NOUNS.choose(rng) {
        Some(&s) => s,
        None     => "programmer",
    };
    return format!("{adjective}-{noun}");
}

#[derive(Default)]
struct FurryNames {
    // stateless
}

register_plugin!(FurryNames);

// NOTE: you can start a development environment inside Zellij by running `zellij -l zellij.kdl` in
// this plugin's folder
//
// More info on plugins: https://zellij.dev/documentation/plugins

impl ZellijPlugin for FurryNames {

    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        subscribe(&[EventType::PermissionRequestResult]);
        request_permission(&[PermissionType::ChangeApplicationState]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(PermissionStatus::Granted) => {
                rename_session(get_furry_name().as_str());
                false  
            },
            _ => false
        }
    }

    fn pipe (&mut self, _pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {
        // pass
    }

}
