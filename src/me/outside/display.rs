//! An account chooses a linked spelling to show. Keep the sign-in username,
//! its directory watch and the profile's storage owner independent of it.
use super::*;

const REFRESH: &str = "profile: refresh display name";
const EXPIRE: &str = "profile: expire display name";

#[derive(Default)]
pub(super) struct Display {
    names: Vec<String>,
    selected: Option<String>,
    until: i64,
}

pub(in crate::me) fn linked_spelling(name: &str) -> bool {
    directory_name(name).is_some_and(|it| !it.protected && it.suffix.is_none() && it.name == name)
}

fn current(core: &Core) -> Option<&Display> {
    let display = &core.own_profile.directory.display;
    ((1..=MINUTE).contains(&display.until.saturating_sub(core.now)) && official_directory(core)).then_some(display)
}

pub(crate) fn selected(core: &Core) -> Option<&str> {
    current(core)?.selected.as_deref()
}

pub(in crate::me) fn choices(core: &Core) -> Vec<String> {
    current(core).map(|it| it.names.clone()).unwrap_or_default()
}

pub(super) fn reset(core: &mut Core) {
    core.not_later(REFRESH);
    core.not_later(EXPIRE);
    core.own_profile.directory.display = Display::default();
}

fn expire(core: &mut Core) {
    core.own_profile.directory.display = Display::default();
}

pub(super) fn refresh(core: &mut Core) {
    if !core.kept("acct_address").is_empty() && official_directory(core) {
        request_display(core, None, None, false);
    }
}

pub(super) fn request_display(core: &mut Core, number: Option<u32>, name: Option<&str>, select: bool) {
    let valid = name.is_none_or(|it| linked_spelling(it) || select && it.is_empty());
    if !valid || core.kept("acct_address").is_empty() || !official_directory(core) {
        if let Some(n) = number {
            profile_done(core, n, Some(UNREACHABLE), "");
        }
        return;
    }
    let op = if name.is_none() {
        "list"
    } else if select {
        "set"
    } else {
        "add"
    };
    let serial = (i64::from_le_bytes(crate::crypto::random()) & ((1 << 52) - 1)) + 1;
    let what = json!({"dir":"displayAs", "displayId":serial, "op":op}).and("name", name);
    ask(core, what, Action::Display { number, serial, direct: false, expected: name.map(str::to_owned), select });
    timer(core);
}

fn read(core: &Core, said: &Json, serial: i64) -> Option<Display> {
    let link = core.net.links.link(core.own_profile.directory.link?)?;
    if said.get_str("dir")? != "displayAs"
        || said.get("displayId")?.int()? != serial
        || said.get_str("id")? != link.id
        || !said.get("ok")?.bool()?
        || said.get("err").is_some()
    {
        return None;
    }
    let rows = said.get("names")?.list()?;
    if rows.len() > 32 {
        return None;
    }
    let mut names = Vec::new();
    for row in rows {
        let name = row.str()?;
        if !linked_spelling(name) || names.iter().any(|n| n == name) {
            return None;
        }
        names.push(name.to_owned());
    }
    let chosen = said.get_str("selected")?;
    if !chosen.is_empty() && !names.iter().any(|it| it == chosen) {
        return None;
    }
    Some(Display { names, selected: (!chosen.is_empty()).then(|| chosen.to_owned()), until: core.now.saturating_add(MINUTE) })
}

pub(super) fn done(core: &mut Core, said: Option<&Json>, number: Option<u32>, serial: i64, expected: Option<String>, select: bool) {
    let result = said.filter(|_| official_directory(core)).and_then(|it| read(core, it, serial)).filter(|it| {
        expected.as_ref().is_none_or(|name| if select { it.selected.as_deref().unwrap_or_default() == name } else { it.names.contains(name) })
    });
    let ok = result.is_some();
    if let Some(display) = result {
        let changed = core.own_profile.directory.display.selected != display.selected;
        let active = !display.names.is_empty();
        core.own_profile.directory.display = display;
        core.not_later(REFRESH);
        core.not_later(EXPIRE);
        if active {
            core.later(EXPIRE, MINUTE, expire);
            core.later(REFRESH, 30 * SECOND, refresh);
        } else if changed {
            // A restart or an index recovering from a network outage can
            // temporarily leave the linked set empty. Never display it stale.
            core.later(REFRESH, 30 * SECOND, refresh);
        }
    } else if official_directory(core) && (number.is_none() || !core.own_profile.directory.display.names.is_empty()) {
        core.later(REFRESH, 30 * SECOND, refresh);
    }
    if let Some(n) = number {
        profile_done(core, n, (!ok).then_some(UNREACHABLE), if ok { "ok" } else { "" });
    }
}
