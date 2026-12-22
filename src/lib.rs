//! Arrange Cartographer: where the message box sits, the welcome on an empty chat, what each message card's heading
//! shows and the usage "i" on your messages, and how Previous conversations are grouped and what each one shows.
//! Order the conversation menu and add shortcuts to the message box and either end of a chat.
//! This guest only receives its preferences. Tenko keeps every message, conversation, model, approval and sign-in,
//! and changing the layout never sends, loads or opens anything. Every shortcut needs an explicit click.
use serde_json::{json, Value};
use tenko_layout_sdk::bindings;

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "models" => &["model", "ai-settings", "history", "decision-routing"],
        "controls" => &["decision-routing", "ai-settings", "model", "history"],
        _ => &["history", "model", "ai-settings", "decision-routing"],
    }
}

// The shortcuts Chat navigation adds to the conversation menu, in menu order.
fn navigation(choice: &str) -> &'static [&'static str] {
    match choice {
        "composer" => &["compose"],
        "conversation" => &["first-message", "latest-message"],
        "all" => &["compose", "latest-message", "first-message"],
        _ => &[],
    }
}

// One Cartographer chat, and its Help tab, which is the same chat. Tenko fills every card and conversation from its
// own records. Sign-in and access notices, approval, permission and budget cards, Retry, walkthrough navigation, the
// model and provider controls, attachments, the estimate and Send always stay where they are.
struct View {
    // Where the message box sits: "below" the conversation (Tenko's own) or "above" it.
    composer: &'static str,
    // The welcome on an empty chat, with its links to Previous conversations and Sign in. Without it an empty chat
    // shows the message box alone, a needed sign-in shows as its own card, and History in the conversation menu
    // still lists every conversation. A temporary conversation always keeps its note.
    welcome: bool,
    // Tighter message cards, and one-line rows in Previous conversations.
    compact: bool,
    // What each message card's heading shows, in order: "time" and "status", each at most once, with a caption.
    // Tenko's own words are "Time" and "Status", and any other caption shows before its detail (up to 36 characters,
    // starting with a letter or digit). A detail left out is not drawn.
    turns: &'static [(&'static str, &'static str)],
    // The "i" on each of your messages that shows the request's estimate and usage.
    usage: bool,
    // How Previous conversations are grouped: "day" (date and time bars, newest first), "source" (one heading per
    // owner, Cartographer first, then by name) or "none" (one list, newest first).
    group: &'static str,
    // What each conversation shows after its title: "excerpt" (its first message), "source" (where it lives when that
    // is not Cartographer) and "time" (when it last changed), each at most once, with a caption. The first of
    // "excerpt" and "source" a conversation has fills the line under its title, and the other shows when you point
    // at the row. "time" always ends the row, with the date when there are no date bars. Tenko's own words are
    // "First message", "Source" and "Updated", and any other caption shows before its detail.
    chats: &'static [(&'static str, &'static str)],
}

// Tenko's own chat: the welcome on an empty chat, the message box below the conversation, each card's time and status
// with the usage "i", and Previous conversations under date and time bars, each with its first message (or where it
// lives) under its title and its time at the end.
const CONTINUE: View = View {
    composer: "below",
    welcome: true,
    compact: false,
    turns: &[("time", "Time"), ("status", "Status")],
    usage: true,
    group: "day",
    chats: &[("excerpt", "First message"), ("source", "Source"), ("time", "Updated")],
};

// Each card's status before its time, with the usage "i", and Previous conversations under one heading per owner,
// each with its first message and its date and time.
const MODELS: View = View {
    composer: "below",
    welcome: true,
    compact: false,
    turns: &[("status", "Status"), ("time", "Time")],
    usage: true,
    group: "source",
    chats: &[("excerpt", "First message"), ("time", "Updated")],
};

// Tighter cards with the message box above the conversation, each card's status alone without the usage "i", and
// Previous conversations in one-line rows, newest first, without headings.
const DECISIONS: View = View {
    composer: "above",
    welcome: true,
    compact: true,
    turns: &[("status", "Status")],
    usage: false,
    group: "none",
    chats: &[("excerpt", "First message"), ("source", "Source"), ("time", "Updated")],
};

fn view(layout: &str) -> &'static View {
    match layout {
        "models" => &MODELS,
        "controls" => &DECISIONS,
        _ => &CONTINUE,
    }
}

// Control, short caption and public icon. Empty values keep Tenko's description and glyph. A caption adds to Tenko's
// description: "open" is each conversation's own click, and its caption shows on the arrow that ends the row, and
// "usage" is the "i" on your messages. An icon needs a caption: "chevron-right" for open and "info" for usage.
const LOOKS: &[(&str, &str, &str)] = &[("open", "", ""), ("usage", "", "")];

// Each name known, and at most once.
fn names(list: &[&str], known: &[&str]) -> bool {
    list.iter().enumerate().all(|(at, name)| known.contains(name) && !list[..at].contains(name))
}

fn fields(columns: &[(&'static str, &'static str)]) -> Vec<&'static str> {
    columns.iter().map(|column| column.0).collect()
}

// Declare the chat after the menu and its shortcuts: the welcome, then the cards and the message box in their order,
// then Previous conversations. No message, conversation, title, path or count is sent.
fn declare(nodes: &mut Vec<Value>, view: &View) -> Result<(), String> {
    // A misspelt, repeated or unknown name or icon fails the render, so the chat never changes without notice.
    let controls: Vec<&str> = LOOKS.iter().map(|look| look.0).collect();
    let known = ["above", "below"].contains(&view.composer)
        && ["day", "source", "none"].contains(&view.group)
        && names(&fields(view.turns), &["time", "status"])
        && names(&fields(view.chats), &["excerpt", "source", "time"])
        && names(&controls, &["open", "usage"])
        && LOOKS.iter().all(|&(control, caption, icon)| {
            // An icon needs a caption, and only the glyph Tenko draws for that control can stand for it.
            let glyph = if control == "open" { "chevron-right" } else { "info" };
            icon.is_empty() || (!caption.is_empty() && icon == glyph)
        });
    if !known {
        return Err("Unknown or repeated Cartographer layout name or icon".into());
    }
    let density = if view.compact { json!({"token":"compact"}) } else { json!({}) };
    nodes.push(json!({"id":"view", "kind":"column", "parent":null, "props":density}));
    if view.welcome {
        nodes.push(json!({"id":"welcome", "kind":"row", "parent":"view", "props":{}}));
    }
    // The message box declared before the cards sits above the conversation, after them below.
    let composer = json!({"id":"composer", "kind":"row", "parent":"view", "props":{}});
    if view.composer == "above" {
        nodes.push(composer.clone());
    }
    section(nodes, "turns", view.turns, None, if view.usage { &["usage"] } else { &[] });
    if view.composer == "below" {
        nodes.push(composer);
    }
    let group = if view.group == "none" { None } else { Some(view.group) };
    section(nodes, "chats", view.chats, group, &["open"]);
    Ok(())
}

// A list of rows: its details first, then its grouping, then the row with its tools.
fn section(nodes: &mut Vec<Value>, id: &str, columns: &[(&str, &str)], group: Option<&str>, tools: &[&str]) {
    nodes.push(json!({"id":id, "kind":"column", "parent":"view", "props":{}}));
    let cells = format!("{id}.columns");
    nodes.push(json!({"id":cells, "kind":"row", "parent":id, "props":{}}));
    for &(field, caption) in columns {
        nodes.push(json!({"id":format!("{cells}.{field}"), "kind":"text", "parent":cells, "props":{"text":caption}}));
    }
    if let Some(key) = group {
        nodes.push(json!({"id":format!("{id}.by-{key}"), "kind":"row", "parent":id, "props":{}}));
    }
    // The row stays the list's last child.
    let row = format!("{id}.row");
    nodes.push(json!({"id":row, "kind":"row", "parent":id, "props":{}}));
    if !tools.is_empty() {
        let lane = format!("{row}.tools");
        nodes.push(json!({"id":lane, "kind":"row", "parent":row, "props":{}}));
        for &tool in tools {
            nodes.push(json!({"id":format!("{row}.{tool}"), "kind":"button", "parent":lane, "props":look(tool)}));
        }
    }
}

// One tool's props: Tenko's description and glyph, or the caption and icon from LOOKS.
fn look(tool: &str) -> Value {
    match LOOKS.iter().find(|look| look.0 == tool && !look.1.is_empty()) {
        Some(&(_, caption, icon)) => {
            let mut props = json!({"action":tool, "label":caption, "iconOnly":true});
            if !icon.is_empty() {
                props["icon"] = json!(icon);
            }
            props
        }
        None => json!({"action":tool, "label":tool}),
    }
}

struct Assistant;
impl bindings::exports::nucleus::public_widget::widget::Guest for Assistant {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        // The menu order exactly as earlier releases sent it. This also checks the input.
        let row = tenko_layout_sdk::render(&props, tools)?;
        let input: Value = serde_json::from_str(&props).map_err(|_| "Invalid settings")?;
        let shortcuts: &[&str] = if input["panelNavigationVersion"].as_u64() == Some(1) {
            navigation(input["settings"]["navigation"].as_str().unwrap_or_default())
        } else {
            &[]
        };
        // Only a desktop that draws Cartographer's layout asks for it. Older desktops get the menu alone.
        let declared = input["panelViewVersion"].as_u64().is_some_and(|version| version >= 1);
        if shortcuts.is_empty() && !declared { return Ok(row); }
        let mut tree: Value = serde_json::from_str(&row).map_err(|_| "Invalid controls")?;
        let nodes = tree["nodes"].as_array_mut().ok_or("Missing controls")?;
        for &id in shortcuts.iter().rev() {
            if nodes.iter().any(|node| node["id"] == id) { continue; }
            nodes.insert(1, json!({"id":id, "kind":"button", "parent":"tools",
                "props":{"action":id, "label":id, "size":"compact"}}));
        }
        // The chat follows the menu and its shortcuts, inside the same node list.
        if declared {
            declare(nodes, view(input["settings"]["layout"].as_str().unwrap_or_default()))?;
        }
        Ok(tree.to_string())
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Assistant with_types_in bindings);
