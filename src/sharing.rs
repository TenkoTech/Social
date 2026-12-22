//! Arrange the Sharing list and its shortcuts. The host always keeps
//! access warnings, confirmations, revocation and stop controls.
use super::{caption, node, props, repeated};
use serde_json::{json, Value};

pub(super) fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "permissions" => &["received", "access", "sent", "folder", "online"],
        "folders" => &["sent", "folder", "received", "access"],
        _ => &["sent", "online", "received", "access", "folder"],
    }
}

// One shares tree. Tenko fills every row from its own records and performs each action.
struct View {
    // Top to bottom, each at most once. Required: "protection" (the notice Tenko shows while sharing
    // changes are paused), "sent-shares" (My Shares) and "received-shares" (Shared With Me). Optional:
    // "people" (the people under each of your shares) and "note" (the "To share something" note).
    // The two groups follow this order; a click on My shares first or Shared with me first still wins.
    // The notice and the note sit above the tree when listed before both groups, below it otherwise.
    // "people" always sits under its shares. Without it each of your shares is one row that counts
    // its people and keeps Manage, where they are managed. Where Manage cannot open a share (no Share
    // dialog, or no folder on this device yet) its people stay under it, each with Revoke.
    sections: &'static [&'static str],
    // Columns after each name: field and header. Fields: "online", "access", "folder", "owner", "people".
    // At most five, each once. Headers: up to 36 characters, starting with a letter or digit.
    // Access always shows: left out, Tenko adds it after the listed columns as "Access". "owner" moves
    // "from" out of a received share's name into its column. "people" counts the people with access to
    // each of your shares. Where your shares are single rows it always shows: left out, Tenko adds it
    // after the others as "People". Without "folder" a received share that is still syncing says so
    // after its name.
    // A detail a row does not have leaves its cell empty. A column shortcut puts its column first.
    // Rows follow Appearance Row Height: the tree has no compact density.
    columns: &'static [(&'static str, &'static str)],
    // Actions on each of your shares: "unshare" (Stop sharing, required), "manage" and "rotate".
    sent: &'static [&'static str],
    // Actions on each person under your shares: "revoke" (required) and "role" (read only or read and write).
    people: &'static [&'static str],
    // Actions on each received share: "leave" (Stop syncing, required) and "onward" (Share with more people).
    // Manage shows only where Tenko has the Share dialog, and onward only where the owner lets you invite.
    received: &'static [&'static str],
    // Action, short caption and public icon for an icon-only button. An action not listed keeps
    // Tenko's glyph and description. The caption follows Tenko's description in the tooltip. Icons:
    // unshare "close", "trash" or "stop"; manage "sliders" or "edit"; rotate "refresh"; revoke "close"
    // or "trash"; role "edit" or "eye"; leave "close" or "stop"; onward "plus" or "link". An empty icon
    // keeps Tenko's glyph.
    looks: &'static [(&'static str, &'static str, &'static str)],
}

// Tenko's own tree: the notice, My Shares with the people under each share, Shared With Me, then the note.
const OVERVIEW: View = View {
    sections: &["protection", "sent-shares", "people", "received-shares", "note"],
    columns: &[("online", "Online"), ("access", "Access"), ("folder", "Folder")],
    sent: &["unshare", "manage", "rotate"],
    people: &["revoke", "role"],
    received: &["leave", "onward"],
    looks: &[],
};

// Received shares first, each owner in its own column. Your shares are single rows that count their
// people, who are managed through Manage.
const PERMISSIONS: View = View {
    sections: &["protection", "received-shares", "sent-shares", "note"],
    columns: &[
        ("access", "Access"),
        ("owner", "Shared by"),
        ("people", "People"),
        ("folder", "Folder"),
        ("online", "Online"),
    ],
    sent: &["unshare", "manage", "rotate"],
    people: &[],
    received: &["leave", "onward"],
    looks: &[("leave", "Leave", "stop"), ("onward", "Invite", "plus")],
};

// Your shares first, led by each folder and how many people it reaches, with glyph buttons and no note.
const FOLDERS: View = View {
    sections: &["protection", "sent-shares", "people", "received-shares"],
    columns: &[("folder", "Folder"), ("people", "People"), ("access", "Access")],
    sent: &["unshare", "manage", "rotate"],
    people: &["revoke", "role"],
    received: &["leave"],
    looks: &[
        ("unshare", "Unshare", "stop"),
        ("manage", "People", "sliders"),
        ("rotate", "New keys", "refresh"),
        ("revoke", "Remove", "close"),
        ("role", "Switch access", "edit"),
    ],
};

fn view(layout: &str) -> &'static View {
    match layout {
        "permissions" => &PERMISSIONS,
        "folders" => &FOLDERS,
        _ => &OVERVIEW,
    }
}

// Each row action, its decision and the public icons that can stand for it.
const ACTIONS: &[(&str, &str, &[&str])] = &[
    ("unshare", "negative", &["close", "trash", "stop"]),
    ("manage", "affirmative", &["sliders", "edit"]),
    ("rotate", "affirmative", &["refresh"]),
    ("revoke", "negative", &["close", "trash"]),
    ("role", "affirmative", &["edit", "eye"]),
    ("leave", "negative", &["close", "stop"]),
    ("onward", "affirmative", &["plus", "link"]),
];

// Declare the tree after the shortcuts: the columns, then each block and group with its row actions.
// No share, name, folder, person or count is sent.
pub(super) fn declare(nodes: &mut Vec<Value>, layout: &str) -> Result<(), String> {
    let view = view(layout);
    // A misspelt, repeated or missing name fails the render, so the list never changes without notice.
    let sections = ["protection", "sent-shares", "people", "received-shares", "note"];
    if view.sections.iter().any(|id| !sections.contains(id))
        || repeated(view.sections)
        || ["protection", "sent-shares", "received-shares"].iter().any(|id| !view.sections.contains(id))
    {
        return Err("Unknown, repeated or missing Sharing section".into());
    }
    let fields: Vec<&str> = view.columns.iter().map(|column| column.0).collect();
    if fields.iter().any(|field| !["online", "access", "folder", "owner", "people"].contains(field))
        || repeated(&fields)
        || view.columns.iter().any(|column| !caption(column.1))
    {
        return Err("Unknown or repeated Sharing column, or a header that is not a caption".into());
    }
    if view.looks.iter().any(|look| !ACTIONS.iter().any(|action| action.0 == look.0)) {
        return Err("Unknown Sharing row action".into());
    }
    node(nodes, "view", None, "column", json!({}));
    node(nodes, "columns", Some("view"), "row", json!({}));
    for &(field, header) in view.columns {
        node(nodes, &format!("columns.{field}"), Some("columns"), "text", json!({"text":header}));
    }
    for &section in view.sections {
        let (actions, offered): (&[&str], &[&str]) = match section {
            "sent-shares" => (view.sent, &["unshare", "manage", "rotate"]),
            "people" => (view.people, &["revoke", "role"]),
            "received-shares" => (view.received, &["leave", "onward"]),
            // The notice and the note are blocks Tenko draws.
            _ => {
                node(nodes, section, Some("view"), "row", json!({}));
                continue;
            }
        };
        node(nodes, section, Some("view"), "column", json!({}));
        // The share or person row stays the last child of its group.
        let row = format!("{section}.row");
        node(nodes, &row, Some(section), "row", json!({}));
        slots(nodes, &row, actions, offered, view.looks)?;
    }
    Ok(())
}

// The decision slots of one row. Tenko keeps negative actions on the left, so Stop sharing, Revoke
// and Stop syncing come first, then the others in the order listed.
fn slots(nodes: &mut Vec<Value>, row: &str, actions: &[&str], offered: &[&str], looks: &[(&str, &str, &str)]) -> Result<(), String> {
    // The first action a row offers is the one it always keeps.
    if actions.iter().any(|name| !offered.contains(name)) || repeated(actions) || !actions.contains(&offered[0]) {
        return Err("Unknown, repeated or missing Sharing row action".into());
    }
    let lane = format!("{row}.actions");
    node(nodes, &lane, Some(row), "actions", json!({}));
    let negative = |name: &str| ACTIONS.iter().any(|action| action.0 == name && action.1 == "negative");
    let ordered = actions.iter().filter(|name| negative(name)).chain(actions.iter().filter(|name| !negative(name)));
    for &action in ordered {
        let &(_, decision, icons) = ACTIONS.iter().find(|entry| entry.0 == action).ok_or("Unknown Sharing row action")?;
        let (text, icon) = match looks.iter().find(|look| look.0 == action) {
            Some(&(_, text, icon)) if caption(text) && (icon.is_empty() || icons.contains(&icon)) => (text, icon),
            Some(_) => return Err("A Sharing row action needs a caption and one of its own icons".into()),
            None => ("", ""),
        };
        node(nodes, &format!("{row}.{action}"), Some(lane.as_str()), "button", props(action, Some(decision), text, icon));
    }
    Ok(())
}
