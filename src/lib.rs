//! Social provides one editable widget for Friends, Messages and Sharing.
//! Tenko supplies only presentation preferences. The host keeps every record,
//! executes actions and confirms changes to people’s access.
use serde_json::{json, Value};
use tenko_layout_sdk::bindings;

mod sharing;

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "groups" => &["groups", "friends", "expanded", "compact"],
        "size" => &["compact", "expanded"],
        _ => &["friends", "groups"],
    }
}

// The Social panel. Tenko fills every list from its own friends, conversations and messages and runs every action.
struct View {
    // Top to bottom, each at most once. Required: "friend-list" (the friends directory), "conversations" (groups and
    // saved conversations) and "thread" (the open conversation's messages). Optional: "account" (your account card
    // and status choice). The first of "friend-list" and "conversations" leads the sidebar: its button comes first,
    // and a new panel opens on that list (a saved panel opens where it was left). "thread" and "account" stay where
    // Tenko draws them. Left out, "account" folds the card into its status button, which opens the card again.
    sections: &'static [&'static str],
    // Friend ordering: "presence" (online friends first, then by name) or none (by name).
    friend_groups: &'static [&'static str],
    // The line under each friend's name: field and caption. Fields: "presence" (Online, Away, Busy or Offline) and
    // "location" (where an online friend is working, shown in place of Online). Each at most once. A caption other
    // than Tenko's own name ("Status", "Location") shows before its detail when you point at the friend. A friend
    // whose key changed always shows the warning. Empty: names alone; the dot on each picture still shows who is
    // online. Captions: up to 36 characters, starting with a letter or digit.
    friend_columns: &'static [(&'static str, &'static str)],
    // The buttons on each friend, in order: tool, caption and public icon. Tools: "message" (always kept) and
    // "shares" (Shared files; each friend's More menu keeps it when left out). An empty caption keeps Tenko's look.
    // A caption follows Tenko's description in the tooltip, and an icon needs a caption: "folder" or "link" for
    // shares. Message keeps Tenko's glyph.
    friend_tools: &'static [(&'static str, &'static str, &'static str)],
    // Conversation ordering, outermost first, at most two: "kind" (direct messages before groups), "unread" (unread
    // first) and "day" (newest day first). Inside each, Tenko's order: newest first.
    conversation_groups: &'static [&'static str],
    // Each conversation row: field and caption. Fields: "kind" (Direct message, or how many members) and "time"
    // (when the last message came): the first listed sits under the title and the second at the right. "unread"
    // shows the unread count. Each at most once. Conversation rows keep Tenko's tooltip, so these captions do not
    // show.
    conversation_columns: &'static [(&'static str, &'static str)],
    // The open conversation's buttons in its head: action, caption and public icon. Actions: "leave" (Leave, which
    // asks first) and "archive" (Archive: a copy in your vault). Leave always sits left of Archive, each in its
    // decision colours. An empty caption keeps Tenko's words. A caption follows Tenko's description in the tooltip,
    // and an icon shows that glyph alone: "close" for leave, "file" or "folder" for archive. A button left out is
    // not offered.
    decisions: &'static [(&'static str, &'static str, &'static str)],
    // Each message's header: field and caption. Fields: "author" (picture and name) and "time". Without "author",
    // messages show no header and "time" sits at the right of the first message of each run; with it, the time
    // follows the name. Where either is left out, pointing at a message names its author and time. These captions
    // do not show.
    message_columns: &'static [(&'static str, &'static str)],
}

// Tenko's own panel: Friends leads, friends online first with their status or where they are working, Message and
// Shared files on each, conversations newest first with their kind under the title, the time at the right and the
// unread count, each run of messages under its author and time, Leave and Archive in words, and the account card.
const PEOPLE: View = View {
    sections: &["friend-list", "conversations", "thread", "account"],
    friend_groups: &["presence"],
    friend_columns: &[("presence", "Status"), ("location", "Location")],
    friend_tools: &[("message", "", ""), ("shares", "", "")],
    conversation_groups: &[],
    conversation_columns: &[("kind", "Kind"), ("time", "Time"), ("unread", "Unread")],
    decisions: &[("leave", "", ""), ("archive", "", "")],
    message_columns: &[("author", "Author"), ("time", "Time")],
};

// Conversations first: a new panel opens on Groups & history, unread conversations first and then by day, each row
// led by when its last message came, with Leave and Archive as glyphs. Friends by name with their status and Message.
const CONVERSATIONS: View = View {
    sections: &["conversations", "friend-list", "thread", "account"],
    friend_groups: &[],
    friend_columns: &[("presence", "Status")],
    friend_tools: &[("message", "", "")],
    conversation_groups: &["unread", "day"],
    conversation_columns: &[("time", "Last message"), ("unread", "Unread")],
    decisions: &[("leave", "Stop receiving messages", "close"), ("archive", "Markdown copy in your vault", "folder")],
    message_columns: &[("author", "Author"), ("time", "Time")],
};

// A lean sidebar for a narrow panel: friends online first by name alone, each with Message, conversation titles
// with their unread count, and the account card folded into its status button.
const LEAN: View = View {
    sections: &["friend-list", "conversations", "thread"],
    friend_groups: &["presence"],
    friend_columns: &[],
    friend_tools: &[("message", "", "")],
    conversation_groups: &[],
    conversation_columns: &[("unread", "Unread")],
    decisions: &[("leave", "", ""), ("archive", "", "")],
    message_columns: &[("author", "Author"), ("time", "Time")],
};

fn view(layout: &str) -> &'static View {
    match layout {
        "groups" => &CONVERSATIONS,
        "size" => &LEAN,
        _ => &PEOPLE,
    }
}

// Each decision of the open conversation, its role and the public icons that can stand for it, Leave first.
const DECISIONS: &[(&str, &str, &[&str])] = &[("leave", "negative", &["close"]), ("archive", "affirmative", &["file", "folder"])];

// Each button on a friend and the public icons that can stand for it. Message has none: it keeps Tenko's glyph.
const TOOLS: &[(&str, &[&str])] = &[("message", &[]), ("shares", &["folder", "link"])];

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// A caption: up to 36 characters, starting with a letter or digit, then letters, digits, spaces and .,'’()&+/-
// only, without a space at the end.
fn caption(text: &str) -> bool {
    text.chars().count() <= 36
        && text.chars().next().is_some_and(char::is_alphanumeric)
        && !text.ends_with(' ')
        && text.chars().all(|ch| ch.is_alphanumeric() || " .,'’()&+/-".contains(ch))
}

// Columns: each field known and at most once, each with a caption.
fn fits_columns(list: &[(&str, &str)], known: &[&str]) -> bool {
    let fields: Vec<&str> = list.iter().map(|column| column.0).collect();
    fields.iter().all(|field| known.contains(field)) && !repeated(&fields) && list.iter().all(|column| caption(column.1))
}

// Buttons: each known and at most once. An empty caption keeps Tenko's look, and an icon needs a caption and must
// stand for its button.
fn fits_looks(list: &[(&str, &str, &str)], icons: impl Fn(&str) -> Option<&'static [&'static str]>) -> bool {
    let names: Vec<&str> = list.iter().map(|button| button.0).collect();
    !repeated(&names)
        && list.iter().all(|&(name, text, icon)| {
            icons(name).is_some_and(|allowed| {
                (text.is_empty() || caption(text)) && (icon.is_empty() || (!text.is_empty() && allowed.contains(&icon)))
            })
        })
}

// A misspelt, repeated or missing name fails the render, so the panel never changes without notice.
fn check(view: &View) -> Result<(), String> {
    let sections = ["friend-list", "conversations", "thread", "account"];
    let known = view.sections.iter().all(|id| sections.contains(id))
        && !repeated(view.sections)
        && ["friend-list", "conversations", "thread"].iter().all(|id| view.sections.contains(id))
        && view.friend_groups.iter().all(|key| *key == "presence")
        && !repeated(view.friend_groups)
        && fits_columns(view.friend_columns, &["presence", "location"])
        && fits_looks(view.friend_tools, |name| TOOLS.iter().find(|tool| tool.0 == name).map(|tool| tool.1))
        && view.friend_tools.iter().any(|tool| tool.0 == "message")
        && view.conversation_groups.iter().all(|key| ["kind", "unread", "day"].contains(key))
        && !repeated(view.conversation_groups)
        && view.conversation_groups.len() <= 2
        && fits_columns(view.conversation_columns, &["kind", "time", "unread"])
        && fits_looks(view.decisions, |name| DECISIONS.iter().find(|decision| decision.0 == name).map(|decision| decision.2))
        && fits_columns(view.message_columns, &["author", "time"]);
    if known { Ok(()) } else { Err("Unknown, repeated or missing Social layout name, or a caption or icon that does not fit".into()) }
}

// Declare the panel after the shortcuts: each section in order with its own columns, its ordering levels and its
// row, then the row's buttons. No friend, conversation, message, name or count is sent.
fn declare(nodes: &mut Vec<Value>, view: &View) -> Result<(), String> {
    check(view)?;
    node(nodes, "view", None, "column", json!({}));
    for &section in view.sections {
        if section == "account" {
            // A block Tenko draws: your account card and status choice.
            node(nodes, section, Some("view"), "row", json!({}));
            continue;
        }
        node(nodes, section, Some("view"), "column", json!({}));
        let (columns, groups): (&[(&str, &str)], &[&str]) = match section {
            "friend-list" => (view.friend_columns, view.friend_groups),
            "conversations" => (view.conversation_columns, view.conversation_groups),
            _ => (view.message_columns, &[]),
        };
        cells(nodes, section, columns);
        for &key in groups {
            node(nodes, &format!("{section}.by-{key}"), Some(section), "row", json!({}));
        }
        // The row stays the section's last child.
        let row = format!("{section}.row");
        node(nodes, &row, Some(section), "row", json!({}));
        match section {
            "friend-list" => buttons(nodes, &row, view.friend_tools),
            "conversations" => decisions(nodes, &row, view.decisions),
            _ => {}
        }
    }
    Ok(())
}

// A section's own columns, its first child: one caption per detail, in order.
fn cells(nodes: &mut Vec<Value>, section: &str, columns: &[(&str, &str)]) {
    let lane = format!("{section}.columns");
    node(nodes, &lane, Some(section), "row", json!({}));
    for &(field, header) in columns {
        node(nodes, &format!("{lane}.{field}"), Some(lane.as_str()), "text", json!({"text":header}));
    }
}

// The buttons on each friend, in the listed order.
fn buttons(nodes: &mut Vec<Value>, row: &str, tools: &[(&str, &str, &str)]) {
    let lane = format!("{row}.tools");
    node(nodes, &lane, Some(row), "row", json!({}));
    for &(tool, text, icon) in tools {
        node(nodes, &format!("{row}.{tool}"), Some(lane.as_str()), "button", props(tool, None, text, icon));
    }
}

// The open conversation's decisions. Tenko keeps negative actions on the left, so Leave comes first.
fn decisions(nodes: &mut Vec<Value>, row: &str, listed: &[(&str, &str, &str)]) {
    if listed.is_empty() {
        return;
    }
    let lane = format!("{row}.actions");
    node(nodes, &lane, Some(row), "actions", json!({}));
    for &(action, role, _) in DECISIONS {
        if let Some(&(_, text, icon)) = listed.iter().find(|decision| decision.0 == action) {
            node(nodes, &format!("{row}.{action}"), Some(lane.as_str()), "button", props(action, Some(role), text, icon));
        }
    }
}

fn props(action: &str, decision: Option<&str>, text: &str, icon: &str) -> Value {
    let mut props = json!({"action":action, "label":action});
    if let Some(role) = decision {
        props["decision"] = json!(role);
    }
    if !text.is_empty() {
        props["label"] = json!(text);
        props["iconOnly"] = json!(true);
        if !icon.is_empty() { props["icon"] = json!(icon); }
    }
    props
}

fn node(nodes: &mut Vec<Value>, id: &str, parent: Option<&str>, kind: &str, props: Value) {
    nodes.push(json!({"id":id, "parent":parent, "kind":kind, "props":props}));
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        let mut input: Value = serde_json::from_str(&props).map_err(|_| "Invalid Social preferences")?;
        let shares = match input["surface"].as_str() {
            Some("messages") => false,
            Some("shares") => true,
            _ => return Err("Unknown Social surface".into()),
        };
        // The shared toolbar SDK reads 'layout'. Scope it to this request
        // without changing either saved preference.
        let toolbar = if shares {
            let settings = input["settings"].as_object_mut().ok_or("Missing Social preferences")?;
            let layout = settings.remove("sharing-layout").unwrap_or_else(|| json!("overview"));
            settings.insert("layout".into(), layout);
            tenko_layout_sdk::render(&input.to_string(), sharing::tools)?
        } else {
            tenko_layout_sdk::render(&props, tools)?
        };
        if input["panelToolbarVersion"].as_u64() != Some(1)
            || input["panelViewVersion"].as_u64().unwrap_or_default() < 1 {
            return Ok(toolbar);
        }
        let layout = input["settings"]["layout"].as_str().unwrap_or_default();
        let mut tree: Value = serde_json::from_str(&toolbar).map_err(|_| "Invalid shortcuts")?;
        let nodes = tree["nodes"].as_array_mut().ok_or("Missing shortcuts")?;
        if shares {
            sharing::declare(nodes, layout)?;
        } else {
            declare(nodes, view(layout))?;
        }
        Ok(tree.to_string())
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);
