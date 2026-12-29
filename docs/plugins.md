# Making a plugin

Run these commands from this repository. The author command checks a file with the same rules as Uplink. A successful build writes the canonical bytes and reports the SHA-256 that a reviewer can compare with the submitted package.

```sh
cargo run --bin uplink_plugin -- init myplugin myplugin.json --template=tool
cargo run --bin uplink_plugin -- check myplugin.json
cargo run --bin uplink_plugin -- build myplugin.json myplugin.uplinkplugin
```

Choose `tool`, `sounds`, `music` or `usernames` as the template. Add `--submission` to check or build with the Marketplace's requirements and `--app-version=1.2.3` to check against a particular app version. To convert an older file, use `migrate OLD.json NEW.json`. Existing output files are left alone unless you pass `--force`.

## Opening the username page

```sh
cargo run --bin uplink_plugin -- init namefinder namefinder.json --template=usernames
cargo run --bin uplink_plugin -- build namefinder.json namefinder.uplinkplugin
```

The [sample](../src/packs/templates/usernames.json) declares `ui.tool` and
`usernames.open`. Its only slot is `list.header`. The value of
`rules.tool.usernames.input` names one of the tool's text inputs. The host
draws the button and opens its own username page when the user presses it.
This permission excludes clipboard and call features. Adding it requires new
consent. The tool receives no lookup results, identity or wallet access.

Approval and transaction preparation belong to the [native host](collectible-usernames.md).
