use leptos::*;
use crate::ui::*;
use crate::ThemeState;

#[component]
pub fn Settings() -> impl IntoView {
    let theme = use_context::<ThemeState>().expect("theme context");

    let current_theme = theme.theme.get();
    let current_accent = theme.accent.get();
    let subtitle_size = theme.subtitle_size.get();
    let subtitle_color = theme.subtitle_color.get();

    let set_theme = move |t: Theme| {
        theme.theme.set(t);
        theme.apply_css();
    };

    let set_accent = move |a: Accent| {
        theme.accent.set(a);
        theme.apply_css();
    };

    let reset_handler = Callback::new(move |_| {
        set_theme(Theme::Dark);
        set_accent(Accent::Blue);
        theme.subtitle_size.set(1.0);
        theme.subtitle_color.set("#ffffff".into());
        theme.apply_css();
    });

    view! {
        <div class="app-main">
            <h2>"Settings"</h2>

            <div class="settings-section">
                <h3>"Appearance"</h3>

                <div class="settings-item">
                    <span class="settings-label">"Theme"</span>
                    <select class="theme-select" prop:value=move || current_theme.as_str().to_string() on:change=move |ev| {
                        let val = event_target_value(&ev);
                        let t = match val.as_str() {
                            "light" => Theme::Light,
                            "system" => Theme::System,
                            _ => Theme::Dark,
                        };
                        set_theme(t);
                    }>
                        <option value="dark">"Dark"</option>
                        <option value="light">"Light"</option>
                        <option value="system">"System"</option>
                    </select>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Accent Color"</span>
                    <select class="accent-select" prop:value=move || current_accent.name().to_string() on:change=move |ev| {
                        let val = event_target_value(&ev);
                        let a = match val.as_str() {
                            "Purple" => Accent::Purple,
                            "Pink" => Accent::Pink,
                            "Emerald" => Accent::Emerald,
                            "Amber" => Accent::Amber,
                            "Rose" => Accent::Rose,
                            _ => Accent::Blue,
                        };
                        set_accent(a);
                    }>
                        <option value="Blue">"Blue"</option>
                        <option value="Purple">"Purple"</option>
                        <option value="Pink">"Pink"</option>
                        <option value="Emerald">"Emerald"</option>
                        <option value="Amber">"Amber"</option>
                        <option value="Rose">"Rose"</option>
                    </select>
                </div>
            </div>

            <div class="settings-section">
                <h3>"Subtitles"</h3>

                <div class="settings-item">
                    <span class="settings-label">"Text Size"</span>
                    <div class="subtitle-size">
                        <input
                            type="range"
                            min="0.8"
                            max="1.6"
                            step="0.1"
                            prop:value=subtitle_size
                            class="subtitle-slider"
                        />
                        <span class="settings-value">{move || format!("{:.1}x", theme.subtitle_size.get())}</span>
                    </div>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Text Color"</span>
                    <input
                        type="color"
                        prop:value=subtitle_color
                        class="subtitle-slider"
                        style="width:2rem;height:2rem;padding:0;border-radius:var(--radius-sm);cursor:pointer;"
                    />
                </div>
            </div>

            <div class="settings-section">
                <h3>"Account"</h3>

                <div class="settings-item">
                    <span class="settings-label">"Watchlist"</span>
                    <span class="settings-value">"Synced to your account"</span>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Reset to defaults"</span>
                    <Button class="btn-danger btn-sm" on_click=reset_handler>"Reset"</Button>
                </div>
            </div>
        </div>
    }
}
