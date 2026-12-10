## zellij-furry-names: replace the normal random session name generator with something more cringe

This plugin will simply set your session name to a dumb combination of words recognizable to any
member of the furry fandom.

Simply build the .wasm and load it into your config, like:

```kdl
load_plugins {
    "file:./plugins/zellij-furry-names.wasm" {
        nsfw false
    }
}
```
