//! Arrange the Social panel: which of Friends and Groups & history leads the sidebar (its button comes first, and a new panel opens on that list while a saved panel keeps its own), how friends are ordered, the details under each name and the buttons on each friend, how conversations are ordered and what each row shows, each message's header, which of Leave and Archive the open conversation offers and how they look, and whether the account card shows.
//! Tenko draws every friend, conversation and message from its own records and runs every action with its own confirmation. Invites, Add Friend, New group, attachments, sending and the Shares pane stay Tenko's, no name, title, message or count reaches this plugin, and changing the layout never reads, sends, leaves or archives anything.
use tenko_layout_sdk::bindings;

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
fn declare(nodes: &mut String, view: &View) -> Result<(), String> {
    check(view)?;
    node(nodes, "view", None, "column", "{}");
    for &section in view.sections {
        if section == "account" {
            // A block Tenko draws: your account card and status choice.
            node(nodes, section, Some("view"), "row", "{}");
            continue;
        }
        node(nodes, section, Some("view"), "column", "{}");
        let (columns, groups): (&[(&str, &str)], &[&str]) = match section {
            "friend-list" => (view.friend_columns, view.friend_groups),
            "conversations" => (view.conversation_columns, view.conversation_groups),
            _ => (view.message_columns, &[]),
        };
        cells(nodes, section, columns);
        for &key in groups {
            node(nodes, &format!("{section}.by-{key}"), Some(section), "row", "{}");
        }
        // The row stays the section's last child.
        let row = format!("{section}.row");
        node(nodes, &row, Some(section), "row", "{}");
        match section {
            "friend-list" => buttons(nodes, &row, view.friend_tools),
            "conversations" => decisions(nodes, &row, view.decisions),
            _ => {}
        }
    }
    Ok(())
}

// A section's own columns, its first child: one caption per detail, in order.
fn cells(nodes: &mut String, section: &str, columns: &[(&str, &str)]) {
    let lane = format!("{section}.columns");
    node(nodes, &lane, Some(section), "row", "{}");
    for &(field, header) in columns {
        node(nodes, &format!("{lane}.{field}"), Some(lane.as_str()), "text", &format!("{{\"text\":{}}}", quote(header)));
    }
}

// The buttons on each friend, in the listed order.
fn buttons(nodes: &mut String, row: &str, tools: &[(&str, &str, &str)]) {
    let lane = format!("{row}.tools");
    node(nodes, &lane, Some(row), "row", "{}");
    for &(tool, text, icon) in tools {
        node(nodes, &format!("{row}.{tool}"), Some(lane.as_str()), "button", &props(tool, None, text, icon));
    }
}

// The open conversation's decisions. Tenko keeps negative actions on the left, so Leave comes first.
fn decisions(nodes: &mut String, row: &str, listed: &[(&str, &str, &str)]) {
    if listed.is_empty() {
        return;
    }
    let lane = format!("{row}.actions");
    node(nodes, &lane, Some(row), "actions", "{}");
    for &(action, role, _) in DECISIONS {
        if let Some(&(_, text, icon)) = listed.iter().find(|decision| decision.0 == action) {
            node(nodes, &format!("{row}.{action}"), Some(lane.as_str()), "button", &props(action, Some(role), text, icon));
        }
    }
}

// One button's props: Tenko's own look, or the caption and icon of an icon-only look.
fn props(action: &str, decision: Option<&str>, text: &str, icon: &str) -> String {
    let mut props = format!("{{\"action\":{}", quote(action));
    if let Some(decision) = decision {
        props.push_str(&format!(",\"decision\":{}", quote(decision)));
    }
    if text.is_empty() {
        props.push_str(&format!(",\"label\":{}", quote(action)));
    } else {
        props.push_str(&format!(",\"label\":{},\"iconOnly\":true", quote(text)));
        if !icon.is_empty() {
            props.push_str(&format!(",\"icon\":{}", quote(icon)));
        }
    }
    props.push('}');
    props
}

// One public widget node, after the nodes before it.
fn node(nodes: &mut String, id: &str, parent: Option<&str>, kind: &str, props: &str) {
    let parent = parent.map_or_else(|| "null".to_string(), quote);
    nodes.push_str(&format!(",{{\"id\":{},\"parent\":{parent},\"kind\":\"{kind}\",\"props\":{props}}}", quote(id)));
}

// A JSON string.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ch if u32::from(ch) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(ch))),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

// Tenko's render input and the shortcut reply are each one JSON object. Find
// where one member's value starts and ends: a number's digits, a string with
// its quotes, or a whole array or object.
fn member_at(json: &str, key: &str) -> Option<(usize, usize)> {
    let bytes = json.as_bytes();
    let mut at = space(bytes, 0);
    if bytes.get(at) != Some(&b'{') {
        return None;
    }
    at = space(bytes, at + 1);
    loop {
        if bytes.get(at) != Some(&b'"') {
            return None;
        }
        let name = skip(bytes, at)?;
        let colon = space(bytes, name);
        if bytes.get(colon) != Some(&b':') {
            return None;
        }
        let start = space(bytes, colon + 1);
        let end = skip(bytes, start)?;
        if json.get(at + 1..name - 1)? == key {
            return Some((start, end));
        }
        at = space(bytes, end);
        if bytes.get(at) != Some(&b',') {
            return None;
        }
        at = space(bytes, at + 1);
    }
}

fn member<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let (start, end) = member_at(json, key)?;
    json.get(start..end)
}

// A whole-number member, such as a feature version.
fn number(json: &str, key: &str) -> Option<u64> {
    member(json, key)?.parse().ok()
}

// The end of the JSON value that starts at `at`.
fn skip(bytes: &[u8], at: usize) -> Option<usize> {
    match *bytes.get(at)? {
        b'"' => {
            let mut i = at + 1;
            loop {
                match *bytes.get(i)? {
                    b'\\' => i += 2,
                    b'"' => return Some(i + 1),
                    _ => i += 1,
                }
            }
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut i = at;
            loop {
                match *bytes.get(i)? {
                    b'"' => {
                        i = skip(bytes, i)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            return Some(i + 1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        }
        _ => {
            let length = bytes[at..].iter().position(|b| matches!(b, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'));
            let end = length.map_or(bytes.len(), |length| at + length);
            (end > at).then_some(end)
        }
    }
}

fn space(bytes: &[u8], mut at: usize) -> usize {
    while matches!(bytes.get(at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        // The shortcut row exactly as earlier releases built it, on every desktop. This also checks the input.
        let toolbar = tenko_layout_sdk::render(&props, tools)?;
        // Older desktops get the original buttons.
        if number(&props, "panelToolbarVersion") != Some(1) {
            return Ok(toolbar);
        }
        // Only a desktop that draws the Social panel from a layout asks for one.
        if !number(&props, "panelViewVersion").is_some_and(|version| version >= 1) {
            return Ok(toolbar);
        }
        let layout = member(&props, "settings")
            .and_then(|settings| member(settings, "layout"))
            .and_then(|raw| raw.strip_prefix('"')?.strip_suffix('"'))
            .unwrap_or_default();
        let mut nodes = String::new();
        declare(&mut nodes, view(layout))?;
        // The panel follows the shortcut row, inside the same node list.
        let (_, end) = member_at(&toolbar, "nodes").ok_or("Missing shortcuts")?;
        Ok(format!("{}{nodes}{}", &toolbar[..end - 1], &toolbar[end - 1..]))
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);
