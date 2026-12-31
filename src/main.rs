use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Deserialize)]
struct Song { name: String, url: String, lrc: String }
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Msg { Songs(Vec<Song>), Time(f64) }
#[derive(Clone, Default, Serialize, Deserialize)]
struct Prefs { name: String, bio: String, a1: String, a2: String, style: String }

const TABS: [&str; 5] = ["songs", "lyrics", "uploads", "profile", "settings"];
const STYLES: [(&str, &str); 7] = [("classic","Classic"),("spot","Spotlight"),("bubble","Bubbles"),("mag","Editorial"),("big","Poster"),("marq","Marquee"),("space","Orbit")];

fn main() { dioxus::launch(App) }

/// "[mm:ss.xx]text" lines to (seconds, text)
fn parse(lrc: &str) -> Vec<(f64, String)> {
    lrc.lines().filter_map(|l| {
        let (t, text) = l.strip_prefix('[')?.split_once(']')?;
        let (m, s) = t.split_once(':')?;
        let text = text.trim();
        Some((m.parse::<f64>().ok()? * 60.0 + s.parse::<f64>().ok()?, if text.is_empty() { "♪".into() } else { text.into() }))
    }).collect()
}

#[component]
fn App() -> Element {
    let mut songs = use_signal(Vec::<Song>::new);
    let mut time = use_signal(|| 0.0);
    let mut cur = use_signal(|| None::<Song>);
    let mut tab = use_signal(|| "songs");
    let mut editing = use_signal(|| false);
    let mut p = use_signal(Prefs::default);

    use_future(move || async move {
        let mut e = document::eval("dioxus.send(JSON.parse(localStorage.prefs||'null'))");
        if let Ok(Some(v)) = e.recv::<Option<Prefs>>().await { p.set(v) }
        let js = include_str!("../assets/bridge.js");
        let mut e = document::eval(js);
        while let Ok(m) = e.recv::<Msg>().await {
            match m { Msg::Songs(s) => songs.set(s), Msg::Time(t) => time.set(t) }
        }
    });
    let save = move || {
        if let Ok(j) = serde_json::to_string(&*p.peek()) {
            let e = document::eval("localStorage.prefs=JSON.stringify(await dioxus.recv())");
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&j) { let _ = e.send(v); }
        }
    };

    let prefs = p();
    let a1 = if prefs.a1.is_empty() { "#1fb6a6".to_string() } else { prefs.a1.clone() };
    let a2 = if prefs.a2.is_empty() { "#7c4dff".to_string() } else { prefs.a2.clone() };
    let style = if prefs.style.is_empty() { "classic".to_string() } else { prefs.style.clone() };
    let t = tab();
    let lines = cur().map(|s| parse(&s.lrc)).unwrap_or_default();
    let now = lines.iter().rposition(|l| l.0 <= time());
    use_effect(move || {
        let _ = (tab(), cur(), time() as u64);
        document::eval("setTimeout(()=>document.querySelector('#ly p.now')?.scrollIntoView({block:'center',behavior:'smooth'}),100)");
    });

    rsx! {
        document::Style { {include_str!("../assets/theme.css")} }
        document::Style { {include_str!("../assets/motion.css")} }
        document::Style { ":root{{--a1:{a1};--a2:{a2}}}" }
        div { class: if t == "lyrics" { "lyr" } else { "" }, "data-ls": "{style}",
            div { id: "view",
                for key in [t] {
                    div { key: "{key}", class: "page {key}",
                        h1 { style: "text-transform:capitalize", "{key}" }
                        if key == "songs" {
                            if songs().is_empty() { p { "No songs yet. Add some in Uploads." } }
                            for (name, s) in songs().into_iter().map(|s| (s.name.clone(), s)) {
                                div { class: "g row", onclick: move |_| cur.set(Some(s.clone())), b { "{name}" } }
                            }
                        } else if key == "lyrics" {
                            div { id: "lsty",
                                for (id, label) in STYLES {
                                    button { class: if style == id { "on" } else { "" }, onclick: move |_| { p.write().style = id.into(); save() }, "{label}" }
                                }
                            }
                            div { id: "ly", class: if lines.is_empty() { "" } else { "synced" },
                                if lines.is_empty() { p { "Play a song that has a matching .lrc file." } }
                                for (i, (at, text)) in lines.iter().enumerate() {
                                    {
                                        let active = now == Some(i);
                                        let near = now.is_some_and(|n| n.abs_diff(i) == 1);
                                        let next = lines.get(i + 1).map_or(at + 5.0, |l| l.0);
                                        let span = ((next - at).min(8.0) * 0.9).max(0.1);
                                        let done = (time() - at) / span * text.chars().filter(|c| *c != ' ').count() as f64;
                                        let mut offset = 0;
                                        let words: Vec<(usize, &str)> = text.split(' ').map(|w| { let start = offset; offset += w.chars().count(); (start, w) }).collect();
                                        rsx! {
                                            p { class: if active { "now" } else if near { "near" } else { "" },
                                                if active {
                                                    for (start, word) in words {
                                                        span {
                                                            for (k, c) in word.chars().enumerate() {
                                                                i { class: if ((start + k) as f64) < done { "d" } else { "" }, "{c}" }
                                                            }
                                                        }
                                                        " "
                                                    }
                                                } else { "{text}" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else if key == "uploads" {
                            label { class: "g card wide", r#for: "file", "Import songs and .lrc lyrics" }
                            input { id: "file", r#type: "file", multiple: true, accept: "audio/*,.lrc,.txt", style: "display:none" }
                            p { class: "g card", "Give each lyrics file the same name as its song. {songs().len()} songs saved." }
                        } else if key == "profile" {
                            if editing() {
                                input { placeholder: "Name", value: "{prefs.name}", oninput: move |e| p.write().name = e.value() }
                                textarea { placeholder: "Bio", value: "{prefs.bio}", oninput: move |e| p.write().bio = e.value() }
                                button { class: "wide", onclick: move |_| { save(); editing.set(false) }, "Save profile" }
                            } else {
                                div { class: "g card",
                                    h2 { if prefs.name.is_empty() { "Your name" } else { "{prefs.name}" } }
                                    p { "{prefs.bio}" }
                                }
                                button { class: "wide", onclick: move |_| editing.set(true), "Edit profile" }
                            }
                        } else {
                            label { "Accent 1" }
                            input { r#type: "color", value: "{a1}", oninput: move |e| { p.write().a1 = e.value(); save() } }
                            label { "Accent 2" }
                            input { r#type: "color", value: "{a2}", oninput: move |e| { p.write().a2 = e.value(); save() } }
                        }
                    }
                }
            }
            footer {
                if let Some(s) = cur() {
                    div { class: "g",
                        b { "{s.name}" }
                        audio { id: "au", src: "{s.url}", controls: true, autoplay: true, style: "width:100%" }
                    }
                }
                nav { class: "g",
                    for name in TABS {
                        button { class: if t == name { "on" } else { "" }, onclick: move |_| { editing.set(false); tab.set(name) }, "{name}" }
                    }
                }
            }
        }
    }
}
