use leptos::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Dark,
    Light,
    System,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}

impl Theme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::System => "system",
        }
    }

    pub fn resolve(&self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::System => {
                if is_system_dark() {
                    "dark"
                } else {
                    "light"
                }
            }
        }
    }
}

fn is_system_dark() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Blue,
    Purple,
    Pink,
    Emerald,
    Amber,
    Rose,
}

impl Accent {
    pub fn css_var(&self) -> &'static str {
        match self {
            Accent::Blue => "--accent: #3b82f6;",
            Accent::Purple => "--accent: #a855f7;",
            Accent::Pink => "--accent: #ec4899;",
            Accent::Emerald => "--accent: #10b981;",
            Accent::Amber => "--accent: #f59e0b;",
            Accent::Rose => "--accent: #f43f5e;",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Accent::Blue => "Blue",
            Accent::Purple => "Purple",
            Accent::Pink => "Pink",
            Accent::Emerald => "Emerald",
            Accent::Amber => "Amber",
            Accent::Rose => "Rose",
        }
    }
}

impl Default for Accent {
    fn default() -> Self {
        Accent::Blue
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ThemeState {
    pub theme: RwSignal<Theme>,
    pub accent: RwSignal<Accent>,
    pub subtitle_size: RwSignal<f64>,
    pub subtitle_color: RwSignal<String>,
}

impl ThemeState {
    pub fn new() -> Self {
        Self {
            theme: RwSignal::new(Theme::Dark),
            accent: RwSignal::new(Accent::Blue),
            subtitle_size: RwSignal::new(1.0),
            subtitle_color: RwSignal::new("#ffffff".to_string()),
        }
    }

    pub fn apply_css(&self) {
        let doc = web_sys::window()
            .and_then(|w| w.document())
            .expect("document");
        let root = doc.document_element().expect("html element");

        let resolved = self.theme.get().resolve();
        root.set_attribute("data-theme", resolved).ok();

        let accent = self.accent.get();
        root.set_attribute("style", accent.css_var()).ok();

        root.set_attribute("data-accent", accent.name()).ok();
    }
}

#[component]
pub fn ThemeProvider(children: Children) -> impl IntoView {
    let state = ThemeState::new();
    state.apply_css();

    provide_context(state);

    view! { {children()} }
}
