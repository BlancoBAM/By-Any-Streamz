//! Glassy coverflow carousel — a Leptos port of the "glassy-coverflow-carousel"
//! React component, adapted for the BAS home hero (poster layout only).
//!
//! * Arrow keys / Home / End, pointer swipe and the dock buttons share one selection.
//! * Selecting the active card opens a native `<dialog>` preview; Escape, the Close
//!   button or a backdrop click closes it.
//! * Autoplay pauses on hover, keyboard focus, dragging, an open preview and when the
//!   OS asks for reduced motion.
//! * Styling lives in `ui.css` under "Glassy coverflow" and reads the app theme tokens
//!   (`--bg`, `--panel`, `--text`, `--accent`, ...), so theme/accent changes apply.

use leptos::html::{Dialog, Div};
use leptos::*;
use std::time::Duration;
use wasm_bindgen::JsCast;

/// One card in the coverflow.
#[derive(Clone, Debug, PartialEq)]
pub struct CoverflowItem {
    /// Unique, stable id.
    pub id: String,
    pub title: String,
    /// Short line under the title, e.g. "2024 · Movie".
    pub subtitle: String,
    /// Poster artwork (2:3).
    pub image: String,
    /// Wide artwork shown behind the stage and in the preview dialog.
    pub backdrop: Option<String>,
    pub description: Option<String>,
    /// In-app route the primary action goes to (detail / play page).
    pub href: Option<String>,
    /// Small chips in the preview dialog (rating, year, kind...).
    pub badges: Vec<String>,
}

const MIN_INTERVAL_MS: u32 = 2500;

fn wrap(value: i64, len: usize) -> usize {
    let len = len as i64;
    (((value % len) + len) % len) as usize
}

fn now_ms() -> f64 {
    js_sys::Date::now()
}

fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .map(|m| m.matches())
        .unwrap_or(false)
}

#[derive(Clone, Copy)]
struct Gesture {
    x: f64,
    y: f64,
    time: f64,
    horizontal: bool,
}

#[component]
pub fn GlassyCoverflow(
    /// Cards to show. An empty list renders nothing; one item disables navigation.
    #[prop(into)]
    items: Signal<Vec<CoverflowItem>>,
    /// Initially selected index (wraps).
    #[prop(default = 0)]
    initial_index: i64,
    /// Autoplay delay in ms (minimum 2500).
    #[prop(default = 6000)]
    interval_ms: u32,
    /// Start with autoplay on.
    #[prop(default = false)]
    auto_play: bool,
    /// Accessible name of the region.
    #[prop(default = "Featured titles")]
    label: &'static str,
    /// Label of the primary action in the preview dialog.
    #[prop(default = "Watch now")]
    primary_label: &'static str,
) -> impl IntoView {
    let (index, set_index) = create_signal(initial_index);
    let (playing, set_playing) = create_signal(auto_play);
    let (drag, set_drag) = create_signal(0.0_f64);
    let (dragging, set_dragging) = create_signal(false);
    let (stage_size, set_stage_size) = create_signal((1100.0_f64, 460.0_f64));
    let (preview, set_preview) = create_signal::<Option<CoverflowItem>>(None);
    let (hovered, set_hovered) = create_signal(false);
    let (focused, set_focused) = create_signal(false);
    let reduced = prefers_reduced_motion();

    let gesture = store_value::<Option<Gesture>>(None);
    let suppress_click_until = store_value(0.0_f64);
    let focus_after_move = store_value(false);

    let stage_ref = create_node_ref::<Div>();
    let dialog_ref = create_node_ref::<Dialog>();

    let len = move || items.with(|i| i.len());
    let active_index = move || {
        let n = len();
        if n == 0 { 0 } else { wrap(index.get(), n) }
    };
    let active = move || items.with(|i| i.get(active_index()).cloned());

    // Poster geometry (same formula as the React original).
    let card_width = move || {
        let (w, h) = stage_size.get();
        270.0_f64.min(w * 0.58).min(100.0_f64.max((h - 28.0) / 1.5))
    };
    let step = move || card_width() * 0.78;
    let before = move || 2.min((len().saturating_sub(1)) / 2) as i64;
    let after = move || 2.min(len().saturating_sub(1).div_ceil(2)) as i64;

    // Virtual slots: off-stage slots recycle invisibly so wrap-around never
    // sweeps a card through the deck.
    let slots = move || {
        let i = index.get();
        if len() > 1 {
            let (b, a) = (before(), after());
            (0..(b + a + 3)).map(|p| i + p - b - 1).collect::<Vec<_>>()
        } else {
            vec![i]
        }
    };

    // --- Measure the stage on mount and on resize -------------------------
    let measure = move || {
        if let Some(el) = stage_ref.get_untracked() {
            let w = el.client_width() as f64;
            let h = el.client_height() as f64;
            if w > 0.0 && h > 0.0 {
                set_stage_size.set((w, h));
            }
        }
    };
    stage_ref.on_load(move |_| request_animation_frame(measure));
    let resize = window_event_listener(ev::resize, move |_| measure());
    on_cleanup(move || resize.remove());

    // --- Autoplay ---------------------------------------------------------
    let duration = Duration::from_millis(interval_ms.max(MIN_INTERVAL_MS) as u64);
    let running = move || {
        playing.get()
            && !reduced
            && preview.with(|p| p.is_none())
            && !dragging.get()
            && !hovered.get()
            && !focused.get()
            && len() > 1
    };
    create_effect(move |_| {
        let _tick = index.get();
        if !running() {
            return;
        }
        if let Ok(handle) = set_timeout_with_handle(move || set_index.update(|i| *i += 1), duration)
        {
            on_cleanup(move || handle.clear());
        }
    });

    // --- Keep keyboard focus on the active card after arrow navigation ----
    create_effect(move |_| {
        let _tick = index.get();
        if focus_after_move.get_value() {
            focus_after_move.set_value(false);
            request_animation_frame(move || {
                if let Some(el) = stage_ref
                    .get_untracked()
                    .and_then(|s| s.query_selector(".gc-card[data-active]").ok().flatten())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            });
        }
    });

    // --- Open / close the native dialog when `preview` changes ------------
    create_effect(move |_| {
        let want_open = preview.with(|p| p.is_some());
        if let Some(dialog) = dialog_ref.get() {
            if want_open && !dialog.open() {
                let _ = dialog.show_modal();
            } else if !want_open && dialog.open() {
                dialog.close();
            }
        }
    });

    let select = move |next: i64| {
        set_index.set(next);
        set_drag.set(0.0);
    };
    let open_preview = move |item: CoverflowItem| {
        if now_ms() > suppress_click_until.get_value() {
            set_preview.set(Some(item));
        }
    };

    // --- Pointer swipe ----------------------------------------------------
    let pointer_down = move |ev: web_sys::PointerEvent| {
        if !ev.is_primary() || (ev.pointer_type() == "mouse" && ev.button() != 0) {
            return;
        }
        gesture.set_value(Some(Gesture {
            x: ev.client_x() as f64,
            y: ev.client_y() as f64,
            time: now_ms(),
            horizontal: false,
        }));
    };
    let pointer_move = move |ev: web_sys::PointerEvent| {
        let Some(mut g) = gesture.get_value() else {
            return;
        };
        let dx = ev.client_x() as f64 - g.x;
        let dy = ev.client_y() as f64 - g.y;
        if !g.horizontal && dy.abs() > 12.0 && dy.abs() > dx.abs() {
            gesture.set_value(None);
            return;
        }
        if !g.horizontal && dx.abs() > 8.0 {
            g.horizontal = true;
            gesture.set_value(Some(g));
            if let Some(el) = ev
                .current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            {
                let _ = el.set_pointer_capture(ev.pointer_id());
            }
            set_dragging.set(true);
        }
        if g.horizontal {
            set_drag.set((dx / step()).clamp(-1.2, 1.2));
        }
    };
    let pointer_up = move |ev: web_sys::PointerEvent, cancel: bool| {
        let start = gesture.get_value();
        gesture.set_value(None);
        if let Some(g) = start.filter(|g| g.horizontal) {
            let dx = ev.client_x() as f64 - g.x;
            let velocity = dx.abs() / (now_ms() - g.time).max(1.0);
            let far = dx.abs() > 55.0_f64.min(card_width() * 0.18);
            let flick = dx.abs() > 14.0 && velocity > 0.35;
            if !cancel && (far || flick) {
                set_index.update(|i| *i += if dx < 0.0 { 1 } else { -1 });
            }
            suppress_click_until.set_value(now_ms() + 300.0);
        }
        set_drag.set(0.0);
        set_dragging.set(false);
        if let Some(el) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            && el.has_pointer_capture(ev.pointer_id())
        {
            let _ = el.release_pointer_capture(ev.pointer_id());
        }
    };

    // --- Keyboard ---------------------------------------------------------
    let on_keydown = move |ev: web_sys::KeyboardEvent| {
        if preview.with_untracked(|p| p.is_some()) || ev.alt_key() || ev.ctrl_key() || ev.meta_key()
        {
            return;
        }
        let key = ev.key();
        if !matches!(key.as_str(), "ArrowRight" | "ArrowLeft" | "Home" | "End") {
            return;
        }
        ev.prevent_default();
        let on_card = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest(".gc-card").ok().flatten())
            .is_some();
        focus_after_move.set_value(on_card);
        let i = index.get_untracked();
        match key.as_str() {
            "ArrowRight" => select(i + 1),
            "ArrowLeft" => select(i - 1),
            "Home" => select(0),
            _ => select(len() as i64 - 1),
        }
    };

    let shell_style = move || format!("--gc-card-width:{}px", card_width());
    let backdrop = move || {
        active()
            .and_then(|a| a.backdrop.clone().or(Some(a.image.clone())))
            .unwrap_or_default()
    };

    view! {
        <Show when=move || { len() > 0 } fallback=|| ()>
            <section
                class="gc-shell"
                data-layout="poster"
                aria-label=label
                aria-roledescription="carousel"
                style=shell_style
                on:keydown=on_keydown
            >
                <div class="gc-atmosphere" aria-hidden="true">
                    <img class="gc-atmosphere-art" src=backdrop alt="" />
                </div>

                <div
                    class="gc-stage"
                    node_ref=stage_ref
                    data-dragging=move || dragging.get().then_some("")
                    on:pointerdown=pointer_down
                    on:pointermove=pointer_move
                    on:pointerup=move |ev| pointer_up(ev, false)
                    on:pointercancel=move |ev| pointer_up(ev, true)
                    on:mouseenter=move |_| set_hovered.set(true)
                    on:mouseleave=move |_| set_hovered.set(false)
                    on:focusin=move |_| set_focused.set(true)
                    on:focusout=move |ev: web_sys::FocusEvent| {
                        let still_inside = ev
                            .related_target()
                            .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                            .zip(stage_ref.get_untracked())
                            .map(|(n, stage)| stage.contains(Some(&n)))
                            .unwrap_or(false);
                        if !still_inside {
                            set_focused.set(false);
                        }
                    }
                >
                    <div class="gc-floor" aria-hidden="true"></div>
                    <For
                        each=slots
                        key=|slot| *slot
                        children=move |slot: i64| {
                            let item = move || {
                                items.with(|i| {
                                    if i.is_empty() {
                                        None
                                    } else {
                                        Some(i[wrap(slot, i.len())].clone())
                                    }
                                })
                            };
                            let d = move || slot - index.get();
                            let hidden = move || { let d = d(); d < -before() || d > after() };
                            let selected = move || d() == 0;
                            let style = move || {
                                let offset = d() as f64 + drag.get();
                                let abs = offset.abs();
                                let depth = abs.min(3.0);
                                format!(
                                    "transform:translate3d({x}px,0,{z}px) rotateY({r}deg) scale({s});opacity:{o};z-index:{zi};{pe}--gc-shade:{sh}",
                                    x = offset * step(),
                                    z = -depth * 130.0,
                                    r = -(offset * 30.0).clamp(-42.0, 42.0),
                                    s = 1.0 - depth * 0.08,
                                    o = if hidden() { 0 } else { 1 },
                                    zi = 10 - d().abs(),
                                    pe = if hidden() { "pointer-events:none;" } else { "" },
                                    sh = abs.min(2.0) * 0.19,
                                )
                            };
                            let title = move || item().map(|i| i.title).unwrap_or_default();
                            view! {
                                <button
                                    type="button"
                                    class="gc-card"
                                    data-active=move || selected().then_some("")
                                    tabindex=move || if selected() { "0" } else { "-1" }
                                    aria-label=move || {
                                        if selected() {
                                            format!("Preview {}", title())
                                        } else {
                                            format!("Select {}", title())
                                        }
                                    }
                                    aria-current=move || selected().then_some("true")
                                    aria-hidden=move || hidden().then_some("true")
                                    style=style
                                    on:click=move |_| {
                                        if now_ms() < suppress_click_until.get_value() {
                                            return;
                                        }
                                        if selected() {
                                            if let Some(i) = item() {
                                                open_preview(i);
                                            }
                                        } else {
                                            select(slot);
                                        }
                                    }
                                >
                                    <span class="gc-poster">
                                        <img
                                            src=move || item().map(|i| i.image).unwrap_or_default()
                                            alt=move || format!("{} poster", title())
                                            draggable="false"
                                            loading=move || if d().abs() < 2 { "eager" } else { "lazy" }
                                        />
                                        <span class="gc-poster-shade" aria-hidden="true"></span>
                                        <span class="gc-watch" aria-hidden="true">
                                            <IconPlay size=13 />
                                            " Preview"
                                        </span>
                                    </span>
                                </button>
                            }
                        }
                    />
                </div>

                <div class="gc-bottom">
                    <div class="gc-active-info">
                        <h2>{move || active().map(|a| a.title).unwrap_or_default()}</h2>
                        <p>{move || active().map(|a| a.subtitle).unwrap_or_default()}</p>
                    </div>
                    <div class="gc-dock" role="group" aria-label="Carousel controls">
                        <span class="gc-position" aria-hidden="true">
                            <span>{move || format!("{:02}", active_index() + 1)}</span>
                            <span>"/"</span>
                            <span>{move || format!("{:02}", len())}</span>
                        </span>
                        <div class="gc-transport">
                            <button
                                type="button"
                                aria-label="Previous slide"
                                disabled=move || len() < 2
                                on:click=move |_| select(index.get_untracked() - 1)
                            >
                                <IconChevron left=true />
                            </button>
                            <button
                                type="button"
                                class="gc-play-toggle"
                                aria-label=move || if playing.get() { "Pause carousel" } else { "Play carousel" }
                                aria-pressed=move || if playing.get() { "true" } else { "false" }
                                disabled=move || reduced || len() < 2
                                on:click=move |_| set_playing.update(|p| *p = !*p)
                            >
                                {move || if playing.get() {
                                    view! { <IconPause /> }.into_view()
                                } else {
                                    view! { <IconPlay size=14 /> }.into_view()
                                }}
                            </button>
                            <button
                                type="button"
                                aria-label="Next slide"
                                disabled=move || len() < 2
                                on:click=move |_| select(index.get_untracked() + 1)
                            >
                                <IconChevron left=false />
                            </button>
                        </div>
                    </div>
                    <p class="gc-hint">
                        <span>"Drag to explore"</span>
                        <span class="gc-hint-separator">"or"</span>
                        <kbd>"←"</kbd>
                        <kbd>"→"</kbd>
                        <span>"to browse"</span>
                    </p>
                </div>

                <p class="gc-sr-only" aria-live="polite" aria-atomic="true">
                    {move || {
                        if playing.get() {
                            String::new()
                        } else {
                            format!(
                                "{}. {} of {}.",
                                active().map(|a| a.title).unwrap_or_default(),
                                active_index() + 1,
                                len()
                            )
                        }
                    }}
                </p>

                <dialog
                    class="gc-dialog"
                    node_ref=dialog_ref
                    aria-labelledby="gc-preview-title"
                    on:cancel=move |_: web_sys::Event| set_preview.set(None)
                    on:close=move |_: web_sys::Event| set_preview.set(None)
                    on:click=move |ev: web_sys::MouseEvent| {
                        if ev.target() == ev.current_target() {
                            set_preview.set(None);
                        }
                    }
                >
                    {move || preview.get().map(|p| {
                        let art = p.backdrop.clone().unwrap_or_else(|| p.image.clone());
                        let wide = p.backdrop.is_some();
                        let href = p.href.clone();
                        view! {
                            <div class="gc-dialog-panel">
                                <div class="gc-dialog-bar">
                                    <span><i></i>"Preview"</span>
                                    <button type="button" on:click=move |_| set_preview.set(None)>
                                        <IconClose />
                                        " Close"
                                    </button>
                                </div>
                                <div class="gc-project-preview" data-wide=wide.then_some("")>
                                    <img src=art alt=format!("{} artwork", p.title) />
                                </div>
                                <div class="gc-dialog-caption">
                                    <div>
                                        <h2 id="gc-preview-title">{p.title.clone()}</h2>
                                        <div class="gc-badges">
                                            {p.badges.iter().map(|b| view! { <span class="gc-badge">{b.clone()}</span> }).collect_view()}
                                        </div>
                                        <p>{p.description.clone().unwrap_or_else(|| p.subtitle.clone())}</p>
                                    </div>
                                </div>
                                <div class="gc-dialog-actions">
                                    {href.map(|h| view! {
                                        <a class="gc-external" href=h on:click=move |_| set_preview.set(None)>
                                            <IconPlay size=14 />
                                            {primary_label}
                                        </a>
                                    })}
                                    <button type="button" class="gc-secondary" on:click=move |_| set_preview.set(None)>
                                        "Keep browsing"
                                    </button>
                                </div>
                            </div>
                        }
                    })}
                </dialog>
            </section>
        </Show>
    }
}

// --- Inline icons (replaces lucide-react) -----------------------------------

#[component]
fn IconPlay(#[prop(default = 14)] size: u32) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d="M7 4.8v14.4c0 .9 1 1.5 1.8 1L20 13a1.2 1.2 0 0 0 0-2L8.8 3.9C8 3.4 7 4 7 4.8Z"></path>
        </svg>
    }
}

#[component]
fn IconPause() -> impl IntoView {
    view! {
        <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <rect x="6" y="4" width="4" height="16" rx="1"></rect>
            <rect x="14" y="4" width="4" height="16" rx="1"></rect>
        </svg>
    }
}

#[component]
fn IconChevron(left: bool) -> impl IntoView {
    let d = if left {
        "m15 18-6-6 6-6"
    } else {
        "m9 18 6-6-6-6"
    };
    view! {
        <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d=d></path>
        </svg>
    }
}

#[component]
fn IconClose() -> impl IntoView {
    view! {
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
            <path d="M18 6 6 18M6 6l12 12"></path>
        </svg>
    }
}
