use zellij_tile::prelude::*;

use std::collections::BTreeMap;
use rand::seq::IndexedRandom;

mod dicts;

fn combine_adjective_lists(f: &FurryNames) -> Vec<String> {
    let mut list = dicts::base::ADJECTIVES.to_vec();
    if f._nsfw {
        list.extend(dicts::nsfw::ADJECTIVES.iter());
    }
    list.iter().map(|s| s.to_string()).collect()
}

fn combine_noun_lists(f: &FurryNames) -> Vec<String> {
    let mut list = dicts::base::NOUNS.to_vec();
    if f._nsfw {
        list.extend(dicts::nsfw::NOUNS.iter());
    }
    list.iter().map(|s| s.to_string()).collect()
}

fn get_furry_name(f: &FurryNames) -> String {
    let rng = &mut rand::rng();
    let adjectives = combine_adjective_lists(f);
    let nouns = combine_noun_lists(f);
    let adjective = match adjectives.choose(rng) {
        Some(s) => s,
        None    => "stupid",
    };
    let noun = match nouns.choose(rng) {
        Some(s) => s,
        None    => "programmer",
    };
    return format!("{adjective}-{noun}");
}

#[derive(Default)]
struct FurryNames {
    _nsfw: bool
}

register_plugin!(FurryNames);

// NOTE: you can start a development environment inside Zellij by running `zellij -l zellij.kdl` in
// this plugin's folder
//
// More info on plugins: https://zellij.dev/documentation/plugins

impl ZellijPlugin for FurryNames {

    fn load(&mut self, configuration: BTreeMap<String, String>) {
        subscribe(&[EventType::PermissionRequestResult]);
        request_permission(&[PermissionType::ChangeApplicationState]);

        let false_str: String = String::from("false");
        let use_nsfw = configuration.get("nsfw").unwrap_or(&false_str);
        self._nsfw = match use_nsfw.trim().to_lowercase().as_str() {
            "true" => true,
            _      => false
        };
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(PermissionStatus::Granted) => {
                rename_session(get_furry_name(self).as_str());
                true
            },
            _ => false
        }
    }

    fn pipe (&mut self, _pipe_message: PipeMessage) -> bool {
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {
        // pass
        let nsfw = self._nsfw;
        println!("_nsfw: {nsfw}");
    }

}
